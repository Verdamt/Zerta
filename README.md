<div align="center">

<img src="assets/icons/app/zerta-256.png" alt="ZERTA Logo" width="128" height="128" />

# ZERTA

**Offline-first, Rust-native security cockpit terminal with the VERDAMT Obsidian HUD, collapsible Inspector Rail, on-demand 3D WGSL globe, and safe CWD file viewers.**

*v0.1.11 · 9 Crates · 0 Unsafe Code · 0 Listening Network Ports · Zero Electron*

[![Release](https://img.shields.io/github/v/release/Verdamt/Zerta?color=c8ae74&label=release&style=flat-square)](https://github.com/Verdamt/Zerta/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0--only-blue?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.95%2B-orange?style=flat-square&logo=rust)](Cargo.toml)
[![Unsafe Code: Forbid](https://img.shields.io/badge/unsafe__code-forbid-brightgreen?style=flat-square)](SECURITY.md)
[![Platform](https://img.shields.io/badge/platform-Linux%20x86__64-lightgrey?style=flat-square&logo=linux)](docs/INSTALL.md)
[![Tests](https://img.shields.io/badge/tests-149%20passing-brightgreen?style=flat-square)](CHANGELOG.md)

[Website](https://verdamt.github.io/Zerta/) · [Releases](https://github.com/Verdamt/Zerta/releases/latest) · [Install](docs/INSTALL.md) · [User Guide](docs/USER_GUIDE.md) · [Benchmarks](benchmarks/RESULTS.md) · [Changelog](CHANGELOG.md)

</div>

---

ZERTA is a single native Linux binary built on `eframe`/`egui`/`wgpu`, `portable-pty`, and `alacritty_terminal`. Inspired by eDEX-UI's sci-fi workstation aesthetic and rebuilt from scratch in Rust, it eliminates Electron's memory overhead, unauthenticated localhost WebSockets, DOM XSS, and unsolicited network telemetry.

## Highlights

- **In-Process PTY Terminal:** 5 concurrent tabs, 24-bit TrueColor + 12-op `colorFilter`, live OSC 4/10/11/12 theme queries, CSI 14t pixel geometry, DECSET 1004 focus events, wavy `undercurl`, SGR/X10 mouse reporting, allowlist bracketed paste, and direct `/proc` CWD & foreground tracking.
- **VERDAMT Obsidian HUD:** Windowed-first desktop defaults with native titlebar (`F11` & Top Bar `FS`/`WIN` + Minimize), `Command` & `Zen` (`Ctrl+Shift+Z`) layouts, collapsible Inspector Rail (`Ctrl+Shift+B`: `SYS | GLOBE | FILES | RADAR`), terminal-safe **Command Palette** (`Ctrl+Shift+P`), and **5 curated live themes** (`verdamt-obsidian`, `nord-slate`, `midnight-amber`, `stealth-mono`, `crimson-watch`).
- **On-Demand 3D WGSL Globe & Telemetry:** Native `wgpu` 3,937-tile 3D Obsidian Globe (GPU redraws auto-pause off-tab), dual-bank CPU charts, 440-dot RAM matrix, selective Linux PSS process reporting, and `< 1 ms` DRM/Vulkan auto-renderer pre-probe.
- **CWD Filesystem & Safe Viewers:** `notify`-watched explorer with 1,664 embedded SVG icons (`0.831 µs/file`), fail-closed shell-`cd` guard, TOCTOU-bounded Text/Image/SVG/pure-Rust `hayro` PDF viewers, and optional 13 embedded WAV SFX cues (`--features audio`).
- **Hardened & Measured:** **9 workspace crates** enforcing `#![forbid(unsafe_code)]`, **0 listening TCP/UDP ports**, strict offline-first defaults (`allow_ping_probe`, `allow_external_ip_lookup`, and `allow_update_check` all `false`), **149/149** workspace tests (+12 audio), 1M-iteration CI ANSI fuzzing, **36–43 MB** binary, **142.8 MiB** live Wayland RSS (`0 kB` swap), and **0.21 ms** terminal / **0.75 ms** 1080p HUD frame p50 ([`benchmarks/RESULTS.md`](benchmarks/RESULTS.md)).

## Quick Install (Linux x86_64)

Download signed-checksum release artifacts and `SHA256SUMS.txt` from **[GitHub Releases](https://github.com/Verdamt/Zerta/releases/latest)**:

```bash
# Verify checksums first
sha256sum --ignore-missing -c SHA256SUMS.txt

# Debian / Ubuntu / Linux Mint (.deb)
sudo apt install ./zerta_<VERSION>_amd64.deb

# AppImage (Fedora / openSUSE / universal)
chmod +x zerta-<VERSION>-x86_64.AppImage && ./zerta-<VERSION>-x86_64.AppImage

# Portable Tarball (no sudo required)
tar -xzf zerta-<VERSION>-linux-x86_64.tar.gz && cd zerta-<VERSION>-linux-x86_64 && ./install.sh

# Build from source (Rust >= 1.95; omit `--features audio` for zero-ALSA build)
git clone https://github.com/Verdamt/Zerta.git && cd Zerta
cargo build --release --features audio --bin zerta
./scripts/install-local-desktop.sh
```

See [`docs/INSTALL.md`](docs/INSTALL.md) for per-distro dependencies, low-RAM build flags, and troubleshooting, or [`packaging/aur/README.md`](packaging/aur/README.md) for Arch Linux AUR `PKGBUILD` templates (`zerta-bin` / `zerta-git`).

## Usage & Essential Shortcuts

```bash
zerta                             # Launch windowed with auto-selected GPU backend
zerta --theme nord-slate --nointro
zerta --check-config              # Validate config, themes, 17 shortcuts & SQLite state
zerta --print-privacy-report      # Print active offline-first network policy
```

| Shortcut | Action |
|---|---|
| `Ctrl+Shift+P` | Command Palette (terminal-safe; `Ctrl+K`/`Ctrl+B` pass to shell) |
| `Ctrl+Shift+B` / `Ctrl+Shift+Z` | Toggle Inspector Rail (`SYS \| GLOBE \| FILES \| RADAR`) / Toggle `Zen` mode |
| `Ctrl+Shift+C` / `Ctrl+Shift+V` | Copy selection / Safe allowlist bracketed paste (`Ctrl+C`/`X`/`V` go to PTY) |
| `Ctrl+1..5`, `Ctrl+Tab` | Focus, spawn (`EMPTY`), or cycle the 5 PTY tabs |
| `Ctrl+Shift+F` | FuzzyFinder (POSIX/fish-quoted path insertion) |
| `Ctrl+Shift+T` / `Ctrl+Shift+S` | Live Theme & Layout Switcher / Settings & Network Privacy modal |
| `Ctrl+Shift+M` / `F11` | Password Audio Mask Mode / Toggle Fullscreen & Windowed (`FS`/`WIN`) |

Full CLI flags, all 17 shortcuts, built-in viewers, and privacy controls live in [`docs/USER_GUIDE.md`](docs/USER_GUIDE.md).

## Roadmap

- **`0.1.x` (Current — `v0.1.11`):** Foundation and consolidation line complete (bugfixes, security hardening, and docs only).
- **`0.2.x+` (Next):** Opt-in local `0600` Unix-socket AI agent guardrails (starting with Claude Code `PreToolUse`, fail-closed inside ZERTA), multi-signal attribution, risk-category `policy.toml`, and Split Panes — see [`docs/migration-0.2.0.md`](docs/migration-0.2.0.md).

## Documentation

| Document | Contents |
|---|---|
| [User Guide](docs/USER_GUIDE.md) | CLI reference, themes, custom fonts, 17 shortcuts, viewers & privacy |
| [Install Guide](docs/INSTALL.md) | `.deb`, `.AppImage`, `.tar.gz`, Arch AUR, source builds & troubleshooting |
| [Rust Architecture](docs/RUST_ARCHITECTURE.md) | 9-crate workspace graph, rendering pipeline & subsystem contracts |
| [Security Analysis](docs/SECURITY_ANALYSIS.md) | Threat model, upstream audit & defense-in-depth controls |
| [Benchmark Results](benchmarks/RESULTS.md) | Measured binary size, render frame pacing & live Wayland RAM/PSS |
| [Changelog](CHANGELOG.md) | Full release history through `v0.1.11` |
| [Contributing](CONTRIBUTING.md) | SemVer scope, PR verification checklist & low-RAM build tips |
| [Security Policy](SECURITY.md) | Supported versions, honest boundaries & private vulnerability reporting |

Additional references: [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) · [`docs/TESTING_STRATEGY.md`](docs/TESTING_STRATEGY.md) · [`docs/DEPENDENCY_ANALYSIS.md`](docs/DEPENDENCY_ANALYSIS.md) · **`0.2.0` Draft Blueprints:** [`provenance-model.md`](docs/provenance-model.md) · [`policy-format.md`](docs/policy-format.md) · [`attribution.md`](docs/attribution.md) · [`ebpf-architecture-adr.md`](docs/ebpf-architecture-adr.md) · [`migration-0.2.0.md`](docs/migration-0.2.0.md).

---

Licensed under **GPL-3.0-only** ([`LICENSE`](LICENSE)). Bundles SIL OFL-1.1 typography (**Saira**, **Fira Mono**, **Fira Code**); proprietary *United Sans* fonts are never redistributed.
