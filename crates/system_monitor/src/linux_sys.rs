//! Direct Linux `/sys` and `/proc` hardware, battery/power, CPU frequency/temp,
//! and optional GPU DRM/hwmon readers (100% safe Rust, fixture-testable parsers).

use crate::{GpuSnapshot, PowerState};
#[cfg(target_os = "linux")]
use std::path::Path;

/// Maps SMBIOS numeric chassis type code (`/sys/class/dmi/id/chassis_type`) to a concise label.
#[must_use]
pub fn smbios_chassis_label(code: u32) -> &'static str {
    match code {
        3 => "Desktop",
        4 => "Low Profile",
        6 => "Mini Tower",
        7 => "Tower",
        8 => "Portable",
        9 => "Laptop",
        10 => "Notebook",
        11 => "Hand Held",
        13 => "All-in-One",
        14 => "Sub Notebook",
        15 => "Space-Saving",
        17 => "Main Server",
        23 => "Rack Mount",
        30 => "Tablet",
        31 => "Convertible",
        32 => "Detachable",
        _ => "Desktop",
    }
}

/// Deduplicates `raw_model` against `manufacturer` and `chassis` and trims to at most 2 words,
/// matching eDEX-UI's `hardwareInspector.class.js` formatting (`SYS-03`).
#[must_use]
pub fn format_hardware_model(manufacturer: &str, raw_model: &str, chassis: &str) -> String {
    let mfr_lower = manufacturer.trim().to_ascii_lowercase();
    let ch_lower = chassis.trim().to_ascii_lowercase();

    let words: Vec<&str> = raw_model
        .split_whitespace()
        .filter(|w| {
            let wl = w.to_ascii_lowercase();
            !wl.is_empty() && wl != mfr_lower && wl != ch_lower
        })
        .take(2)
        .collect();

    if words.is_empty() {
        let fallback = raw_model.trim();
        if fallback.is_empty() {
            "UNKNOWN".to_owned()
        } else {
            fallback
                .split_whitespace()
                .take(2)
                .collect::<Vec<_>>()
                .join(" ")
        }
    } else {
        words.join(" ")
    }
}

/// Shortens verbose CPU brand strings to at most 30 characters for the `CPU USAGE` header.
#[must_use]
pub fn format_cpu_brand_short(brand: &str) -> String {
    let cleaned = brand
        .replace("(R)", "")
        .replace("(TM)", "")
        .replace("CPU", "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.chars().count() <= 30 {
        cleaned
    } else {
        let mut s: String = cleaned.chars().take(29).collect();
        s.push('…');
        s
    }
}

/// Parses Linux `/sys/class/power_supply/*` entries into a canonical [`PowerState`].
#[must_use]
pub fn parse_power_state_entries(entries: &[PowerSupplyEntry]) -> PowerState {
    let mut has_battery = false;
    let mut charging = false;
    let mut wired = false;
    let mut best_capacity: Option<u8> = None;

    for entry in entries {
        if entry.kind.eq_ignore_ascii_case("battery") {
            has_battery = true;
            if let Some(cap) = entry.capacity {
                let clamped = cap.min(100);
                best_capacity = Some(best_capacity.map_or(clamped, |prev| prev.max(clamped)));
            }
            let st = entry.status.trim().to_ascii_lowercase();
            if st == "charging" {
                charging = true;
            } else if st == "full" || st == "not charging" {
                wired = true;
            }
        } else if entry.kind.eq_ignore_ascii_case("mains") && entry.online == Some(true) {
            wired = true;
        }
    }

    if !has_battery {
        return PowerState::DesktopOn;
    }
    if charging {
        return PowerState::Charging;
    }
    if wired {
        return PowerState::Wired;
    }
    PowerState::Discharging(best_capacity.unwrap_or(0))
}

/// Raw power supply sysfs snapshot used by [`parse_power_state_entries`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PowerSupplyEntry {
    pub kind: String,
    pub status: String,
    pub capacity: Option<u8>,
    pub online: Option<bool>,
}

