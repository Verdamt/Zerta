# ZERTA — Implementation Roadmap (Phases 1–9 & `0.1.x` Consolidation)

**Document Status:** Phases 1–9 Delivered (`v0.1.0`) · `0.1.x` Consolidation Complete (`v0.1.11`, 9 Crates, 149/149 Tests)  
**Methodology:** Incremental, compilation-checked, visually and functionally verified phases. No phase advances until its exit criteria pass on real hardware.

> [!NOTE]
> **Post-Phase 9 Evolution (`v0.1.1` → `v0.1.11`):** The table below preserves the historical Phases 1–9 (`v0.1.0`) delivery ledger verbatim. After `v0.1.0`, `v0.1.3` (Phase 3A) introduced the **VERDAMT Obsidian** redesign (consolidating to **9 workspace crates** by removing `crates/keyboard`, **5 curated themes**, `Command` + `Zen` layouts, collapsible Inspector Rail, `Ctrl+Shift+P` Command Palette, and sub-second intro), and `v0.1.4`–`v0.1.11` completed security hardening, `< 1 ms` DRM/Vulkan pre-probe, Linux packaging (`.deb`, `.AppImage`, `.tar.gz`, AUR templates), windowed-first defaults, modern PTY fidelity (`OSC 4/10/11/12`, `CSI 14t`, `DECSET 1004`, wavy `undercurl`), and **149/149** workspace tests (+12 audio, 1M CI fuzz). See [`CHANGELOG.md`](../CHANGELOG.md) and [`docs/migration-0.2.0.md`](migration-0.2.0.md) for the upcoming `0.2.x` roadmap.

---

## Historical Phase 1–9 Ledger (`v0.1.0` Milestone)

| Phase | Name | Status | Primary Milestone |
|---|---|---|---|
| **Phase 1** | Acquisition | **COMPLETED** | Environment verified, `edex-ui-reference/` cloned untouched, `ZERTA/` initialized as independent Git repo |
| **Phase 2** | Research & Reverse Engineering | **COMPLETED** | Full source, CSS, theme, keyboard, asset/license, and security audits completed |
| **Phase 3** | Architecture & Scaffolding | **COMPLETED** | Workspace `Cargo.toml`, 10 crates, `LICENSE`/`THIRD_PARTY_NOTICES.md`, `core`, `configuration`, and `security` crates implemented & verified (`fmt`, `clippy`, 41 tests, `cargo audit`, `cargo deny`) |
| **Phase 4** | Visual Foundation | **COMPLETED** | `eframe 0.38.1` / `egui 0.38.1` / `wgpu 30.0.2` (+GL fallback verified live on Wayland), bundled SIL OFL-1.1 Saira/Fira fonts + `~/.config/zerta/fonts/`, dot grid, 21 themes + 6 layout presets, augmented-ui chrome, slanted 5-tab bar, draggable multi-modals, 54/54 tests |
| **Phase 5** | Terminal Engine | **COMPLETED** | In-process `portable-pty 0.9` + `alacritty_terminal 0.26` (zero listening sockets), 5 slanted tabs, ANSI/256/truecolor/`colorFilter` renderer, 1,500-line scrollback, mouse selection & SGR/X10 reporting, `Ctrl+Shift+C`/`V` + safe bracketed paste, direct Linux `/proc` CWD & `tpgid` tracker, 69/69 tests |
| **Phase 6** | System & Network Monitoring | **COMPLETED** | Unified Tokio `zerta-system-monitor` & offline-first `zerta-network-monitor` actors, Clock, Sysinfo, HardwareInspector (+ DRM/hwmon GPU tooltip), Cpuinfo dual `50 ms/px` charts, 440-dot RAM matrix + Swap bar, Toplist + sortable 8-column `Active Processes` modal, Netstat, native 3D WGSL ENCOM Globe (3,937 MIT `grid.json` tiles, 6 satellites, peer pins), Conninfo mirrored `70 ms/px` charts, 82/82 tests |
| **Phase 7** | Remaining Features & Polish | **COMPLETED** | CWD-synced Filesystem (`notify` + 1,664 SVG icons + Grid/List/Disks), safe Fuzzy/Text/Image/PDF(`hayro`)/Media/Settings/Shortcuts modals, 19-layout Virtual Keyboard + 13 dead keys + Password Mode, ZERTA boot log & glitch intro, 13 WAV SFX (`--features audio`), app icons & desktop launcher, 101/101 tests |
| **Phase 8** | Verification & Benchmarking | **COMPLETED** | Adversarial security audit suite (`phase8_security_audit`, 107/107 tests, 0 `unsafe`, 0 listening sockets), `cargo audit`/`deny` (0 advisories), visual & 64-feature parity report (`docs/VISUAL_PARITY_REPORT.md`), constrained 4 GiB RAM Linux benchmarks (`benchmarks/RESULTS.md`: 39 MB release binary, 142.8 MiB live GUI RSS, 0.796 µs/file icon match, 58.4 MiB/s VT parser) |
| **Phase 9** | Release & Packaging | **COMPLETED** | Linux x86_64 `.deb` + `.tar.gz` + AppImage-ready `ZERTA.AppDir` packaging scripts (`packaging/`), `--features audio` release binary (43 MB), `SHA256SUMS.txt`, `docs/USER_GUIDE.md`, clean install/launch verification, local desktop launcher updated, tagged `v0.1.0` |

