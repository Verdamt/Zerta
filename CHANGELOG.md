# Changelog

All notable changes to **ZERTA** will be documented in this file.

## [0.1.0-dev] - Unreleased

### Added (Phase 1–3)
- Independent ZERTA Git repository and complete Phase 2 reverse-engineering & architecture documentation (`docs/`).
- Modular 10-crate Cargo workspace (`app`, `core`, `ui`, `terminal`, `system_monitor`, `network_monitor`, `filesystem`, `keyboard`, `configuration`, `security`) with `#![forbid(unsafe_code)]`.
- `LICENSE` (GPL-3.0), `THIRD_PARTY_NOTICES.md`, `deny.toml`, and `rustfmt.toml`.
- `zerta-core`: theme/color model, pure-Rust ANSI color filter pipeline (exact parity with eDEX-UI's 12 color ops), `LayoutPreset`, `RingSeries`, SQLite `StateDb` (`rusqlite` bundled), `AudioBackend` / `NullAudioBackend` architecture behind optional `audio` feature, and shared events/errors.
- `zerta-security`: strict POSIX shell quoting (`shell_quote_posix`, `build_cd_command`), shell binary validation, file/symlink/FIFO/size/binary open guards, offline-first `PrivacyPolicy` with explicit network activity reporting, external URL validation, and structured secret redaction.
- `zerta-configuration`: typed TOML `AppConfig`, `ShortcutsConfig` (14 default shortcuts), 21 built-in ZERTA themes (`assets/themes/*.toml`) using SIL OFL-1.1 Saira + Fira Mono/Code, safe legacy eDEX-UI `.json` theme importer, XDG path resolution (`~/.config/zerta/fonts/`), and atomic configuration writes.
- Comprehensive unit and integration test suites across `zerta-core`, `zerta-security`, and `zerta-configuration`.