/// Reads static DMI manufacturer, model, and chassis labels (cached once at startup).
#[must_use]
pub fn read_dmi_strings() -> (String, String, String) {
    #[cfg(target_os = "linux")]
    {
        let raw_mfr = read_trimmed("/sys/class/dmi/id/sys_vendor")
            .or_else(|| read_trimmed("/sys/class/dmi/id/board_vendor"))
            .unwrap_or_else(|| "Generic".to_owned());
        let mfr = raw_mfr
            .split_whitespace()
            .next()
            .unwrap_or("Generic")
            .to_owned();
        let chassis = read_trimmed("/sys/class/dmi/id/chassis_type")
            .and_then(|s| s.parse::<u32>().ok())
            .map_or_else(
                || "Desktop".to_owned(),
                |c| smbios_chassis_label(c).to_owned(),
            );
        let raw_model = read_trimmed("/sys/class/dmi/id/product_name")
            .or_else(|| read_trimmed("/sys/class/dmi/id/board_name"))
            .unwrap_or_else(|| "Linux".to_owned());
        let model = format_hardware_model(&mfr, &raw_model, &chassis);
        (mfr, model, chassis)
    }
    #[cfg(not(target_os = "linux"))]
    {
        (
            "Generic".to_owned(),
            std::env::consts::ARCH.to_owned(),
            "Desktop".to_owned(),
        )
    }
}

/// Reads current battery/AC [`PowerState`] directly from `/sys/class/power_supply`.
#[must_use]
pub fn read_power_state() -> PowerState {
    #[cfg(target_os = "linux")]
    {
        let dir = Path::new("/sys/class/power_supply");
        let Ok(read_dir) = std::fs::read_dir(dir) else {
            return PowerState::DesktopOn;
        };
        let mut entries = Vec::new();
        for item in read_dir.flatten() {
            let p = item.path();
            let Some(kind) = read_trimmed_path(&p.join("type")) else {
                continue;
            };
            let status = read_trimmed_path(&p.join("status")).unwrap_or_default();
            let capacity =
                read_trimmed_path(&p.join("capacity")).and_then(|s| s.parse::<u8>().ok());
            let online = read_trimmed_path(&p.join("online")).map(|s| s == "1");
            entries.push(PowerSupplyEntry {
                kind,
                status,
                capacity,
                online,
            });
        }
        parse_power_state_entries(&entries)
    }
    #[cfg(not(target_os = "linux"))]
    {
        PowerState::DesktopOn
    }
}

/// Reads CPU maximum rated frequency in GHz from Linux `cpufreq` sysfs if available.
#[must_use]
pub fn read_cpu_max_freq_ghz() -> Option<f32> {
    #[cfg(target_os = "linux")]
    {
        let khz = read_trimmed("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq")
            .or_else(|| read_trimmed("/sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq"))
            .and_then(|s| s.parse::<f64>().ok())?;
        if khz > 0.0 {
            Some((khz / 1_000_000.0) as f32)
        } else {
            None
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Reads Linux DRM/hwmon GPU summary if exposed by kernel drivers (`SYS-10`).
#[must_use]
pub fn read_linux_gpu_snapshot() -> Option<GpuSnapshot> {
    #[cfg(target_os = "linux")]
    {
        let drm = Path::new("/sys/class/drm");
        let entries = std::fs::read_dir(drm).ok()?;
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name_str) = name.to_str() else {
                continue;
            };
            // Match `card0`, `card1`, ... (skip connector nodes like `card0-eDP-1`)
            if !name_str.starts_with("card") || name_str.contains('-') {
                continue;
            }
            let dev = entry.path().join("device");
            let Some(vendor_hex) = read_trimmed_path(&dev.join("vendor")) else {
                continue;
            };
            let vendor_name = match vendor_hex.to_ascii_lowercase().as_str() {
                "0x8086" => "Intel GPU",
                "0x1002" => "AMD Radeon",
                "0x10de" => "NVIDIA GPU",
                _ => "DRM GPU",
            };
            let utilization_pct = read_trimmed_path(&dev.join("gpu_busy_percent"))
                .and_then(|s| s.parse::<f32>().ok());
            let vram_used_bytes = read_trimmed_path(&dev.join("mem_info_vram_used"))
                .and_then(|s| s.parse::<u64>().ok());
            let vram_total_bytes = read_trimmed_path(&dev.join("mem_info_vram_total"))
                .and_then(|s| s.parse::<u64>().ok());
            let temp_celsius = read_hwmon_temp(&dev.join("hwmon"));

            return Some(GpuSnapshot {
                name: vendor_name.to_owned(),
                utilization_pct,
                temp_celsius,
                vram_used_bytes,
                vram_total_bytes,
            });
        }
        None
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

#[cfg(target_os = "linux")]
fn read_hwmon_temp(hwmon_dir: &Path) -> Option<f32> {
    let entries = std::fs::read_dir(hwmon_dir).ok()?;
    for entry in entries.flatten() {
        if let Some(milli_c) =
            read_trimmed_path(&entry.path().join("temp1_input")).and_then(|s| s.parse::<f32>().ok())
        {
            if milli_c > 0.0 && milli_c < 150_000.0 {
                return Some(milli_c / 1000.0);
            }
        }
    }
    None
}

/// Parses `Pss:` (in KiB) from Linux `/proc/<pid>/smaps_rollup` and returns bytes.
#[must_use]
pub fn parse_smaps_rollup_pss_bytes(raw: &str) -> Option<u64> {
    for line in raw.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("Pss:") {
            let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb.saturating_mul(1024));
        }
    }
    None
}

/// Reads Linux Proportional Set Size (`Pss`) in bytes from `/proc/<pid>/smaps_rollup`.
///
/// Returns `None` on non-Linux systems, when the process has exited, or when kernel
/// permissions (`EACCES`) prevent reading another user's memory maps.
#[must_use]
pub fn read_process_pss_bytes(pid: u32) -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let raw = std::fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).ok()?;
        parse_smaps_rollup_pss_bytes(&raw)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = pid;
        None
    }
}

