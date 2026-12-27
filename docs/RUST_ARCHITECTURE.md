# ZERTA — Rust-Native Software Architecture

**Document Status:** Updated for `v0.1.11` (9-Crate Workspace; originally authored in Phase 3)  
**Target Product:** **ZERTA** (binary: `zerta`, window title: `ZERTA`)  
**Implementation Language:** 100% Native Rust `>= 1.95` (zero Electron, Node.js, JS/TS, or WebView)

---

## 1. Architectural Principles

1. **Single-Process Native Efficiency**: One statically coordinated Rust binary containing the GPU UI thread, async background Tokio runtime, and direct OS PTY sessions — eliminating Electron's multi-process Chromium + Node cluster + loopback WebSocket architecture.
2. **Strict Separation of Concerns**: Modular Cargo workspace with **9 focused crates** and an acyclic dependency graph (`crates/keyboard` was permanently removed in `v0.1.3`); domain crates (`terminal`, `system_monitor`, `network_monitor`, `filesystem`, `configuration`, `security`) have **zero GUI framework dependencies** so they compile, unit-test, and benchmark headlessly.
3. **Security by Construction**: Zero listening TCP/UDP network ports for terminal I/O, zero HTML/CSS injection surface, strict POSIX/`fish` shell quoting and TOCTOU-bounded file guards via `zerta-security`, offline-first outbound telemetry defaults, and `#![forbid(unsafe_code)]` enforced across all 9 workspace crates.
4. **Hardware-Realistic Rendering**: Targets smooth 60 FPS even on constrained 4 GiB RAM / integrated OpenGL laptops by combining `eframe`/`egui` + `wgpu` (`Backends::PRIMARY | Backends::GL`), a `< 1 ms` Linux DRM/Vulkan auto-renderer pre-probe cached in `state.db`, fractional HiDPI pixel snapping, and demand-driven frame/telemetry gating.

---

## 2. Cargo Workspace Layout (`v0.1.11`)

```
ZERTA/
├── Cargo.toml                        # Workspace manifest (9 crates, rust-version 1.95, forbid(unsafe_code))
├── Cargo.lock                        # Reproducible dependency lockfile
├── README.md
├── LICENSE                           # GPL-3.0-only + THIRD_PARTY_NOTICES.md
├── CHANGELOG.md
├── assets/
│   ├── audio/                        # 13 WAV SFX cues (GPL-3.0, attr. IceWolf; enabled via --features audio)
│   ├── fonts/                        # SIL OFL-1.1 fonts (Saira Medium/Light, Fira Mono, Fira Code)
│   ├── globe/                        # grid.json (3,937 geodesic hex/pent tiles, MIT)
│   ├── icons/                        # Compiled 1,664-SVG file-icons bundle + ZERTA app icons (16..512px)
│   └── themes/                       # 5 curated VERDAMT Obsidian theme TOML files
├── crates/
│   ├── app/                          # Binary entrypoint (`zerta`), CLI, redacted panic hook, DRM pre-probe, eframe runner, integration tests
│   ├── core/                         # Shared domain types, 12-op ANSI colorFilter math, RingSeries, SQLite StateDb, AudioService
│   ├── ui/                           # egui/wgpu VERDAMT Obsidian HUD, Inspector Rail, Command Palette, WGSL 3D globe, modals, sub-second intro
│   ├── terminal/                     # portable-pty + alacritty_terminal 5-tab pool, OSC/CSI replies, rustix pgrp teardown, Linux /proc tracker
│   ├── system_monitor/               # spawn_blocking CPU, 440-dot RAM, Swap, Temp, DMI Hardware, Battery, DRM/hwmon GPU & selective Linux PSS
│   ├── network_monitor/              # Offline-first interfaces, RX/TX graphs, opt-in TCP ping & cached-root rustls HTTPS, /proc/net/tcp*, local GeoIP
│   ├── filesystem/                   # CWD-synced dir scanner (10k entry cap), notify watcher, 1,664-SVG resvg matcher, hayro PDF & safe viewers
│   ├── configuration/                # Typed TOML config/shortcuts/themes, 5 themes, UI-agnostic shortcut parser & migration, 0600 atomic writes
│   └── security/                     # POSIX/fish shell quoting, TOCTOU-bounded file/symlink/FIFO guards, PrivacyPolicy, best-effort log redaction
├── docs/                             # User/install guides, architecture, security, testing & 0.2.0 blueprints
├── packaging/                        # Linux .deb, .tar.gz, AppImage & Arch AUR PKGBUILD templates
└── benchmarks/                       # Measured microbenchmarks, render frame-pacing & live Wayland GUI results
```

