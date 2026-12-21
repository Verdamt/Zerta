use crate::error::SecurityError;
use crate::url_guard::validate_https_only_url;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Categories of optional network or geolocation activity in ZERTA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkActivityKind {
    PingProbe,
    ExternalIpLookup,
    UpdateCheck,
    LocalGeoIpLookup,
}

/// Transparent, user-facing description of a configured network/GeoIP capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkActivityDescriptor {
    pub kind: NetworkActivityKind,
    pub enabled: bool,
    pub makes_outbound_connection: bool,
    pub target: String,
    pub protocol: &'static str,
    pub purpose: &'static str,
}

/// Strict offline-first network privacy policy for **ZERTA**.
///
/// By default, ZERTA performs **zero** outbound internet requests and **never**
/// automatically downloads GeoIP databases. Every external capability must be
/// explicitly opted into by the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrivacyPolicy {
    /// Whether TCP connectivity/latency probing is enabled (default: `false`).
    pub allow_ping_probe: bool,
    /// Target host/IPv4 address for latency probe when `allow_ping_probe = true`.
    pub ping_addr: String,
    /// Target TCP port for latency probe (default: `80`).
    pub ping_port: u16,
    /// Whether public IPv4 discovery via HTTPS is enabled (default: `false`).
    pub allow_external_ip_lookup: bool,
    /// Configurable HTTPS endpoint used when `allow_external_ip_lookup = true`.
    pub external_ip_endpoint: String,
    /// Whether GitHub/release update checks are enabled (default: `false`).
    pub allow_update_check: bool,
    /// Optional path to a user-provided local MaxMind `.mmdb` database (never auto-downloaded).
    pub geoip_db_path: Option<PathBuf>,
}

impl Default for PrivacyPolicy {
    fn default() -> Self {
        Self::offline_default()
    }
}

impl PrivacyPolicy {
    /// Strict offline-first default policy.
    #[must_use]
    pub fn offline_default() -> Self {
        Self {
            allow_ping_probe: false,
            ping_addr: "1.1.1.1".to_owned(),
            ping_port: 80,
            allow_external_ip_lookup: false,
            external_ip_endpoint: "https://api.ipify.org?format=json".to_owned(),
            allow_update_check: false,
            geoip_db_path: None,
        }
    }

    /// Returns `true` when all outbound network probes/lookups are disabled.
    #[must_use]
    pub const fn is_strictly_offline(&self) -> bool {
        !self.allow_ping_probe && !self.allow_external_ip_lookup && !self.allow_update_check
    }

    /// Validates all configured endpoints and port ranges.
    pub fn validate(&self) -> Result<(), SecurityError> {
        if self.ping_addr.trim().is_empty()
            || self.ping_addr.bytes().any(|b| b <= 0x20 || b == 0x7f)
        {
            return Err(SecurityError::InvalidPrivacyConfig(
                "ping_addr must be a non-empty host or IP without whitespace/control chars",
            ));
        }
        if self.ping_port == 0 {
            return Err(SecurityError::InvalidPrivacyConfig(
                "ping_port must be in 1..=65535",
            ));
        }
        let _ = validate_https_only_url(&self.external_ip_endpoint)?;
        Ok(())
    }

    /// Guard checked before initiating a TCP latency probe.
    pub fn check_ping_allowed(&self) -> Result<(&str, u16), SecurityError> {
        if !self.allow_ping_probe {
            return Err(SecurityError::NetworkOperationBlocked("ping_probe"));
        }
        self.validate()?;
        Ok((self.ping_addr.as_str(), self.ping_port))
    }

    /// Guard checked before querying an external IP echo endpoint.
    pub fn check_external_ip_allowed(&self) -> Result<&str, SecurityError> {
        if !self.allow_external_ip_lookup {
            return Err(SecurityError::NetworkOperationBlocked("external_ip_lookup"));
        }
        let _ = validate_https_only_url(&self.external_ip_endpoint)?;
        Ok(self.external_ip_endpoint.as_str())
    }

    /// Guard checked before querying for application updates.
    pub fn check_update_check_allowed(&self) -> Result<(), SecurityError> {
        if !self.allow_update_check {
            return Err(SecurityError::NetworkOperationBlocked("update_check"));
        }
        Ok(())
    }

    /// Produces a complete transparency summary of all network and GeoIP features
    /// for display in ZERTA's Settings UI and diagnostics.
    #[must_use]
    pub fn describe_activities(&self) -> Vec<NetworkActivityDescriptor> {
        vec![
            NetworkActivityDescriptor {
                kind: NetworkActivityKind::PingProbe,
                enabled: self.allow_ping_probe,
                makes_outbound_connection: true,
                target: format!("{}:{}", self.ping_addr, self.ping_port),
                protocol: "TCP connect",
                purpose: "Measure internet connectivity and latency (ms) in Netstat",
            },
            NetworkActivityDescriptor {
                kind: NetworkActivityKind::ExternalIpLookup,
                enabled: self.allow_external_ip_lookup,
                makes_outbound_connection: true,
                target: self.external_ip_endpoint.clone(),
                protocol: "HTTPS GET",
                purpose: "Resolve public IPv4 address for Netstat and World View endpoint",
            },
            NetworkActivityDescriptor {
                kind: NetworkActivityKind::UpdateCheck,
                enabled: self.allow_update_check,
                makes_outbound_connection: true,
                target: "Configured release metadata endpoint (HTTPS)".to_owned(),
                protocol: "HTTPS GET",
                purpose: "Check for newer ZERTA versions on startup",
            },
            NetworkActivityDescriptor {
                kind: NetworkActivityKind::LocalGeoIpLookup,
                enabled: self.geoip_db_path.is_some(),
                makes_outbound_connection: false,
                target: self.geoip_db_path.as_ref().map_or_else(
                    || "(none configured)".to_owned(),
                    |p| p.display().to_string(),
                ),
                protocol: "Local file read (.mmdb)",
                purpose: "Resolve IP coordinates offline using user-provided GeoIP database",
            },
        ]
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_strictly_offline() {
        let policy = PrivacyPolicy::default();
        assert!(!policy.allow_ping_probe);
        assert!(!policy.allow_external_ip_lookup);
        assert!(!policy.allow_update_check);
        assert!(policy.geoip_db_path.is_none());
        assert!(policy.is_strictly_offline());
        policy.validate().unwrap();

        assert!(policy.check_ping_allowed().is_err());
        assert!(policy.check_external_ip_allowed().is_err());
        assert!(policy.check_update_check_allowed().is_err());

        let activities = policy.describe_activities();
        assert_eq!(activities.len(), 4);
        assert!(activities.iter().all(|a| !a.enabled));
    }

    #[test]
    fn opt_in_enforces_https_endpoint_and_valid_ping() {
        let mut policy = PrivacyPolicy {
            allow_external_ip_lookup: true,
            external_ip_endpoint: "http://insecure.example/json".to_owned(),
            ..Default::default()
        };
        assert!(policy.check_external_ip_allowed().is_err());

        policy.external_ip_endpoint = "https://api.ipify.org?format=json".to_owned();
        assert_eq!(
            policy.check_external_ip_allowed().unwrap(),
            "https://api.ipify.org?format=json"
        );

        policy.allow_ping_probe = true;
        assert_eq!(policy.check_ping_allowed().unwrap(), ("1.1.1.1", 80));
    }
}