#[cfg(target_os = "linux")]
fn read_trimmed(path: &str) -> Option<String> {
    read_trimmed_path(Path::new(path))
}

#[cfg(target_os = "linux")]
fn read_trimmed_path(path: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(path).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("to be filled by o.e.m.")
        || trimmed.eq_ignore_ascii_case("default string")
    {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_hardware_model_and_chassis_cleanly() {
        assert_eq!(smbios_chassis_label(10), "Notebook");
        assert_eq!(smbios_chassis_label(3), "Desktop");
        assert_eq!(
            format_hardware_model("LENOVO", "LENOVO ThinkPad X240 Notebook", "Notebook"),
            "ThinkPad X240"
        );
        assert_eq!(
            format_cpu_brand_short("Intel(R) Core(TM) i5-4200U CPU @ 1.60GHz"),
            "Intel Core i5-4200U @ 1.60GHz"
        );
    }

    #[test]
    fn parses_power_state_from_battery_and_ac_fixtures() {
        assert_eq!(parse_power_state_entries(&[]), PowerState::DesktopOn);

        let discharging = vec![PowerSupplyEntry {
            kind: "Battery".to_owned(),
            status: "Discharging".to_owned(),
            capacity: Some(67),
            online: None,
        }];
        assert_eq!(
            parse_power_state_entries(&discharging),
            PowerState::Discharging(67)
        );

        let charging = vec![PowerSupplyEntry {
            kind: "Battery".to_owned(),
            status: "Charging".to_owned(),
            capacity: Some(82),
            online: None,
        }];
        assert_eq!(parse_power_state_entries(&charging), PowerState::Charging);

        let full_wired = vec![
            PowerSupplyEntry {
                kind: "Mains".to_owned(),
                status: String::new(),
                capacity: None,
                online: Some(true),
            },
            PowerSupplyEntry {
                kind: "Battery".to_owned(),
                status: "Full".to_owned(),
                capacity: Some(100),
                online: None,
            },
        ];
        assert_eq!(parse_power_state_entries(&full_wired), PowerState::Wired);
    }

    #[test]
    fn parses_smaps_rollup_pss_bytes_accurately() {
        let sample = "\
55b3c4000000-7ffd00000000 ---p 00000000 00:00 0                          [rollup]
Rss:               64200 kB
Pss:               31488 kB
Pss_Dirty:         28000 kB
Shared_Clean:      32712 kB
";
        assert_eq!(parse_smaps_rollup_pss_bytes(sample), Some(31_488 * 1024));
        assert_eq!(parse_smaps_rollup_pss_bytes("Rss: 120 kB\n"), None);
        assert_eq!(parse_smaps_rollup_pss_bytes("Pss: not_a_number kB\n"), None);

        #[cfg(target_os = "linux")]
        {
            let self_pss = read_process_pss_bytes(std::process::id());
            assert!(self_pss.is_some_and(|bytes| bytes > 0));
        }
    }
}
