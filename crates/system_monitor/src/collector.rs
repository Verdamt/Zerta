//! Unified Tokio background actor collecting CPU, RAM, swap, DMI hardware, battery,
//! optional GPU, and process telemetry with zero duplicate polling.

use crate::linux_sys::{
    format_cpu_brand_short, read_cpu_max_freq_ghz, read_dmi_strings, read_linux_gpu_snapshot,
    read_power_state, read_process_pss_bytes,
};
use crate::processes::{aggregate_and_sort_processes, ProcessSortColumn, SortDirection};
use crate::{CpuSnapshot, HardwareInfo, MemorySnapshot, ProcessEntry, SystemSnapshot};
use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use sysinfo::{
    Components, CpuRefreshKind, MemoryRefreshKind, ProcessRefreshKind, ProcessesToUpdate,
    RefreshKind, System, UpdateKind, Users,
};
use tokio::sync::watch;

/// Maximum per-core history samples retained (`120 × 500ms = 60s` sliding window).
const MAX_CPU_HISTORY_SAMPLES: usize = 120;

/// Maximum number of top candidate PIDs probed via `/proc/<pid>/smaps_rollup` when the full
/// `Active Processes` modal is closed (keeps Top 5 PSS accurate while cutting >90% of kernel VMA walks).
const TOP_PSS_CANDIDATE_LIMIT: usize = 24;

/// Configuration options for spawning [`SystemMonitorHandle`].
#[derive(Debug, Clone)]
pub struct SystemMonitorConfig {
    pub exclude_threads_from_toplist: bool,
}

impl Default for SystemMonitorConfig {
    fn default() -> Self {
        Self {
            exclude_threads_from_toplist: true,
        }
    }
}

/// Handle owning the background system telemetry actor and latest immutable [`SystemSnapshot`].
#[derive(Debug)]
pub struct SystemMonitorHandle {
    rx: watch::Receiver<Arc<SystemSnapshot>>,
    active_processes_open: Arc<AtomicBool>,
    detailed_processes_visible: Arc<AtomicBool>,
    exclude_threads: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    task: Option<tokio::task::JoinHandle<()>>,
}

impl SystemMonitorHandle {
    /// Spawns the unified system telemetry collector onto `rt`.
    #[must_use]
    pub fn spawn(
        rt: &tokio::runtime::Handle,
        config: SystemMonitorConfig,
        on_update: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let active_processes_open = Arc::new(AtomicBool::new(false));
        let detailed_processes_visible = Arc::new(AtomicBool::new(true));
        let exclude_threads = Arc::new(AtomicBool::new(config.exclude_threads_from_toplist));
        let stop = Arc::new(AtomicBool::new(false));

        let initial = Arc::new(SystemSnapshot::default());
        let (tx, rx) = watch::channel(initial);

        let proc_flag = Arc::clone(&active_processes_open);
        let detail_flag = Arc::clone(&detailed_processes_visible);
        let group_flag = Arc::clone(&exclude_threads);
        let stop_flag = Arc::clone(&stop);

        let task = rt.spawn(async move {
            run_collector_loop(
                tx,
                proc_flag,
                detail_flag,
                group_flag,
                stop_flag,
                Arc::new(on_update),
            )
            .await;
        });

        Self {
            rx,
            active_processes_open,
            detailed_processes_visible,
            exclude_threads,
            stop,
            task: Some(task),
        }
    }

    /// Returns the most recent immutable system telemetry snapshot without blocking the UI thread.
    #[must_use]
    pub fn latest(&self) -> Arc<SystemSnapshot> {
        Arc::clone(&self.rx.borrow())
    }

    /// Raises process polling cadence from 2s to 1s while the `Active Processes` modal is open.
    pub fn set_active_processes_open(&self, open: bool) {
        self.active_processes_open.store(open, Ordering::Relaxed);
    }

