use std::path::PathBuf;
use thiserror::Error;

/// Errors raised when a ZERTA security boundary rejects an unsafe operation or input.
#[derive(Debug, Error)]
pub enum SecurityError {
    /// Rejected an input containing ASCII control characters (e.g. `\r`, `\n`, `\0`, ESC).
    #[error("input contains disallowed control character 0x{byte:02x}")]
    DisallowedControlChar { byte: u8 },

    /// Rejected a non-UTF-8 path where shell text representation is required.
    #[error("path `{0}` is not valid UTF-8")]
    NonUtf8Path(PathBuf),

    /// Configured shell binary does not exist, is not a regular file, or is not executable.
    #[error("invalid shell binary `{path}`: {reason}")]
    InvalidShellBinary { path: PathBuf, reason: &'static str },

    /// Target file is not a regular file (e.g. FIFO, device node, directory, or socket).
    #[error("refusing to open non-regular file `{0}`")]
    NotARegularFile(PathBuf),

    /// Target file exceeds configured byte cap.
    #[error("file `{path}` size ({size_bytes} bytes) exceeds limit ({max_bytes} bytes)")]
    FileTooLarge {
        path: PathBuf,
        size_bytes: u64,
        max_bytes: u64,
    },

    /// Text editor refused binary or invalid UTF-8 file.
    #[error("file `{0}` contains binary data or invalid UTF-8")]
    BinaryOrInvalidUtf8(PathBuf),

    /// GeoIP database file failed validation.
    #[error("invalid local GeoIP database `{path}`: {reason}")]
    InvalidGeoIpDatabase { path: PathBuf, reason: &'static str },

    /// Network operation blocked by offline-first `PrivacyPolicy`.
    #[error("network operation `{0}` is disabled by privacy policy")]
    NetworkOperationBlocked(&'static str),

    /// Privacy or endpoint configuration is invalid.
    #[error("invalid privacy configuration: {0}")]
    InvalidPrivacyConfig(&'static str),

    /// External URL uses an unpermitted scheme or invalid syntax.
    #[error("rejected unsafe URL `{url}`: {reason}")]
    UnsafeUrl { url: String, reason: &'static str },

    /// Underlying filesystem error (e.g. broken symlink, symlink loop, permission denied).
    #[error("filesystem security check failed for `{path}`: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}
