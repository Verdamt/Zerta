//! Entrypoint for the **ZERTA** desktop binary (`zerta`).
//!
//! Launches the native `eframe` / `egui` / `wgpu` desktop window
//! (with automatic Vulkan → GLES/OpenGL fallback for legacy integrated GPU compatibility),
//! enforces single-instance locking, registers bundled SIL OFL-1.1 typography
//! (Saira + Fira Mono + Fira Code + `~/.config/zerta/fonts/`), renders the
//! VERDAMT Obsidian `Zerta Command` & `Zen` HUD across 5 curated themes, and
//! persists window geometry in SQLite `StateDb`.

#![forbid(unsafe_code)]

mod app;
mod gpu_probe;
mod instance_lock;

use crate::app::{ZertaApp, ZertaAppInit};
use crate::instance_lock::SingleInstanceLock;
use clap::{Parser, ValueEnum};
use egui::{IconData, ViewportBuilder};
use egui_wgpu::{WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::EnvFilter;
use zerta_configuration::{
    cleanup_orphan_temp_files, discover_custom_fonts, load_theme_with_fallback, AppConfig,
    AppPaths, RendererBackend, ShortcutsConfig,
};
use zerta_core::{
    audio::is_audio_feature_compiled, StateDb, BINARY_NAME, PRODUCT_NAME, VERSION, WINDOW_TITLE,
};
use zerta_security::redact_text;
use zerta_ui::{HudNoticeSeverity, ResolvedVisualTheme};

/// CLI override for GPU rendering backend.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliRenderer {
    Auto,
    Vulkan,
    Opengl,
}

impl From<CliRenderer> for RendererBackend {
    fn from(value: CliRenderer) -> Self {
        match value {
            CliRenderer::Auto => Self::Auto,
            CliRenderer::Vulkan => Self::Vulkan,
            CliRenderer::Opengl => Self::OpenGl,
        }
    }
}

/// Command-line flags for ZERTA (`zerta`).
#[derive(Debug, Parser)]
#[command(
    name = BINARY_NAME,
    version = VERSION,
    about = "ZERTA — Offline-First Rust Security Cockpit Terminal"
)]
struct Cli {
    /// Skip the startup boot log and title glitch sequence.
    #[arg(long)]
    nointro: bool,

    /// Hide the mouse cursor inside the ZERTA interface.
    #[arg(long)]
    nocursor: bool,

    /// Override active theme for this session.
    #[arg(long)]
    theme: Option<String>,

    /// Start in windowed mode instead of fullscreen.
    #[arg(long)]
    windowed: bool,

    /// Override wgpu graphics backend (`auto`, `vulkan`, `opengl`).
    #[arg(long, value_enum)]
    renderer: Option<CliRenderer>,

    /// Override root directory for configuration and data files.
    #[arg(long)]
    config_dir: Option<PathBuf>,

    /// Print the active network privacy & activity transparency report and exit.
    #[arg(long)]
    print_privacy_report: bool,

    /// Validate configuration, themes, shortcuts, and SQLite state, then exit cleanly.
    #[arg(long)]
    check_config: bool,
}

/// `tracing` writer that scrubs sensitive secrets via [`zerta_security::redact_text`]
/// before forwarding log lines to stderr.
struct RedactingStderrWriter;

struct RedactingStderrGuard;

impl Write for RedactingStderrGuard {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let raw = String::from_utf8_lossy(buf);
        let scrubbed = redact_text(&raw);
        let mut stderr = io::stderr().lock();
        stderr.write_all(scrubbed.as_bytes())?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        io::stderr().lock().flush()
    }
}

impl<'a> MakeWriter<'a> for RedactingStderrWriter {
    type Writer = RedactingStderrGuard;

    fn make_writer(&'a self) -> Self::Writer {
        RedactingStderrGuard
    }
}

fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_writer(RedactingStderrWriter)
        .try_init();
}

/// Formats a panic payload with best-effort secret redaction and actionable Linux dependency hints.
fn format_redacted_panic_report(location: Option<(&str, u32, u32)>, raw_message: &str) -> String {
    let safe_message = redact_text(raw_message);
    let mut report = format!("{PRODUCT_NAME} v{VERSION} encountered an unexpected error:\n");
    if let Some((file, line, col)) = location {
        let safe_file = redact_text(file);
        report.push_str(&format!("  location: {safe_file}:{line}:{col}\n"));
    }
    report.push_str(&format!("  details:  {safe_message}\n"));

    let lower = safe_message.to_ascii_lowercase();
    if lower.contains("libxkbcommon-x11") || lower.contains("xkbcommon") {
        report.push_str(
            "  hint:     missing X11 XKB runtime library. Install `libxkbcommon-x11-0` (Debian/Ubuntu/Mint), `libxkbcommon-x11` (Fedora/Arch), or run under Wayland.\n",
        );
    } else if lower.contains("libwayland") || lower.contains("wayland") {
        report.push_str(
            "  hint:     Wayland display initialization failed. Ensure Wayland runtime libraries are present or retry with `WINIT_UNIX_BACKEND=x11 zerta`.\n",
        );
    } else if lower.contains("vulkan") || lower.contains("wgpu") || lower.contains("adapter") {
        report.push_str(
            "  hint:     GPU graphics initialization failed. Retry with OpenGL fallback: `zerta --renderer opengl`.\n",
        );
    }
    report
}