---

## Detailed Phase Breakdown & Exit Gates

### Phase 3 — Architecture & Workspace Scaffolding
- **Deliverables**:
  - Root `Cargo.toml` workspace + 10 crate manifests (`app`, `core`, `ui`, `terminal`, `system_monitor`, `network_monitor`, `filesystem`, `keyboard`, `configuration`, `security`).
  - `LICENSE` (GPL-3.0), `THIRD_PARTY_NOTICES.md`, `README.md`, `CHANGELOG.md`, `.gitignore`, `deny.toml`.
  - Core types in `zerta-core` (Theme, ColorFilter, LayoutPreset, RingSeries, SQLite `StateDb`).
  - `zerta-configuration` (TOML schema + 21 built-in theme assets + legacy JSON importer + atomic writes).
  - `zerta-security` (`shell_quote_posix`, `validate_shell_binary`, `validate_open_file`, `PrivacyPolicy`, `LogRedactor`) with unit tests.
- **Exit Gate**: `cargo check --workspace`, `cargo test --workspace`, and `cargo clippy --workspace --all-targets -- -D warnings` pass cleanly.

### Phase 4 — Visual Foundation
- **Deliverables**:
  - `zerta-app` CLI (`--nointro`, `--nocursor`, `--theme`, `--windowed`), single-instance lock, `tracing` init, `eframe`/`wgpu` startup with Vulkan → GLES/GL fallback verified live on Linux Wayland.
  - Font loader (bundled SIL OFL-1.1 fonts: **Saira Medium / Light**, **Fira Mono**, **Fira Code** + `~/.config/zerta/fonts/` custom user font override).
  - Dot-grid background renderer (`2.04vh` tile).
  - `ViewportUnits` responsive layout solver supporting 16:9, 16:10, 21:9, 4:3, 5:4 and all 6 `LayoutPreset`s (`Standard`, `NoType`, `Disrupted`, `FullType`, `TypeLeft`, `Focus`).
  - Augmented-UI chamfered polygon border/clip primitives (`tr-clip`, `bl-clip`, `bl-rect`, `r-clip`, `r-rect`, `b-rect`), section title bars with downward ticks, module dividers with upward ticks.
  - Draggable multi-modal window framework (`info`, `warning`, `error`, `custom`).
  - Live instant theme switching across all 21 built-in themes.
- **Exit Gate**: Window launches on Wayland/X11 at 60 FPS; placeholder HUD matches eDEX-UI panel proportions across all 6 layout presets and 4 aspect ratios.

### Phase 5 — Terminal Subsystem
- **Deliverables**:
  - `zerta-terminal`: `portable-pty` session pool (slots 0–4) + `alacritty_terminal` VT state + Tokio/blocking reader threads with coalesced repaints.
  - Skewed `35°` 5-tab bar (`MAIN SHELL` / `MAIN - <proc>` / `EMPTY` / `#N - <proc>`), tab creation, switching, and close semantics.
  - Custom terminal cell renderer supporting bold/italic/underline/inverse, 16/256/truecolor, `colorFilter` pipeline, block/underline/bar blinking cursor, mouse selection, mouse reporting (for `nvim`/`htop`/`ranger`), wheel & touch scrollback (1,500 lines), and `Ctrl+Shift+C`/`V` clipboard.
  - Direct Linux `/proc/<pid>/cwd` and `/proc/<pid>/stat` + `tpgid` foreground process tracking (zero `ps`/`lsof` subprocesses) with graceful detached fallback.
- **Exit Gate**: Interactive `bash`/`zsh`, `neofetch`, `nvim`, `htop`, `cmatrix`, and `ranger` run cleanly across 5 concurrent tabs; terminal resize updates `LINES`/`COLUMNS` accurately; zero listening network sockets confirmed.

