//! Strict offline-only local MaxMind `.mmdb` GeoIP resolver.
//!
//! ZERTA NEVER automatically downloads GeoIP databases. Users may optionally configure
//! a local `.mmdb` path in `config.toml` (`privacy.geoip_db_path`).

use crate::GeoCoord;
use maxminddb::{geoip2, Reader};
use std::net::IpAddr;
use std::path::Path;
use zerta_security::validate_local_geoip_db;

/// Offline GeoIP lookup handle backed by a validated local `.mmdb` file.
pub struct LocalGeoIp {
    reader: Reader<Vec<u8>>,
}

impl std::fmt::Debug for LocalGeoIp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LocalGeoIp")
            .field("database_type", &self.reader.metadata().database_type)
            .finish()
    }
}

impl LocalGeoIp {
    /// Validates and opens a user-provided local `.mmdb` GeoIP database.
    pub fn open(path: &Path) -> Result<Self, String> {
        let validated = validate_local_geoip_db(path).map_err(|err| err.to_string())?;
        let reader = Reader::open_readfile(&validated.canonical_path)
            .map_err(|err| format!("failed to open local GeoIP database: {err}"))?;
        Ok(Self { reader })
    }

    /// Resolves `ip` to latitude/longitude coordinates without any network I/O.
    #[must_use]
    pub fn lookup(&self, ip: IpAddr) -> Option<GeoCoord> {
        let result = self.reader.lookup(ip).ok()?;
        let city: geoip2::City<'_> = result.decode().ok()??;
        let lat = city.location.latitude?;
        let lon = city.location.longitude?;
        if lat.is_finite() && lon.is_finite() {
            Some(GeoCoord {
                latitude: lat,
                longitude: lon,
            })
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn rejects_non_mmdb_and_corrupt_local_geoip_files() {
        let dir = tempdir().unwrap_or_else(|_| std::process::abort());
        let txt = dir.path().join("geo.txt");
        let _ = std::fs::write(&txt, "not an mmdb");
        assert!(LocalGeoIp::open(&txt).is_err());

        let corrupt = dir.path().join("GeoLite2-City.mmdb");
        let _ = std::fs::write(&corrupt, b"invalid mmdb bytes");
        assert!(LocalGeoIp::open(&corrupt).is_err());
    }
}
