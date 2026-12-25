//! Fast Linux DRM/Vulkan pre-probe and `StateDb` backend cache for `--renderer auto` (`L2`).
//!
//! Avoids multi-second Vulkan + `llvmpipe` ICD probing stalls on legacy integrated GPUs and
//! systems without hardware Vulkan ICDs while keeping explicit `--renderer vulkan` / `opengl`
//! overrides completely authoritative.

use std::path::Path;
use zerta_configuration::RendererBackend;
use zerta_core::StateDb;

/// `StateDb` `kv_state` key storing the verified `--renderer auto` backend for the active GPU.
pub(crate) const AUTO_WGPU_BACKEND_KV_KEY: &str = "auto_wgpu_backend_v1";

/// PCI vendor/device identifier pair discovered from Linux `/sys/class/drm/card*/device/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PciGpuId {
    pub(crate) vendor: u16,
    pub(crate) device: u16,
}

/// Selected `wgpu::Backends` and metadata for logging/caching during startup.
#[derive(Debug, Clone)]
pub(crate) struct BackendSelection {
    pub(crate) backends: wgpu::Backends,
    pub(crate) reason: &'static str,
    pub(crate) fingerprint: Option<String>,
}

/// Resolves the `wgpu::Backends` mask for startup, bypassing slow Vulkan/llvmpipe auto-probing
/// when cached or when a legacy pre-Skylake integrated GPU / missing hardware Vulkan ICD is detected.
pub(crate) fn select_wgpu_backends(
    requested: RendererBackend,
    state_db: &StateDb,
) -> BackendSelection {
    match requested {
        RendererBackend::Vulkan => BackendSelection {
            backends: wgpu::Backends::VULKAN,
            reason: "explicit-vulkan",
            fingerprint: None,
        },
        RendererBackend::OpenGl => BackendSelection {
            backends: wgpu::Backends::GL,
            reason: "explicit-opengl",
            fingerprint: None,
        },
        RendererBackend::Auto => {
            let gpus = read_linux_drm_pci_gpus(Path::new("/sys/class/drm"));
            let kernel = read_linux_kernel_release();
            let fingerprint = build_gpu_fingerprint(&gpus, &kernel);
            let cached_kv = state_db.get_kv(AUTO_WGPU_BACKEND_KV_KEY).ok().flatten();
            let has_hw_icd = has_hardware_vulkan_icd(&[
                Path::new("/usr/share/vulkan/icd.d"),
                Path::new("/etc/vulkan/icd.d"),
            ]);
            let (backends, reason) =
                resolve_auto_wgpu_backends(&gpus, has_hw_icd, cached_kv.as_deref(), &fingerprint);
            BackendSelection {
                backends,
                reason,
                fingerprint: Some(fingerprint),
            }
        }
    }
}

/// Pure decision function for `--renderer auto` backend selection.
#[must_use]
pub(crate) fn resolve_auto_wgpu_backends(
    gpus: &[PciGpuId],
    has_hw_icd: bool,
    cached_kv: Option<&str>,
    fingerprint: &str,
) -> (wgpu::Backends, &'static str) {
    if let Some(raw) = cached_kv {
        if let Some(cached) = decode_cached_backend(raw, fingerprint) {
            return (cached, "cached-auto-backend");
        }
    }
    if !has_hw_icd {
        return (wgpu::Backends::GL, "no-hw-vulkan-icd");
    }
    if !gpus.is_empty() && gpus.iter().all(|g| is_legacy_intel_vulkan_gpu(*g)) {
        return (wgpu::Backends::GL, "legacy-intel-fast-gl");
    }
    (wgpu::Backends::PRIMARY | wgpu::Backends::GL, "auto-probe")
}

/// Returns `true` for pre-Skylake Intel integrated GPUs (IvyBridge, Haswell, BayTrail,
/// Broadwell, CherryView) whose incomplete `hasvk` Vulkan drivers trigger multi-second
/// fallback stalls before `wgpu` selects OpenGL.
#[must_use]
pub(crate) fn is_legacy_intel_vulkan_gpu(gpu: PciGpuId) -> bool {
    if gpu.vendor != 0x8086 {
        return false;
    }
    matches!(
        gpu.device,
        0x0152..=0x016a // Gen7 IvyBridge
            | 0x0402..=0x042e // Gen7.5 Haswell Desktop/Mobile
            | 0x0a02..=0x0a2e // Gen7.5 Haswell ULT
            | 0x0c02..=0x0c2e // Gen7.5 Haswell SDV
            | 0x0d02..=0x0d2e // Gen7.5 Haswell CRW
            | 0x0f30..=0x0f33 // Gen7 Valleyview / BayTrail
            | 0x1602..=0x163e // Gen8 Broadwell
            | 0x22b0..=0x22b3 // Gen8 CherryView / Braswell
    )
}