### Phase 6 — System & Network Monitoring
- **Deliverables**:
  - `zerta-system_monitor` unified Tokio actor + left column widgets:
    - `Clock` (12h/24h), `Sysinfo` (Date, Uptime, OS Type, Battery/Power), `HardwareInspector` (cached DMI Manufacturer/Model/Chassis + optional GPU summary).
    - `Cpuinfo` dual-bank streaming line charts (`50 ms/px`, per-core traces, `Avg. XX%`, `TEMP`/`SPD`/`MAX`/`TASKS`).
    - `RAMwatcher` 40×11 shuffled 440-dot matrix (Active/Available/Free opacities) + animated Swap progress bar.
    - `Toplist` top-5 table + clickable draggable 8-column sortable `Active Processes` modal (with thread/name grouping toggle).
  - `zerta-network_monitor` unified Tokio actor + right column widgets:
    - `Netstat` interface selection, Online/Offline state, local/opt-in external IPv4, async TCP connect latency probe.
    - `LocationGlobe` native WGSL 3D shader via `egui_wgpu::Callback`: 3,937 hex/pent tiles from `grid.json`, depth fog, 2s intro sweep lines + tile drop-in, 45s orbit, 6 constellation satellites, endpoint marker+pin, `/proc/net/tcp*` `ESTABLISHED` peer pins via local `maxminddb`, dimmed `OFFLINE` overlay, plus opt-in terminal IP extraction hook.
    - `Conninfo` dual mirrored upload/download streaming graphs (`70 ms/px`, synchronized symmetric Y-scale, grid lines + labels, `TOTAL OUT/IN`, `OFFLINE` overlay).
- **Exit Gate**: All 9 monitoring widgets match reference screenshots visually and update smoothly with < 5% idle CPU.

### Phase 7 — Filesystem, Virtual Keyboard, Animations, Audio & Configuration
- **Deliverables**:
  - `zerta-filesystem` + Filesystem panel: CWD auto-tracking, `notify` watcher, Grid/List views, dotfiles toggle, 1,664 compiled SVG icons (LRU raster cache) + ZERTA special icons, `Show disks` view + `EXIT DISPLAY`, mount usage bar with scanning animation, 30ms staggered reveal, safe POSIX-quoted click/Shift+click/Ctrl+click actions.
  - Built-in Modals: `FuzzyFinder` (`Ctrl+Shift+F`), safe Text File Editor, Image Viewer, PDF Reader (`hayro`), Media Player (native audio under optional `audio` feature; video preview + external player default with optional `video` feature), `Settings` Editor modal (live apply + TOML save), `Shortcuts` modal.
  - `zerta-keyboard` + Virtual Keyboard panel: all 19 layouts (including repaired `en-WORKMAN`), split ISO Enter, outlined Spacebar, arrow SVGs, physical keyboard live mirroring (`active`/`blink`), mouse/touch hold-repeat, all 13 dead-key diacritics + Greek (cedilla bug fixed), Password Mode (`Ctrl+Shift+P`), modal detach/reattach.
  - Boot choreography: ZERTA-branded 85-line boot log + Arch Easter egg + `ZERTA` derezzer title glitch + `Welcome back, <user>` greeter + staggered panel/keyboard entrance.
  - Audio SFX mixer (13 WAV cues, master/volume/feedback toggles, activated under optional `--features audio` when host provides `libasound2-dev`).
- **Exit Gate**: End-to-end feature parity checklist in `FEATURE_INVENTORY.md` passes manual & automated verification.

### Phase 8 — Verification, Security Audit & Benchmarking
- **Deliverables**:
  - Side-by-side visual comparison against all 4 reference screenshots (`tron`, `blade`, `tron-disrupted`, `nord`/`cyborg-focus`) documenting any intentional differences (branding, OFL UI font).
  - Full unit, integration, adversarial security, and visual regression test execution.
  - `cargo audit` & `cargo deny check` zero high/critical advisories.
  - Measured performance report on constrained 4 GiB RAM Linux hardware (idle RAM, active RAM, FPS, idle CPU %, cold startup latency).
- **Exit Gate**: Zero critical/high security defects; all tests and lints green; honest benchmark report recorded.

### Phase 9 — Linux Packaging & Release
- **Deliverables**:
  - Release build profile (`lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`).
  - Linux packaging: `.deb` (`cargo-deb` or standard `dpkg-deb`), portable AppImage, and `.tar.gz` release archive with `.desktop` entry and ZERTA multi-resolution PNG/SVG icons.
  - Complete user installation guide, theming/keyboard guide, `CHANGELOG.md`, and `THIRD_PARTY_NOTICES.md`.
- **Exit Gate**: Clean install & launch test from packaged artifact on Linux Mint / Ubuntu.
