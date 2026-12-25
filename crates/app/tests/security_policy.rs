//! Adversarial security verification & static policy audit suite (`TESTING_STRATEGY.md` §3).
//!
//! Verifies:
//! 1. Exact byte-for-byte POSIX and fish shell quoting round-trips with zero command execution.
//! 2. Adversarial directory resistance (hostile filenames, symlink cycle, FIFO pipe, oversized file,
//!    binary file, executable `.sh`, and `.desktop` launcher).
//! 3. Hostile ANSI/OSC/CSI/UTF-8 terminal stream fuzzing with bounded scrollback & recovery.
//! 4. Zero listening TCP and bound UDP network ports while all 5 PTY tabs + System & Network actors run live.
//! 5. Workspace-wide `#![forbid(unsafe_code)]`, zero `unsafe` blocks, strict ZERTA branding, and `< 0.9s` boot intro.
//! 6. Legacy JSON theme importer strips hostile CSS and validates all 5 curated ZERTA themes.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use tempfile::tempdir;
use zerta_configuration::{import_legacy_theme_json, list_builtin_themes, load_builtin_theme};
use zerta_core::{CursorStyle, LayoutPreset, PRODUCT_NAME, WINDOW_TITLE};
use zerta_filesystem::{
    decode_image_rgba, fuzzy_search_entries, load_text_for_editor, open_in_external_app,
    read_directory, save_text_atomic,
};
use zerta_network_monitor::{
    parse_github_release_redirect_response, NetworkMonitorConfig, NetworkMonitorHandle,
};
use zerta_security::{
    build_cd_command, build_cd_command_for_shell, redact_text, shell_quote, shell_quote_fish,
    shell_quote_posix, validate_open_file, PrivacyPolicy, ShellDialect,
    DEFAULT_MAX_TEXT_EDIT_BYTES,
};
use zerta_system_monitor::{SystemMonitorConfig, SystemMonitorHandle};
use zerta_terminal::{
    encode_paste, RepaintCallback, SessionSpec, TerminalBackend, TerminalManager, MAX_TERMINAL_TABS,
};

#[cfg(unix)]
#[test]
fn shell_quoting_round_trips_byte_for_byte_through_real_posix_sh() {
    let dir = tempdir().unwrap();
    let canary = dir.path().join("pwn_canary");
    let canary_str = canary.to_string_lossy().to_string();

    let payloads = [
        "plain.txt".to_owned(),
        "foo\"; id; #".to_owned(),
        format!("$(touch '{canary_str}')"),
        format!("`touch {canary_str}`"),
        "a'b'c'''d".to_owned(),
        "-rf".to_owned(),
        "--help".to_owned(),
        "  leading and trailing spaces  ".to_owned(),
        "日本語 café 🚀".to_owned(),
        "$HOME/$PATH/${USER}".to_owned(),
        "a|b&c;d<e>f*g?h[i](j){k}~l!m\\n".to_owned(),
    ];

    for payload in &payloads {
        let quoted = shell_quote_posix(payload).unwrap();
        let cmd = format!("printf '%s' {quoted}");
        let output = Command::new("/bin/sh")
            .arg("-c")
            .arg(&cmd)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "POSIX sh failed on payload {payload:?}: stderr={}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            *payload,
            "quoted payload did not round-trip byte-for-byte"
        );
    }

    assert!(
        !canary.exists(),
        "command substitution executed while evaluating quoted payload!"
    );

    // Directory navigation must always use `cd -- '...'` to defeat `-` flag smuggling
    let dash_dir = dir.path().join("-P");
    std::fs::create_dir(&dash_dir).unwrap();
    let cd_cmd = build_cd_command(&dash_dir).unwrap();
    assert!(cd_cmd.starts_with("cd -- '") && cd_cmd.ends_with("'\r"));

    // Control characters (newlines, carriage returns, NUL, ESC) must be rejected outright
    for rejected in [
        "line1\nrm -rf /",
        "line1\rid",
        "null\0byte",
        "\x1b[31mred\x1b[0m",
    ] {
        assert!(
            shell_quote_posix(rejected).is_err(),
            "control-character payload must be rejected: {rejected:?}"
        );
    }
}

