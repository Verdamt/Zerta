# ZERTA — Rust-Native Software Architecture

**Document Status:** Initial Baseline (Phase 3 — Architecture)  
**Target Product:** **ZERTA** (binary: `zerta`, window title: `ZERTA`)  
**Implementation Language:** 100% Native Rust (zero Electron, Node.js, JS/TS, or WebView)

---

## 1. Architectural Principles

1. **Single-Process Native Efficiency**: One statically coordinated Rust binary containing the GPU UI thread, async background Tokio runtime, and direct OS PTY sessions — eliminating Electron's multi-process Chromium + Node cluster + loopback WebSocket architecture.
2. **Strict Separation of Concerns**: Modular Cargo workspace with 10 focused crates and an acyclic dependency graph; domain crates (`terminal`, `system_monitor`, `network_monitor`, `filesystem`, `keyboard`, `configuration`, `security`) have **zero GUI framework dependencies** so they can be compiled, unit-tested, and benchmarked headlessly.
3. **Security by Construction**: No local network sockets for terminal I/O, no HTML/CSS injection surface, strict shell-escaping and path-boundary enforcement via `zerta-security`, opt-in outbound telemetry, and `#![forbid(unsafe_code)]` across workspace crates (with any unavoidable OS FFI isolated and audited).
4. **Hardware-Realistic Rendering**: Targets 60 FPS on Intel Haswell (Gen 7.5) / 3.7 GiB RAM hardware by combining `eframe`/`egui` + `wgpu` (with Vulkan → GLES/OpenGL automatic fallback) and demand-driven frame scheduling (`request_repaint_after`).

---

## 2. Cargo Workspace Layout

```
ZERTA/
├── Cargo.toml                        # Workspace manifest, shared deps & lints
├── Cargo.lock                        # Reproducible dependency lockfile
├── README.md
├── LICENSE                           # GPL-3.0 + THIRD_PARTY_NOTICES.md
├── CHANGELOG.md
├── .gitignore
├── assets/
│   ├── audio/                        # 13 WAV SFX assets (GPL-3.0, attr. IceWolf)
│   ├── fonts/                        # SIL OFL-1.1 fonts (Fira Mono, Fira Code, squared UI sans)
│   ├── globe/                        # grid.json (3,937 hex/pent tiles, MIT)
│   ├── icons/                        # Compiled file-icons bundle + ZERTA app icons
│   ├── kb_layouts/                   # 19 keyboard layout JSON/TOML files
│   ├── misc/                         # boot_log.txt (ZERTA rebranded)
│   └── themes/                       # 21 built-in theme TOML files
├── crates/
│   ├── app/                          # Binary entrypoint (`zerta`), CLI, single-instance lock, eframe runner, audio mixer
│   ├── core/                         # Shared domain types, events, error types, theme/color math, SQLite state store
│   ├── ui/                           # egui/wgpu layout engine, augmented-ui chrome, widgets, WGSL ENCOM globe, modals, animations
│   ├── terminal/                     # portable-pty + alacritty_terminal session manager, CWD/process tracker, multi-tab pool
│   ├── system_monitor/               # Unified CPU, RAM, Swap, Temp, DMI Hardware, Battery, GPU & Process telemetry service
│   ├── network_monitor/              # Interfaces, RX/TX throughput, TCP latency probe, /proc/net connections, local GeoIP
│   ├── filesystem/                   # CWD-synced async dir scanner, notify watcher, disk usage, icon matcher, file/media/PDF loaders
│   ├── keyboard/                     # 19-layout parser, physical/virtual key mapper, 13 dead-key composer, shortcuts, password mode
│   ├── configuration/                # Typed TOML config/shortcuts/themes loader, validator, atomic saver, legacy eDEX JSON importer
│   └── security/                     # Shell escaping, path/symlink validation, file size/MIME guards, log redaction, privacy policy
├── docs/                             # Architecture, UI spec, security, roadmap & testing docs
├── tests/                            # Cross-crate integration tests & visual golden baselines
└── benchmarks/                       # Criterion microbenchmarks & live resource measurement scripts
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
  │zerta-sys_monitor│   │zerta-net_monitor│   │zerta-fs      │
  └────────┬────────┘   └────────┬────────┘   └──────┬───────┘
           │                     │                   │
           │             ┌───────┴────────┐          │
           │             ▼                ▼          │
           │      ┌──────────────┐ ┌──────────────┐  │
           └─────►│zerta-keyboard│ │zerta-security│◄─┘
                  └──────┬───────┘ └──────┬───────┘
                         │                │
                         └───────┬────────┘
                                 ▼
                          ┌──────────────┐
                          │  zerta-core  │  (zero heavy deps)
                          └──────────────┘
```

