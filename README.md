<div align="center">

<img src="assets/icons/app/zerta-256.png" alt="ZERTA Logo" width="144" height="144" />

# ZERTA

**Rust-native, security-hardened sci-fi desktop terminal emulator, real-time system & network monitor with a 3D WGSL globe, CWD-synced filesystem browser, and 19-layout virtual keyboard.**

*Zero Electron · Zero Node.js · Zero WebViews · Zero Listening Sockets · Strict Offline-First*

[![Release](https://img.shields.io/github/v/release/Verdamt/Zerta?color=aacfd1&label=release&style=flat-square)](https://github.com/Verdamt/Zerta/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.95%2B-orange?style=flat-square&logo=rust)](Cargo.toml)
[![Unsafe Code: Forbid](https://img.shields.io/badge/unsafe__code-forbid-brightgreen?style=flat-square)](SECURITY.md)
[![Platform](https://img.shields.io/badge/platform-Linux%20x86__64-lightgrey?style=flat-square&logo=linux)](docs/USER_GUIDE.md)
[![Tests](https://img.shields.io/badge/tests-107%20passing-brightgreen?style=flat-square)](docs/VISUAL_PARITY_REPORT.md)

[Website & Download Hub](https://verdamt.github.io/Zerta/) · [GitHub Releases](https://github.com/Verdamt/Zerta/releases/latest) · [User Guide](docs/USER_GUIDE.md) · [Benchmarks](benchmarks/RESULTS.md) · [Security Audit](docs/SECURITY_ANALYSIS.md) · [Changelog](CHANGELOG.md)

</div>

---

## Why ZERTA?

ZERTA faithfully recreates the classic **eDEX-UI** sci-fi desktop experience as a single native Rust binary built on `eframe`, `egui`, `wgpu`, `portable-pty`, and `alacritty_terminal` — eliminating Electron's memory footprint and all critical/high security vulnerabilities identified in the archived upstream codebase (`0.0.0.0` unauthenticated PTY WebSockets, `nodeIntegration` XSS, double-quoted shell injection, and unsolicited network telemetry).

## Key Features

| Subsystem | Capabilities |
|---|---|
| **Terminal Engine** | 5 concurrent slanted PTY tabs (`portable-pty` + `alacritty_terminal`), ANSI/256/TrueColor + 12-op `colorFilter` pipeline, 1,500-line scrollback, SGR/X10 mouse reporting (`nvim`/`htop`/`ranger`), safe bracketed paste, direct Linux `/proc` CWD & foreground process tracking (**zero listening sockets**) |
| **System Monitor** | 12h/24h Clock, Sysinfo (Date/Uptime/OS/Battery), cached DMI Hardware Inspector + optional Linux DRM/hwmon GPU tooltip, dual-bank `50 ms/px` CPU charts + `TEMP`/`SPD`/`MAX`/`TASKS`, 40×11 shuffled **440-dot RAM matrix** + Swap bar, Top 5 Processes + clickable 8-column sortable **Active Processes** modal |
| **Network & 3D Globe** | Offline-first Netstat, opt-in `rustls` HTTPS external IP & TCP latency probes, local-only `.mmdb` GeoIP, native **3D WGSL ENCOM World View Globe** (3,937 hex/pent tiles, 15,745 triangles, depth fog, 6 orbiting satellites, live `/proc/net/tcp*` peer pins), mirrored `70 ms/px` UP/DOWN traffic graphs |
| **Filesystem & Viewers** | CWD-synced `notify` watcher, Grid & List views (`Ctrl+Shift+L`), dotfiles toggle (`Ctrl+Shift+H`), **1,664 embedded SVG icons** (`resvg` LRU cache), `Show disks` block devices + mount usage bar, POSIX-quoted click actions, `FuzzyFinder` (`Ctrl+Shift+F`), safe UTF-8 Text Editor (atomic save), Image/SVG viewer, pure-Rust PDF Reader (`hayro`), and Media Player |
| **Virtual Keyboard** | All **19 multi-language layouts** (including repaired `en-WORKMAN`) + custom user layouts, split ISO `ENTER`, outlined `SPACEBAR`, physical key mirroring (`active` + 100ms `blink`), 400ms/70ms hold-repeat, **13 dead-key diacritics + Greek mode**, and **Password Mode** (`Ctrl+Shift+P`) |
| **Themes, Intro & Audio** | **21 built-in themes** & **6 declarative layout presets** with live zero-restart hot-switching (`Ctrl+Shift+T`), SIL OFL-1.1 typography (**Saira** + **Fira Mono / Fira Code**), ZERTA 85-line boot choreography + derezzer glitch intro, and **13 embedded WAV SFX cues** (`--features audio`) |

---

## Quick Download & Install (Linux x86_64)

Download the latest release assets from **[GitHub Releases](https://github.com/Verdamt/Zerta/releases/latest)**:

### Debian / Ubuntu / Linux Mint (`.deb`, ~15 MB)
```bash
sudo apt install ./zerta_0.1.0_amd64.deb
```

### Portable Tarball (`.tar.gz`, ~19 MB — no `sudo` required)
```bash
tar -xzf zerta-0.1.0-linux-x86_64.tar.gz
cd zerta-0.1.0-linux-x86_64
./install.sh
```

### Build From Source
```bash
git clone https://github.com/Verdamt/Zerta.git
cd Zerta

# Standard release build (with native ALSA audio SFX — requires `libasound2-dev`)
cargo build --release --features audio --bin zerta

# Or zero-extra-dependency build (without native audio)
cargo build --release --bin zerta

# Install local user launcher (~/.local/bin/zerta, icons, .desktop entry)
./scripts/install-local-desktop.sh
```

> **Tip for older Intel GPUs (Haswell / HD 4400):** Launch with `zerta --renderer opengl` (or set `renderer = "opengl"` in `~/.config/zerta/config.toml`) to skip Mesa Vulkan probing for instant startup.

---

## Verified Benchmarks & Security

Measured directly on **Intel Core i5-4210U (Haswell, 2c/4t) · 3.7 GiB RAM · Mesa Intel HD Graphics 4400 `[Gl]` · Linux Mint 22.3 Wayland** (full report in [`benchmarks/RESULTS.md`](benchmarks/RESULTS.md)):

| Metric | ZERTA `v0.1.0` (Measured) | Reference eDEX-UI v2.2.8 |
|---|---|---|
| **Binary Footprint** | **39 MB** (default) / **43 MB** (`--features audio`) | ~250–300 MB (Electron 12 + Chromium 89) |
| **Live Wayland GUI RAM** | **142.8 MiB RSS** (`137.5 MiB PSS`, `0 kB` Swap) | ~450–700 MiB |
| **Listening Network Sockets** | **0 TCP / 0 UDP** (`ss -tulnp` & `/proc/net/*` verified) | Unauthenticated `0.0.0.0:3000..3005` WS |
| **Unsafe Rust Code** | **0 blocks** (`#![forbid(unsafe_code)]` on all 10 crates) | N/A (`nodeIntegration: true` + `innerHTML`) |
| **Icon Matching (1,664 SVGs)** | **0.796 µs/file** (p50, 1,000 files in 0.80 ms) | 2,415 JS regex loop |
| **Terminal ANSI Throughput** | **58.4 MiB/s** sustained 24-bit TrueColor stream | xterm.js over WebSocket |
| **RAM 440-Dot Update** | **32.2 ns/update** | 440 DOM element mutations |
| **Quality & Supply Chain** | **107 / 107 tests**, `clippy -D warnings`, **0** `cargo audit` / `cargo deny` advisories | Archived / EOL dependencies |

---

## Usage & Interactive Hotkeys

```bash
zerta --windowed --renderer opengl   # Launch windowed on OpenGL
zerta --theme blade --nointro        # Override theme & skip boot intro
zerta --check-config                 # Headlessly validate config, themes, shortcuts & SQLite state
zerta --print-privacy-report         # Print active outbound network policy report
./packaging/build-release.sh         # Build .deb, .tar.gz, ZERTA.AppDir & SHA256SUMS.txt
```

| Hotkey | Action |
|---|---|
| `Ctrl+Shift+C` / `Ctrl+Shift+V` (or `Shift+Insert`) | Copy terminal selection / Safe bracketed paste (`Ctrl+C`/`X`/`V` go directly to the shell) |
| `Ctrl+1..5`, `Ctrl+Tab`, `Ctrl+Shift+Tab` | Switch, spawn (`EMPTY`), or cycle terminal tabs |
| `Shift+PageUp` / `Shift+PageDown` (or wheel) | Scroll 1,500-line scrollback buffer |
| `Ctrl+Shift+F` | Open `FuzzyFinder` (POSIX-quoted path insertion) |
| `Ctrl+Shift+L` / `Ctrl+Shift+H` | Toggle Filesystem List/Grid view / Toggle dotfiles |
| `Ctrl+Shift+P` | Toggle Virtual Keyboard Password Mode |
| `Ctrl+Shift+T` | Live Theme & Layout Switcher modal (21 themes × 6 presets) |
| `Ctrl+Shift+S` | Settings & Network Privacy Inspector modal |
| `Ctrl+Shift+K` | Shortcuts modal |
| `F11` | Toggle Fullscreen / Windowed mode |

---

## Privacy-First Defaults

ZERTA operates **strictly offline by default**:
- `allow_ping_probe = false`
- `allow_external_ip_lookup = false`
- `allow_update_check = false`
- Zero automatic GeoIP database downloads (loads only user-provided local `.mmdb` databases).

---

## Workspace Architecture

| Crate | Package | Purpose |
|---|---|---|
| `crates/app` | `zerta-app` (`bin: zerta`) | Binary entrypoint, CLI, single-instance lock, runtime wiring, integration & adversarial security tests |
| `crates/core` | `zerta-core` | Shared domain types, 12-op ANSI `colorFilter` math, `RingSeries`, SQLite `StateDb`, `AudioService` (`--features audio`) |
| `crates/security` | `zerta-security` | POSIX shell quoting, shell/file/symlink/FIFO/size guards, strict offline-first `PrivacyPolicy`, log redaction |
| `crates/configuration` | `zerta-configuration` | Typed TOML config/shortcuts/themes, 21 built-in themes, safe legacy JSON importer, custom font discovery, atomic persistence |
| `crates/ui` | `zerta-ui` | Responsive `egui`/`wgpu` HUD, SIL OFL-1.1 font loader, augmented-ui chrome, slanted tabs, terminal renderer, 3D WGSL Globe, Filesystem/Keyboard views, boot intro, modals |
| `crates/terminal` | `zerta-terminal` | In-process `portable-pty` + `alacritty_terminal`, 5 tabs, SGR/X10 mouse + bracketed paste, direct `/proc` CWD & process tracking |
| `crates/system_monitor` | `zerta-system-monitor` | Unified Tokio CPU, 440-dot RAM, swap, DMI hardware, battery, optional DRM/hwmon GPU, and process telemetry |
| `crates/network_monitor` | `zerta-network-monitor` | Offline-first Tokio interface stats, RX/TX graphs, opt-in TCP ping & `rustls` external IP, local `.mmdb` GeoIP, `/proc/net/tcp*` peer scanner |
| `crates/filesystem` | `zerta-filesystem` | CWD-synced browser, `notify` watcher, 1,664-SVG `resvg` icon matcher, `hayro` PDF & safe built-in viewers |
| `crates/keyboard` | `zerta-keyboard` | 19 layouts, 13 dead-key composer, hold-repeat, physical/virtual mirroring, Password Mode |

---

## Documentation

- [User & Administrator Guide](docs/USER_GUIDE.md) — installation, CLI flags, themes, keyboards, viewers & troubleshooting
- [Benchmark Results](benchmarks/RESULTS.md) — measured workstation microbenchmarks, live GUI RSS/PSS & startup data
- [Visual Parity & Phase 8 Audit Report](docs/VISUAL_PARITY_REPORT.md) — 64-feature parity matrix & reference screenshot audit
- [Security Policy](SECURITY.md) & [Security Architecture Audit](docs/SECURITY_ANALYSIS.md)
- [Implementation Roadmap (Phases 1–9 Complete)](docs/IMPLEMENTATION_ROADMAP.md)
- [Rust Architecture](docs/RUST_ARCHITECTURE.md) · [UI Specification](docs/UI_SPECIFICATION.md) · [Testing Strategy](docs/TESTING_STRATEGY.md) · [Dependency Analysis](docs/DEPENDENCY_ANALYSIS.md)
- [Contributing Guide](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Third-Party Notices](THIRD_PARTY_NOTICES.md)

## Typography & License

- **Default UI Font**: **Saira** (`Saira Medium` / `Saira Light`, SIL OFL-1.1). **Terminal Fonts**: **Fira Mono** & **Fira Code** (SIL OFL-1.1). Custom `.ttf`/`.otf` fonts can be placed in `~/.config/zerta/fonts/`. Proprietary *United Sans* fonts are never redistributed.
- Licensed under the **GNU General Public License v3.0 (GPL-3.0)**. See [`LICENSE`](LICENSE) and [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