/// Reads unique sorted PCI GPU `(vendor, device)` IDs from a Linux DRM sysfs directory.
#[must_use]
pub(crate) fn read_linux_drm_pci_gpus(drm_root: &Path) -> Vec<PciGpuId> {
    let mut gpus = Vec::new();
    let Ok(entries) = std::fs::read_dir(drm_root) else {
        return gpus;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        let Some(card_num) = name_str.strip_prefix("card") else {
            continue;
        };
        if card_num.is_empty() || !card_num.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let dev_dir = entry.path().join("device");
        let Some(vendor) = read_hex_u16(&dev_dir.join("vendor")) else {
            continue;
        };
        let Some(device) = read_hex_u16(&dev_dir.join("device")) else {
            continue;
        };
        gpus.push(PciGpuId { vendor, device });
    }
    gpus.sort();
    gpus.dedup();
    gpus
}

/// Checks whether at least one non-software Vulkan ICD manifest (`.json`) is installed.
#[must_use]
pub(crate) fn has_hardware_vulkan_icd(icd_dirs: &[&Path]) -> bool {
    // Respect explicit Vulkan loader environment overrides first when set.
    for env_key in ["VK_DRIVER_FILES", "VK_ICD_FILENAMES"] {
        if let Ok(val) = std::env::var(env_key) {
            if !val.trim().is_empty() {
                return val.split(':').any(|p| {
                    let path = Path::new(p.trim());
                    path.is_file() && !is_software_icd_filename(path)
                });
            }
        }
    }

    for dir in icd_dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let is_json = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("json"));
            if is_json && !is_software_icd_filename(&path) {
                return true;
            }
        }
    }
    false
}

/// Builds a compact hardware + kernel fingerprint to invalidate cached auto-backend decisions
/// automatically after a GPU or kernel/driver change.
#[must_use]
pub(crate) fn build_gpu_fingerprint(gpus: &[PciGpuId], kernel_release: &str) -> String {
    let gpu_part = if gpus.is_empty() {
        "none".to_owned()
    } else {
        gpus.iter()
            .map(|g| format!("{:04x}:{:04x}", g.vendor, g.device))
            .collect::<Vec<_>>()
            .join(",")
    };
    let kern = kernel_release.trim();
    format!(
        "{gpu_part}|{}",
        if kern.is_empty() { "unknown" } else { kern }
    )
}

/// Encodes an observed `wgpu::Backend` for persistence in `StateDb::kv_state`.
#[must_use]
pub(crate) fn encode_cached_backend(fingerprint: &str, backend: wgpu::Backend) -> Option<String> {
    let tag = match backend {
        wgpu::Backend::Gl => "gl",
        wgpu::Backend::Vulkan => "vulkan",
        _ => return None,
    };
    Some(format!("{fingerprint}={tag}"))
}

/// Decodes a cached backend entry when its hardware fingerprint still matches `expected_fingerprint`.
#[must_use]
pub(crate) fn decode_cached_backend(
    raw: &str,
    expected_fingerprint: &str,
) -> Option<wgpu::Backends> {
    let (fp, tag) = raw.rsplit_once('=')?;
    if fp != expected_fingerprint {
        return None;
    }
    match tag {
        "gl" => Some(wgpu::Backends::GL),
        "vulkan" => Some(wgpu::Backends::VULKAN),
        _ => None,
    }
}

fn is_software_icd_filename(path: &Path) -> bool {
    let lower = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    lower.starts_with("lvp_")
        || lower.contains("lavapipe")
        || lower.contains("swiftshader")
        || lower.contains("virtio")
}

fn read_hex_u16(path: &Path) -> Option<u16> {
    let raw = std::fs::read_to_string(path).ok()?;
    let trimmed = raw.trim();
    let hex = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    u16::from_str_radix(hex, 16).ok()
}

