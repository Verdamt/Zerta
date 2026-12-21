# Changelog

All notable changes to **ZERTA** will be documented in this file.

## [0.1.0-dev] - Unreleased

### Added (Phase 5 — Terminal Engine)
- In-process multi-tab PTY engine (`crates/terminal/src/session.rs`) built on `portable-pty 0.9.0` + `alacritty_terminal 0.26.0` + `parking_lot 0.12.5` with zero localhost WebSocket servers (verified zero listening TCP sockets via `/proc/net/tcp*`).
- 5 concurrent slanted tabs (`MAIN SHELL` / `MAIN - <proc>` + 4 spawnable `EMPTY` → `#N - <proc>` slots): clicking `EMPTY` or pressing `Ctrl+1..5` spawns a new shell in the active tab's live CWD; middle-clicking tabs 2–5 or exiting a secondary shell resets the slot to `EMPTY`; exiting Tab 0 closes ZERTA cleanly.
- Direct Linux `/proc/<pid>/cwd` and `tcgetpgrp` / `/proc/<pid>/stat` (`tpgid`) foreground process tracker (`crates/terminal/src/proc_tracker.rs`) with zero `ps`/`lsof` subprocesses, graceful detached fallback, and live CWD sync into the Filesystem panel header.
- Native hybrid ASCII-run + exact-column non-ASCII terminal cell renderer (`crates/ui/src/terminal_view.rs`) supporting bold, italic, dim, underline/double-underline/undercurl, strikeout, inverse, 16-color `colorFilter` ANSI palette, xterm-256, 24-bit truecolor, blinking `block`/`underline`/`bar` cursors, 1,500-line scrollback with visual scroll badge, mouse selection (Simple/Semantic/Lines/Block), SGR 1006 + X10 mouse reporting (`nvim`/`htop`/`ranger`), and live cell-metric PTY refit (`TIOCSWINSZ`).
- Terminal-safe clipboard & input routing (`clipboard_shortcuts = false` so `Ctrl+C`/`X`/`V` pass directly to the PTY, `Ctrl+Shift+C` copies & clears selection, `Ctrl+Shift+V` / `Shift+Insert` pastes with bracketed-paste escape-injection sanitization, OSC 52 copy-only support).
- 15 new unit & live PTY integration tests across `zerta-terminal`, `zerta-ui`, and `crates/app/tests/phase5_terminal_integration.rs` (69 total workspace tests).

### Added (Phase 4 — Visual Foundation)
- Native desktop GUI window via `eframe 0.38.1`, `egui 0.38.1`, `egui-wgpu 0.38.1`, and `wgpu 30.0.2` with automatic Vulkan → OpenGL (`PRIMARY | GL`) backend fallback verified live on Wayland + Intel Haswell (`Mesa Intel(R) HD Graphics 4400 (HSW GT2) [Gl]`).
- Bundled SIL OFL-1.1 typography in `assets/fonts/` (`Saira-Medium.ttf`, `Saira-Light.ttf`, `FiraMono-Regular.ttf`, `FiraCode-Regular.ttf`, `SAIRA_OFL.txt`) plus validated custom font discovery in `~/.config/zerta/fonts/` (SFNT magic check + 16 MiB size cap).
- Responsive `LayoutGeometry` solver (`crates/ui/src/layout.rs`) supporting all 6 declarative layout presets (`Standard`, `NoType`, `Disrupted`, `FullType`, `TypeLeft`, `Focus`), 4 aspect-ratio classes (`16:9`, `16:10`, `21:9`, `4:3`/`5:4`), and smooth 16:9 `keep_geometry` clamping.
- GPU theme resolution (`ResolvedVisualTheme`) covering all 21 built-in themes with live zero-restart hot-switching and light-surface detection (`interstellar`).
- Authentic vector HUD chrome (`crates/ui/src/chrome.rs`): `2.04vh` dot-grid / solid background, collision-safe clipped section headers with downward ticks, module dividers with upward ticks, dashed hairlines, exact triangulated concave/convex chamfered `augmented-ui` polygon frames (`ClipTrBl`, `ErrorModal`, `WarningModal`), and chamfer-aligned `35°`-slanted 5-tab bar.
- Draggable z-ordered `ModalManager` (`crates/ui/src/modals.rs`) with stable cascade positions on focus, scrollable responsive bodies, 100ms close-blink animation, live Theme & Layout Switcher modal (`Ctrl+Shift+T`), and Network Privacy & Activity Inspector modal (`Ctrl+Shift+S`).
- Complete Phase 4 HUD layout foundation (`crates/ui/src/hud.rs`): clipped panels, live 12h/24h digital Clock + Date, Sysinfo/Hardware/CPU/440-dot RAM matrix + Swap/Top Processes frames, chamfered `MAIN SHELL` with 16-color ANSI palette swatches, Network Status/World View/mirrored Traffic frames, Filesystem tile grid + mount bar frame, and 5-row US QWERTY keyboard skeleton with vector arrow keys and live physical key highlighting.
- Zero-dependency RAII `SingleInstanceLock` (`std::fs::File::try_lock()`), SQLite `WindowState` persistence (with non-clobbering `--windowed` override and non-spamming 16:9 `WindowGeometryTracker`), `--renderer <auto|vulkan|opengl>` CLI override, and 11 `zerta-ui` + 3 `zerta-app` unit tests (54 total workspace tests).

### Added (Phase 1–3)
- Independent ZERTA Git repository and complete Phase 2 reverse-engineering & architecture documentation (`docs/`).
- Modular 10-crate Cargo workspace (`app`, `core`, `ui`, `terminal`, `system_monitor`, `network_monitor`, `filesystem`, `keyboard`, `configuration`, `security`) with `#![forbid(unsafe_code)]`.
- `LICENSE` (GPL-3.0), `THIRD_PARTY_NOTICES.md`, `deny.toml`, and `rustfmt.toml`.
- `zerta-core`: theme/color model, pure-Rust ANSI color filter pipeline (exact parity with eDEX-UI's 12 color ops), `LayoutPreset`, `RingSeries`, SQLite `StateDb` (`rusqlite` bundled), `AudioBackend` / `NullAudioBackend` architecture behind optional `audio` feature, and shared events/errors.
- `zerta-security`: strict POSIX shell quoting (`shell_quote_posix`, `build_cd_command`), shell binary validation, file/symlink/FIFO/size/binary open guards, offline-first `PrivacyPolicy` with explicit network activity reporting, external URL validation, and structured secret redaction.
- `zerta-configuration`: typed TOML `AppConfig`, `ShortcutsConfig` (14 default shortcuts), 21 built-in ZERTA themes (`assets/themes/*.toml`) using SIL OFL-1.1 Saira + Fira Mono/Code, safe legacy eDEX-UI `.json` theme importer, XDG path resolution (`~/.config/zerta/fonts/`), and atomic configuration writes.
- Comprehensive unit and integration test suites across `zerta-core`, `zerta-security`, and `zerta-configuration`.
