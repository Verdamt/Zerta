# Security Policy — ZERTA

## Supported Versions

| Version | Supported |
|---|---|
| `0.1.x` | Yes |

## Security Architecture & Honest Threat Model

ZERTA is engineered as a defense-in-depth, Linux-first native Rust desktop terminal. Key guarantees verified continuously by our adversarial security suite ([`crates/app/tests/security_policy.rs`](crates/app/tests/security_policy.rs)), deterministic fuzz harness ([`crates/app/examples/ansi_fuzz.rs`](crates/app/examples/ansi_fuzz.rs)), and full audit ([`docs/SECURITY_ANALYSIS.md`](docs/SECURITY_ANALYSIS.md)):

- **Memory Safety:** `#![forbid(unsafe_code)]` enforced across all **9 workspace crates** (`0` `unsafe` blocks in ZERTA code).
- **Zero Listening Network Ports:** In-process `portable-pty` + `alacritty_terminal` architecture opens **0 listening TCP or UDP network ports** (desktop/local IPC sockets such as Wayland/X11/audio remain standard OS client sockets).
- **No HTML/JS/CSS Injection Surface:** Native `egui`/`wgpu` rendering eliminates Electron `nodeIntegration` and DOM XSS by construction.
- **Strict Shell, Paste & Filesystem Boundaries:**
  - Strict character-allowlist bracketed-paste sanitization (strips nested end markers, `ESC`, C1 CSI, `NUL`, and disallowed C0/C1 controls).
  - POSIX + `fish` shell quoting (`shell_quote_posix`, `shell_quote_fish`, `cd -- '...'`), fail-closed unsupported shells, non-shell PTY foreground guard, and fail-closed pending-input folder-click guard.
  - TOCTOU-bounded file readers (`read_validated_bytes` with `File::metadata` + `Read::take`), symlink-loop/FIFO/oversized/binary guards, image/SVG/PDF decompression-bomb caps, directory entry caps (`10,000`), permission-preserving atomic saves with parent-dir `fsync`, executable/`.desktop` external-opener blocking, and safe process-group PTY teardown.
- **Best-Effort Secret Redaction:** `zerta_security::redact_text()` scrubs common tokens (`Bearer`, `Basic`, JWT, PEM private key blocks, `ghp_`, `github_pat_`, `sk-`, `AKIA`, `xoxb-`, CLI secret flags, and `KEY=VALUE` patterns) before writing to stderr logs, panic reports, or GUI diagnostic notices. Redaction is explicitly **best-effort** and cannot guarantee detection of arbitrary opaque secrets (such as raw base64/hex blobs or custom formats).
- **Offline-First Privacy Defaults:** Zero unsolicited outbound network requests (`allow_ping_probe = false`, `allow_external_ip_lookup = false`, `allow_update_check = false`, local-only `.mmdb` GeoIP).
- **Supply Chain & Fuzzing:** Reproducible `Cargo.lock` audited via `cargo audit` and `cargo deny` (`deny.toml`), SHA-pinned GitHub Actions, and a `1,000,000`-iteration CI fuzz workflow (`.github/workflows/fuzz.yml`).

### Honest Boundaries (What ZERTA Is Not in `0.1.x`–`0.2.x`)
- `#![forbid(unsafe_code)]` does not by itself eliminate OOM aborts or algorithmic DoS in third-party pure-Rust decoders; ZERTA mitigates these via explicit pre-decode size/dimension/page/entry caps.
- Upcoming `0.2.x` AI agent guardrails are designed as an **observability & human-in-the-loop safety net** for agents launched inside ZERTA — **not** a kernel sandbox against malicious/adversarial agents (opt-in kernel enforcement is deferred to `0.4.0`).

## Reporting a Vulnerability

Please **do not** open public GitHub issues for sensitive security vulnerabilities.

Instead, report security issues privately via:
- **GitHub Security Advisories:** `https://github.com/Verdamt/Zerta/security/advisories/new`
- **Maintainer Contact:** `verdamt@gmail.com`

Include reproduction steps, affected version (`zerta --version`), OS/display server details, and impact assessment. Confirmed issues will be acknowledged promptly and patched with regression tests in `crates/app/tests/security_policy.rs`.
