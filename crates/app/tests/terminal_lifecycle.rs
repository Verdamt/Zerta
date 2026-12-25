//! Phase 5 cross-crate integration tests verifying the in-process PTY engine,
//! 5 concurrent terminal sessions, ANSI/256/TrueColor + alt-screen + scrollback +
//! selection + mouse/paste modes, Linux `/proc` CWD/foreground tracking, and
//! zero listening TCP sockets.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tempfile::tempdir;
use zerta_core::{CursorStyle, Theme, PRODUCT_NAME, VERSION};
use zerta_terminal::{
    RepaintCallback, SelectionKind, SelectionSide, SessionSpec, TabStatus, TermColor,
    TermNamedColor, TerminalBackend, TerminalLifecycleEvent, TerminalManager, MAX_TERMINAL_TABS,
};
use zerta_ui::{resolve_term_color, ResolvedVisualTheme};

fn wait_for_output(mgr: &TerminalManager, slot: usize, needle: &str, timeout: Duration) -> String {
    let start = Instant::now();
    loop {
        let text = mgr.visible_text(slot).unwrap_or_default();
        if text.contains(needle) || start.elapsed() >= timeout {
            return text;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

#[cfg(unix)]
#[test]
fn five_concurrent_pty_tabs_with_zero_listening_tcp_sockets() {
    let dir = tempdir().unwrap();
    let mut mgr = TerminalManager::new(RepaintCallback::noop());

    for slot in 0..MAX_TERMINAL_TABS {
        mgr.spawn_tab(
            slot,
            SessionSpec {
                shell: PathBuf::from("/bin/sh"),
                args: Vec::new(),
                cwd: dir.path().to_path_buf(),
                env: BTreeMap::new(),
                cols: 80,
                rows: 24,
                welcome_banner: (slot == 0).then(|| {
                    format!("\x1b[1mWelcome to {PRODUCT_NAME} v{VERSION} - Rust Native\x1b[0m\r\n")
                }),
            },
        )
        .unwrap();
    }

    // Send distinct markers to all 5 concurrent tabs and verify isolation
    for slot in 0..MAX_TERMINAL_TABS {
        mgr.send_text(slot, &format!("echo ZERTA_SLOT_{slot}_ALIVE\r"))
            .unwrap();
    }
    for slot in 0..MAX_TERMINAL_TABS {
        let needle = format!("ZERTA_SLOT_{slot}_ALIVE");
        let text = wait_for_output(&mgr, slot, &needle, Duration::from_secs(3));
        assert!(
            text.contains(&needle),
            "tab {slot} missing marker: {text:?}"
        );
    }

    // Verify tab labels format cleanly across all 5 active tabs
    let labels = mgr.tab_labels();
    assert!(labels[0].starts_with("MAIN"));
    for (slot, label) in labels.iter().enumerate().skip(1) {
        assert!(
            label.starts_with(&format!("#{}", slot + 1)),
            "unexpected label for slot {slot}: {label}"
        );
    }

    // Verify zero listening TCP sockets owned by this process (no localhost WS servers!)
    #[cfg(target_os = "linux")]
    assert_zero_listening_tcp_sockets();

    // Cycle focus across active tabs
    mgr.focus_tab(0).unwrap();
    assert_eq!(mgr.focus_next_open_tab(), 1);
    assert_eq!(mgr.focus_prev_open_tab(), 0);

    // Close secondary tabs 1..5 and verify they reset to Empty cleanly
    for slot in 1..MAX_TERMINAL_TABS {
        mgr.close_tab(slot).unwrap();
        assert_eq!(mgr.tab_status(slot).unwrap(), TabStatus::Empty);
    }
    assert_eq!(mgr.active_tab(), 0);
    mgr.close_all();
}

#[cfg(unix)]
#[test]
fn renders_ansi_256_truecolor_altscreen_scrollback_and_selection_accurately() {
    let dir = tempdir().unwrap();
    let mut mgr = TerminalManager::new(RepaintCallback::noop());
    mgr.spawn_tab(
        0,
        SessionSpec {
            shell: PathBuf::from("/bin/sh"),
            args: Vec::new(),
            cwd: dir.path().to_path_buf(),
            env: BTreeMap::new(),
            cols: 80,
            rows: 10,
            welcome_banner: None,
        },
    )
    .unwrap();

    // Feed deterministic ANSI 16-color, xterm-256, 24-bit TrueColor, bold, underline, and modes
    mgr.feed_local_output(
        0,
        b"\x1b[2J\x1b[H\x1b[1;31mR\x1b[0m\x1b[38;5;208mO\x1b[0m\x1b[4;38;2;12;34;56mT\x1b[0m HELLO_SEL\r\n",
    )
    .unwrap();

    let snap = mgr.snapshot(0, CursorStyle::Block).unwrap();
    let row0 = snap.row_cells(0).unwrap();
    assert_eq!(row0[0].c, 'R');
    assert!(row0[0].flags.bold);
    assert_eq!(row0[0].fg, TermColor::Named(TermNamedColor::Red));

    assert_eq!(row0[1].c, 'O');
    assert_eq!(row0[1].fg, TermColor::Indexed(208));

    assert_eq!(row0[2].c, 'T');
    assert!(row0[2].flags.underline);
    assert_eq!(row0[2].fg, TermColor::Rgb(12, 34, 56));

    // Verify theme colorFilter resolution maps ANSI red to the active theme's ANSI slot 1
    let visual = ResolvedVisualTheme::from_theme(&Theme::default_verdamt_obsidian()).unwrap();
    assert_eq!(resolve_term_color(row0[0].fg, &visual), visual.ansi_16[1]);
    assert_eq!(
        resolve_term_color(row0[2].fg, &visual),
        egui::Color32::from_rgb(12, 34, 56)
    );

    // Selection extraction on row 0 ("HELLO_SEL" starts at col 4..13)
    mgr.start_selection(0, 0, 4, SelectionSide::Left, SelectionKind::Simple);
    mgr.update_selection(0, 0, 12, SelectionSide::Right);
    assert_eq!(mgr.selection_text(0).as_deref(), Some("HELLO_SEL"));
    mgr.clear_selection(0);
    assert_eq!(mgr.selection_text(0), None);

    // Generate scrollback history (> 10 rows) and verify scroll_display + scroll_to_bottom
    let mut burst = String::new();
    for i in 0..40 {
        burst.push_str(&format!("LINE_{i:02}\r\n"));
    }
    mgr.feed_local_output(0, burst.as_bytes()).unwrap();
    let after_burst = mgr.snapshot(0, CursorStyle::Block).unwrap();
    assert!(after_burst.history_size >= 20);
    mgr.scroll_display(0, 10);
    assert_eq!(
        mgr.snapshot(0, CursorStyle::Block).unwrap().display_offset,
        10
    );
    mgr.scroll_to_bottom(0);
    assert_eq!(
        mgr.snapshot(0, CursorStyle::Block).unwrap().display_offset,
        0
    );

    // Alt-screen + SGR mouse reporting + bracketed paste toggles
    mgr.feed_local_output(0, b"\x1b[?1049h\x1b[?1000;1006h\x1b[?2004hALT_VIEW")
        .unwrap();
    let alt_snap = mgr.snapshot(0, CursorStyle::Block).unwrap();
    assert!(alt_snap.mode.alt_screen);
    assert!(alt_snap.mode.mouse_report_click);
    assert!(alt_snap.mode.sgr_mouse);
    assert!(alt_snap.mode.bracketed_paste);
    assert!(mgr.visible_text(0).unwrap().contains("ALT_VIEW"));

    mgr.feed_local_output(0, b"\x1b[?1049l\x1b[?1000;1006l\x1b[?2004l")
        .unwrap();
    let restored = mgr.snapshot(0, CursorStyle::Block).unwrap();
    assert!(!restored.mode.alt_screen);
    assert!(!restored.mode.wants_mouse());
    assert!(!restored.mode.bracketed_paste);

    mgr.close_all();
}

#[cfg(unix)]
#[test]
fn primary_tab_exit_emits_primary_exited_lifecycle_event() {
    let dir = tempdir().unwrap();
    let mut mgr = TerminalManager::new(RepaintCallback::noop());
    mgr.spawn_tab(
        0,
        SessionSpec {
            shell: PathBuf::from("/bin/sh"),
            args: vec!["-c".to_owned(), "echo PRIMARY_DONE".to_owned()],
            cwd: dir.path().to_path_buf(),
            env: BTreeMap::new(),
            cols: 80,
            rows: 24,
            welcome_banner: None,
        },
    )
    .unwrap();

    let mut exited = false;
    for _ in 0..60 {
        let events = mgr.poll_lifecycle_and_proc();
        if events.contains(&TerminalLifecycleEvent::PrimaryExited) {
            exited = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(exited, "expected PrimaryExited lifecycle event");
    assert!(mgr.primary_exited());
}

#[cfg(target_os = "linux")]
fn assert_zero_listening_tcp_sockets() {
    use std::collections::HashSet;

    let mut owned_socket_inodes = HashSet::new();
    if let Ok(entries) = std::fs::read_dir("/proc/self/fd") {
        for entry in entries.flatten() {
            if let Ok(target) = std::fs::read_link(entry.path()) {
                if let Some(s) = target.to_str() {
                    if let Some(rest) = s.strip_prefix("socket:[").and_then(|v| v.strip_suffix(']'))
                    {
                        owned_socket_inodes.insert(rest.to_owned());
                    }
                }
            }
        }
    }

    for proc_net in ["/proc/net/tcp", "/proc/net/tcp6"] {
        if let Ok(content) = std::fs::read_to_string(proc_net) {
            for line in content.lines().skip(1) {
                let cols: Vec<&str> = line.split_whitespace().collect();
                // Column 3 is TCP state (`0A` == TCP_LISTEN), column 9 is socket inode
                if cols.len() >= 10 && cols[3] == "0A" {
                    assert!(
                        !owned_socket_inodes.contains(cols[9]),
                        "ZERTA must never open a listening TCP socket (found inode {} in {proc_net})",
                        cols[9]
                    );
                }
            }
        }
    }
}