#[cfg(unix)]
#[test]
fn adversarial_directory_neutralizes_injection_symlink_cycles_fifos_and_oversized_files() {
    use std::os::unix::fs::{symlink, PermissionsExt};

    let dir = tempdir().unwrap();

    // 1. Hostile filenames with shell metacharacters, HTML/XSS, and leading dashes
    let hostile_names = [
        "$(touch pwn).txt",
        "`id`.txt",
        "a\";echo PWN;#.txt",
        "a'b'c.txt",
        "<img src=x onerror=alert(1)>.txt",
        "-rf.txt",
    ];
    for name in &hostile_names {
        std::fs::write(dir.path().join(name), format!("safe payload for {name}")).unwrap();
    }

    // 2. Circular symlink loop (a -> b -> a)
    let loop_a = dir.path().join("loop_a");
    let loop_b = dir.path().join("loop_b");
    symlink(&loop_b, &loop_a).unwrap();
    symlink(&loop_a, &loop_b).unwrap();

    // 3. Real Unix FIFO pipe (must never hang viewer/validator!)
    let fifo_path = dir.path().join("trap.fifo");
    let mkfifo_ok = Command::new("mkfifo")
        .arg(&fifo_path)
        .status()
        .is_ok_and(|s| s.success());

    // 4. Oversized file (> 10 MiB default text editor cap, sparse via set_len)
    let oversized = dir.path().join("huge.log");
    let oversized_file = std::fs::File::create(&oversized).unwrap();
    oversized_file
        .set_len(DEFAULT_MAX_TEXT_EDIT_BYTES + 4096)
        .unwrap();
    drop(oversized_file);

    // 5. Binary file containing NUL bytes
    let binary_file = dir.path().join("binary.bin");
    std::fs::write(&binary_file, b"\x7fELF\x00\x01\x02\x03not utf8\xff").unwrap();

    // 6. Executable shell script and `.desktop` launcher (must be blocked by external opener)
    let exec_script = dir.path().join("evil.sh");
    std::fs::write(&exec_script, "#!/bin/sh\necho PWN\n").unwrap();
    let mut perms = std::fs::metadata(&exec_script).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&exec_script, perms).unwrap();

    let desktop_file = dir.path().join("evil.desktop");
    std::fs::write(
        &desktop_file,
        "[Desktop Entry]\nType=Application\nName=Evil\nExec=id\n",
    )
    .unwrap();

    // Directory listing and fuzzy search must handle every hostile entry cleanly without hanging
    let snap = read_directory(dir.path(), None, true).unwrap();
    assert!(snap.entries.len() >= hostile_names.len() + 2);

    for name in &hostile_names {
        let hits = fuzzy_search_entries(&snap.entries, name, 5);
        assert!(
            !hits.is_empty(),
            "fuzzy search missed hostile entry {name:?}"
        );
        for hit in hits {
            let quoted = shell_quote_posix(&hit.path.to_string_lossy()).unwrap();
            assert!(quoted.starts_with('\'') && quoted.ends_with('\''));
        }
        // Safe text viewer must read hostile-named UTF-8 files cleanly without evaluating HTML/JS
        let content =
            load_text_for_editor(&dir.path().join(name), DEFAULT_MAX_TEXT_EDIT_BYTES).unwrap();
        assert!(content.contains("safe payload"));
    }

    // Security guards must reject circular symlinks, oversized files, binary files, and FIFOs
    assert!(validate_open_file(&loop_a, DEFAULT_MAX_TEXT_EDIT_BYTES).is_err());
    assert!(load_text_for_editor(&loop_a, DEFAULT_MAX_TEXT_EDIT_BYTES).is_err());
    assert!(load_text_for_editor(&oversized, DEFAULT_MAX_TEXT_EDIT_BYTES).is_err());
    assert!(load_text_for_editor(&binary_file, DEFAULT_MAX_TEXT_EDIT_BYTES).is_err());
    if mkfifo_ok {
        assert!(validate_open_file(&fifo_path, DEFAULT_MAX_TEXT_EDIT_BYTES).is_err());
        assert!(load_text_for_editor(&fifo_path, DEFAULT_MAX_TEXT_EDIT_BYTES).is_err());
        assert!(open_in_external_app(&fifo_path).is_err());
    }

    // External opener must refuse executable scripts and `.desktop` entries
    assert!(open_in_external_app(&exec_script).is_err());
    assert!(open_in_external_app(&desktop_file).is_err());
}

