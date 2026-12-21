# ZERTA

**ZERTA** is an independent, Rust-native, security-hardened sci-fi desktop terminal emulator, system monitor, network monitor, filesystem browser, and virtual keyboard recreating the classic eDEX-UI experience without Electron, Node.js, or WebViews.

## Project Status

- **Phase 1 (Acquisition)**: Completed
- **Phase 2 (Reverse Engineering & Audit)**: Completed
- **Phase 3 (Architecture, Workspace Scaffolding & Core Crates)**: Completed
- **Phase 4 (Visual Foundation)**: Completed (`eframe`/`egui`/`wgpu` native window verified live on Wayland + Intel Haswell GL fallback, bundled SIL OFL-1.1 Saira/Fira fonts, 21 themes + 6 layout presets, augmented-ui chrome, slanted 5-tab bar, draggable multi-modals; `fmt`, strict `clippy`, 54 tests, `cargo audit`, and `cargo deny` passing)

See [`docs/`](docs/) for the full technical analysis, feature inventory, UI specification, Rust architecture, security audit, dependency analysis, implementation roadmap, and testing strategy.

## Workspace Architecture

| Crate | Package | Purpose |
|---|---|---|
| `crates/app` | `zerta-app` (`bin: zerta`) | Binary entrypoint, CLI, single-instance lock, runtime wiring, optional audio feature |
| `crates/core` | `zerta-core` | Shared domain types, ANSI color filter math, `RingSeries`, SQLite `StateDb`, `AudioBackend` trait |
| `crates/security` | `zerta-security` | POSIX shell quoting, shell/file/symlink/size guards, strict offline-first `PrivacyPolicy`, log redaction |
| `crates/configuration` | `zerta-configuration` | Typed TOML config/shortcuts/themes, 21 built-in themes, legacy eDEX-UI JSON importer, atomic persistence |
| `crates/ui` | `zerta-ui` | Responsive `egui`/`wgpu` HUD, SIL OFL-1.1 font loader, augmented-ui chrome, slanted tabs, draggable modals *(Phase 4 complete; WGSL 3D globe in Phase 6)* |
| `crates/terminal` | `zerta-terminal` | In-process `portable-pty` + `alacritty_terminal`, 5 tabs, direct `/proc` CWD & process tracking *(Phase 5)* |
| `crates/system_monitor` | `zerta-system-monitor` | Unified CPU, RAM, swap, hardware, battery, GPU, and process telemetry *(Phase 6)* |
| `crates/network_monitor` | `zerta-network-monitor` | Interface stats, RX/TX graphs, opt-in ping/IP, local GeoIP, `/proc/net` peer scanner *(Phase 6)* |
| `crates/filesystem` | `zerta-filesystem` | CWD-synced dir viewer, watcher, icon matcher, safe viewers/editors *(Phase 7)* |
| `crates/keyboard` | `zerta-keyboard` | 19 layouts, 13 dead-key composer, physical/virtual sync, Password Mode *(Phase 7)* |

## Typography & Licensing

- **Default UI Font**: **Saira** (`Saira Medium` / `Saira Light`, SIL OFL-1.1).
- **Terminal Fonts**: **Fira Mono** and **Fira Code** (SIL OFL-1.1).
- **Custom Fonts**: Place `.ttf` or `.otf` files in `~/.config/zerta/fonts/`.
- Proprietary `United Sans` fonts from the reference repository are **never** redistributed.

## Optional Features & Host Dependencies

- **Audio (`--features audio`)**: Disabled by default during initial development. On Linux, native audio builds will require the optional system package `libasound2-dev` (ALSA development headers) when native playback (`rodio`/`cpal`) is activated in Phase 7.
- **Video (`--features video`)**: Optional GStreamer/FFmpeg integration (never mandatory). Default builds display a video file preview with a safe external media player launcher.

## Privacy-First Defaults

ZERTA operates strictly offline by default:
- `allow_ping_probe = false`
- `allow_external_ip_lookup = false`
- `allow_update_check = false`
- Zero automatic GeoIP database downloads (loads only user-provided local `.mmdb` databases).

## Running ZERTA (Phase 4 Visual Foundation)

```bash
# Validate configuration, themes, shortcuts, and SQLite state headlessly
cargo run --bin zerta -- --check-config

# Print network privacy & outbound activity transparency report
cargo run --bin zerta -- --print-privacy-report

# Launch in windowed mode (automatic Vulkan -> OpenGL fallback)
cargo run --bin zerta -- --windowed

# Optional overrides: --theme blade --renderer opengl --nointro --nocursor
```

**Phase 4 Interactive Hotkeys**:
- `Ctrl+Shift+T`: Open Theme & Layout Matrix modal (live hot-switch all 21 themes & 6 presets)
- `Ctrl+Shift+S`: Open Network Privacy & Activity Inspector modal
- `Ctrl+1..5`, `Ctrl+Tab`, `Ctrl+Shift+Tab`: Switch between the 5 slanted terminal tabs
- `F11`: Toggle fullscreen (when windowed mode is enabled)

## Development Commands

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo audit
cargo deny check
```

## License

Licensed under the **GNU General Public License v3.0 (GPL-3.0)**. See [`LICENSE`](LICENSE) and [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