    /// Controls whether the Top Processes list is visibly rendered (e.g. `SYS` rail tab open).
    /// When `false` and the `Active Processes` modal is closed, per-process `/proc/<pid>/smaps_rollup`
    /// walks are skipped to save CPU and kernel `mmap_lock` overhead.
    pub fn set_detailed_processes_visible(&self, visible: bool) {
        self.detailed_processes_visible
            .store(visible, Ordering::Relaxed);
    }

    /// Updates thread/name grouping mode dynamically.
    pub fn set_exclude_threads(&self, exclude: bool) {
        self.exclude_threads.store(exclude, Ordering::Relaxed);
    }

    /// Stops the background telemetry task cleanly.
    pub fn shutdown(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.task.take() {
            handle.abort();
        }
    }
}

impl Drop for SystemMonitorHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

struct SystemCollectorState {
    sys: System,
    components: Option<Components>,
    users: Option<Users>,
    hardware: HardwareInfo,
    max_speed_ghz: f32,
    per_core_history: Vec<VecDeque<(f64, f32)>>,
    cached_memory: MemorySnapshot,
    cached_power: crate::PowerState,
    cached_gpu: Option<crate::GpuSnapshot>,
    cached_processes: Vec<ProcessEntry>,
    cached_total_tasks: usize,
}

impl SystemCollectorState {
    /// Initializes synchronous `sysinfo` and Linux `/sys` probes on a blocking worker thread.
    fn init() -> Option<Self> {
        let sys = match System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        ) {
            Ok(s) => s,
            Err(err) => {
                tracing::error!(error = %err, "Failed to initialize sysinfo::System");
                return None;
            }
        };

        let components = Components::new_with_refreshed_list().ok();
        let users = Users::new_with_refreshed_list().ok();

        // Cached static hardware info (queried ONCE at startup, fixing eDEX-UI's 20s DMI polling)
        let (manufacturer, model, chassis) = read_dmi_strings();
        let raw_cpu_brand = sys
            .cpus()
            .first()
            .map_or_else(|| "CPU".to_owned(), |c| c.brand().to_owned());
        let cpu_brand = format_cpu_brand_short(&raw_cpu_brand);
        let logical_cores = sys.cpus().len().max(1);
        let max_speed_ghz = read_cpu_max_freq_ghz().unwrap_or_else(|| {
            let max_mhz = sys.cpus().iter().map(|c| c.frequency()).max().unwrap_or(0);
            (max_mhz as f32) / 1000.0
        });
        let os_label = std::env::consts::OS.to_owned();

        let hardware = HardwareInfo {
            manufacturer,
            model,
            chassis,
            cpu_brand,
            logical_cores,
            os_label,
        };

        let per_core_history =
            vec![VecDeque::with_capacity(MAX_CPU_HISTORY_SAMPLES); logical_cores];
        let cached_memory = read_memory_snapshot(&sys);
        let cached_power = read_power_state();
        let cached_gpu = read_linux_gpu_snapshot();

