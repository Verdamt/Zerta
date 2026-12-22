# ZERTA

**ZERTA** is an independent, Rust-native, security-hardened sci-fi desktop terminal emulator, system monitor, network monitor, filesystem browser, and virtual keyboard recreating the classic eDEX-UI experience without Electron, Node.js, or WebViews.

## Project Status

- **Phase 1 (Acquisition)**: Completed
- **Phase 2 (Reverse Engineering & Audit)**: Completed
- **Phase 3 (Architecture, Workspace Scaffolding & Core Crates)**: Completed
- **Phase 4 (Visual Foundation)**: Completed
- **Phase 5 (Terminal Engine)**: Completed (`portable-pty 0.9` + `alacritty_terminal 0.26` in-process 5-tab PTY pool with zero listening sockets, ANSI/256/truecolor/`colorFilter` renderer, 1,500-line scrollback, mouse selection & SGR/X10 reporting, `Ctrl+Shift+C`/`V` + safe bracketed paste, direct Linux `/proc` CWD & foreground tracker)
- **Phase 6 (System & Network Monitoring + 3D WGSL Globe)**: Completed (unified Tokio system & offline-first network actors, all 9 live HUD monitoring widgets, 440-dot RAM matrix + Swap bar, clickable 8-column sortable `Active Processes` modal, native 3D WGSL ENCOM Globe with 3,937 hex/pent tiles from MIT `grid.json`, mirrored `70 ms/px` UP/DOWN traffic charts; `fmt`, strict `clippy -D warnings`, 82 tests, `cargo audit`, and `cargo deny` passing)
- **Phase 7 (Filesystem, Virtual Keyboard, Viewers, Modals, Boot Intro & Audio SFX)**: Completed (CWD-synced `notify` Filesystem browser with 1,664-SVG `resvg` icon rasterizer, Grid/List/Dotfiles/`Show disks`, safe Fuzzy/Text/Image/`hayro` PDF/Media/Settings/Shortcuts modals, 19-layout Virtual Keyboard with 13 dead keys + hold-repeat + Password Mode, ZERTA boot log & glitch intro, 13 WAV SFX cues with optional `--features audio`, multi-resolution app icons & local desktop installer; `fmt`, strict `clippy -D warnings`, 101 tests, `--features audio`, `cargo audit`, and `cargo deny` passing)
- **Phase 8 (Verification, Security Audit & Benchmarking)**: Completed (6 adversarial security tests in `phase8_security_audit` bringing total to 107/107 passing tests, `#![forbid(unsafe_code)]` & 0 listening TCP/UDP sockets verified, `cargo audit` & `cargo deny check advisories bans licenses sources` passing, visual & 64-feature parity report in [`docs/VISUAL_PARITY_REPORT.md`](docs/VISUAL_PARITY_REPORT.md), real Haswell/3.7 GiB RAM benchmarks in [`benchmarks/RESULTS.md`](benchmarks/RESULTS.md): **39 MB** release binary, **142.8 MiB** live Wayland GUI RSS, **0.796 µs/file** icon matching, **58.4 MiB/s** ANSI parser)
- **Phase 9 (Linux Packaging & Release `v0.1.0`)**: Completed (`.deb`, `.tar.gz` with unprivileged installer, AppImage-ready `ZERTA.AppDir` + `packaging/build-release.sh`, `SHA256SUMS.txt`, [`docs/USER_GUIDE.md`](docs/USER_GUIDE.md), `--features audio` release binary **43 MB**, verified clean install & launch, tagged `v0.1.0`)

See [`docs/`](docs/) for the full technical analysis, feature inventory, UI specification, Rust architecture, security audit, dependency analysis, implementation roadmap, and testing strategy.

## Workspace Architecture

| Crate | Package | Purpose |
|---|---|---|
| `crates/app` | `zerta-app` (`bin: zerta`) | Binary entrypoint, CLI, single-instance lock, runtime wiring, optional audio feature |
| `crates/core` | `zerta-core` | Shared domain types, ANSI color filter math, `RingSeries`, SQLite `StateDb`, `AudioBackend` trait |
| `crates/security` | `zerta-security` | POSIX shell quoting, shell/file/symlink/size guards, strict offline-first `PrivacyPolicy`, log redaction |
| `crates/configuration` | `zerta-configuration` | Typed TOML config/shortcuts/themes, 21 built-in themes, legacy eDEX-UI JSON importer, atomic persistence |
| `crates/ui` | `zerta-ui` | Responsive `egui`/`wgpu` HUD, SIL OFL-1.1 font loader, augmented-ui chrome, slanted tabs, live terminal cell renderer, 3D WGSL ENCOM Globe, live telemetry widgets, draggable modals |
| `crates/terminal` | `zerta-terminal` | In-process `portable-pty` + `alacritty_terminal`, 5 tabs, SGR/X10 mouse + bracketed paste, direct `/proc` CWD & process tracking *(Phase 5 complete)* |
| `crates/system_monitor` | `zerta-system-monitor` | Unified Tokio CPU, RAM 440-dot, swap, DMI hardware, battery, optional DRM/hwmon GPU, and process telemetry *(Phase 6 complete)* |
| `crates/network_monitor` | `zerta-network-monitor` | Offline-first Tokio interface stats, RX/TX graphs, opt-in TCP ping & `rustls` external IP, local `.mmdb` GeoIP, `/proc/net/tcp*` peer scanner *(Phase 6 complete)* |
| `crates/filesystem` | `zerta-filesystem` | CWD-synced dir viewer, `notify` watcher, 1,664-SVG `resvg` icon matcher, `hayro` PDF & safe viewers *(Phase 7 complete)* |
| `crates/keyboard` | `zerta-keyboard` | 19 layouts, 13 dead-key composer, hold-repeat, physical/virtual sync, Password Mode *(Phase 7 complete)* |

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

## Running & Packaging ZERTA (`v0.1.0`)

See [`docs/USER_GUIDE.md`](docs/USER_GUIDE.md) for full `.deb`, `.tar.gz`, AppImage, theming, keyboard, and troubleshooting instructions.

```bash
# Build all Linux release artifacts (.deb, .tar.gz, ZERTA.AppDir, SHA256SUMS.txt)
./packaging/build-release.sh

# Validate configuration, themes, shortcuts, and SQLite state headlessly
cargo run --bin zerta -- --check-config

# Print network privacy & outbound activity transparency report
cargo run --bin zerta -- --print-privacy-report

# Launch in windowed mode (pass --renderer opengl on older Intel Haswell GPUs)
cargo run --bin zerta -- --windowed --renderer opengl

# Optional overrides: --theme blade --nointro --nocursor --config-dir /path
```

**Interactive Hotkeys**:
- `Ctrl+Shift+C` / `Ctrl+Shift+V` (or `Shift+Insert`): Copy terminal selection / Paste into PTY (`Ctrl+C`/`X`/`V` pass directly to the shell)
- `Ctrl+1..5`, `Ctrl+Tab`, `Ctrl+Shift+Tab` (or click/middle-click tabs): Switch, spawn (`EMPTY`), or close secondary shell tabs
- `Shift+PageUp` / `Shift+PageDown` (or mouse wheel): Scroll 1,500-line scrollback buffer (hold `Shift` to select text inside mouse-reporting TUIs)
- `Ctrl+Shift+T`: Open Theme & Layout Matrix modal (live hot-switch all 21 themes & 6 presets without restarting shells)
- `Ctrl+Shift+S`: Open Network Privacy & Activity Inspector modal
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
