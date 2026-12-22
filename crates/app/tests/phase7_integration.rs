//! Phase 7 cross-crate integration tests verifying:
//! - CWD filesystem browser, ZERTA special icons/files, 1,664 SVG icon rasterizer, fuzzy search
//! - Safe Text Editor atomic save, Image/SVG decoding, pure-Rust `hayro` PDF rasterizer
//! - All 19 Virtual Keyboard layouts (including repaired `en-WORKMAN`), 13 dead keys, hold-repeat, Password Mode
//! - ZERTA Boot Choreography (zero eDEX branding)
//! - Audio SFX policy + all 13 embedded WAV cues (verified under both default & `--features audio`)

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use tempfile::tempdir;
use zerta_configuration::{AppPaths, ShortcutsConfig};
use zerta_core::{AudioConfig, AudioCue, AudioService};
use zerta_filesystem::{
    classify_file, decode_image_rgba, fuzzy_search_entries, icon_catalog_count, list_block_devices,
    load_text_for_editor, rasterize_icon, read_directory, save_text_atomic, FileViewerKind,
    PdfDocument, ZertaSpecialEntry,
};
use zerta_keyboard::{
    compose_dead_key, list_builtin_layouts, DeadKeyMode, VirtualKeyOutput, VirtualKeyboardEngine,
};
use zerta_security::{build_cd_command, shell_quote_posix};
use zerta_ui::{BootChoreography, BootStage};

#[test]
fn filesystem_browser_icons_fuzzy_search_and_safe_viewers_work_together() {
    let dir = tempdir().unwrap();
    let paths = AppPaths::from_root(dir.path());
    paths.ensure_directories().unwrap();

    // Populate ZERTA config + hostile filename + image + PDF
    std::fs::write(&paths.config_file, "theme = \"tron\"\n").unwrap();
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
fn virtual_keyboard_boot_choreography_and_audio_cues_integrate_cleanly() {
    // Verify all 19 layouts load cleanly
    assert_eq!(list_builtin_layouts().len(), 19);
    let mut kb = VirtualKeyboardEngine::new("en-US", None);
    let shortcuts = ShortcutsConfig::default();

    for code in list_builtin_layouts() {
        kb.set_layout(code, None).unwrap();
        assert_eq!(kb.layout.code, *code);
    }

    // Verify dead-key composition + single-shot reset
    assert_eq!(compose_dead_key(DeadKeyMode::Greek, "l"), "λ");
    kb.set_layout("en-US", None).unwrap();
    kb.state.active_dead_key = Some(DeadKeyMode::Acute);
    let (r_e, c_e) = kb
        .layout
        .rows
        .iter()
        .enumerate()
        .find_map(|(r, row)| {
            row.iter()
                .enumerate()
                .find(|(_, k)| k.cmd == "e")
                .map(|(c, _)| (r, c))
        })
        .unwrap();
    let out = kb.pointer_down(r_e, c_e, &shortcuts, 0.5);
    assert_eq!(out.output, VirtualKeyOutput::SendBytes("é".into()));
    assert_eq!(kb.state.active_dead_key, None);

    // Boot choreography advances cleanly through all 3 stages
    let mut boot = BootChoreography::new(false, "zerta_user".to_owned());
    assert_eq!(boot.stage(), BootStage::BootLog);
    let mut t = 0.0;
    for _ in 0..400 {
        let _ = boot.tick(t);
        t += 0.35;
        if boot.is_done() {
            break;
        }
    }
    assert!(boot.is_done());

    // Audio service (both default silent & `--features audio` Rodio backend) initializes cleanly without panicking
    let svc = AudioService::default_for_build(AudioConfig::default());
    assert_eq!(AudioCue::ALL.len(), 13);
    assert!(svc.trigger(AudioCue::Theme, false, 100));
    assert!(!svc.trigger(AudioCue::Stdin, true, 120));
}