### 2.1 Acyclic Crate Dependency Graph

```
                          ┌──────────────┐
                          │  zerta-app   │  (bin: `zerta`)
                          └──────┬───────┘
                                 │
          ┌──────────────────────┼──────────────────────┐
          ▼                      ▼                      ▼
    ┌──────────┐          ┌──────────────┐       ┌──────────────┐
    │ zerta-ui │          │zerta-terminal│       │zerta-config  │
    └────┬─────┘          └──────┬───────┘       └──────┬───────┘
         │                       │                      │
         │   ┌───────────────────┼──────────────────┐   │
         ▼   ▼                   ▼                  ▼   ▼
  ┌─────────────────┐   ┌─────────────────┐   ┌──────────────┐
  │zerta-sys-monitor│   │zerta-net-monitor│   │  zerta-fs    │
  └────────┬────────┘   └────────┬────────┘   └──────┬───────┘
           │                     │                   │
           └──────────────┬──────┴───────┬───────────┘
                          │              ▼
                          │       ┌──────────────┐
                          │       │zerta-security│
                          │       └──────┬───────┘
                          │              │
                          └──────┬───────┘
                                 ▼
                          ┌──────────────┐
                          │  zerta-core  │  (zero heavy GUI deps)
                          └──────────────┘
```

*(Note: `zerta-ui` renders from read-only view-model snapshots; `zerta-app` wires all live services, PTY sessions, and command channels together.)*

---

## 3. Major Architectural Decisions & Rationale

### Decision 1: GUI & Rendering — `eframe` / `egui` + `wgpu` (with Fast DRM/GL Auto-Probe)
- **Choice**: `eframe 0.38.1` / `egui 0.38.1` with `wgpu 30.0` configured with `wgpu::Backends::PRIMARY | wgpu::Backends::GL`.
- **Why**:
  - `egui`'s immediate-mode `Painter` provides direct pixel-exact vector drawing (batched RLE terminal cells with fractional HiDPI pixel snapping, wavy `undercurl`, 440-dot RAM matrix, streaming CPU/Network line charts, antique-gold active corner brackets) without retained CSS box overhead.
  - `egui_wgpu::Callback` embeds a **native WGSL 3D render pass** directly inside the Inspector Rail's `GLOBE` tab (3,937 hex/pent tiles, 15,745 triangles, depth fog, spherical graticule rings, 6 satellites, peer pins) with zero offscreen readback and strict on-demand redraw gating (auto-paused when off-tab or in `Zen` mode).
  - **Hardware Adaptation (`v0.1.5`):** `--renderer auto` executes a `< 1 ms` Linux DRM PCI & Vulkan ICD pre-probe and caches the auto-selected backend in SQLite `state.db` (keyed by GPU + kernel fingerprint), skipping slow Vulkan/`llvmpipe` stalls on older integrated GPUs while keeping explicit `--renderer opengl` / `--renderer vulkan` authoritative.
- **Alternatives Considered**:
  - *Retained/Elm-style GUI toolkits*: Strong architecture for form apps, but custom GPU shader callbacks and direct vector HUD/terminal batching require significantly more boilerplate than `egui::Painter` + `egui_wgpu::Callback`.
  - *Slint / GTK4*: Better suited to standard desktop widgets than custom vector telemetry HUDs, 3D WGSL globes, and custom terminal grids.