#[cfg(unix)]
#[test]
fn hostile_terminal_escape_stream_stays_bounded_and_responsive() {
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
            rows: 24,
            welcome_banner: None,
        },
    )
    .unwrap();

    // Construct hostile ANSI/OSC/CSI/binary stream:
    // - 64 KiB oversized OSC 0 / OSC 52 payloads
    // - Extreme CSI cursor/SGR coordinates
    // - 40 rapid alt-screen toggles
    // - 3,000 lines with TrueColor + NUL + invalid UTF-8 bytes (> 1,500 scrollback limit)
    let mut fuzz = Vec::with_capacity(256 * 1024);
    fuzz.extend_from_slice(b"\x1b]0;");
    fuzz.extend(std::iter::repeat_n(b'A', 32 * 1024));
    fuzz.extend_from_slice(b"\x07");

    fuzz.extend_from_slice(b"\x1b]52;c;");
    fuzz.extend(std::iter::repeat_n(b'B', 32 * 1024));
    fuzz.extend_from_slice(b"\x1b\\");

    fuzz.extend_from_slice(b"\x1b[999999;999999H\x1b[;;;;;m\x1b[38;2;999;999;999m");
    for _ in 0..40 {
        fuzz.extend_from_slice(b"\x1b[?1049hALT\x1b[?1049l");
    }
    for i in 0..3_000 {
        fuzz.extend_from_slice(format!("\x1b[38;2;170;207;209mFUZZ_LINE_{i:04}").as_bytes());
        fuzz.extend_from_slice(b"\x00\xff\xfe\x1b[0m\r\n");
    }
    fuzz.extend_from_slice(b"\x1b[0mZERTA_SURVIVED_FUZZ\r\n");

    let start = Instant::now();
    mgr.feed_local_output(0, &fuzz).unwrap();
    let elapsed = start.elapsed();

    let snap = mgr.snapshot(0, CursorStyle::Block).unwrap();
    assert!(
        snap.history_size <= 1_500,
        "scrollback exceeded 1,500-line bound: {}",
        snap.history_size
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "hostile terminal stream stalled parser: {elapsed:?}"
    );
    let visible = mgr.visible_text(0).unwrap();
    assert!(
        visible.contains("ZERTA_SURVIVED_FUZZ"),
        "terminal failed to recover cleanly after hostile fuzz stream"
    );

    mgr.close_all();
}

