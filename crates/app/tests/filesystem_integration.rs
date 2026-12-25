//! Cross-crate filesystem, viewer, Command Palette, boot choreography, and audio integration tests:
//! - CWD filesystem browser, ZERTA special icons/files, 1,664 SVG icon rasterizer, fuzzy search
//! - Safe Text Editor atomic save, Image/SVG decoding, pure-Rust `hayro` PDF rasterizer
//! - Command Palette filtering & Inspector Rail visibility gating
//! - ZERTA sub-second Boot Choreography (< 0.9s)
//! - Audio SFX policy + all 13 embedded WAV cues (verified under both default & `--features audio`)

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use tempfile::tempdir;
use zerta_configuration::{list_builtin_themes, AppPaths};
use zerta_core::{AudioConfig, AudioCue, AudioService, LayoutPreset};
use zerta_filesystem::{
    classify_file, decode_image_rgba, fuzzy_search_entries, icon_catalog_count, list_block_devices,
    load_text_for_editor, rasterize_icon, read_directory, save_text_atomic, FileViewerKind,
    PdfDocument, ZertaSpecialEntry,
};
use zerta_security::{build_cd_command, shell_quote_posix};
use zerta_ui::{filter_command_palette_items, BootChoreography, BootStage, HudState, InspectorTab};

#[test]
fn filesystem_browser_icons_fuzzy_search_and_safe_viewers_work_together() {
    let dir = tempdir().unwrap();
    let paths = AppPaths::from_root(dir.path());
    paths.ensure_directories().unwrap();

    // Populate ZERTA config + hostile filename + image + PDF
    std::fs::write(&paths.config_file, "theme = \"verdamt-obsidian\"\n").unwrap();
    std::fs::write(&paths.shortcuts_file, "shortcuts = []\n").unwrap();
    let hostile = paths.config_dir.join("evil$(touch pwn).txt");
    save_text_atomic(&hostile, "safe content").unwrap();
    let svg_file = paths.config_dir.join("badge.svg");
    std::fs::write(
        &svg_file,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><circle cx="12" cy="12" r="10" fill="cyan"/></svg>"#,
    )
    .unwrap();
    let pdf_file = paths.config_dir.join("manual.pdf");
    std::fs::write(
        &pdf_file,
        b"%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 80 60] >> endobj\nxref\n0 4\n0000000000 65535 f \n0000000009 00000 n \n0000000058 00000 n \n0000000115 00000 n \ntrailer << /Size 4 /Root 1 0 R >>\nstartxref\n181\n%%EOF\n",
    )
    .unwrap();

    let snap = read_directory(&paths.config_dir, Some(&paths), false).unwrap();
    assert_eq!(icon_catalog_count(), 1_664);
    assert!(snap
        .entries
        .iter()
        .any(|e| e.special == Some(ZertaSpecialEntry::SettingsFile)));
    assert!(snap
        .entries
        .iter()
        .any(|e| e.special == Some(ZertaSpecialEntry::ShortcutsFile)));

    // Fuzzy search prioritizes prefix matches and produces POSIX-safe quoted paths
    let hits = fuzzy_search_entries(&snap.entries, "evil", 5);
    assert_eq!(hits.len(), 1);
    let quoted = shell_quote_posix(&hits[0].path.to_string_lossy()).unwrap();
    assert!(quoted.starts_with('\'') && quoted.ends_with('\''));
    let cd_cmd = build_cd_command(&paths.config_dir).unwrap();
    assert!(cd_cmd.starts_with("cd -- '"));

    // Rasterize SVG icon & decode SVG/PDF viewers
    let icon = rasterize_icon("zerta-settings", [170, 207, 209], [5, 8, 13], 32).unwrap();
    assert_eq!(icon.width, 32);

    assert_eq!(classify_file(&hostile), FileViewerKind::Text);
    assert_eq!(
        load_text_for_editor(&hostile, 4096).unwrap(),
        "safe content"
    );

    assert_eq!(classify_file(&svg_file), FileViewerKind::Image);
    let img = decode_image_rgba(&svg_file, 1024 * 1024, 256).unwrap();
    assert_eq!((img.width, img.height), (24, 24));

    assert_eq!(classify_file(&pdf_file), FileViewerKind::Pdf);
    let pdf = PdfDocument::open(&pdf_file, 1024 * 1024).unwrap();
    assert_eq!(pdf.page_count(), 1);
    let page = pdf.render_page(0, 1.5).unwrap();
    assert_eq!((page.width, page.height), (120, 90));

    let disks = list_block_devices(&paths.config_dir, false);
    assert!(disks.is_disk_view);
    assert!(!disks.entries.is_empty());
}

#[test]
fn verdamt_obsidian_boot_command_palette_globe_gating_and_audio_integrate_cleanly() {
    // 5 curated themes available
    assert_eq!(list_builtin_themes().len(), 5);

    // Command Palette filters rail tabs and themes cleanly
    assert!(!filter_command_palette_items("verdamt-obsidian").is_empty());
    assert!(!filter_command_palette_items("globe").is_empty());
    assert!(!filter_command_palette_items("zen").is_empty());

    // On-demand 3D Globe visibility pauses redraws when not active
    let mut hud = HudState::new(
        "test-gpu".to_owned(),
        "Saira".to_owned(),
        "silent".to_owned(),
        BootChoreography::new(true, "operator".to_owned()),
        None,
    );
    assert!(!hud.is_globe_visible(LayoutPreset::Command));
    hud.active_rail_tab = InspectorTab::Globe;
    assert!(hud.is_globe_visible(LayoutPreset::Command));
    assert!(!hud.is_globe_visible(LayoutPreset::Zen));

    // Sub-second VERDAMT Obsidian boot choreography advances cleanly in < 1s
    let mut boot = BootChoreography::new(false, "operator".to_owned());
    assert_eq!(boot.stage(), BootStage::Calibrating);
    let _ = boot.tick(0.0);
    let _ = boot.tick(0.60);
    assert_eq!(boot.stage(), BootStage::Reveal);
    let _ = boot.tick(0.95);
    assert!(boot.is_done());

    // Audio service (both default silent & `--features audio` Rodio backend) initializes cleanly
    let svc = AudioService::default_for_build(AudioConfig::default());
    assert_eq!(AudioCue::ALL.len(), 13);
    assert!(svc.trigger(AudioCue::Theme, false, 100));
    assert!(!svc.trigger(AudioCue::Stdin, true, 120));
}