### Decision 2: Terminal Emulation — `portable-pty` + `alacritty_terminal` (In-Process)
- **Choice**: `portable-pty 0.9` for native PTY allocation + `alacritty_terminal 0.26` (`vte`) for ANSI/VT/xterm-256color/24-bit TrueColor grid state, alternate screen, SGR/X10 mouse reporting, selection, and 1,500-line scrollback.
- **Why**:
  - Eliminates eDEX-UI's entire `ws` WebSocket server + localhost port pool (`3000..3005`), removing `SEC-REF-01` and cutting I/O latency to in-process memory transfers.
  - **Fidelity & Concurrency (`v0.1.11`):** Deferred lock-safe PTY replies flush coalesced strictly after releasing `Term`'s mutex; live `AlacEvent::ColorRequest` (OSC 4/10/11/12), `AlacEvent::TextAreaSizeRequest` (CSI 14t with physical cell dimensions), and `DECSET 1004` focus events (`\x1b[I` / `\x1b[O`) keep modern TUI apps and AI CLIs responsive without startup query timeouts.
  - **Safe Teardown & Linux `/proc` Tracking:** Reads `/proc/<pid>/cwd` and `/proc/<pid>/stat` (`tpgid`) directly with zero `ps`/`lsof` subprocess forks, and uses safe `rustix::process::kill_process_group` (`SIGHUP`/`SIGTERM`/`SIGKILL`, guarded against PID `0`/`1`/self) to terminate grandchild processes cleanly across all 5 tabs concurrently.

### Decision 3: Concurrency, Offloaded Telemetry & Demand-Driven Pacing
- **Choice**: Bounded Tokio multi-threaded runtime (`1..=4` workers) executing synchronous `sysinfo` and `/proc`/`/sys` refreshes inside `tokio::task::spawn_blocking`, publishing immutable `Arc` snapshots over `tokio::sync::watch` channels.
- **Visibility-Gated Work (`v0.1.11`):**
  - Linux `/proc/<pid>/smaps_rollup` PSS probing runs only for up to 24 top CPU/RAM candidates when the `SYS` rail tab is open (full table when `Active Processes` modal is open, and `0` scans when hidden or in `Zen` mode).
  - `network_monitor` UI repaint wakes and `/proc/net/tcp*` peer scans gate to visible network panels, and OS TLS root certificates for opt-in HTTPS probes are cached once via `OnceLock` + `spawn_blocking`.
  - The 3D WGSL Globe redraw loop runs only while the `GLOBE` tab is actively visible in `Command` mode.

### Decision 4: Configuration (TOML) & State Persistence (SQLite)
- **Choice**:
  - Human-edited config: **TOML** (`~/.config/zerta/config.toml`, `shortcuts.toml`, `themes/<name>.toml`) with strict `serde` validation, identifier sanitization (`validate_safe_identifier`), conflict-safe shortcut migration (`load_or_create_with_migration`), and exclusive `0o600` atomic writes with Unix parent-directory `sync_all()` + dead-PID orphan `.tmp.<pid>` cleanup.
  - Legacy compatibility: Read-only **JSON importer** for legacy eDEX-UI `.json` themes (stripping arbitrary CSS safely) plus automatic fallback for removed legacy theme names and legacy `LayoutPreset` serde aliases.
  - Structured state: **SQLite** via `rusqlite 0.44` (`bundled`, WAL mode) at `~/.local/share/zerta/state.db` storing window geometry/fullscreen state (windowed-first default since `v0.1.10`), GPU auto-probe cache, and version history.