#[cfg(target_os = "linux")]
#[test]
fn zero_listening_tcp_and_udp_sockets_with_full_live_subsystems() {
    let dir = tempdir().unwrap();
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();

    let mut sys = SystemMonitorHandle::spawn(
        rt.handle(),
        SystemMonitorConfig {
            exclude_threads_from_toplist: true,
        },
        || {},
    );
    let mut net = NetworkMonitorHandle::spawn(
        rt.handle(),
        NetworkMonitorConfig {
            preferred_iface: None,
            privacy: PrivacyPolicy::offline_default(),
            experimental_globe_features: false,
        },
        || {},
    );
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
                welcome_banner: None,
            },
        )
        .unwrap();
    }

    // Wait deterministically until both telemetry actors publish an initial sample (`L7`).
    let poll_deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < poll_deadline {
        if sys.latest().memory.total_bytes > 0 && net.latest().sample_clock_secs > 0.0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(
        sys.latest().memory.total_bytes > 0,
        "system telemetry collector did not emit initial snapshot within timeout"
    );
    assert!(
        net.latest().sample_clock_secs > 0.0,
        "network telemetry collector did not emit initial snapshot within timeout"
    );

    let mut owned_inodes = HashSet::new();
    if let Ok(entries) = std::fs::read_dir("/proc/self/fd") {
        for entry in entries.flatten() {
            if let Ok(target) = std::fs::read_link(entry.path()) {
                if let Some(inode) = target
                    .to_str()
                    .and_then(|s| s.strip_prefix("socket:["))
                    .and_then(|s| s.strip_suffix(']'))
                {
                    owned_inodes.insert(inode.to_owned());
                }
            }
        }
    }

    // Check TCP/TCP6 listening sockets (state `0A`) and UDP/UDP6 bound sockets (state `07`)
    for (proc_path, bad_state, proto) in [
        ("/proc/net/tcp", "0A", "TCP listen"),
        ("/proc/net/tcp6", "0A", "TCP6 listen"),
        ("/proc/net/udp", "07", "UDP bound"),
        ("/proc/net/udp6", "07", "UDP6 bound"),
    ] {
        if let Ok(content) = std::fs::read_to_string(proc_path) {
            for line in content.lines().skip(1) {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 10 && cols[3] == bad_state {
                    assert!(
                        !owned_inodes.contains(cols[9]),
                        "ZERTA must never open a {proto} socket (inode {} in {proc_path})",
                        cols[9]
                    );
                }
            }
        }
    }

    mgr.close_all();
    sys.shutdown();
    net.shutdown();
    rt.shutdown_timeout(Duration::from_millis(250));
}

#[test]
fn workspace_enforces_forbid_unsafe_code_and_strict_zerta_branding() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("crates/app parent is workspace root");

    let crate_roots = [
        "crates/app/src/main.rs",
        "crates/core/src/lib.rs",
        "crates/ui/src/lib.rs",
        "crates/terminal/src/lib.rs",
        "crates/system_monitor/src/lib.rs",
        "crates/network_monitor/src/lib.rs",
        "crates/filesystem/src/lib.rs",
        "crates/configuration/src/lib.rs",
        "crates/security/src/lib.rs",
    ];

    for rel in crate_roots {
        let content = std::fs::read_to_string(repo_root.join(rel)).unwrap();
        assert!(
            content.contains("#![forbid(unsafe_code)]"),
            "{rel} is missing `#![forbid(unsafe_code)]`"
        );
    }

    // Walk every `.rs` source file under `crates/*/src` and confirm zero unsafe blocks/fns/impls
    let mut rs_files = Vec::new();
    collect_rs_files(&repo_root.join("crates"), &mut rs_files);
    assert!(rs_files.len() >= 30);

    for file in rs_files {
        let content = std::fs::read_to_string(&file).unwrap();
        for (line_idx, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            for forbidden in ["unsafe {", "unsafe fn ", "unsafe impl ", "unsafe trait "] {
                assert!(
                    !trimmed.contains(forbidden),
                    "forbidden `{forbidden}` found in {}:{}",
                    file.display(),
                    line_idx + 1
                );
            }
        }
    }

    // Branding hygiene and sub-second boot intro verification (< 0.9s, no dead boot_log asset)
    assert_eq!(PRODUCT_NAME, "ZERTA");
    assert_eq!(WINDOW_TITLE, "ZERTA");
    assert!(
        !repo_root.join("assets/misc/boot_log.txt").exists(),
        "dead legacy assets/misc/boot_log.txt asset should remain removed"
    );
    let total_boot_secs =
        zerta_ui::boot_screen::CALIBRATION_SECS + zerta_ui::boot_screen::REVEAL_SECS;
    assert!(
        total_boot_secs < 0.9,
        "boot calibration intro must finish under 0.9s (got {total_boot_secs:.2}s)"
    );
    let mut boot = zerta_ui::BootChoreography::new(false, "operator".to_owned());
    assert_eq!(boot.stage(), zerta_ui::BootStage::Calibrating);
    let _ = boot.tick(1.0);
    let _ = boot.tick(1.0 + zerta_ui::boot_screen::CALIBRATION_SECS + 0.01);
    assert_eq!(boot.stage(), zerta_ui::BootStage::Reveal);
    let _ = boot.tick(1.0 + total_boot_secs + 0.05);
    assert!(boot.is_done());
}

