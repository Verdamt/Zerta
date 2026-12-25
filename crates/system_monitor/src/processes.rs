//! Process aggregation (`exclude_threads_from_toplist`), 8-column sorting (`Active Processes`),
//! and eDEX-UI uptime/runtime formatters.

use crate::ProcessEntry;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Sortable columns of the `Active Processes` modal (`SYS-09`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ProcessSortColumn {
    /// Default `Toplist` score: `(cpu_pct * 100.0 + mem_pct)` descending.
    #[default]
    DefaultScore,
    Pid,
    Name,
    User,
    Cpu,
    Memory,
    State,
    Started,
    Runtime,
}

/// 3-state sort direction matching eDEX-UI's `Active Processes` header clicks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SortDirection {
    #[default]
    Descending,
    Ascending,
}

impl SortDirection {
    /// Toggles sort direction between descending and ascending.
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Descending => Self::Ascending,
            Self::Ascending => Self::Descending,
        }
    }
}

/// Aggregates processes sharing the same name when `group_by_name == true`
/// (matching eDEX-UI's `excludeThreadsFromToplist`) and sorts them by `column` / `dir`.
#[must_use]
pub fn aggregate_and_sort_processes(
    entries: &[ProcessEntry],
    group_by_name: bool,
    column: ProcessSortColumn,
    dir: SortDirection,
) -> Vec<ProcessEntry> {
    let mut list = if group_by_name {
        let mut grouped: BTreeMap<String, ProcessEntry> = BTreeMap::new();
        for proc in entries {
            grouped
                .entry(proc.name.clone())
                .and_modify(|agg| {
                    agg.cpu_pct += proc.cpu_pct;
                    agg.mem_pct = (agg.mem_pct + proc.mem_pct).clamp(0.0, 100.0);
                    agg.mem_is_pss = agg.mem_is_pss && proc.mem_is_pss;
                    if proc.pid < agg.pid {
                        agg.pid = proc.pid;
                    }
                    if proc.runtime_secs > agg.runtime_secs {
                        agg.runtime_secs = proc.runtime_secs;
                    }
                })
                .or_insert_with(|| proc.clone());
        }
        grouped.into_values().collect::<Vec<_>>()
    } else {
        entries.to_vec()
    };

    list.sort_by(|a, b| {
        let ord = match column {
            ProcessSortColumn::DefaultScore => {
                let sa = a.cpu_pct * 100.0 + a.mem_pct;
                let sb = b.cpu_pct * 100.0 + b.mem_pct;
                sa.total_cmp(&sb)
            }
            ProcessSortColumn::Pid => a.pid.cmp(&b.pid),
            ProcessSortColumn::Name => a
                .name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase()),
            ProcessSortColumn::User => a
                .user
                .to_ascii_lowercase()
                .cmp(&b.user.to_ascii_lowercase()),
            ProcessSortColumn::Cpu => a.cpu_pct.total_cmp(&b.cpu_pct),
            ProcessSortColumn::Memory => a.mem_pct.total_cmp(&b.mem_pct),
            ProcessSortColumn::State => a.state.cmp(&b.state),
            ProcessSortColumn::Started => a.started_unix_secs.cmp(&b.started_unix_secs),
            ProcessSortColumn::Runtime => a.runtime_secs.cmp(&b.runtime_secs),
        };
        let ordered = match dir {
            SortDirection::Ascending => ord,
            SortDirection::Descending => ord.reverse(),
        };
        ordered.then_with(|| a.pid.cmp(&b.pid))
    });

    list
}

/// Formats system uptime into eDEX-UI's compact `DdHH:MM` parts `(days, hours, mins)`.
#[must_use]
pub fn format_uptime_parts(uptime_secs: u64) -> (u64, u64, u64) {
    let days = uptime_secs / 86_400;
    let hours = (uptime_secs % 86_400) / 3_600;
    let mins = (uptime_secs % 3_600) / 60;
    (days, hours, mins)
}

/// Formats process runtime as `DD:HH:MM:SS` for the `Active Processes` modal.
#[must_use]
pub fn format_runtime_ddhhmmss(secs: u64) -> String {
    let d = secs / 86_400;
    let h = (secs % 86_400) / 3_600;
    let m = (secs % 3_600) / 60;
    let s = secs % 60;
    format!("{d:02}:{h:02}:{m:02}:{s:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(pid: u32, name: &str, cpu: f32, mem: f32) -> ProcessEntry {
        ProcessEntry {
            pid,
            name: name.to_owned(),
            user: "zerta_user".to_owned(),
            cpu_pct: cpu,
            mem_pct: mem,
            mem_is_pss: true,
            state: "Run".to_owned(),
            started_unix_secs: 1_700_000_000,
            runtime_secs: 90_061,
        }
    }

    #[test]
    fn aggregates_same_name_processes_and_sorts_by_default_score() {
        let raw = vec![
            sample(200, "zerta", 1.5, 2.0),
            sample(150, "zerta", 2.5, 1.5),
            sample(10, "idle_daemon", 0.1, 10.0),
        ];

        let grouped = aggregate_and_sort_processes(
            &raw,
            true,
            ProcessSortColumn::DefaultScore,
            SortDirection::Descending,
        );
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[0].name, "zerta");
        assert_eq!(grouped[0].pid, 150);
        assert!((grouped[0].cpu_pct - 4.0).abs() < 1e-4);
        assert!((grouped[0].mem_pct - 3.5).abs() < 1e-4);
        assert!(grouped[0].mem_is_pss);

        let by_mem_asc = aggregate_and_sort_processes(
            &raw,
            true,
            ProcessSortColumn::Memory,
            SortDirection::Ascending,
        );
        assert_eq!(by_mem_asc[0].name, "zerta");
        assert_eq!(by_mem_asc[1].name, "idle_daemon");
    }

    #[test]
    fn grouped_memory_clamps_to_100_and_propagates_rss_fallback_flag() {
        let mut p1 = sample(10, "worker", 1.0, 60.0);
        p1.mem_is_pss = true;
        let mut p2 = sample(11, "worker", 1.0, 55.0);
        p2.mem_is_pss = false;
        let grouped = aggregate_and_sort_processes(
            &[p1, p2],
            true,
            ProcessSortColumn::Memory,
            SortDirection::Descending,
        );
        assert_eq!(grouped.len(), 1);
        assert!((grouped[0].mem_pct - 100.0).abs() < 1e-4);
        assert!(!grouped[0].mem_is_pss);
    }

    #[test]
    fn formats_uptime_and_runtime_strings() {
        assert_eq!(format_uptime_parts(90_061), (1, 1, 1));
        assert_eq!(format_runtime_ddhhmmss(90_061), "01:01:01:01");
    }
}