### Decision 5: VERDAMT Obsidian Workspace (`Command` & `Zen`) + 5 Curated Themes
- In `v0.1.3`, the 21 legacy themes, 6 legacy CSS-derived layout presets, and on-screen virtual keyboard (`crates/keyboard`) were consolidated into **5 curated WCAG-AAA dark themes** (`verdamt-obsidian`, `nord-slate`, `midnight-amber`, `stealth-mono`, `crimson-watch`) and **2 declarative layouts**:
  - **`Command`:** Top Tactical Bar (emblem, 5 PTY tabs, CWD breadcrumb, vitals, clock, `CMD`/`RAIL`/`ZEN`, `FS`/`WIN`, `_` Minimize), wide precision terminal viewport, collapsible right Inspector Rail (`Ctrl+Shift+B` with `SYS | GLOBE | FILES | RADAR`), and slim bottom status strip with redacted click-to-dismiss HUD notices.
  - **`Zen` (`Ctrl+Shift+Z`):** Distraction-free 100% width terminal with compact floating notice pill.
- Legacy `LayoutPreset` serde aliases (`standard`, `no_type`, `disrupted`, `full_type`, `type_left`, `focus`) and removed config keys (`keyboard = ...`) remain deserializable so upgrades from `v0.1.0`–`v0.1.2` never break.

---

## 4. Core Module Interfaces & Data Contracts (9 Crates)

### 4.1 `zerta-app` (`bin: zerta`)
- CLI (`clap`), single-instance RAII lock (`std::fs::File::try_lock()`), redacted global panic hook (`redact_text`), `< 1 ms` DRM/Vulkan pre-probe (`gpu_probe.rs`), modal-isolated shortcut routing, runtime service wiring, and domain-named integration & adversarial security test suites (`foundation_integration`, `terminal_lifecycle`, `monitoring_integration`, `filesystem_integration`, `security_policy`) plus `ansi_fuzz` and `phase8_bench` examples.

### 4.2 `zerta-core`
- Shared domain types (`Theme`, `LayoutPreset`, `ColorFilterOp` 12-op ANSI math), allocation-free `RingSeries<T, N>`, SQLite `StateDb`, and optional `AudioService` (13 embedded GPL-3.0 WAV cues via `rodio 0.23` under `--features audio`; silent `NullAudioBackend` default).

### 4.3 `zerta-terminal`
- `TerminalManager` managing up to 5 concurrent PTY slots (`portable-pty` + `alacritty_terminal`), generation-keyed `TerminalRenderSnapshot` caching, lock-safe deferred PTY reply queue (`OSC 4/10/11/12`, `CSI 14t`, `DECSET 1004`), strict allowlist bracketed paste, fail-closed `is_safe_for_shell_cd` folder-click guard, direct `/proc` CWD & foreground process tracking, and concurrent `rustix` process-group teardown on `close_all()`.

### 4.4 `zerta-system-monitor`
- Non-blocking (`spawn_blocking`) Tokio actor emitting `Arc<SystemSnapshot>`: cached-once DMI `HardwareInfo`, dual-bank per-core CPU history (`500 ms`), 440-dot quantized RAM + Swap, `/sys/class/power_supply` battery/AC, optional Linux DRM/hwmon GPU tooltip, and thread-filtered process lists with selective `/proc/<pid>/smaps_rollup` Linux **PSS** (honest `*` RSS fallback).

### 4.5 `zerta-network-monitor`
- Offline-first `spawn_blocking` Tokio actor emitting `Arc<NetworkSnapshot>`: interface stats & RX/TX Mb/s (`bytes / 125_000`), visibility-gated `/proc/net/tcp*` `ESTABLISHED` peer scanner, strict local-only `maxminddb` GeoIP resolver, and strictly `PrivacyPolicy`-gated opt-in TCP ping, cached-root `rustls` HTTPS external IPv4 lookup (`16 KiB` cap), and `HEAD` GitHub release update check.

