<div align="center">

<img src="assets/icons/app/zerta-256.png" alt="ZERTA Logo" width="144" height="144" />

# ZERTA

**Offline-first, Rust-native security cockpit terminal with the VERDAMT Obsidian HUD, collapsible Inspector Rail (`SYS | GLOBE | FILES | RADAR`), on-demand 3D WGSL globe, CWD-synced filesystem browser with safe viewers, and terminal-safe Command Palette.**

*Zero Electron · Zero Node.js · Zero WebViews · Zero Listening Network Ports · Strict Offline-First*

[![Release](https://img.shields.io/github/v/release/Verdamt/Zerta?color=aacfd1&label=release&style=flat-square)](https://github.com/Verdamt/Zerta/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.95%2B-orange?style=flat-square&logo=rust)](Cargo.toml)
[![Unsafe Code: Forbid](https://img.shields.io/badge/unsafe__code-forbid-brightgreen?style=flat-square)](SECURITY.md)
[![Platform](https://img.shields.io/badge/platform-Linux%20x86__64-lightgrey?style=flat-square&logo=linux)](docs/USER_GUIDE.md)
[![Tests](https://img.shields.io/badge/tests-144%20passing-brightgreen?style=flat-square)](docs/VISUAL_PARITY_REPORT.md)

[Website & Download Hub](https://verdamt.github.io/Zerta/) · [Install Guide](docs/INSTALL.md) · [GitHub Releases](https://github.com/Verdamt/Zerta/releases/latest) · [User Guide](docs/USER_GUIDE.md) · [Benchmarks](benchmarks/RESULTS.md) · [Security Audit](docs/SECURITY_ANALYSIS.md) · [Changelog](CHANGELOG.md)

</div>

---

## Why ZERTA?

ZERTA faithfully recreates the classic **eDEX-UI** sci-fi desktop experience as a single native Rust binary built on `eframe`, `egui`, `wgpu`, `portable-pty`, and `alacritty_terminal` — eliminating Electron's memory footprint and all critical/high security vulnerabilities identified in the archived upstream codebase (`0.0.0.0` unauthenticated PTY WebSockets, `nodeIntegration` XSS, double-quoted shell injection, and unsolicited network telemetry).

## Key Features

| Subsystem | Capabilities |
|---|---|
| **Terminal Engine** | 5 concurrent PTY tabs (`portable-pty` + `alacritty_terminal`), ANSI/256/TrueColor + 12-op `colorFilter` pipeline, 1,500-line scrollback, SGR/X10 mouse reporting (`nvim`/`htop`/`ranger`), allowlist bracketed paste, fail-closed shell-input folder-click guard, direct Linux `/proc` CWD & foreground process tracking (**zero listening network ports**) |
| **System Monitor** | 12h/24h Clock, Sysinfo (Date/Uptime/OS/Battery), cached DMI Hardware Inspector + optional Linux DRM/hwmon GPU tooltip, dual-bank `50 ms/px` CPU charts + `TEMP`/`SPD`/`MAX`/`TASKS`, 40×11 shuffled **440-dot RAM matrix** + Swap bar, Top 5 Processes + clickable 8-column sortable **Active Processes** modal with Linux **PSS** memory (honest `*` RSS fallback), offloaded via `spawn_blocking` |
| **Network & 3D Globe** | Offline-first Netstat, opt-in `rustls` HTTPS external IP & TCP latency probes, local-only `.mmdb` GeoIP, on-demand native **3D WGSL Obsidian Globe** (3,937 hex/pent tiles, 15,745 triangles, depth fog, 6 orbiting satellites, live `/proc/net/tcp*` peer pins), mirrored `70 ms/px` UP/DOWN traffic graphs |
| **Filesystem & Viewers** | CWD-synced `notify` watcher, Grid & List views (`Ctrl+Shift+L`), dotfiles toggle (`Ctrl+Shift+H`), **1,664 embedded SVG icons** (`resvg` LRU cache), `Show disks` block devices + mount usage bar, POSIX/fish-quoted click actions, `FuzzyFinder` (`Ctrl+Shift+F`), safe UTF-8 Text Editor (atomic save + unsaved close confirmation), bounded TOCTOU-safe Image/SVG viewer (`64 MiB` anti-bomb), pure-Rust PDF Reader (`hayro`), and Media Player |
| **Workspace & Command Palette** | `Zerta Command` (~76% wide terminal + collapsible Inspector Rail `Ctrl+Shift+B` with `SYS \| GLOBE \| FILES \| RADAR`) & `Zen` (`Ctrl+Shift+Z`) layouts, centered keyboard-navigable **Command Palette** (`Ctrl+Shift+P`), and **Password Audio Mask Mode** (`Ctrl+Shift+M`) |
| **Themes, Intro & Audio** | **5 curated themes** (`verdamt-obsidian`, `nord-slate`, `midnight-amber`, `stealth-mono`, `crimson-watch`) with live zero-restart hot-switching (`Ctrl+Shift+T`), SIL OFL-1.1 typography (**Saira** + **Fira Mono / Fira Code**), sub-second emblem calibration intro, redacted panic hook, and **13 embedded WAV SFX cues** (`--features audio`) |

---

## Quick Download & Install (Linux x86_64)

Download the latest release assets and `SHA256SUMS.txt` from **[GitHub Releases](https://github.com/Verdamt/Zerta/releases/latest)** (full per-distro instructions & troubleshooting in [`docs/INSTALL.md`](docs/INSTALL.md)):

### Debian / Ubuntu / Linux Mint (`.deb`, ~15 MB)
```bash
sha256sum --ignore-missing -c SHA256SUMS.txt
sudo apt install ./zerta_<VERSION>_amd64.deb
```

### Portable Tarball (`.tar.gz`, ~19 MB — no `sudo` required)
```bash
tar -xzf zerta-<VERSION>-linux-x86_64.tar.gz
cd zerta-<VERSION>-linux-x86_64
./install.sh
```

### AppImage & Arch Linux (AUR Templates)
- **AppImage (Fedora / openSUSE / universal):** `chmod +x zerta-<VERSION>-x86_64.AppImage && ./zerta-<VERSION>-x86_64.AppImage`
- **Arch Linux:** upstream `PKGBUILD` templates for `zerta-bin` and `zerta-git` are maintained in [`packaging/aur/`](packaging/aur/README.md).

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

> **Fast GPU auto-selection (`v0.1.5`):** `--renderer auto` runs a `< 1 ms` Linux DRM/Vulkan pre-probe and caches the auto-selected backend in `state.db` (keyed by GPU + kernel fingerprint), skipping slow Vulkan/`llvmpipe` probing on older integrated GPUs. Explicit `--renderer opengl` / `--renderer vulkan` flags or `renderer = "opengl"` in `~/.config/zerta/config.toml` remain authoritative.

---

## Verified Benchmarks & Security

Measured directly on a **low-power dual-core x86_64 · 4 GiB RAM class · Integrated Mesa OpenGL · Linux Wayland** reference machine (full report in [`benchmarks/RESULTS.md`](benchmarks/RESULTS.md)):

| Metric | ZERTA (Measured) | Reference eDEX-UI v2.2.8 |
|---|---|---|
| **Binary Footprint** | **36–39 MB** (default) / **43 MB** (`--features audio`) | ~250–300 MB (Electron 12 + Chromium 89) |
| **Live Wayland GUI RAM** | **142.8 MiB RSS** (`137.2–137.5 MiB PSS`, `0 kB` Swap) | ~450–700 MiB |
| **Listening Network Ports** | **0 TCP / 0 UDP** (`ss -tulnp` & `/proc/net/*` verified) | Unauthenticated `0.0.0.0:3000..3005` WS |
| **Unsafe Rust Code** | **0 blocks** (`#![forbid(unsafe_code)]` on all 9 crates) | N/A (`nodeIntegration: true` + `innerHTML`) |
| **Icon Matching (1,664 SVGs)** | **0.831 µs/file** (p50, 1,000 files in 0.83 ms) | 2,415 JS regex loop |
| **Terminal ANSI Throughput** | **57.4 MiB/s** sustained 24-bit TrueColor stream (parser) | xterm.js over WebSocket |
| **Headless Render Frame Pacing** | **0.21 ms** terminal (1.25× HiDPI) / **0.75 ms** full 1080p HUD p50 | Electron Chromium repaint |
| **RAM 440-Dot Update** | **34.1 ns/update** | 440 DOM element mutations |
| **Quality & Supply Chain** | **144 / 144 tests** (+ 12 audio), `clippy -D warnings`, **0** `cargo audit` / `cargo deny` advisories | Archived / EOL dependencies |

---

## Usage & Interactive Hotkeys

```bash
zerta --windowed --renderer opengl   # Launch windowed on OpenGL
zerta --theme nord-slate --nointro   # Override theme & skip boot intro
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
| `Ctrl+Shift+P` | Open Command Palette (terminal-safe; `Ctrl+K`/`Ctrl+B` pass to shell) |
| `Ctrl+Shift+B` | Toggle collapsible right Inspector Rail (`SYS \| GLOBE \| FILES \| RADAR`) |
| `Ctrl+Shift+Z` | Toggle `Zen` 100% full-width terminal mode |
| `Ctrl+Shift+M` | Toggle Password Audio Mask Mode (mutes terminal SFX) |
| `Ctrl+Shift+T` | Live Theme & Layout Switcher modal (5 curated themes × 2 presets) |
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
| `crates/app` | `zerta-app` (`bin: zerta`) | Binary entrypoint, CLI, redacted panic hook, single-instance lock, runtime wiring, integration & adversarial security tests |
| `crates/core` | `zerta-core` | Shared domain types, 12-op ANSI `colorFilter` math, `RingSeries`, SQLite `StateDb`, `AudioService` (`--features audio`) |
| `crates/security` | `zerta-security` | POSIX/fish shell quoting, TOCTOU-bounded file/symlink/FIFO/size guards, strict offline-first `PrivacyPolicy`, best-effort log redaction |
| `crates/configuration` | `zerta-configuration` | Typed TOML config/shortcuts/themes, 5 curated themes, UI-agnostic shortcut parser & conflict-safe migration, legacy JSON importer, custom font discovery, atomic persistence |
| `crates/ui` | `zerta-ui` | Responsive `egui`/`wgpu` VERDAMT Obsidian HUD, SIL OFL-1.1 font loader, Inspector Rail, terminal renderer, on-demand 3D WGSL Globe, Filesystem view, sub-second boot intro, Command Palette & modals |
| `crates/terminal` | `zerta-terminal` | In-process `portable-pty` + `alacritty_terminal`, 5 tabs, SGR/X10 mouse + allowlist bracketed paste, fail-closed shell-cd guard, direct `/proc` CWD & process tracking |
| `crates/system_monitor` | `zerta-system-monitor` | Non-blocking (`spawn_blocking`) Tokio CPU, 440-dot RAM, swap, DMI hardware, battery, optional DRM/hwmon GPU, and Linux PSS process telemetry |
| `crates/network_monitor` | `zerta-network-monitor` | Offline-first non-blocking Tokio interface stats, RX/TX graphs, opt-in TCP ping & `rustls` external IP/update check, local `.mmdb` GeoIP, `/proc/net/tcp*` peer scanner |
| `crates/filesystem` | `zerta-filesystem` | CWD-synced browser, `notify` watcher, 1,664-SVG `resvg` icon matcher, `hayro` PDF & TOCTOU-bounded safe built-in viewers |

---

## Roadmap (`0.1.x` Consolidation → `0.2.x` AI Agent Guardrails)

ZERTA follows strict SemVer discipline:

- **`0.1.x` (Current — Foundation & Consolidation):** Stability, crash handling, security audit hardening, Wayland/X11/HiDPI rendering performance, reproducible benchmarks, Linux packaging, and clean contributor docs — no large new feature expansions inside `0.1.x`.
- **`0.2.x+` (Next Major Line — Defensive Terminal for AI Agents):** Local `0600` Unix-socket agent hook gate (starting with Claude Code `PreToolUse`, fail-closed inside ZERTA sessions), human-vs-agent attribution & policy engine, in-window Split Panes + opt-in workspace CWD/tab restore, and later (`0.3.x`–`0.4.x`) causal lineage graphs and optional kernel enforcement.

---

## Documentation

- [Installation Guide (Per-Distro)](docs/INSTALL.md) — `.deb`, Arch AUR `PKGBUILD`s, AppImage, tarball, SHA-256 checks & troubleshooting
- [User & Administrator Guide](docs/USER_GUIDE.md) — CLI flags, themes, custom fonts, viewers & troubleshooting
- [Benchmark Results](benchmarks/RESULTS.md) — measured workstation microbenchmarks, live GUI RSS/PSS & startup data
- [Visual Parity & Phase 8 Audit Report](docs/VISUAL_PARITY_REPORT.md) — 64-feature parity matrix & reference screenshot audit
- [Security Policy](SECURITY.md) & [Security Architecture Audit](docs/SECURITY_ANALYSIS.md)
- [Implementation Roadmap (Phases 1–9 Complete)](docs/IMPLEMENTATION_ROADMAP.md)
- [Rust Architecture](docs/RUST_ARCHITECTURE.md) · [UI Specification](docs/UI_SPECIFICATION.md) · [Testing Strategy](docs/TESTING_STRATEGY.md) · [Dependency Analysis](docs/DEPENDENCY_ANALYSIS.md)
- [Contributing Guide](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Third-Party Notices](THIRD_PARTY_NOTICES.md)
- **`0.2.0` Architecture Blueprints (`v0.1.9` Freeze Drafts):** [Provenance & Hook IPC](docs/provenance-model.md) · [Policy Format](docs/policy-format.md) · [Attribution Model](docs/attribution.md) · [eBPF ADR](docs/ebpf-architecture-adr.md) · [`0.1.9 → 0.2.0` Migration Plan](docs/migration-0.2.0.md)

## Typography & License

- **Default UI Font**: **Saira** (`Saira Medium` / `Saira Light`, SIL OFL-1.1). **Terminal Fonts**: **Fira Mono** & **Fira Code** (SIL OFL-1.1). Custom `.ttf`/`.otf` fonts can be placed in `~/.config/zerta/fonts/`. Proprietary *United Sans* fonts are never redistributed.
- Licensed under the **GNU General Public License v3.0 (GPL-3.0)**. See [`LICENSE`](LICENSE) and [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