*(Note: `zerta-ui` depends only on read-only view-model traits/snapshots from `zerta-core` and domain crates; `zerta-app` wires all live services and command channels together.)*

---

## 3. Major Architectural Decisions & Rationale

### Decision 1: GUI & Rendering — `eframe` / `egui` + `wgpu` (with GLES/GL Fallback)
- **Choice**: `eframe` with `wgpu` backend configured with `wgpu::Backends::PRIMARY | wgpu::Backends::GL`.
- **Why**:
  - `egui`'s immediate-mode `Painter` provides direct pixel-exact vector drawing (`Shape::convex_polygon`, `PathShape`, dashed lines, custom skewed parallelogram tabs, augmented-ui chamfered polygons, 440-dot RAM grid, SmoothieChart-style streaming line graphs) without fighting retained widget CSS boxes.
  - `egui_wgpu::Callback` allows embedding a **native WGSL 3D render pass** directly inside the `mod_globe` panel rectangle for the ENCOM Globe (3,937 hex tiles + depth fog + intro sweep + satellites + pins) with zero offscreen readback overhead.
  - **Critical Hardware Adaptation**: Because the target Intel Haswell GPU emits `MESA-INTEL: warning: Haswell Vulkan support is incomplete`, configuring `wgpu` to include `Backends::GL` (and optionally supporting `eframe`'s `glow` feature or `ZERTA_RENDERER=gl|vulkan` override) guarantees reliable 60 FPS startup across both modern Vulkan GPUs and legacy Intel/OpenGL laptops.
- **Alternatives Considered**:
  - *Iced*: Good Elm architecture, but custom shader widgets and exact chamfered/skewed polygon layouts require more boilerplate than `egui::Painter` + `egui_wgpu::Callback`.
  - *Slint / GTK4*: Better for standard desktop apps, poor fit for custom sci-fi vector HUDs, 3D WebGL-equivalent globe, and GPU terminal grids.

### Decision 2: Terminal Emulation — `portable-pty` + `alacritty_terminal` (In-Process)
- **Choice**: `portable-pty` for cross-platform PTY allocation + `alacritty_terminal` (built on `vte`) for ANSI/VT/xterm-256color/truecolor grid state, alternate screen, mouse reporting, selection, and scrollback.
- **Why**:
  - Eliminates eDEX-UI's entire `ws` WebSocket server + localhost port pool (`3000..3005`), eliminating the single worst security vulnerability and cutting I/O latency to sub-millisecond in-process memory transfers.
  - `alacritty_terminal` is battle-tested against `nvim`, `ranger`, `tmux`, `htop`, `cmatrix`, and `neofetch`.
  - **Custom Terminal Renderer**: Renders `alacritty_terminal::Term::renderable_content()` directly onto `egui`'s `Painter` (or a dedicated `wgpu` glyph/rect quad batch if profiling warrants it), applying ZERTA's pure-Rust ANSI `colorFilter` pipeline (`grayscale().mix(theme, 0.3)` or theme chain).
  - **CWD & Foreground Process Tracking (Linux)**: Reads `/proc/<shell_pid>/cwd` via `std::fs::read_link` and queries foreground process group via `tcgetpgrp` / `/proc/<pid>/stat` + `/proc/<fg_pid>/comm` — **zero `ps` or `lsof` subprocess spawning**.

### Decision 3: Concurrency & Reactive Frame Pacing
- **Choice**: Tokio multi-threaded runtime (`worker_threads = min(num_cpus, 4)`) running background telemetry & I/O actors, sharing immutable snapshots to the UI thread via `tokio::sync::watch` channels (plus bounded `mpsc` channels for UI → Backend commands).
- **Frame Pacing**:
  - During active animations (boot sequence, globe rotation, streaming charts, key blink), UI schedules repaints at 60 FPS (`16.6ms`) or globe/chart cadence (`30–60 FPS`, configurable `target_fps`).
  - When minimized/unfocused or in low-power mode, polling throttles down cleanly to preserve battery and CPU.
  - Background telemetry tasks use **one shared collector** per subsystem so `processes()` is read once per 2s (1s while Active Processes modal is open), DMI hardware info is read **once at startup**, and network stats are read once per 1s.

### Decision 4: Configuration (TOML) & State Persistence (SQLite)
- **Choice**:
  - Human-edited config: **TOML** (`~/.config/zerta/config.toml`, `shortcuts.toml`, `themes/<name>.toml`) with strict `serde` schema validation and atomic temp-file + `rename` writes.
  - Legacy compatibility: Read-only **JSON importer** for eDEX-UI `.json` themes and `kb_layouts/*.json` (mapping known `injectCSS` snippets to safe `LayoutPreset` enums and stripping arbitrary CSS).
  - Structured application state: **SQLite** via `rusqlite` (`bundled` feature, WAL mode) at `~/.local/share/zerta/state.db` storing window geometry/fullscreen state, version history (`first_seen`, `last_seen`), recent detached FS bookmarks, and optional structured crash/audit records.

### Decision 5: Declarative Layout Presets Instead of `injectCSS`
- All 6 layout variants present across eDEX-UI's 21 themes (`Standard`, `NoType`, `Disrupted`, `FullType`, `TypeLeft`, `Focus`) are represented as an explicit Rust enum `LayoutPreset` with optional typed geometry overrides (`panel_width_ratio`, `show_keyboard`, `show_filesystem`, `show_headers`, `compact_keyboard`). This achieves 100% visual coverage of all 21 built-in themes with zero CSS parser or injection attack surface.

---

## 4. Core Module Interfaces & Data Contracts

### 4.1 `zerta-core`
- `Theme` / `ThemeColors` / `TerminalTheme` / `GlobeTheme` / `LayoutPreset` / `ColorFilterOp`
- `AppEvent` / `AppCommand` (enum for switching tabs, triggering shortcuts, changing theme/keyboard, opening modals, writing to active PTY)
- `StateDb` (SQLite wrapper with versioned schema migrations)
- `RingSeries<T, N>` (allocation-free time-series ring buffer for CPU & Network charts)

### 4.2 `zerta-terminal`
```rust
pub struct TerminalManager { /* up to 5 slots: [Option<TerminalSession>; 5] */ }
impl TerminalManager {
    pub fn spawn_tab(&mut self, slot: usize, spec: SessionSpec) -> Result<TabHandle, TerminalError>;
    pub fn write_input(&self, slot: usize, bytes: &[u8]) -> Result<(), TerminalError>;
    pub fn resize(&self, slot: usize, cols: u16, rows: u16) -> Result<(), TerminalError>;
    pub fn snapshot(&self, slot: usize) -> Option<TerminalRenderSnapshot>;
    pub fn cwd(&self, slot: usize) -> Option<PathBuf>;
    pub fn foreground_process(&self, slot: usize) -> Option<String>;
}
```
- PTY reader runs on a dedicated blocking thread per open tab (max 5 threads), feeding bytes directly into `alacritty_terminal::vte::ansi::Processor` behind a `parking_lot::Mutex` and calling `egui::Context::request_repaint()` on output (coalesced to prevent event storms under `cat /dev/urandom` or `cmatrix`).

### 4.3 `zerta-system_monitor`
- Emits `SystemSnapshot` via `watch::Receiver<Arc<SystemSnapshot>>`:
  - `hardware: HardwareInfo` (populated once: manufacturer, model, chassis, CPU brand, core count, GPU names)
  - `cpu: CpuSnapshot` (per-core loads, bank averages, min/current/max GHz, max temp °C, task count, 500ms history)
  - `memory: MemorySnapshot` (total, active, available, free, swap_total, swap_used, pre-quantized 440-slot counts)
  - `power: PowerSnapshot` (has_battery, state: `Charging | Wired | Discharging(u8) | DesktopOn`)
  - `uptime_secs: u64`
  - `gpu: Option<GpuSnapshot>` (utilization %, temp °C, VRAM used/total where Linux DRM/hwmon/NVML reports it)
  - `processes: Vec<ProcessEntry>` (sorted, optional name-grouped aggregation matching `excludeThreadsFromToplist`)

### 4.4 `zerta-network_monitor`
- Emits `NetworkSnapshot` via `watch::Receiver<Arc<NetworkSnapshot>>`:
  - `selected_iface: Option<String>`, `available_ifaces: Vec<String>`
  - `online: bool`, `local_ipv4: Option<IpAddr>`, `external_ipv4: Option<IpAddr>`, `ping_ms: Option<f32>`
  - `endpoint_geo: Option<GeoCoord>`
  - `active_peers: Vec<PeerGeo>` (from `/proc/net/tcp` + `/proc/net/tcp6` `ESTABLISHED` sockets mapped via local `maxminddb`)
  - `tx_bytes_total: u64`, `rx_bytes_total: u64`, `tx_mbps: f32`, `rx_mbps: f32` (using eDEX-UI's `bytes_per_sec / 125_000.0` formula for Mb/s visual parity)

### 4.5 `zerta-filesystem`
- Async actor owning `notify::RecommendedWatcher` + directory reader:
  - Debounces `notify` create/remove/rename events (ignoring pure content-modify events, matching eDEX-UI `#758`).
  - Produces sorted `DirSnapshot` (`Show disks`, `Go up`, dirs, symlinks, files, other) with pre-matched `IconId` from a compiled Rust extension/regex lookup table.
  - Computes mount space (`MountUsage`) via `sysinfo::Disks` / `statvfs` with exact `used / total * 100` math.
  - Exposes safe file-opening dispatch (`FileAction`: `CdInTerminal`, `InsertQuotedPath`, `OpenExternal`, `EditText`, `ViewImage`, `PlayMedia`, `ViewPdf`, `ApplyTheme`, `ApplyKeyboard`, `OpenSettings`, `OpenShortcuts`).

### 4.6 `zerta-keyboard`
- Loads all 19 keyboard layout definitions into `KeyboardLayout` structs.
- Tracks modifier states (`ctrl`, `shift`, `alt`, `caps_lock`, `fn_lock`), `password_mode`, `linked_to_term`, active/blink timers per key, and `DeadKeyState` (13 diacritics + Greek).
- Resolves physical key events (`winit::KeyCode` / text) to highlight matching virtual keys AND resolves virtual mouse/touch key presses into PTY byte sequences, modal text input edits, or `AppCommand` shortcut invocations.

### 4.7 `zerta-security`
- `zerta-security`:
  - `shell_quote_posix(path: &Path) -> Result<String, SecurityError>`: strictly single-quoted POSIX escaping (`'...'` with `'\''`) rejecting ASCII control characters (`\r`, `\n`, `\0`, `\x1b`).
  - `validate_shell_binary(path: &Path) -> Result<PathBuf, SecurityError>`: verifies executable regular file, no shell metacharacter command string injection.
  - `validate_open_file(path: &Path, max_bytes: u64) -> Result<ValidatedFile, SecurityError>`: canonicalizes with symlink-loop guards, checks regular file (rejects `/dev/*`, FIFOs, sockets), enforces size limit before reading into editor.
  - `PrivacyPolicy`: strict offline-first defaults (`allow_ping_probe = false`, `allow_external_ip_lookup = false`, `allow_update_check = false`, local-only user-provided GeoIP `.mmdb`), plus explicit `NetworkActivityDescriptor` reporting.
  - `LogRedactor`: redacts credentials/tokens/secrets before writing to logs.

### 4.8 Approved Font, Audio & Media Decisions
- **Typography**: Default UI typeface is **Saira** (`Saira Medium` / `Saira Light`, SIL OFL-1.1); terminals retain **Fira Code** and **Fira Mono** (SIL OFL-1.1); proprietary United Sans is never redistributed; custom user fonts load from `~/.config/zerta/fonts/`.
- **Optional Audio Feature**: Workspace defines optional Cargo feature `audio` (disabled by default during initial development; Linux builds with `--features audio` require optional host package `libasound2-dev`). `zerta-core::audio` provides `AudioCue`, `AudioConfig`, `AudioBackend`, and `NullAudioBackend` ready for Phase 7 activation.
- **Media Viewers**: Native Image Viewer, Text Editor, Audio Player, and PDF Reader (`hayro` where supported). Video defaults to preview + system external media player launcher; embedded GStreamer/FFmpeg playback is strictly behind an optional `video` feature flag.

---

## 5. Performance & Resource Budget Targets

| Metric | Original eDEX-UI (Typical) | ZERTA Target | Architectural Enabler |
|---|---|---|---|
| **Idle RAM (RSS)** | 350 – 650 MB | **50 – 150 MB** | Single Rust process, no V8/Chromium/Node cluster, LRU-cached SVG icons |
| **Active RAM (5 tabs + viewers)** | 600 – 1,200 MB | **150 – 350 MB** | Bounded 1,500-line scrollbacks, capped file viewer buffers, shared telemetry `Arc` |
| **UI Frame Rate** | 30–60 FPS (janky on low-end CPU) | **60 FPS** | GPU-batched `egui`/`wgpu` + native WGSL globe + zero DOM layout thrashing |
| **Idle CPU (4-thread Haswell)** | 12 – 25% | **< 3–5%** | Direct `/proc` reads (zero subprocess forks), demand-driven redraws, 30 FPS globe option |
| **Cold Startup (`--nointro`)** | 3 – 6 seconds | **< 500 ms** | Native binary init, lazy icon rasterization, cached DMI probe |

*(All performance numbers for ZERTA will be empirically measured on the host hardware in Phase 8 and reported honestly.)*