        Some(Self {
            sys,
            components,
            users,
            hardware,
            max_speed_ghz,
            per_core_history,
            cached_memory,
            cached_power,
            cached_gpu,
            cached_processes: Vec::new(),
            cached_total_tasks: 0,
        })
    }

    /// Executes one blocking telemetry collection tick off the Tokio async worker pool.
    fn collect_tick(
        &mut self,
        tick: u64,
        elapsed_secs: f64,
        active_processes_open: bool,
        detailed_processes_visible: bool,
        exclude_threads: bool,
    ) -> SystemSnapshot {
        // 1. CPU usage & frequency (every 500ms)
        self.sys
            .refresh_cpu_specifics(CpuRefreshKind::nothing().with_usage().with_frequency());
        let cpus = self.sys.cpus();
        let mut loads = Vec::with_capacity(cpus.len());
        let mut freq_sum_mhz: u64 = 0;
        for (idx, cpu) in cpus.iter().enumerate() {
            let load = cpu.usage().clamp(0.0, 100.0);
            loads.push(load);
            freq_sum_mhz = freq_sum_mhz.saturating_add(cpu.frequency());
            if let Some(hist) = self.per_core_history.get_mut(idx) {
                if hist.len() >= MAX_CPU_HISTORY_SAMPLES {
                    hist.pop_front();
                }
                hist.push_back((elapsed_secs, load));
            }
        }
        let speed_ghz = if cpus.is_empty() {
            0.0
        } else {
            (freq_sum_mhz as f32 / cpus.len() as f32) / 1000.0
        };
        let effective_max_ghz = self.max_speed_ghz.max(speed_ghz);

        let split = (loads.len() / 2).max(1);
        let bank_0_avg_pct = avg_pct(&loads[..split.min(loads.len())]);
        let bank_1_avg_pct = if split < loads.len() {
            avg_pct(&loads[split..])
        } else {
            bank_0_avg_pct
        };

        // 2. Memory, Swap, Battery, Temperature & GPU (every 1.5s = every 3 ticks, plus tick 0)
        if tick == 0 || tick.is_multiple_of(3) {
            self.sys
                .refresh_memory_specifics(MemoryRefreshKind::everything());
            self.cached_memory = read_memory_snapshot(&self.sys);
            self.cached_power = read_power_state();
            self.cached_gpu = read_linux_gpu_snapshot();
            if let Some(ref mut comps) = self.components {
                comps.refresh(false);
            }
        }

        let temp_celsius = self.components.as_ref().and_then(pick_cpu_temp_celsius);

        // 3. Processes (every 1s when Active Processes modal open, else every 2s, plus tick 0)
        let proc_period = if active_processes_open { 2 } else { 4 };
        if tick == 0 || tick.is_multiple_of(proc_period) {
            let proc_kind = ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .with_user(UpdateKind::OnlyIfNotSet)
                .without_tasks();
            self.sys
                .refresh_processes_specifics(ProcessesToUpdate::All, true, proc_kind);
            if tick.is_multiple_of(40) {
                if let Some(ref mut u) = self.users {
                    u.refresh();
                }
            }
            let total_mem_f = self.cached_memory.total_bytes.max(1) as f64;
            let mut raw_procs: Vec<ProcessEntry> = self
                .sys
                .processes()
                .values()
                .filter(|p| p.thread_kind().is_none())
                .map(|p| {
                    let pid = p.pid().as_u32();
                    let user_name = p
                        .user_id()
                        .and_then(|uid| self.users.as_ref().and_then(|u| u.get_user_by_id(uid)))
                        .map_or_else(|| "-".to_owned(), |u| u.name().to_owned());
                    let rss_bytes = p.memory();
                    let mem_pct =
                        ((rss_bytes as f64 / total_mem_f) * 100.0).clamp(0.0, 100.0) as f32;
                    ProcessEntry {
                        pid,
                        name: p.name().to_string_lossy().into_owned(),
                        user: user_name,
                        cpu_pct: p.cpu_usage().max(0.0),
                        mem_pct,
                        mem_is_pss: false,
                        state: format!("{:?}", p.status()),
                        started_unix_secs: p.start_time(),
                        runtime_secs: p.run_time(),
                    }
                })
                .collect();

            // Upgrade RSS -> Linux PSS via `/proc/<pid>/smaps_rollup` selectively:
            // - Full modal open: probe all processes so every row in the 8-column table shows PSS.
            // - Rail SYS tab visible (modal closed): probe only top candidate PIDs (<= 24) to avoid
            //   walking page tables of hundreds of idle background processes every 2 seconds.
            // - Zen mode / rail collapsed / non-SYS tab: skip `smaps_rollup` completely.
            if active_processes_open {
                for proc in &mut raw_procs {
                    if let Some(pss) = read_process_pss_bytes(proc.pid) {
                        proc.mem_pct =
                            ((pss as f64 / total_mem_f) * 100.0).clamp(0.0, 100.0) as f32;
                        proc.mem_is_pss = true;
                    }
                }
            } else if detailed_processes_visible {
                let candidates = select_pss_candidate_pids(&raw_procs, TOP_PSS_CANDIDATE_LIMIT);
                for proc in &mut raw_procs {
                    if candidates.contains(&proc.pid) {
                        if let Some(pss) = read_process_pss_bytes(proc.pid) {
                            proc.mem_pct =
                                ((pss as f64 / total_mem_f) * 100.0).clamp(0.0, 100.0) as f32;
                            proc.mem_is_pss = true;
                        }
                    }
                }
            }

            self.cached_total_tasks = raw_procs.len();
            self.cached_processes = aggregate_and_sort_processes(
                &raw_procs,
                exclude_threads,
                ProcessSortColumn::DefaultScore,
                SortDirection::Descending,
            );
        }

        let uptime_secs = System::uptime().unwrap_or(0);
        let cpu_history = self
            .per_core_history
            .iter()
            .map(|dq| dq.iter().copied().collect())
            .collect();

        SystemSnapshot {
            hardware: self.hardware.clone(),
            uptime_secs,
            power: self.cached_power,
            cpu: CpuSnapshot {
                per_core_load_pct: loads,
                bank_0_avg_pct,
                bank_1_avg_pct,
                temp_celsius,
                speed_ghz,
                max_speed_ghz: effective_max_ghz,
                total_tasks: self.cached_total_tasks,
            },
            cpu_history,
            sample_clock_secs: elapsed_secs,
            memory: self.cached_memory.clone(),
            gpu: self.cached_gpu.clone(),
            processes: self.cached_processes.clone(),
        }
    }
}