/// Installs a global panic hook that scrubs sensitive data before writing crash diagnostics.
fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let raw_msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_owned()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "non-string panic payload".to_owned()
        };
        let loc = info.location().map(|l| (l.file(), l.line(), l.column()));
        let mut report = format_redacted_panic_report(loc, &raw_msg);

        let bt = std::backtrace::Backtrace::capture();
        if bt.status() == std::backtrace::BacktraceStatus::Captured {
            let safe_bt = redact_text(&bt.to_string());
            report.push_str("  backtrace (redacted, best-effort):\n");
            report.push_str(&safe_bt);
            if !report.ends_with('\n') {
                report.push('\n');
            }
        } else {
            report
                .push_str("  note:     re-run with `RUST_BACKTRACE=1` for a redacted backtrace.\n");
        }

        let _ = io::stderr().lock().write_all(report.as_bytes());
    }));
}

/// Embedded 256×256 transparent PNG application icon derived from `ZERTA-Logo.jpeg`.
const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/icons/app/zerta-256.png");

/// Decodes the embedded ZERTA window icon into [`egui::IconData`].
fn load_app_icon() -> Option<Arc<IconData>> {
    match eframe::icon_data::from_png_bytes(APP_ICON_PNG) {
        Ok(icon) => Some(Arc::new(icon)),
        Err(err) => {
            tracing::warn!(error = %err, "Failed to decode embedded ZERTA application icon");
            None
        }
    }
}

