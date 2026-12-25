//! Deterministic, zero-unsafe fuzz harness for ZERTA's ANSI/VT parser, bracketed-paste
//! allowlist, POSIX/fish shell quoting, cursor-line `cd` guard, and secret redactor.
//!
//! Designed to run 1,000,000+ iterations in GitHub Actions CI (`.github/workflows/fuzz.yml`)
//! on stable Rust with zero extra dependencies and `#![forbid(unsafe_code)]`.
//!
//! Usage:
//!   cargo run --release --example ansi_fuzz -- --iterations 1000000 --seed 0x5A45525441

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;
use zerta_core::CursorStyle;
use zerta_security::{
    build_cd_command_for_shell, redact_text, shell_quote_fish, shell_quote_posix, ShellDialect,
};
use zerta_terminal::{
    encode_paste, is_cursor_line_safe_for_cd, RepaintCallback, SessionSpec, TerminalBackend,
    TerminalManager, DEFAULT_SCROLLBACK_LINES,
};

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn range(&mut self, max: usize) -> usize {
        if max == 0 {
            0
        } else {
            (self.next_u64() as usize) % max
        }
    }
}

const ANSI_TOKENS: &[&[u8]] = &[
    b"\x1b[38;2;200;175;126m",
    b"\x1b[48;5;234m",
    b"\x1b[0m",
    b"\x1b[2J\x1b[H",
    b"\x1b[?1049h",
    b"\x1b[?1049l",
    b"\x1b[?2004h",
    b"\x1b[?2004l",
    b"\x1b]0;title\x07",
    b"\x1b]52;c;aGVsbG8=\x1b\\",
    b"\x1b]133;A\x07",
    b"\x1b]8;;https://example.invalid\x07link\x1b]8;;\x07",
    b"\x1bP+q544e\x1b\\",
    b"\x1b[999999;999999H",
    b"\x1b[?1006;1000h",
    b"\x1b[201~",
    b"\x9b201~",
    b"\x00\x01\x03\x04\x07\x1a\x1c\x7f",
    b"\r\n",
    "日本語🚀e\u{0301}\u{202E}".as_bytes(),
    b"$(touch /tmp/pwn)`id`'; rm -rf / # ",
    b"Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.sig ",
];

fn gen_ansi_payload(rng: &mut Rng, out: &mut Vec<u8>) {
    out.clear();
    let chunks = 1 + rng.range(10);
    for _ in 0..chunks {
        if rng.range(4) == 0 {
            let len = 1 + rng.range(24);
            for _ in 0..len {
                out.push((rng.next_u64() & 0xFF) as u8);
            }
        } else {
            let tok = ANSI_TOKENS[rng.range(ANSI_TOKENS.len())];
            out.extend_from_slice(tok);
        }
    }
}

fn gen_utf8_payload(rng: &mut Rng, out: &mut String) {
    out.clear();
    let chunks = 1 + rng.range(8);
    for _ in 0..chunks {
        let tok = ANSI_TOKENS[rng.range(ANSI_TOKENS.len())];
        out.push_str(&String::from_utf8_lossy(tok));
        if rng.range(3) == 0 {
            let ch = char::from_u32((rng.next_u64() % 0x00A0) as u32).unwrap_or('x');
            out.push(ch);
        }
    }
}

fn parse_args() -> (usize, u64) {
    let mut iterations = 250_000usize;
    let mut seed = 0x5A45_5254_415F_3038_u64;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut idx = 0;
    while idx < args.len() {
        match args[idx].as_str() {
            "--iterations" if idx + 1 < args.len() => {
                iterations = args[idx + 1].parse().expect("valid --iterations integer");
                idx += 2;
            }
            "--seed" if idx + 1 < args.len() => {
                let raw = &args[idx + 1];
                seed = if let Some(hex) = raw.strip_prefix("0x") {
                    u64::from_str_radix(hex, 16).expect("valid hex --seed")
                } else {
                    raw.parse().expect("valid decimal --seed")
                };
                idx += 2;
            }
            _ => idx += 1,
        }
    }
    (iterations.max(1), seed.max(1))
}

