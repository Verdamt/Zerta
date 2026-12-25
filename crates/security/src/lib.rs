//! Security enforcement and trust-boundary primitives for **ZERTA**.
//!
//! Designed directly from the security audit of eDEX-UI v2.2.8 (`docs/SECURITY_ANALYSIS.md`)
//! to prevent command injection, path/symlink/FIFO hazards, unsolicited outbound network
//! calls, unsafe external URLs, and accidental secret leakage in logs.

#![forbid(unsafe_code)]

pub mod error;
pub mod fs_guard;
pub mod privacy;
pub mod redaction;
pub mod shell;
pub mod url_guard;

pub use error::SecurityError;
pub use fs_guard::{
    read_validated_bytes, read_validated_utf8_text, validate_local_geoip_db, validate_open_file,
    ValidatedFile, DEFAULT_MAX_AUDIO_BYTES, DEFAULT_MAX_IMAGE_BYTES, DEFAULT_MAX_PDF_BYTES,
    DEFAULT_MAX_TEXT_EDIT_BYTES, DEFAULT_MAX_VIDEO_PREVIEW_BYTES,
};
pub use privacy::{NetworkActivityDescriptor, NetworkActivityKind, PrivacyPolicy};
pub use redaction::{is_sensitive_key, redact_env_entry, redact_text};
pub use shell::{
    build_cd_command, build_cd_command_for_shell, is_potentially_executable, quote_path_for_shell,
    quote_path_for_terminal, shell_quote, shell_quote_fish, shell_quote_posix,
    validate_shell_binary, ShellDialect,
};
pub use url_guard::{validate_external_url, validate_https_only_url};
