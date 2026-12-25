# Contributing to ZERTA

Thank you for your interest in contributing to **ZERTA**!

## Development Prerequisites

- **Rust toolchain:** `>= 1.95` (with `rustfmt` and `clippy`)
- **Linux system packages:** standard C linker toolchain; optional `libasound2-dev` + `pkg-config` for native ALSA audio SFX (`--features audio`)
- **Optional audit tools:** `cargo-audit` and `cargo-deny`

## Workspace Layout

ZERTA is organized as a 9-crate Rust workspace under `crates/`:
- `app` (`zerta-app`, binary `zerta`)
- `core`, `security`, `configuration`, `ui`, `terminal`, `system_monitor`, `network_monitor`, `filesystem`

## Mandatory Quality & Security Rules

1. **Zero `unsafe` code:** Every workspace crate enforces `#![forbid(unsafe_code)]`.
2. **Strict offline-first defaults:** Never introduce unsolicited outbound network calls, auto-downloaded binaries/databases, or listening network ports (TCP/UDP).
3. **Strict lints:** Avoid `unwrap()`, `expect()`, `panic!()`, `dbg!()`, and `todo!()` in production code (enforced via `[workspace.lints.clippy]`).
4. **Licensing hygiene:** Do not commit proprietary fonts, non-GPL-3.0-compatible crates, or unattributed third-party assets. Update `THIRD_PARTY_NOTICES.md` when adding assets.

## Verification Checklist Before Opening a PR

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# If libasound2-dev is installed:
cargo clippy -p zerta-core --features audio --all-targets -- -D warnings
cargo test -p zerta-core --features audio

# Supply-chain checks:
cargo audit
cargo deny check
```

## Low-RAM Build Tip (4 GiB RAM / HDD Workstations)

Create a local `.cargo/config.toml` (excluded via `.git/info/exclude`) with `jobs = 1`, `rustflags = ["-C", "link-arg=-Wl,--threads=1"]`, and `[profile.dev.package."*"] debug = 0` to keep peak compile memory low and shrink `target/`.