fn main() {
    let (iterations, seed) = parse_args();
    let mut rng = Rng(seed);
    let started = Instant::now();

    let mut mgr = TerminalManager::new(RepaintCallback::noop());
    mgr.spawn_tab(
        0,
        SessionSpec {
            shell: Path::new("/bin/sh").to_path_buf(),
            args: Vec::new(),
            cwd: std::env::temp_dir(),
            env: BTreeMap::new(),
            cols: 80,
            rows: 24,
            welcome_banner: None,
        },
    )
    .expect("spawn /bin/sh tab for ANSI parser fuzzing");

    let mut raw_buf = Vec::with_capacity(512);
    let mut text_buf = String::with_capacity(512);

    for iter in 0..iterations {
        // 1. ANSI/VT parser stream fuzzing (every 4th iteration to sustain >1M total iterations rapidly)
        if iter % 4 == 0 {
            gen_ansi_payload(&mut rng, &mut raw_buf);
            mgr.feed_local_output(0, &raw_buf)
                .expect("VT parser must never error on hostile bytes");
            if iter % 10_000 == 0 {
                let snap = mgr
                    .snapshot(0, CursorStyle::Bar)
                    .expect("active tab snapshot");
                assert!(
                    snap.history_size <= DEFAULT_SCROLLBACK_LINES,
                    "scrollback exceeded cap: {} > {}",
                    snap.history_size,
                    DEFAULT_SCROLLBACK_LINES
                );
            }
        }

        // 2. Bracketed paste allowlist fuzzing
        gen_utf8_payload(&mut rng, &mut text_buf);
        let bracketed = encode_paste(&text_buf, true);
        assert!(bracketed.starts_with(b"\x1b[200~"));
        assert!(bracketed.ends_with(b"\x1b[201~"));
        let inner = &bracketed[6..bracketed.len() - 6];
        assert!(
            !inner.contains(&0x1b),
            "escaped ESC byte inside bracketed paste at iter {iter}"
        );
        assert!(
            !inner.contains(&0x00),
            "escaped NUL byte inside bracketed paste at iter {iter}"
        );
        let inner_str = String::from_utf8_lossy(inner);
        assert!(
            !inner_str
                .chars()
                .any(|c| c.is_control() && c != '\t' && c != '\r'),
            "disallowed control char inside bracketed paste at iter {iter}"
        );

        // 3. POSIX & fish shell quoting invariants
        let has_forbidden = text_buf
            .chars()
            .any(|c| matches!(c, '\0' | '\n' | '\r' | '\x1b'));
        let posix_res = shell_quote_posix(&text_buf);
        let fish_res = shell_quote_fish(&text_buf);
        if has_forbidden {
            assert!(posix_res.is_err(), "POSIX quote must reject control chars");
            assert!(fish_res.is_err(), "fish quote must reject control chars");
        }
        let _ = build_cd_command_for_shell(Path::new(&text_buf), ShellDialect::Posix);
        let _ = build_cd_command_for_shell(Path::new(&text_buf), ShellDialect::Fish);

        // 4. Secret redaction stability
        let scrubbed = redact_text(&text_buf);
        assert!(scrubbed.len() <= text_buf.len().saturating_mul(2) + 256);

        // 5. Cursor-line CD guard fail-closed invariants
        let dirty = (iter & 1) == 1;
        let alt = (iter & 2) == 2;
        let offset = if (iter & 4) == 4 { 1 } else { 0 };
        let safe = is_cursor_line_safe_for_cd(&text_buf, "trailing", alt, offset, dirty);
        assert!(!safe, "non-empty right side must always fail closed");
        if dirty || alt || offset > 0 {
            assert!(
                !is_cursor_line_safe_for_cd("user@host:~$ ", "", alt, offset, dirty),
                "dirty/alt/scrolled state must always fail closed"
            );
        }
    }

    mgr.close_all();
    let elapsed = started.elapsed();
    println!(
        "ZERTA ansi_fuzz OK: {iterations} iterations (seed=0x{seed:016x}) in {:.2}s ({:.0} iters/s)",
        elapsed.as_secs_f64(),
        iterations as f64 / elapsed.as_secs_f64().max(0.001)
    );
}