fn build_wgpu_configuration(backends: wgpu::Backends) -> WgpuConfiguration {
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    setup.instance_descriptor.backends = backends;

    WgpuConfiguration {
        wgpu_setup: WgpuSetup::CreateNew(setup),
        ..WgpuConfiguration::default()
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    let paths = match cli.config_dir {
        Some(root) => AppPaths::from_root(&root),
        None => AppPaths::resolve()?,
    };

    let cleaned_orphans = cleanup_orphan_temp_files(&paths);
    if cleaned_orphans > 0 {
        tracing::info!(
            cleaned_orphans,
            "Cleaned up orphaned atomic-write temporary files"
        );
    }

    let mut config = AppConfig::load_or_create(&paths)?;
    if cli.nointro {
        config.nointro = true;
    }
    if cli.nocursor {
        config.nocursor = true;
    }
    if let Some(theme_override) = cli.theme {
        config.theme = theme_override;
        config.validate()?;
    }
    if cli.windowed {
        config.force_fullscreen = false;
        config.allow_windowed = true;
    }
    if let Some(renderer) = cli.renderer {
        config.renderer_backend = renderer.into();
    }

    let mut startup_notices: Vec<(HudNoticeSeverity, String)> = Vec::new();
    let (shortcuts, shortcuts_migration) = ShortcutsConfig::load_or_create_with_migration(&paths)?;
    if !shortcuts_migration.added.is_empty() {
        tracing::info!(
            added = ?shortcuts_migration.added,
            "Merged missing default shortcuts into existing shortcuts.toml"
        );
    }
    for (action, trigger) in &shortcuts_migration.conflicts {
        tracing::warn!(
            action = ?action,
            default_trigger = %trigger,
            "Skipped adding default shortcut because an existing binding already uses this trigger; existing binding preserved (rebind via Ctrl+Shift+K)"
        );
        startup_notices.push((
            HudNoticeSeverity::Warning,
            format!(
                "Shortcut conflict on {trigger}: preserved existing binding (rebind via Ctrl+Shift+K)"
            ),
        ));
    }
    let configured_theme = config.theme.clone();
    let (theme, used_theme_fallback) =
        load_theme_with_fallback(&configured_theme, Some(&paths.themes_dir))?;
    if used_theme_fallback {
        tracing::info!(
            configured = %configured_theme,
            fallback = %theme.name,
            "Configured legacy theme not found; falling back to curated default"
        );
        startup_notices.push((
            HudNoticeSeverity::Info,
            format!(
                "Legacy theme `{}` unavailable — using `{}`",
                redact_text(&configured_theme),
                theme.name
            ),
        ));
        config.theme = theme.name.clone();
    }
    let visual_theme = ResolvedVisualTheme::from_theme(&theme)?;
    let custom_fonts = discover_custom_fonts(&paths.fonts_dir);

    let state_db = StateDb::open(&paths.state_db_file)?;
    let version_rec = state_db.record_version_launch(VERSION)?;
    let window_state = state_db.load_window_state()?;

    tracing::info!(
        product = PRODUCT_NAME,
        window_title = WINDOW_TITLE,
        version = VERSION,
        theme = %theme.name,
        layout = ?theme.layout_preset,
        ui_font = %theme.typography.font_main,
        term_font = %theme.terminal.font_family,
        custom_fonts = custom_fonts.len(),
        shortcuts = shortcuts.shortcuts.len(),
        launches = version_rec.launch_count,
        offline_first = config.privacy.is_strictly_offline(),
        renderer = ?config.renderer_backend,
        audio_feature = is_audio_feature_compiled(),
        "ZERTA bootstrap verified"
    );

    if cli.print_privacy_report {
        println!("{PRODUCT_NAME} v{VERSION} — Network Privacy & Activity Report");
        println!(
            "Mode: {}",
            if config.privacy.is_strictly_offline() {
                "STRICT OFFLINE (zero outbound network requests)"
            } else {
                "CUSTOM OPT-IN (outbound activity explicitly enabled)"
            }
        );
        for item in config.privacy.describe_activities() {
            println!(
                "  - [{status}] {kind:?} ({proto}) -> {target} | {purpose}",
                status = if item.enabled { "ENABLED" } else { "DISABLED" },
                kind = item.kind,
                proto = item.protocol,
                target = item.target,
                purpose = item.purpose,
            );
        }
        return Ok(());
    }

    if cli.check_config {
        println!(
            "{PRODUCT_NAME} v{VERSION}: configuration, theme `{}`, {} shortcuts, and SQLite state verified.",
            theme.name,
            shortcuts.shortcuts.len()
        );
        return Ok(());
    }

    // Enforce single-instance exclusivity (matches eDEX-UI `requestSingleInstanceLock`)
    let lock_path = paths.data_dir.join("zerta.lock");
    let Some(instance_lock) = SingleInstanceLock::try_acquire(&lock_path)? else {
        return Err(format!(
            "Another instance of {PRODUCT_NAME} is already running (lock: {})",
            lock_path.display()
        )
        .into());
    };
    tracing::debug!(lock = %instance_lock.path().display(), "Acquired single-instance lock");

    let cli_windowed = cli.windowed;
    let start_fullscreen = if cli_windowed {
        false
    } else if config.allow_windowed {
        window_state.use_fullscreen
    } else {
        config.force_fullscreen
    };

    let init_w = window_state.width.unwrap_or(1280).max(640) as f32;
    let init_h = window_state.height.unwrap_or(720).max(360) as f32;

    let app_icon = load_app_icon();
    let mut viewport = ViewportBuilder::default()
        .with_title(WINDOW_TITLE)
        .with_app_id(BINARY_NAME)
        .with_fullscreen(start_fullscreen)
        .with_decorations(config.allow_windowed)
        .with_inner_size([init_w, init_h])
        .with_min_inner_size([640.0, 360.0]);
    if let Some(ref icon) = app_icon {
        viewport = viewport.with_icon(Arc::clone(icon));
    }

    let backend_selection = gpu_probe::select_wgpu_backends(config.renderer_backend, &state_db);
    tracing::info!(
        backends = ?backend_selection.backends,
        reason = backend_selection.reason,
        "Selected wgpu graphics backend"
    );

    let native_options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: build_wgpu_configuration(backend_selection.backends),
        // Keep Ctrl+C/X/V routed to the terminal PTY; ZERTA binds Ctrl+Shift+C/V for clipboard.
        clipboard_shortcuts: false,
        ..eframe::NativeOptions::default()
    };

    let auto_gpu_fingerprint = backend_selection.fingerprint;

    eframe::run_native(
        WINDOW_TITLE,
        native_options,
        Box::new(move |cc| {
            Ok(Box::new(ZertaApp::new(
                cc,
                ZertaAppInit {
                    paths,
                    config,
                    shortcuts,
                    theme,
                    visual_theme,
                    state_db,
                    window_state,
                    start_fullscreen,
                    cli_windowed,
                    app_icon,
                    auto_gpu_fingerprint,
                    startup_notices,
                    instance_lock,
                },
            )))
        }),
    )
    .map_err(|err| format!("failed to start {PRODUCT_NAME} graphical window: {err}"))?;

    Ok(())
}

fn main() -> ExitCode {
    install_panic_hook();
    init_logging();
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let safe_err = redact_text(&err.to_string());
            tracing::error!(error = %safe_err, "ZERTA startup failed");
            eprintln!("{PRODUCT_NAME} error: {safe_err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn embedded_zerta_window_icon_decodes_cleanly() {
        let icon = load_app_icon().expect("embedded ZERTA PNG icon must decode");
        assert_eq!(icon.width, 256);
        assert_eq!(icon.height, 256);
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
        // Outer corner is transparent (rounded squircle mask); center pixel is opaque.
        assert_eq!(icon.rgba[3], 0);
        let center_alpha = icon.rgba[(128 * 256 + 128) * 4 + 3];
        assert_eq!(center_alpha, 255);
    }

    #[test]
    fn panic_report_redacts_secrets_and_emits_xkbcommon_hint() {
        let report = format_redacted_panic_report(
            Some(("xkbcommon-dl-0.4.2/src/x11.rs", 59, 10)),
            "failed to load libxkbcommon-x11.so with Bearer super_secret_token_1234567890",
        );
        assert!(report.contains("libxkbcommon-x11-0"));
        assert!(!report.contains("super_secret_token_1234567890"));
        assert!(report.contains("xkbcommon-dl-0.4.2/src/x11.rs:59:10"));
    }
}
