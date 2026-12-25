//! Offline-first network monitoring actor, `/proc/net` peer scanner, local `.mmdb`
//! GeoIP reader, and opt-in TCP ping / HTTPS external IP probes for **ZERTA**.
//!
//! All outbound probes (`ping`, `external IP lookup`, `update check`) are gated by
//! [`zerta_security::PrivacyPolicy`] and disabled by default (strict offline-first).

#![forbid(unsafe_code)]

pub mod collector;
pub mod geoip;
pub mod probes;
pub mod proc_net;

pub use collector::{NetworkMonitorConfig, NetworkMonitorHandle};
pub use geoip::LocalGeoIp;
pub use probes::{
    check_latest_release, compare_release_versions, fetch_external_ip,
    parse_external_ip_http_response, parse_github_release_redirect_response,
    parse_github_release_response, parse_semver_key, probe_tcp_ping, ReleaseInfo,
    UpdateCheckOutcome, DEFAULT_RELEASES_API_URL, DEFAULT_RELEASES_LATEST_URL,
};
pub use proc_net::{
    extract_public_ipv4s, is_globally_routable, parse_proc_net_tcp, parse_proc_net_tcp6,
    read_established_remote_peers,
};

use serde::{Deserialize, Serialize};
use std::net::IpAddr;

/// Geographic coordinate for the 3D ENCOM World View globe.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GeoCoord {
    pub latitude: f64,
    pub longitude: f64,
}

/// Active remote connection endpoint mapped via a user-provided local `.mmdb` GeoIP database.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PeerGeo {
    pub ip: IpAddr,
    pub coord: GeoCoord,
}

/// Immutable network telemetry snapshot shared with the UI thread.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct NetworkSnapshot {
    pub selected_iface: Option<String>,
    pub available_ifaces: Vec<String>,
    pub online: bool,
    pub local_ipv4: Option<IpAddr>,
    pub external_ipv4: Option<IpAddr>,
    pub ping_ms: Option<f32>,
    pub endpoint_geo: Option<GeoCoord>,
    pub active_peers: Vec<PeerGeo>,
    /// Public `ESTABLISHED` remote peer IPs observed locally via `/proc/net/tcp*` (offline, zero probes).
    #[serde(default)]
    pub established_remote_ips: Vec<IpAddr>,
    pub tx_bytes_total: u64,
    pub rx_bytes_total: u64,
    pub tx_mbps: f32,
    pub rx_mbps: f32,
    /// Sliding window of `(elapsed_secs, tx_mbps, rx_mbps)` samples for mirrored charts.
    pub traffic_history: Vec<(f64, f32, f32)>,
    /// Monotonic collector clock (seconds) matching the latest sample timestamps.
    pub sample_clock_secs: f64,
}

/// Converts bytes/second into megabits/second matching eDEX-UI's `conninfo.class.js` (`bytes / 125_000`).
#[must_use]
pub fn bytes_per_sec_to_mbps(bytes_per_sec: f64) -> f32 {
    if !bytes_per_sec.is_finite() || bytes_per_sec <= 0.0 {
        0.0
    } else {
        (bytes_per_sec / 125_000.0) as f32
    }
}

/// Formats cumulative transfer bytes concisely (`0B`, `12.4KB`, `3.2MB`, `1.8GB`) for `TOTAL OUT/IN`.
#[must_use]
pub fn format_bytes_compact(bytes: u64) -> String {
    const KB: f64 = 1_024.0;
    const MB: f64 = 1_024.0 * 1_024.0;
    const GB: f64 = 1_024.0 * 1_024.0 * 1_024.0;
    const TB: f64 = 1_024.0 * 1_024.0 * 1_024.0 * 1_024.0;

    let b = bytes as f64;
    if b < KB {
        format!("{bytes}B")
    } else if b < MB {
        format!("{:.1}KB", b / KB)
    } else if b < GB {
        format!("{:.1}MB", b / MB)
    } else if b < TB {
        format!("{:.2}GB", b / GB)
    } else {
        format!("{:.2}TB", b / TB)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_bytes_per_sec_to_mbps_and_formats_compact_bytes() {
        assert!((bytes_per_sec_to_mbps(125_000.0) - 1.0).abs() < 1e-6);
        assert_eq!(bytes_per_sec_to_mbps(-5.0), 0.0);
        assert_eq!(bytes_per_sec_to_mbps(f64::NAN), 0.0);
        assert_eq!(format_bytes_compact(0), "0B");
        assert_eq!(format_bytes_compact(1536), "1.5KB");
        assert_eq!(format_bytes_compact(2 * 1024 * 1024), "2.0MB");
    }
}