async fn run_collector_loop(
    tx: watch::Sender<Arc<SystemSnapshot>>,
    active_processes_open: Arc<AtomicBool>,
    detailed_processes_visible: Arc<AtomicBool>,
    exclude_threads: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    on_update: Arc<dyn Fn() + Send + Sync>,
) {
    let Ok(Some(mut state)) = tokio::task::spawn_blocking(SystemCollectorState::init).await else {
        return;
    };

    let start_instant = Instant::now();
    let mut tick: u64 = 0;
    let mut interval = tokio::time::interval(Duration::from_millis(500));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    while !stop.load(Ordering::Acquire) {
        interval.tick().await;
        if stop.load(Ordering::Acquire) {
            break;
        }

        let elapsed_secs = start_instant.elapsed().as_secs_f64();
        let active_open = active_processes_open.load(Ordering::Relaxed);
        let detail_vis = detailed_processes_visible.load(Ordering::Relaxed);
        let exclude_now = exclude_threads.load(Ordering::Relaxed);
        let cur_tick = tick;

        let Ok((next_state, snapshot)) = tokio::task::spawn_blocking(move || {
            let snap =
                state.collect_tick(cur_tick, elapsed_secs, active_open, detail_vis, exclude_now);
            (state, snap)
        })
        .await
        else {
            break;
        };
        state = next_state;

        if tx.send(Arc::new(snapshot)).is_err() {
            break;
        }
        on_update();
        tick = tick.wrapping_add(1);
    }
}

/// Selects at most `limit` top candidate PIDs (union of top memory and top CPU consumers)
/// for selective `/proc/<pid>/smaps_rollup` PSS upgrades when the full process modal is closed.
#[must_use]
fn select_pss_candidate_pids(procs: &[ProcessEntry], limit: usize) -> HashSet<u32> {
    if limit == 0 || procs.is_empty() {
        return HashSet::new();
    }
    let mut by_score: Vec<usize> = (0..procs.len()).collect();
    by_score.sort_by(|&a, &b| {
        let sa = procs[a].cpu_pct + procs[a].mem_pct;
        let sb = procs[b].cpu_pct + procs[b].mem_pct;
        sb.total_cmp(&sa)
    });
    let mut by_mem: Vec<usize> = (0..procs.len()).collect();
    by_mem.sort_by(|&a, &b| procs[b].mem_pct.total_cmp(&procs[a].mem_pct));

    let mut chosen = HashSet::with_capacity(limit.min(procs.len()));
    let score_quota = (limit / 2).max(1);
    for idx in by_score.into_iter().take(score_quota) {
        chosen.insert(procs[idx].pid);
    }
    for idx in by_mem {
        if chosen.len() >= limit {
            break;
        }
        chosen.insert(procs[idx].pid);
    }
    chosen
}

