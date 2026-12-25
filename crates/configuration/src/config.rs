use crate::error::ConfigError;
use crate::paths::{write_atomic, AppPaths};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use zerta_core::AudioConfig;
use zerta_security::{
    PrivacyPolicy, DEFAULT_MAX_IMAGE_BYTES, DEFAULT_MAX_PDF_BYTES, DEFAULT_MAX_TEXT_EDIT_BYTES,
};

/// 12-hour or 24-hour digital clock display format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ClockFormat {
    #[serde(rename = "12")]
    H12,
    #[default]
    #[serde(rename = "24")]
    H24,
}

/// GPU backend selection for `wgpu` (`Auto` falls back from Vulkan to GLES/GL on legacy GPUs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RendererBackend {
    #[default]
    Auto,
    Vulkan,
    OpenGl,
}

/// Built-in media viewer and file size guard configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaConfig {
    /// Maximum file size opened in the native text editor (default: 10 MiB).
    pub max_text_edit_bytes: u64,
    /// Maximum file size opened in the native image viewer (default: 50 MiB).
    pub max_image_bytes: u64,
    /// Maximum file size opened in the native PDF reader (default: 100 MiB).
    pub max_pdf_bytes: u64,
    /// Default video behavior: show preview and offer launching the system external media player.
    pub prefer_external_video_player: bool,
    /// Reserved compatibility flag (embedded video playback is not compiled in `0.1.x`;
    /// video files open with metadata preview and safe external player fallback).
    pub enable_embedded_video: bool,
}

impl Default for MediaConfig {
    fn default() -> Self {
        Self {
            max_text_edit_bytes: DEFAULT_MAX_TEXT_EDIT_BYTES,
            max_image_bytes: DEFAULT_MAX_IMAGE_BYTES,
            max_pdf_bytes: DEFAULT_MAX_PDF_BYTES,
            prefer_external_video_player: true,
            enable_embedded_video: false,
        }
    }
}

/// Root persistent TOML configuration for **ZERTA** (`~/.config/zerta/config.toml`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// Shell executable name or absolute path (`bash` on Unix, `powershell.exe` on Windows).
    pub shell: String,
    /// Explicit arguments passed to the shell (`argv` array; empty defaults to `--login` on Unix).
    pub shell_args: Vec<String>,
    /// Initial working directory (`None` defaults to current user's home directory).
    pub cwd: Option<PathBuf>,
    /// Additional environment variables merged into the spawned shell environment.
    pub env: BTreeMap<String, String>,
    /// Optional custom greeting name shown during boot animation.
    pub username: Option<String>,
    /// Active theme name (e.g. `"verdamt-obsidian"`).
    pub theme: String,
    /// Terminal font size in logical pixels (default: `15.0`).
    pub term_font_size: f32,
    /// Optional terminal monospace font override (e.g. `"Fira Code"` or a custom font in `~/.config/zerta/fonts/`).
    pub term_font_family: Option<String>,
    /// Sound effect settings (native audio output requires `--features audio`).
    pub audio: AudioConfig,
    /// Clock 12h/24h format.
    pub clock_hours: ClockFormat,
    /// Optional target monitor index (`None` uses primary display).
    pub monitor: Option<u32>,
    /// Skip startup boot log and title glitch sequence.
    pub nointro: bool,
    /// Hide the mouse cursor inside ZERTA.
    pub nocursor: bool,
    /// Optional network interface override (`None` auto-selects active non-loopback interface).
    pub iface: Option<String>,
    /// Launch in fullscreen mode by default.
    pub force_fullscreen: bool,
    /// Allow toggling windowed mode via `F11`.
    pub allow_windowed: bool,
    /// Maintain 16:9 aspect ratio while resizing in windowed mode.
    pub keep_geometry: bool,
    /// Aggregate threads/processes sharing the same name in Top Processes.
    pub exclude_threads_from_toplist: bool,
    /// Hide dotfiles in the filesystem browser.
    pub hide_dotfiles: bool,
    /// Render filesystem entries in detailed list view instead of icon grid.
    pub fs_list_view: bool,
    /// Scan terminal output for IPv4 addresses and plot temporary markers on the 3D globe.
    pub experimental_globe_features: bool,
    /// Preferred `wgpu` graphics backend (`auto`, `vulkan`, `opengl`).
    pub renderer_backend: RendererBackend,
    /// Strict offline-first network privacy policy.
    pub privacy: PrivacyPolicy,
    /// Built-in viewer limits and video fallback preferences.
    pub media: MediaConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            shell: if cfg!(windows) {
                "powershell.exe".to_owned()
            } else {
                "bash".to_owned()
            },
            shell_args: Vec::new(),
            cwd: None,
            env: BTreeMap::new(),
            username: None,
            theme: crate::theme_loader::DEFAULT_THEME_NAME.to_owned(),
            term_font_size: 15.0,
            term_font_family: None,
            audio: AudioConfig::default(),
            clock_hours: ClockFormat::H24,
            monitor: None,
            nointro: false,
            nocursor: false,
            iface: None,
            force_fullscreen: false,
            allow_windowed: true,
            keep_geometry: false,
            exclude_threads_from_toplist: true,
            hide_dotfiles: false,
            fs_list_view: false,
            experimental_globe_features: false,
            renderer_backend: RendererBackend::Auto,
            privacy: PrivacyPolicy::offline_default(),
            media: MediaConfig::default(),
        }
    }
}