### 4.6 `zerta-filesystem`
- CWD-synced directory browser (`MAX_DIRECTORY_ENTRIES = 10,000` with truncation flag), debounced `notify 9.0` watcher, compiled 1,664-SVG `resvg 0.51` icon matcher (512-entry LRU cache), `FuzzyFinder`, pure-Rust `hayro 0.10` PDF reader (`2,000` pages / `4096×4096` cap), TOCTOU-bounded Image/SVG viewer (`64 MiB` decode / `2 MiB` SVG cap), atomic UTF-8 Text Editor (permission-preserving + parent-dir `sync_all()` + dirty close confirmation), and audio/video preview modal (video uses metadata preview + safe external launcher; the empty `video` Cargo feature stub was removed in `v0.1.7`).

### 4.7 `zerta-configuration`
- Typed TOML `AppConfig`, `ShortcutsConfig` (17 default shortcuts, UI-agnostic `parse_trigger` parser, conflict-safe `load_or_create_with_migration`), 5 curated theme loaders with fallback, legacy JSON theme importer, suffix-tolerant custom font discovery (`~/.config/zerta/fonts/`), strict identifier validation, and exclusive `0o600` atomic persistence.

### 4.8 `zerta-ui`
- Responsive `egui`/`wgpu` VERDAMT Obsidian HUD, SIL OFL-1.1 font loader (**Saira** + **Fira Mono** / **Fira Code**), Inspector Rail (`SYS | GLOBE | FILES | RADAR`), `Ctrl+Shift+P` Command Palette, single-pass batched HiDPI terminal renderer with wavy `undercurl`, on-demand 3D WGSL Obsidian Globe, sub-second emblem calibration intro, and severity-colored HUD notice queue.

### 4.9 `zerta-security`
- POSIX & `fish` shell quoting (`ShellDialect::Posix | Fish | Unsupported`), `build_cd_command_for_shell`, TOCTOU-bounded `read_validated_bytes()` & `validate_open_file()` (regular-file, symlink-loop, FIFO, and size caps), offline-first `PrivacyPolicy`, and best-effort `redact_text()` scrubbing credentials/tokens/PEM blocks/JWTs/CLI flags from logs, panics, and HUD notices.

*(Note: `zerta-keyboard` / `crates/keyboard` was permanently removed in `v0.1.3` to reclaim terminal viewport space and reduce workspace complexity.)*

---

## 5. Performance & Resource Results (Measured)

Full methodology, caveats, and microbenchmark breakdowns are recorded in [`benchmarks/RESULTS.md`](../benchmarks/RESULTS.md) (measured on a low-power dual-core x86_64 · 4 GiB RAM class · Mesa OpenGL · Wayland reference machine):

| Metric | Reference eDEX-UI v2.2.8 | ZERTA Target | ZERTA Measured |
|---|---|---|---|
| **Binary Footprint** | ~250–300 MB (Electron) | < 60 MB | **36–39 MB** default / **43 MB** (`--features audio`) |
| **Live Wayland GUI RAM** | ~450–700 MiB | 50 – 150 MB | **142.8 MiB RSS** (`137.2–137.5 MiB PSS`, `0 kB` Swap) |
| **Headless Frame Pacing** | Chromium repaint | < 16.67 ms (60 FPS) | **0.21 ms** terminal (1.25× HiDPI) / **0.75 ms** 1080p HUD p50 |
| **Icon Matching (1,664 SVGs)** | 2,415 JS regex loop | < 5 µs/file | **0.831 µs/file** p50 |
| **ANSI VT Parser Throughput** | xterm.js over WS | High throughput | **57.4 MiB/s** sustained TrueColor stream |
| **Auto-GPU Pre-Probe (`L2`)** | N/A | < 500 ms | **`< 1 ms`** DRM/Vulkan pre-probe + `StateDb` cache |
| **Listening Network Ports** | `0.0.0.0:3000..3005` WS | 0 | **0 TCP / 0 UDP** (`ss -tulnp` & `/proc/net/*` verified) |