fn read_linux_kernel_release() -> String {
    std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_owned())
        .unwrap_or_default()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn fast_paths_legacy_intel_gpu_and_preserves_modern_gpus() {
        let haswell = PciGpuId {
            vendor: 0x8086,
            device: 0x0a16,
        };
        let fp_haswell = build_gpu_fingerprint(&[haswell], "6.8.0");
        let (backends, reason) = resolve_auto_wgpu_backends(&[haswell], true, None, &fp_haswell);
        assert_eq!(backends, wgpu::Backends::GL);
        assert_eq!(reason, "legacy-intel-fast-gl");

        // Modern AMD RDNA GPU keeps normal auto-probe when HW ICD is present
        let modern_amd = PciGpuId {
            vendor: 0x1002,
            device: 0x744c,
        };
        let fp_amd = build_gpu_fingerprint(&[modern_amd], "6.8.0");
        let (backends, reason) = resolve_auto_wgpu_backends(&[modern_amd], true, None, &fp_amd);
        assert_eq!(backends, wgpu::Backends::PRIMARY | wgpu::Backends::GL);
        assert_eq!(reason, "auto-probe");

        // Dual-GPU laptop (legacy Intel + discrete NVIDIA) must still allow auto-probe
        let discrete_nv = PciGpuId {
            vendor: 0x10de,
            device: 0x25a0,
        };
        let fp_dual = build_gpu_fingerprint(&[haswell, discrete_nv], "6.8.0");
        let (backends, reason) =
            resolve_auto_wgpu_backends(&[haswell, discrete_nv], true, None, &fp_dual);
        assert_eq!(backends, wgpu::Backends::PRIMARY | wgpu::Backends::GL);
        assert_eq!(reason, "auto-probe");
    }

    #[test]
    fn skips_vulkan_when_only_software_icd_is_present() {
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("lvp_icd.json"), "{}").unwrap();
        assert!(!has_hardware_vulkan_icd(&[dir.path()]));

        let (backends, reason) = resolve_auto_wgpu_backends(&[], false, None, "none|6.8.0");
        assert_eq!(backends, wgpu::Backends::GL);
        assert_eq!(reason, "no-hw-vulkan-icd");

        std::fs::write(dir.path().join("radeon_icd.json"), "{}").unwrap();
        assert!(has_hardware_vulkan_icd(&[dir.path()]));
    }

    #[test]
    fn caches_and_invalidates_auto_backend_by_hardware_fingerprint() {
        let fp1 = "1002:744c|6.8.0";
        let fp2 = "1002:744c|6.11.0";
        let encoded = encode_cached_backend(fp1, wgpu::Backend::Gl).unwrap();
        assert_eq!(
            decode_cached_backend(&encoded, fp1),
            Some(wgpu::Backends::GL)
        );
        assert_eq!(decode_cached_backend(&encoded, fp2), None);

        let (backends, reason) = resolve_auto_wgpu_backends(&[], true, Some(&encoded), fp1);
        assert_eq!(backends, wgpu::Backends::GL);
        assert_eq!(reason, "cached-auto-backend");
    }

    #[test]
    fn reads_drm_card_pci_ids_and_ignores_connector_entries() {
        let dir = tempdir().unwrap();
        let card = dir.path().join("card0/device");
        let conn = dir.path().join("card0-eDP-1/device");
        std::fs::create_dir_all(&card).unwrap();
        std::fs::create_dir_all(&conn).unwrap();
        std::fs::write(card.join("vendor"), "0x8086\n").unwrap();
        std::fs::write(card.join("device"), "0x0a16\n").unwrap();
        std::fs::write(conn.join("vendor"), "0x10de\n").unwrap();
        std::fs::write(conn.join("device"), "0x9999\n").unwrap();

        let gpus = read_linux_drm_pci_gpus(dir.path());
        assert_eq!(
            gpus,
            vec![PciGpuId {
                vendor: 0x8086,
                device: 0x0a16
            }]
        );
    }

    #[test]
    fn auto_backend_preprobe_completes_well_under_500ms_gate() {
        let db = StateDb::open_in_memory().unwrap();
        let start = std::time::Instant::now();
        let sel = select_wgpu_backends(RendererBackend::Auto, &db);
        let elapsed = start.elapsed();
        assert!(
            elapsed < std::time::Duration::from_millis(500),
            "auto pre-probe took {:?} (exceeded 500ms gate)",
            elapsed
        );
        assert!(!sel.reason.is_empty());
    }
}
