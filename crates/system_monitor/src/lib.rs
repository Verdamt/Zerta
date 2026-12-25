//! Unified system telemetry service, domain models, Linux `/sys` hardware/power/GPU
//! probes, and process aggregation/sorting for **ZERTA**.

#![forbid(unsafe_code)]

pub mod collector;
pub mod linux_sys;
pub mod processes;

pub use collector::{SystemMonitorConfig, SystemMonitorHandle};
pub use linux_sys::{
    format_cpu_brand_short, format_hardware_model, parse_power_state_entries,
    parse_smaps_rollup_pss_bytes, read_dmi_strings, read_linux_gpu_snapshot, read_power_state,
    read_process_pss_bytes, smbios_chassis_label, PowerSupplyEntry,
};
pub use processes::{
    aggregate_and_sort_processes, format_runtime_ddhhmmss, format_uptime_parts, ProcessSortColumn,
    SortDirection,
};

use serde::{Deserialize, Serialize};

/// Total cells in the signature 40×11 RAM watcher dot matrix.
pub const RAM_MATRIX_DOTS: u16 = 440;

/// Static DMI / platform hardware summary (cached once at startup).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub manufacturer: String,
    pub model: String,
    pub chassis: String,
    pub cpu_brand: String,
    pub logical_cores: usize,
    pub os_label: String,
}

/// Power / battery indicator state matching `mod_sysinfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PowerState {
    Charging,
    Wired,
    Discharging(u8),
    #[default]
    DesktopOn,
}

/// Live CPU utilization, frequency, temperature, and task counts.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CpuSnapshot {
    pub per_core_load_pct: Vec<f32>,
    pub bank_0_avg_pct: u8,
    pub bank_1_avg_pct: u8,
    pub temp_celsius: Option<f32>,
    pub speed_ghz: f32,
    pub max_speed_ghz: f32,
    pub total_tasks: usize,
}

/// Quantized RAM 440-dot distribution (`active + available + free == 440`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RamDotDistribution {
    pub active: u16,
    pub available: u16,
    pub free: u16,
}

impl RamDotDistribution {
    /// Quantizes memory metrics safely into exactly `440` dots without throwing on kernel
    /// accounting discrepancies (fixing eDEX-UI's `ramwatcher.class.js:40` throw bug).
    #[must_use]
    pub fn from_bytes(total: u64, active: u64, available: u64, free: u64) -> Self {
        if total == 0 {
            return Self {
                active: 0,
                available: 0,
                free: RAM_MATRIX_DOTS,
            };
        }
        let total_f = total as f64;
        let dots_f = f64::from(RAM_MATRIX_DOTS);
        let active_dots = ((active.min(total) as f64 / total_f) * dots_f)
            .round()
            .clamp(0.0, dots_f) as u16;
        let cached_bytes = available.saturating_sub(free).min(total);
        let avail_dots = ((cached_bytes as f64 / total_f) * dots_f)
            .round()
            .clamp(0.0, f64::from(RAM_MATRIX_DOTS.saturating_sub(active_dots)))
            as u16;
        let free_dots = RAM_MATRIX_DOTS.saturating_sub(active_dots.saturating_add(avail_dots));
        Self {
            active: active_dots,
            available: avail_dots,
            free: free_dots,
        }
    }
}

/// RAM and swap telemetry snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MemorySnapshot {
    pub total_bytes: u64,
    pub active_bytes: u64,
    pub available_bytes: u64,
    pub free_bytes: u64,
    pub swap_total_bytes: u64,
    pub swap_used_bytes: u64,
}

impl MemorySnapshot {
    /// Computes the 440-dot matrix distribution for this snapshot.
    #[must_use]
    pub fn dot_distribution(&self) -> RamDotDistribution {
        RamDotDistribution::from_bytes(
            self.total_bytes,
            self.active_bytes,
            self.available_bytes,
            self.free_bytes,
        )
    }
}

/// Optional GPU telemetry snapshot (populated where Linux DRM/hwmon reports metrics).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GpuSnapshot {
    pub name: String,
    pub utilization_pct: Option<f32>,
    pub temp_celsius: Option<f32>,
    pub vram_used_bytes: Option<u64>,
    pub vram_total_bytes: Option<u64>,
}

/// Single running process entry for `Toplist` and the `Active Processes` modal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub user: String,
    pub cpu_pct: f32,
    pub mem_pct: f32,
    /// `true` when `mem_pct` was computed from Linux proportional set size (`Pss` in
    /// `/proc/<pid>/smaps_rollup`); `false` when using `RSS` fallback (which includes shared pages).
    #[serde(default)]
    pub mem_is_pss: bool,
    pub state: String,
    pub started_unix_secs: u64,
    #[serde(default)]
    pub runtime_secs: u64,
}

/// Immutable system telemetry snapshot shared with the UI thread.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SystemSnapshot {
    pub hardware: HardwareInfo,
    pub uptime_secs: u64,
    pub power: PowerState,
    pub cpu: CpuSnapshot,
    /// Per-core timestamped `(elapsed_secs, load_pct)` history for dual-bank streaming charts.
    pub cpu_history: Vec<Vec<(f64, f32)>>,
    /// Monotonic collector clock (seconds) matching the latest sample timestamps.
    pub sample_clock_secs: f64,
    pub memory: MemorySnapshot,
    pub gpu: Option<GpuSnapshot>,
    pub processes: Vec<ProcessEntry>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ram_dot_distribution_always_sums_to_440() {
        let cases = [
            (0, 0, 0, 0),
            (1000, 500, 500, 200),
            (1000, 1000, 0, 0),
            (1000, 999, 999, 0), // overcommitted / divergent kernel stats
            (4_000_000_000, 1_600_000_000, 2_100_000_000, 850_000_000),
        ];
        for (total, active, avail, free) in cases {
            let dist = RamDotDistribution::from_bytes(total, active, avail, free);
            assert_eq!(dist.active + dist.available + dist.free, RAM_MATRIX_DOTS);
        }
    }
}