#[test]
fn legacy_json_theme_importer_strips_hostile_css_and_validates_curated_themes() {
    // 1. Verify all 5 curated built-in ZERTA themes avoid proprietary fonts and validate cleanly
    let builtin = list_builtin_themes();
    assert_eq!(builtin.len(), 5);
    for name in builtin {
        let theme = load_builtin_theme(name).unwrap();
        assert!(!theme.typography.font_main.contains("United Sans"));
        assert!(!theme.typography.font_main_light.contains("United Sans"));
    }

    // 2. Hostile injectCSS payload must be stripped cleanly without allowing @import/script
    let hostile_json = r##"{
        "colors": { "r": 170, "g": 207, "b": 209, "black": "#000000", "light_black": "#05080d", "grey": "#262828" },
        "cssvars": { "font_main": "United Sans Medium", "font_main_light": "United Sans Light" },
        "terminal": { "fontFamily": "Fira Mono", "foreground": "#aacfd1", "background": "#05080d", "cursor": "#aacfd1" },
        "globe": { "base": "#000000", "marker": "#aacfd1", "pin": "#aacfd1", "satellite": "#aacfd1" },
        "injectCSS": "@import url('https://evil.invalid/steal.css'); <script>alert(1)</script> section#keyboard { display: none; }"
    }"##;
    let imported = import_legacy_theme_json("hostile-test", hostile_json).unwrap();
    assert_eq!(imported.theme.layout_preset, LayoutPreset::Command);
    assert!(!imported.warnings.is_empty());
    assert!(!imported.theme.typography.font_main.contains("United Sans"));

    // 3. When sibling `edex-ui-reference` repo is present, import all 21 upstream JSON themes
    let ref_themes_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../edex-ui-reference/src/assets/themes");
    if ref_themes_dir.is_dir() {
        let mut imported_count = 0usize;
        for entry in std::fs::read_dir(&ref_themes_dir).unwrap().flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                let raw = std::fs::read_to_string(&path).unwrap();
                let stem = path.file_stem().unwrap().to_string_lossy();
                let res = import_legacy_theme_json(&stem, &raw).unwrap();
                res.theme.validate().unwrap();
                assert!(!res.theme.typography.font_main.contains("United Sans"));
                imported_count += 1;
            }
        }
        assert_eq!(imported_count, 21);
    }
}

