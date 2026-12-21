//! Entrypoint for the **ZERTA** desktop binary (`zerta`).
//!
//! Phase 3 establishes CLI parsing, structured logging, XDG path resolution,
//! typed TOML configuration/shortcuts/theme loading, SQLite state persistence,
//! offline-first privacy transparency, and the optional `audio` feature wiring.
//! Full `eframe`/`egui`/`wgpu` windowing begins in Phase 4.

#![forbid(unsafe_code)]

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;
use tracing_subscriber::EnvFilter;
use zerta_configuration::{
    discover_custom_fonts, load_theme, AppConfig, AppPaths, ShortcutsConfig,
};
use zerta_core::{
    audio::is_audio_feature_compiled, AudioService, StateDb, BINARY_NAME, PRODUCT_NAME, VERSION,
    WINDOW_TITLE,
};

/// Command-line flags for ZERTA (`zerta`).
#[derive(Debug, Parser)]
#[command(name = BINARY_NAME, version = VERSION, about = "ZERTA — Rust-native recreation of eDEX-UI")]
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

fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .try_init();
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    let paths = match cli.config_dir {
        Some(root) => AppPaths::from_root(&root),
        None => AppPaths::resolve()?,
    };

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

    let shortcuts = ShortcutsConfig::load_or_create(&paths)?;
    let theme = load_theme(&config.theme, Some(&paths.themes_dir))?;
    let _ansi_palette = theme.resolve_ansi_palette()?;
    let custom_fonts = discover_custom_fonts(&paths.fonts_dir);

    let state_db = StateDb::open(&paths.state_db_file)?;
    let version_rec = state_db.record_version_launch(VERSION)?;
    let _window_state = state_db.load_window_state()?;

    let audio = AudioService::silent(config.audio.clone());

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
        audio_feature = is_audio_feature_compiled(),
        audio_backend = audio.backend_name(),
        "ZERTA core bootstrap verified"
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

    println!(
        "{PRODUCT_NAME} v{VERSION} core architecture ready (Phase 3). Window/GUI rendering begins in Phase 4."
    );
    Ok(())
}

fn main() -> ExitCode {
    init_logging();
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            tracing::error!(error = %err, "ZERTA startup failed");
            eprintln!("{PRODUCT_NAME} error: {err}");
            ExitCode::FAILURE
        }
    }
}