fn read_memory_snapshot(sys: &System) -> MemorySnapshot {
    let total = sys.total_memory();
    let available = sys.available_memory();
    let free = sys.free_memory();
    let active = total.saturating_sub(available);
    MemorySnapshot {
        total_bytes: total,
        active_bytes: active,
        available_bytes: available,
        free_bytes: free,
        swap_total_bytes: sys.total_swap(),
        swap_used_bytes: sys.used_swap(),
    }
}

fn avg_pct(slice: &[f32]) -> u8 {
    if slice.is_empty() {
        return 0;
    }
    let sum: f32 = slice.iter().copied().sum();
    (sum / slice.len() as f32).round().clamp(0.0, 100.0) as u8
}

fn pick_cpu_temp_celsius(components: &Components) -> Option<f32> {
    let mut best_preferred: Option<f32> = None;
    let mut best_any: Option<f32> = None;

    for comp in components {
        let Some(temp) = comp.temperature() else {
            continue;
        };
        if !temp.is_finite() || temp <= 0.0 || temp >= 150.0 {
            continue;
        }
        let label = comp.label().to_ascii_lowercase();
        if label.contains("package")
            || label.contains("tctl")
            || label.contains("tdie")
            || label.contains("core")
            || label.contains("cpu")
        {
            best_preferred = Some(best_preferred.map_or(temp, |prev| prev.max(temp)));
        } else {
            best_any = Some(best_any.map_or(temp, |prev| prev.max(temp)));
        }
    }

    best_preferred.or(best_any)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn avg_pct_handles_empty_and_clamps_bounds() {
        assert_eq!(avg_pct(&[]), 0);
        assert_eq!(avg_pct(&[20.0, 40.0, 60.0]), 40);
        assert_eq!(avg_pct(&[150.0, 200.0]), 100);
        assert_eq!(avg_pct(&[-10.0, -5.0]), 0);
    }

    #[test]
    fn selective_pss_candidate_picker_bounds_count_and_keeps_top_cpu_and_mem() {
        let mut procs: Vec<ProcessEntry> = (0..100)
            .map(|i| ProcessEntry {
                pid: 1000 + i,
                name: format!("idle-{i}"),
                user: "u".to_owned(),
                cpu_pct: 0.1,
                mem_pct: 0.1,
                mem_is_pss: false,
                state: "Sleep".to_owned(),
                started_unix_secs: 0,
                runtime_secs: 0,
            })
            .collect();
        procs[77].cpu_pct = 85.0; // Hot CPU process
        procs[42].mem_pct = 30.0; // Heavy RAM process

        let chosen = select_pss_candidate_pids(&procs, 12);
        assert_eq!(chosen.len(), 12);
        assert!(chosen.contains(&1077));
        assert!(chosen.contains(&1042));
    }

    #[test]
    fn collector_handle_collects_live_snapshot_toggles_flags_and_shuts_down() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();

        let handle = SystemMonitorHandle::spawn(rt.handle(), SystemMonitorConfig::default(), || {});
        handle.set_active_processes_open(true);
        handle.set_exclude_threads(false);
        handle.set_exclude_threads(true);

        let deadline = Instant::now() + Duration::from_secs(4);
        let mut snap = handle.latest();
        while snap.memory.total_bytes == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(25));
            snap = handle.latest();
        }
        assert!(snap.memory.total_bytes > 0);
        assert!(snap.memory.active_bytes <= snap.memory.total_bytes);
        assert!(!snap.cpu.per_core_load_pct.is_empty());

        let mut handle = handle;
        handle.shutdown();
        rt.shutdown_timeout(Duration::from_millis(250));
    }
}