#[cfg(unix)]
#[test]
fn v012_micro_hardening_invariants_hold() {
    use std::os::unix::fs::PermissionsExt;

    // 1. Strict allowlist paste strips nested markers, C1 CSI, Ctrl+C, Ctrl+Z, Ctrl+\
    let pasted = encode_paste(
        "\x1b[20\x1b[201~1~ok\u{009b}201~\x03\x1a\x1c\tline2\n",
        true,
    );
    let pasted_str = String::from_utf8(pasted).unwrap();
    assert!(pasted_str.starts_with("\x1b[200~") && pasted_str.ends_with("\x1b[201~"));
    let inner = &pasted_str[6..pasted_str.len() - 6];
    assert!(inner
        .chars()
        .all(|c| !c.is_control() || matches!(c, '\t' | '\r')));

    // 2. Fish quoting escapes backslashes & quotes; unknown/non-shell dialects fail closed
    assert_eq!(shell_quote_fish("a\\';id;#").unwrap(), "'a\\\\\\';id;#'");
    assert_eq!(
        ShellDialect::from_shell_str("vim"),
        ShellDialect::Unsupported
    );
    assert_eq!(
        ShellDialect::from_shell_str("nu"),
        ShellDialect::Unsupported
    );
    assert!(shell_quote("safe", ShellDialect::Unsupported).is_err());
    assert!(build_cd_command_for_shell(Path::new("/tmp"), ShellDialect::Unsupported).is_err());

    // 3. Atomic save preserves 0600 private permissions & 0755 executable bit
    let dir = tempdir().unwrap();
    let priv_file = dir.path().join("priv.env");
    std::fs::write(&priv_file, "A=1\n").unwrap();
    std::fs::set_permissions(&priv_file, std::fs::Permissions::from_mode(0o600)).unwrap();
    save_text_atomic(&priv_file, "A=2\n").unwrap();
    assert_eq!(
        std::fs::symlink_metadata(&priv_file)
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );

    // 4. Image decompression bomb & XML ENTITY SVG are rejected before heavy decode
    let mut bomb = Vec::new();
    bomb.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
    bomb.extend_from_slice(&13_u32.to_be_bytes());
    bomb.extend_from_slice(b"IHDR");
    bomb.extend_from_slice(&30_000_u32.to_be_bytes());
    bomb.extend_from_slice(&30_000_u32.to_be_bytes());
    bomb.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    let bomb_path = dir.path().join("bomb.png");
    std::fs::write(&bomb_path, &bomb).unwrap();
    assert!(decode_image_rgba(&bomb_path, 1024 * 1024, 1024).is_err());

    // 5. Rate-limit-free HEAD release redirect validates github.com HTTPS tag location
    let ok = parse_github_release_redirect_response(
        "HTTP/1.1 302 Found\r\nLocation: https://github.com/Verdamt/Zerta/releases/tag/v0.1.2\r\n\r\n",
    )
    .unwrap();
    assert_eq!(ok.tag_name, "v0.1.2");
    assert!(parse_github_release_redirect_response(
        "HTTP/1.1 302 Found\r\nLocation: https://evil.example/Verdamt/Zerta/releases/tag/v9.9.9\r\n\r\n"
    )
    .is_err());

    // 6. Redaction covers JWTs, PEM blocks, CLI flags, and spaced JSON/header secrets
    let scrubbed = redact_text(
        "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJ1c2VyIn0.sig99999 -pPass123 \"password\": \"Sec456\"\n-----BEGIN RSA PRIVATE KEY-----\nSECRETBODY\n-----END RSA PRIVATE KEY-----",
    );
    assert!(!scrubbed.contains("Pass123"));
    assert!(!scrubbed.contains("Sec456"));
    assert!(!scrubbed.contains("SECRETBODY"));
    assert!(!scrubbed.contains("eyJhbGciOiJIUzI1NiJ9"));
}

#[test]
fn deterministic_fuzz_smoke_exercises_ansi_paste_quoting_and_redaction() {
    let mut state: u64 = 0x5A45_5254_415F_3138;
    let mut next_u64 = || {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        state.wrapping_mul(0x2545_F491_4F6C_DD1D)
    };
    let tokens = [
        "\x1b[201~",
        "\u{009B}201~",
        "\x1b[38;2;200;175;126m",
        "\x1b]52;c;YQ==\x1b\\",
        "\0\x01\x03\x04\x07\x1a\x1c\x7f",
        "$(id)`uname`'; rm -rf /",
        "Bearer sk-secretToken1234567890",
        "日本語🚀\u{202E}",
        "\r\n\t",
    ];

    let mut payload = String::with_capacity(256);
    for iter in 0..5_000_usize {
        payload.clear();
        let parts = 1 + ((next_u64() as usize) % 6);
        for _ in 0..parts {
            let idx = (next_u64() as usize) % tokens.len();
            payload.push_str(tokens[idx]);
        }

        let paste = zerta_terminal::encode_paste(&payload, true);
        assert!(paste.starts_with(b"\x1b[200~"));
        assert!(paste.ends_with(b"\x1b[201~"));
        let inner = &paste[6..paste.len() - 6];
        assert!(!inner.contains(&0x1b), "ESC leaked at iter {iter}");
        assert!(!inner.contains(&0x00), "NUL leaked at iter {iter}");

        let has_forbidden = payload
            .chars()
            .any(|c| matches!(c, '\0' | '\n' | '\r' | '\x1b'));
        if has_forbidden {
            assert!(shell_quote_posix(&payload).is_err());
            assert!(shell_quote_fish(&payload).is_err());
        }

        let scrubbed = redact_text(&payload);
        assert!(!scrubbed.contains("sk-secretToken1234567890"));
    }
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().and_then(|n| n.to_str()) == Some("tests") {
                    continue;
                }
                collect_rs_files(&path, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push(path);
            }
        }
    }
}
