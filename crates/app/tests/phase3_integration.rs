//! Cross-crate Phase 3 integration tests covering configuration, themes,
//! security boundaries, layout geometry, audio policy, and SQLite state persistence.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use tempfile::tempdir;
use zerta_configuration::{
    import_legacy_theme_json, list_builtin_themes, load_theme, AppConfig, AppPaths, ShortcutsConfig,
};
use zerta_core::{AudioCue, AudioService, LayoutPreset, StateDb, WindowState, PRODUCT_NAME};
use zerta_filesystem::MountUsage;
use zerta_keyboard::{DeadKeyMode, KeyboardState};
use zerta_network_monitor::bytes_per_sec_to_mbps;
use zerta_security::{
    build_cd_command, read_validated_utf8_text, redact_text, validate_external_url, PrivacyPolicy,
};
use zerta_system_monitor::{RamDotDistribution, RAM_MATRIX_DOTS};
use zerta_terminal::{TabStatus, DEFAULT_SCROLLBACK_LINES, MAX_TERMINAL_TABS};
use zerta_ui::{LayoutGeometry, ViewportUnits};

#[test]
fn end_to_end_core_bootstrap_and_state_persistence() {
    let dir = tempdir().unwrap();
    let paths = AppPaths::from_root(dir.path());

    let config = AppConfig::load_or_create(&paths).unwrap();
    let shortcuts = ShortcutsConfig::load_or_create(&paths).unwrap();
    assert_eq!(PRODUCT_NAME, "ZERTA");
    assert_eq!(shortcuts.shortcuts.len(), 14);

    // Offline-first privacy defaults
    assert!(config.privacy.is_strictly_offline());
    assert!(!config.privacy.allow_ping_probe);
    assert!(!config.privacy.allow_external_ip_lookup);
    assert!(!config.privacy.allow_update_check);
    assert!(config.privacy.geoip_db_path.is_none());

    // All 21 built-in themes load, resolve ANSI palettes, and compute valid layout geometry
    let units = ViewportUnits::from_size(1920.0, 1080.0);
    for theme_name in list_builtin_themes() {
        let theme = load_theme(theme_name, Some(&paths.themes_dir)).unwrap();
        let palette = theme.resolve_ansi_palette().unwrap();
        assert_eq!(palette.colors.len(), 16);
        let geom = LayoutGeometry::compute(units, theme.layout_preset);
        assert!(geom.main_shell.width > 0.0 && geom.main_shell.height > 0.0);
    }

    // SQLite state persistence round-trip
    let db = StateDb::open(&paths.state_db_file).unwrap();
    let rec = db.record_version_launch("0.1.0").unwrap();
    assert_eq!(rec.launch_count, 1);
    db.save_window_state(&WindowState {
        use_fullscreen: false,
        width: Some(1600),
        height: Some(900),
        pos_x: Some(10),
        pos_y: Some(20),
        monitor_index: Some(0),
    })
    .unwrap();
    assert!(!db.load_window_state().unwrap().use_fullscreen);

    // Silent audio service handles cues cleanly while `audio` feature is off
    let audio = AudioService::silent(config.audio.clone());
    assert!(audio.trigger(AudioCue::Expand, false, 1000));
    assert!(!audio.trigger(AudioCue::Stdin, true, 1005));
}

#[test]
fn security_controls_and_domain_contracts_hold_together() {
    let dir = tempdir().unwrap();

    // Hostile filename cannot inject shell commands
    let cd = build_cd_command(Path::new("/tmp/foo\"; id; #")).unwrap();
    assert_eq!(cd, "cd -- '/tmp/foo\"; id; #'\r");

    // Text file open guard validates size & UTF-8 cleanly
    let sample = dir.path().join("notes.txt");
    std::fs::write(&sample, "hello zerta").unwrap();
    assert_eq!(
        read_validated_utf8_text(&sample, 4096).unwrap(),
        "hello zerta"
    );

    // Privacy policy blocks external requests until opted in
    let policy = PrivacyPolicy::default();
    assert!(policy.check_ping_allowed().is_err());
    assert!(policy.check_external_ip_allowed().is_err());
    assert!(policy.check_update_check_allowed().is_err());

    // URL guard rejects javascript/file URIs
    assert!(validate_external_url("javascript:alert(1)").is_err());
    assert!(validate_external_url("https://example.org").is_ok());

    // Log redactor scrubs bearer tokens
    assert_eq!(redact_text("Bearer topsecret123"), "Bearer [REDACTED]");

    // Legacy theme import remaps United Sans -> Saira and converts known CSS to LayoutPreset
    let legacy_notype = r##"{
        "colors": {"r": 170, "g": 207, "b": 209, "black": "#000000", "light_black": "#05080d", "grey": "#262828"},
        "cssvars": {"font_main": "United Sans Medium", "font_main_light": "United Sans Light"},
        "terminal": {"fontFamily": "Fira Mono", "foreground": "#aacfd1", "background": "#05080d", "cursor": "#aacfd1"},
        "globe": {"base": "#000000", "marker": "#aacfd1", "pin": "#aacfd1", "satellite": "#aacfd1"},
        "injectCSS": "section#filesystem{left:0;width:100vw} section#keyboard{display:none;}"
    }"##;
    let imported = import_legacy_theme_json("tron-notype", legacy_notype).unwrap();
    assert_eq!(imported.theme.layout_preset, LayoutPreset::NoType);
    assert_eq!(imported.theme.typography.font_main, "Saira Medium");

    // Domain math sanity checks across monitoring, FS, and keyboard contracts
    let dots = RamDotDistribution::from_bytes(4096, 2048, 1024, 512);
    assert_eq!(dots.active + dots.available + dots.free, RAM_MATRIX_DOTS);
    assert!((bytes_per_sec_to_mbps(250_000.0) - 2.0).abs() < 1e-6);
    assert_eq!(
        MountUsage {
            mount_point: "/home".to_owned(),
            used_bytes: 50,
            total_bytes: 200,
        }
        .used_percent(),
        25
    );
    let mut kb = KeyboardState {
        active_dead_key: Some(DeadKeyMode::Cedilla),
        ..Default::default()
    };
    assert_eq!(kb.take_dead_key(), Some(DeadKeyMode::Cedilla));
    assert!(kb.active_dead_key.is_none());
    assert_eq!(MAX_TERMINAL_TABS, 5);
    assert_eq!(DEFAULT_SCROLLBACK_LINES, 1_500);
    assert_eq!(TabStatus::default(), TabStatus::Empty);
}
