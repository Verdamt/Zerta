# Security Policy — ZERTA

## Supported Versions

| Version | Supported |
|---|---|
| `0.1.x` | Yes |

## Security Architecture Summary

ZERTA is engineered as a defense-in-depth native Rust desktop application. Key guarantees verified by our automated security suite (`crates/app/tests/phase8_security_audit.rs`) and full audit ([`docs/SECURITY_ANALYSIS.md`](docs/SECURITY_ANALYSIS.md)):

- **Memory Safety:** `#![forbid(unsafe_code)]` enforced across all 10 workspace crates (`0` `unsafe` blocks).
- **Zero Listening Network Sockets:** In-process `portable-pty` + `alacritty_terminal` architecture opens zero TCP or UDP listeners.
- **No HTML/JS/CSS Injection Surface:** Native `egui`/`wgpu` rendering eliminates Electron `nodeIntegration` and DOM XSS by construction.
- **Strict Shell, Paste & Filesystem Boundaries:** Strict allowlist paste sanitization, POSIX + `fish` quoting (`shell_quote_posix`, `shell_quote_fish`, `cd -- '...'`, fail-closed unsupported shells & non-shell PTY guard), control-character rejection, symlink-loop/FIFO/oversized/binary & image/SVG/PDF decompression-bomb guards, permission-preserving atomic saves, executable/`.desktop` external-opener blocking, and active best-effort secret redaction in logs and error modals.
- **Offline-First Privacy Defaults:** Zero unsolicited outbound requests (`allow_ping_probe = false`, `allow_external_ip_lookup = false`, `allow_update_check = false`, local-only `.mmdb` GeoIP).
- **Supply Chain Auditing:** Reproducible `Cargo.lock` checked via `cargo audit` and `cargo deny` (`deny.toml`).

## Reporting a Vulnerability

Please **do not** open public GitHub issues for sensitive security vulnerabilities.

Instead, report security issues privately via:
- **GitHub Security Advisories:** `https://github.com/Verdamt/Zerta/security/advisories/new`
- **Maintainer Contact:** `verdamt@gmail.com`

Include reproduction steps, affected version (`zerta --version`), OS/display server details, and impact assessment. Confirmed issues will be acknowledged promptly and patched with regression tests in `crates/app/tests/phase8_security_audit.rs`.
