# Contributing to ZERTA

Thank you for your interest in contributing to **ZERTA**!

## SemVer & Contribution Scope

- **`0.1.x` (Current Consolidation Line):** Bug fixes, security audit hardening, Wayland/X11/HiDPI rendering polish, tests, packaging, and documentation.
- **`0.2.x+` (Next Feature Line):** Local `0600` Unix-socket AI agent hook gates, human-vs-agent attribution & policy engine, Split Panes, workspace CWD/tab restore, and provenance views.

Before opening a large feature PR, please open a feature request issue first so scope aligns with the active release line.

## Good First Issues & `help wanted`

Look for issues tagged **`good first issue`** or **`help wanted`** on GitHub. High-value starter areas include:
- Unit and migration tests in `crates/configuration`, `crates/security`, and `crates/system_monitor`
- Packaging validation across Linux distributions (`packaging/`, `packaging/aur/`)
- Documentation, troubleshooting notes, and website bilingual (`EN` / `ID`) polish in `docs/` and `website/`
- UI/UX refinements and WCAG contrast / HiDPI verification in `crates/ui`

## Development Prerequisites

- **Rust toolchain:** `>= 1.95` (with `rustfmt` and `clippy`)
- **Linux system packages:** standard C linker toolchain; optional `libasound2-dev` + `pkg-config` for native ALSA audio SFX (`--features audio`); `fish` + `desktop-file-utils` for full test & packaging validation
- **Optional audit tools:** `cargo-audit` and `cargo-deny`

## Workspace Layout

ZERTA is organized as a **9-crate** Rust workspace under `crates/`:
- `app` (`zerta-app`, binary `zerta`) — entrypoint, CLI, panic hook, GPU pre-probe, integration tests (`foundation_integration`, `terminal_lifecycle`, `monitoring_integration`, `filesystem_integration`, `security_policy`)
- `core`, `security`, `configuration`, `ui`, `terminal`, `system_monitor`, `network_monitor`, `filesystem`

## Mandatory Quality & Security Rules

1. **Zero `unsafe` code:** Every workspace crate enforces `#![forbid(unsafe_code)]`.
2. **Strict offline-first defaults:** Never introduce unsolicited outbound network calls, auto-downloaded binaries/databases, or listening network ports (TCP/UDP).
3. **Strict lints:** Avoid `unwrap()`, `expect()`, `panic!()`, `dbg!()`, and `todo!()` in production code (enforced via `[workspace.lints.clippy]`).
4. **Best-effort secret redaction:** Pass diagnostic errors surfaced to stderr or GUI notices through `zerta_security::redact_text()`.
5. **Licensing hygiene:** Do not commit proprietary fonts, non-GPL-3.0-compatible crates, or unattributed third-party assets. Update `THIRD_PARTY_NOTICES.md` when adding assets.
6. **Commit discipline:** Keep commits focused and isolated per change (`fix(...)`, `feat(...)`, `perf(...)`, `refactor(...)`, `test(...)`, `docs(...)`).

## Verification Checklist Before Opening a PR

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# If libasound2-dev is installed:
cargo clippy -p zerta-core --features audio --all-targets -- -D warnings
cargo test -p zerta-core --features audio

# Packaging & metadata validation:
bash -n packaging/*.sh scripts/*.sh packaging/aur/*/PKGBUILD
desktop-file-validate packaging/zerta.desktop

# Supply-chain checks:
cargo audit
cargo deny check
```

## Low-RAM Build Tip (4 GiB RAM / HDD Workstations)

Create a local `.cargo/config.toml` (excluded via `.git/info/exclude`) with `jobs = 1`, `rustflags = ["-C", "link-arg=-Wl,--threads=1"]`, and `[profile.dev.package."*"] debug = 0` to keep peak compile memory low and shrink `target/`.
