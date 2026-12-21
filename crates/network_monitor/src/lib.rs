//! Network monitoring domain contracts for **ZERTA**.
//!
//! All outbound probes (`ping`, `external IP lookup`, `update check`) are gated by
//! [`zerta_security::PrivacyPolicy`] and disabled by default (strict offline-first).

#![forbid(unsafe_code)]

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
    pub tx_bytes_total: u64,
    pub rx_bytes_total: u64,
    pub tx_mbps: f32,
    pub rx_mbps: f32,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_bytes_per_sec_to_mbps() {
        assert!((bytes_per_sec_to_mbps(125_000.0) - 1.0).abs() < 1e-6);
        assert_eq!(bytes_per_sec_to_mbps(-5.0), 0.0);
        assert_eq!(bytes_per_sec_to_mbps(f64::NAN), 0.0);
    }
}
