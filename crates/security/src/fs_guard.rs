use crate::error::SecurityError;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Default maximum file size for the built-in UTF-8 text editor (10 MiB).
pub const DEFAULT_MAX_TEXT_EDIT_BYTES: u64 = 10 * 1024 * 1024;
/// Default maximum file size for the built-in image viewer (50 MiB).
pub const DEFAULT_MAX_IMAGE_BYTES: u64 = 50 * 1024 * 1024;
/// Default maximum file size for the built-in PDF reader (100 MiB).
pub const DEFAULT_MAX_PDF_BYTES: u64 = 100 * 1024 * 1024;
/// Maximum file size for a local user-provided MaxMind GeoIP `.mmdb` file (256 MiB).
pub const DEFAULT_MAX_GEOIP_DB_BYTES: u64 = 256 * 1024 * 1024;

/// Metadata returned after a file passes ZERTA's security open checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedFile {
    pub canonical_path: PathBuf,
    pub size_bytes: u64,
}

/// Validates that `path` resolves cleanly (no dangling/cyclic symlinks), points to a regular
/// file (never a FIFO, device node, directory, or socket), and does not exceed `max_bytes`.
pub fn validate_open_file(path: &Path, max_bytes: u64) -> Result<ValidatedFile, SecurityError> {
    let canonical_path = std::fs::canonicalize(path).map_err(|source| SecurityError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    let meta = std::fs::metadata(&canonical_path).map_err(|source| SecurityError::Io {
        path: canonical_path.clone(),
        source,
    })?;

    if !meta.file_type().is_file() {
        return Err(SecurityError::NotARegularFile(canonical_path));
    }

    let size_bytes = meta.len();
    if size_bytes > max_bytes {
        return Err(SecurityError::FileTooLarge {
            path: canonical_path,
            size_bytes,
            max_bytes,
        });
    }

    Ok(ValidatedFile {
        canonical_path,
        size_bytes,
    })
}

/// Validates and reads a UTF-8 text file safely up to `max_bytes`, rejecting binary NUL bytes.
pub fn read_validated_utf8_text(path: &Path, max_bytes: u64) -> Result<String, SecurityError> {
    let validated = validate_open_file(path, max_bytes)?;
    let file = File::open(&validated.canonical_path).map_err(|source| SecurityError::Io {
        path: validated.canonical_path.clone(),
        source,
    })?;

    // Guard against TOCTOU file growth between stat and read by reading at most max_bytes + 1.
    let mut buf = Vec::with_capacity(usize::try_from(validated.size_bytes).unwrap_or(0));
    let limit = max_bytes.saturating_add(1);
    file.take(limit)
        .read_to_end(&mut buf)
        .map_err(|source| SecurityError::Io {
            path: validated.canonical_path.clone(),
            source,
        })?;

    if u64::try_from(buf.len()).unwrap_or(u64::MAX) > max_bytes {
        return Err(SecurityError::FileTooLarge {
            path: validated.canonical_path,
            size_bytes: u64::try_from(buf.len()).unwrap_or(u64::MAX),
            max_bytes,
        });
    }

    if buf.contains(&0) {
        return Err(SecurityError::BinaryOrInvalidUtf8(validated.canonical_path));
    }

    String::from_utf8(buf).map_err(|_| SecurityError::BinaryOrInvalidUtf8(validated.canonical_path))
}

/// Validates a user-provided local MaxMind GeoIP database file (`.mmdb`).
pub fn validate_local_geoip_db(path: &Path) -> Result<ValidatedFile, SecurityError> {
    let ext_ok = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("mmdb"));
    if !ext_ok {
        return Err(SecurityError::InvalidGeoIpDatabase {
            path: path.to_path_buf(),
            reason: "expected a local .mmdb database file",
        });
    }
    validate_open_file(path, DEFAULT_MAX_GEOIP_DB_BYTES)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn accepts_valid_text_and_rejects_oversized_and_binary() {
        let dir = tempdir().unwrap();

        let ok = dir.path().join("hello.txt");
        std::fs::write(&ok, "ZERTA</textarea><script>alert(1)</script>").unwrap();
        let text = read_validated_utf8_text(&ok, 1024).unwrap();
        assert!(text.contains("ZERTA"));

        let big = dir.path().join("big.txt");
        std::fs::write(&big, vec![b'a'; 200]).unwrap();
        assert!(matches!(
            read_validated_utf8_text(&big, 100),
            Err(SecurityError::FileTooLarge { .. })
        ));

        let bin = dir.path().join("bin.dat");
        std::fs::write(&bin, b"abc\0def").unwrap();
        assert!(matches!(
            read_validated_utf8_text(&bin, 1024),
            Err(SecurityError::BinaryOrInvalidUtf8(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_cycles_and_directories_and_fifos() {
        use std::os::unix::fs::symlink;
        use std::process::Command;

        let dir = tempdir().unwrap();

        // Directory rejected
        assert!(matches!(
            validate_open_file(dir.path(), 1024),
            Err(SecurityError::NotARegularFile(_))
        ));

        // Symlink loop rejected
        let a = dir.path().join("a");
        let b = dir.path().join("b");
        symlink(&b, &a).unwrap();
        symlink(&a, &b).unwrap();
        assert!(validate_open_file(&a, 1024).is_err());

        // Named pipe (FIFO) rejected without blocking!
        let fifo = dir.path().join("trap.fifo");
        let status = Command::new("mkfifo").arg(&fifo).status().unwrap();
        assert!(status.success());
        assert!(matches!(
            validate_open_file(&fifo, 1024),
            Err(SecurityError::NotARegularFile(_))
        ));
    }

    #[test]
    fn validates_local_geoip_extension() {
        let dir = tempdir().unwrap();
        let wrong = dir.path().join("geo.txt");
        std::fs::write(&wrong, "nope").unwrap();
        assert!(matches!(
            validate_local_geoip_db(&wrong),
            Err(SecurityError::InvalidGeoIpDatabase { .. })
        ));

        let mmdb = dir.path().join("GeoLite2-City.mmdb");
        std::fs::write(&mmdb, b"mock-mmdb").unwrap();
        assert!(validate_local_geoip_db(&mmdb).is_ok());
    }
}
