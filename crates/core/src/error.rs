use thiserror::Error;

/// Errors produced by `zerta-core` primitives.
#[derive(Debug, Error)]
pub enum CoreError {
    /// Failed to parse a CSS/hex/RGB color string.
    #[error("invalid color specification `{input}`: {reason}")]
    InvalidColor { input: String, reason: &'static str },

    /// Failed to parse a terminal color filter expression.
    #[error("invalid color filter operation `{0}`")]
    InvalidColorFilter(String),

    /// SQLite database operation failed.
    #[error("state database error: {0}")]
    Database(#[from] rusqlite::Error),

    /// Invalid state database schema version (newer than this binary supports).
    #[error("unsupported state database schema version {found} (max supported: {max_supported})")]
    UnsupportedSchemaVersion { found: i32, max_supported: i32 },

    /// Invalid capacity or numerical parameter.
    #[error("invalid parameter: {0}")]
    InvalidParameter(&'static str),
}
