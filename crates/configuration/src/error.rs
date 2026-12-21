use std::path::PathBuf;
use thiserror::Error;
use zerta_core::CoreError;
use zerta_security::SecurityError;

/// Errors returned while resolving, parsing, validating, or saving ZERTA configuration.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("unable to determine standard XDG configuration/data directories")]
    DirectoriesUnavailable,

    #[error("configuration I/O error for `{path}`: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid TOML configuration: {0}")]
    TomlDeserialize(#[from] toml::de::Error),

    #[error("failed to serialize TOML configuration: {0}")]
    TomlSerialize(#[from] toml::ser::Error),

    #[error("invalid legacy JSON theme: {0}")]
    JsonDeserialize(#[from] serde_json::Error),

    #[error("core validation error: {0}")]
    Core(#[from] CoreError),

    #[error("security policy validation error: {0}")]
    Security(#[from] SecurityError),

    #[error("invalid configuration value: {0}")]
    InvalidValue(String),

    #[error("theme `{0}` was not found")]
    ThemeNotFound(String),

    #[error("invalid identifier `{0}` (path separators or traversal tokens are disallowed)")]
    InvalidIdentifier(String),
}