impl AppConfig {
    /// Validates all numeric bounds, identifiers, and security/privacy constraints.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.shell.trim().is_empty() {
            return Err(ConfigError::InvalidValue(
                "shell cannot be empty".to_owned(),
            ));
        }
        if !self.term_font_size.is_finite() || !(6.0..=72.0).contains(&self.term_font_size) {
            return Err(ConfigError::InvalidValue(
                "term_font_size must be between 6.0 and 72.0".to_owned(),
            ));
        }
        if let Some(ref fam) = self.term_font_family {
            if fam.len() > 128 || fam.chars().any(char::is_control) {
                return Err(ConfigError::InvalidValue(
                    "term_font_family must not contain control characters or exceed 128 bytes"
                        .to_owned(),
                ));
            }
        }
        if !self.audio.volume.is_finite() || !(0.0..=1.0).contains(&self.audio.volume) {
            return Err(ConfigError::InvalidValue(
                "audio.volume must be between 0.0 and 1.0".to_owned(),
            ));
        }
        validate_safe_identifier(&self.theme)?;
        self.privacy.validate()?;
        if self.media.max_text_edit_bytes == 0
            || self.media.max_image_bytes == 0
            || self.media.max_pdf_bytes == 0
        {
            return Err(ConfigError::InvalidValue(
                "media size limits must be greater than zero".to_owned(),
            ));
        }
        Ok(())
    }

    /// Parses and validates an `AppConfig` from TOML text.
    pub fn from_toml_str(raw: &str) -> Result<Self, ConfigError> {
        let cfg: Self = toml::from_str(raw)?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Serializes this configuration to pretty-printed TOML.
    pub fn to_toml_string(&self) -> Result<String, ConfigError> {
        self.validate()?;
        Ok(toml::to_string_pretty(self)?)
    }

    /// Loads `config.toml` from `paths`, creating a validated default file if absent.
    pub fn load_or_create(paths: &AppPaths) -> Result<Self, ConfigError> {
        paths.ensure_directories()?;
        if paths.config_file.exists() {
            Self::load_from_file(&paths.config_file)
        } else {
            let default_cfg = Self::default();
            default_cfg.save_to_file(&paths.config_file)?;
            Ok(default_cfg)
        }
    }

    /// Loads and validates `AppConfig` from a specific file path.
    pub fn load_from_file(path: &Path) -> Result<Self, ConfigError> {
        let raw = std::fs::read_to_string(path).map_err(|source| ConfigError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_toml_str(&raw)
    }

    /// Atomically persists this configuration to `path`.
    pub fn save_to_file(&self, path: &Path) -> Result<(), ConfigError> {
        let serialized = self.to_toml_string()?;
        write_atomic(path, &serialized)
    }
}

/// Ensures theme/resource identifiers are strictly safe filename tokens (`L1`):
/// ASCII `[A-Za-z0-9][A-Za-z0-9._-]*`, max 128 bytes, rejecting leading `.` or `-`
/// (`.hidden`, `-rf`, `--foo`), `..`, path separators, `$`, whitespace, control chars,
/// and Unicode bidirectional override characters.
pub(crate) fn validate_safe_identifier(ident: &str) -> Result<(), ConfigError> {
    if ident.is_empty() || ident.len() > 128 || ident.contains("..") {
        return Err(ConfigError::InvalidIdentifier(ident.to_owned()));
    }
    let mut chars = ident.chars();
    let Some(first) = chars.next() else {
        return Err(ConfigError::InvalidIdentifier(ident.to_owned()));
    };
    if !first.is_ascii_alphanumeric() {
        return Err(ConfigError::InvalidIdentifier(ident.to_owned()));
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')) {
        return Err(ConfigError::InvalidIdentifier(ident.to_owned()));
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn default_config_is_strictly_offline_and_roundtrips() {
        let dir = tempdir().unwrap();
        let paths = AppPaths::from_root(dir.path());
        let cfg = AppConfig::load_or_create(&paths).unwrap();

        assert!(cfg.privacy.is_strictly_offline());
        assert!(!cfg.privacy.allow_ping_probe);
        assert!(!cfg.privacy.allow_external_ip_lookup);
        assert!(!cfg.privacy.allow_update_check);
        assert!(cfg.privacy.geoip_db_path.is_none());
        assert!(cfg.media.prefer_external_video_player);
        assert!(!cfg.media.enable_embedded_video);
        assert!(!cfg.force_fullscreen);
        assert!(cfg.allow_windowed);
        assert!(!cfg.keep_geometry);
        assert_eq!(cfg.theme, "verdamt-obsidian");

        let reloaded = AppConfig::load_from_file(&paths.config_file).unwrap();
        assert_eq!(cfg, reloaded);
    }

    #[test]
    fn tolerates_legacy_keyboard_field_in_existing_config_toml() {
        let legacy = "theme = \"verdamt-obsidian\"\nkeyboard = \"en-US\"\n";
        let parsed = AppConfig::from_toml_str(legacy).unwrap();
        assert_eq!(parsed.theme, "verdamt-obsidian");
    }

    #[test]
    fn migrates_full_legacy_v010_config_safely_with_theme_fallback() {
        let legacy_v010_toml = r#"
shell = "zsh"
shell_args = ["--login"]
theme = "blade"
keyboard = "en-US"
term_font_size = 16.0
clock_hours = "12"
allow_windowed = true
force_fullscreen = false

[media]
max_text_edit_bytes = 10485760
prefer_external_video_player = true
enable_embedded_video = false
"#;
        let cfg = AppConfig::from_toml_str(legacy_v010_toml).unwrap();
        assert_eq!(cfg.shell, "zsh");
        assert_eq!(cfg.term_font_size, 16.0);
        assert_eq!(cfg.term_font_family, None);
        assert!(cfg.allow_windowed);
        assert!(!cfg.force_fullscreen);
        assert!(cfg.privacy.is_strictly_offline());

        // Removed legacy theme falls back gracefully to curated default without error
        let (theme, used_fallback) =
            crate::theme_loader::load_theme_with_fallback(&cfg.theme, None).unwrap();
        assert!(used_fallback);
        assert_eq!(theme.name, crate::theme_loader::DEFAULT_THEME_NAME);
    }

    #[test]
    fn rejects_invalid_font_size_and_path_traversal_theme() {
        let bad = AppConfig {
            term_font_size: 200.0,
            ..Default::default()
        };
        assert!(bad.validate().is_err());

        let traversal = AppConfig {
            theme: "../../etc/passwd".to_owned(),
            ..Default::default()
        };
        assert!(matches!(
            traversal.validate(),
            Err(ConfigError::InvalidIdentifier(_))
        ));
    }

    #[test]
    fn identifier_validator_rejects_hostile_prefixes_metachars_and_bidi_overrides() {
        for valid in [
            "verdamt-obsidian",
            "nord_slate",
            "custom.v2",
            "Theme01",
            "a",
        ] {
            assert!(
                validate_safe_identifier(valid).is_ok(),
                "expected `{valid}` to be accepted"
            );
        }

        for invalid in [
            "",
            ".hidden",
            "-rf",
            "--foo",
            "$HOME",
            "bad space",
            "foo..bar",
            "dir/theme",
            "dir\\theme",
            "evil\u{202E}txt",
            "null\0byte",
            &"a".repeat(129),
        ] {
            assert!(
                matches!(
                    validate_safe_identifier(invalid),
                    Err(ConfigError::InvalidIdentifier(_))
                ),
                "expected `{invalid:?}` to be rejected"
            );
        }
    }
}
