# ZERTA — Technical Analysis of Reference Implementation (eDEX-UI v2.2.8)

> [!NOTE]
> **Historical Phase 2 Reference Baseline:** This document records the original reverse-engineering analysis of archived upstream `eDEX-UI v2.2.8` prior to ZERTA's implementation. For ZERTA's current `v0.1.11` **VERDAMT Obsidian** architecture (9 workspace crates, 5 curated themes, `Command`/`Zen` layouts + Inspector Rail, virtual keyboard removed in `v0.1.3`), see [`docs/RUST_ARCHITECTURE.md`](RUST_ARCHITECTURE.md), [`docs/USER_GUIDE.md`](USER_GUIDE.md), and [`CHANGELOG.md`](../CHANGELOG.md).

**Document Status:** Historical Baseline (Phase 2 — Upstream Research)  
**Reference Repository:** `https://github.com/GitSquared/edex-ui.git`  
**Inspected Commit / Tag:** `04a00c4` (`v2.2.8-2-g04a00c4`, repository archived October 18, 2021)  
**Reference License:** GNU General Public License v3.0 (`GPL-3.0`)  
**Target Product Identity:** **ZERTA** (binary: `zerta`, window title: `ZERTA`)

---

## 1. Executive Summary

The original eDEX-UI is a fullscreen, cross-platform terminal emulator, real-time system/network monitor, filesystem browser, and touch-friendly virtual keyboard inspired by the *TRON: Legacy* ENCOM boardroom graphics and Seena Burns' `DEX-UI`. While visually iconic and rich in interactive feedback, its implementation relies on a discontinued 2021 Electron 12 / Chromium 89 / Node.js 14 stack with severe architectural inefficiencies and critical security defects.

This document records the complete technical reverse engineering of eDEX-UI's runtime architecture, process topology, module inventory, data pipelines, polling cadences, upstream bugs, and host environment baseline to inform the clean-room, Rust-native design of **ZERTA**.

---

## 2. Target Hardware & Platform Baseline

Engineering constraints established prior to architecture design (ensuring smooth performance even on constrained Linux laptops):

| Component | Target Baseline | Engineering Implication for ZERTA |
|---|---|---|
| **OS / Distro** | Debian / Ubuntu-based Linux x86_64 | Standard `.deb` & portable `.tar.gz` packaging targets; modern systemd/Wayland/X11 userland |
| **Kernel** | Modern Linux 6.x+ x86_64 | Full `/proc`, `/sys`, `inotify`, `netlink`, PTY support |
| **CPU Class** | Low-power Dual-Core x86_64 (2 cores / 4 threads) | Bounded background thread pools; strict idle CPU discipline |
| **Memory Class** | 4 GiB RAM class | Makes 50–150 MB idle RAM target essential; low-RAM Cargo build profiles supported |
| **Storage** | Standard HDD / SSD | Fast incremental asset loading and compact release binaries |
| **GPUs** | Modern Vulkan + legacy integrated OpenGL GPUs | `wgpu` MUST enable automatic fallback from Vulkan to GLES/OpenGL (`Backends::PRIMARY \| Backends::GL`) for GPUs with incomplete Vulkan support |
| **Display Session** | Wayland & X11 | Native Wayland + X11 windowing support via `winit`/`eframe` |
| **Rust Toolchain** | Rust `>= 1.95` (`stable-x86_64-unknown-linux-gnu`) | Modern Rust stable with `clippy`, `rustfmt`, `cargo-audit`, and `cargo-deny` |
| **C Compiler / Build** | Standard GCC/Clang + `pkg-config` | Bundled `rusqlite` compilation; optional `libasound2-dev` for `--features audio` |
| **System Libraries** | Wayland, X11/XCB, OpenGL/EGL/Vulkan, `xkbcommon`, `fontconfig` | Runtime graphics/windowing stack; optional ALSA headers only when `--features audio` is enabled |

---

## 3. Original eDEX-UI Process & Runtime Architecture

eDEX-UI splits execution across **four process categories** orchestrated by Electron 12:

```
┌─────────────────────────────────────────────────────────────────────────┐
│ Electron Main Process (src/_boot.js)                                    │
│  • Single-instance lock, config bootstrapping & asset mirroring         │
│  • Resolves shell via `which` + `shell-env`                             │
│  • Hosts primary Terminal Server (node-pty + ws on port 3000)           │
│  • Spawns up to 4 extra Terminal Servers (ports 3002..3005) on demand   │
│  • IPC channels: log, ttyspawn, terminal_channel-<port>,                │
│    systeminformation-call, get/setThemeOverride, get/setKbOverride      │
└───────────────────┬───────────────────────────────┬─────────────────────┘
                    │ Node `cluster.fork()`         │ Electron IPC +
                    │ (min(cpus-1, 7) workers)      │ WebSocket ws://127.0.0.1:300x
                    ▼                               ▼
┌────────────────────────────────────┐  ┌─────────────────────────────────┐
│ Cluster Workers (src/_multithread) │  │ Chromium Renderer (ui.html +    │
│  • 1..7 Node child processes       │  │ src/_renderer.js + 18 classes)  │
│  • Round-robin dispatch of         │  │  • nodeIntegration: true        │
│    `systeminformation` calls       │  │  • contextIsolation: false      │
│  • JSON serialize/deserialize IPC  │  │  • @electron/remote enabled     │
│    on every poll response          │  │  • xterm.js + WebGL addon       │
└────────────────────────────────────┘  │  • Three.js WebGL ENCOM Globe   │
                                        │  • SmoothieChart 2D canvases    │
                                        │  • Howler.js WebAudio           │
                                        │  • PDF.js worker                │
                                        └─────────────────────────────────┘
```

### 3.1 Startup & Lifecycle Sequence (`src/_boot.js` → `src/_renderer.js`)

1. **Bootstrap (`_boot.js`)**:
   - Registers global `uncaughtException` handler showing native error dialog and killing active PTYs.
   - Acquires `app.requestSingleInstanceLock()` (hard exit if another instance exists).
   - Deletes `http_proxy` / `https_proxy` env vars (workaround for internal WebSocket connection issues).
   - Appends Chromium switches: `ignore-gpu-blocklist`, `enable-gpu-rasterization`, `enable-video-decode`.
   - Creates `userData` directory and default files if absent: `settings.json`, `shortcuts.json`, `lastWindowState.json`.
   - **Mirrors** all bundled `themes/`, `kb_layouts/`, and `fonts/` into `userData` on **every** startup (overwriting user edits to built-in filenames).
   - Updates `versions_log.json` (`firstSeen` / `lastSeen` timestamps).
2. **Shell & PTY Initialization (`app.on('ready')`)**:
   - Resolves `settings.shell` using `which` (default `bash` on Unix, `powershell.exe` on Windows).
   - Captures login shell environment via `shell-env`, injecting `TERM=xterm-256color`, `COLORTERM=truecolor`, `TERM_PROGRAM=eDEX-UI`, `TERM_PROGRAM_VERSION`, plus user `settings.env`.
   - Spawns primary `Terminal` server (`node-pty` + `ws.Server` on `settings.port`, default `3000`). If the primary PTY exits, the entire application quits (`app.quit()`).
   - Initializes `_multithread.js` cluster pool (`min(os.cpus().length - 1, 7)` workers).
   - Reserves 4 extra terminal slots on ports `port + 2` through `port + 5` (skipping `port + 1`).
3. **Window Creation (`createWindow`)**:
   - Selects monitor by `settings.monitor` index or primary display; adds `+1px` to width/height.
   - Launches frameless fullscreen `BrowserWindow` (`backgroundColor: '#000000'`), loads `file://.../ui.html`.
   - Blocks `new-window` (delegates to `shell.openExternal`) and `will-navigate` (prevents navigating away from `ui.html`).
4. **Renderer Boot & Choreography (`_renderer.js`)**:
   - Loads `settings.json`, `shortcuts.json`, `lastWindowState.json`, CLI overrides (`--nointro`, `--nocursor`), and theme/keyboard hotswitch overrides via IPC.
   - Injects `@font-face` (`FontFace` API) and dynamic `<style class="theming">` CSS variables + `theme.injectCSS`.
   - Initializes `AudioManager` (Howler.js).
   - Unless `nointro`: plays 85-line `boot_log.txt` scrolling animation → plays `displayTitleScreen()` with glitch/derezzer effect → waits for fonts → runs `initUI()`.
   - `initUI()` orchestrates timed panel expansion, virtual keyboard wave-in, `Welcome back, <user>` greeter, left/right module instantiation with 500ms staggered fade-in, primary `Terminal` client attach, `FilesystemDisplay` mount, and `UpdateChecker` GitHub query.

---

## 4. Complete Module & Class Inventory (`src/classes/`)

| Class File | Lines | Role | Data Source / Dependencies | Update Cadence |
|---|---:|---|---|---|
| `terminal.class.js` | 489 | Dual-role: PTY+WS server (`Main`) & xterm.js client (`Renderer`) | `node-pty`, `ws`, `xterm` (+ `attach`, `fit`, `ligatures`, `webgl`), `color`, `/proc/<pid>/cwd`, `lsof`, `ps` | Event-driven I/O; 1000ms CWD/process poll when output occurs; 10s refit guard |
| `filesystem.class.js` | 742 | Directory viewer, disk browser, mount usage bar, file/media/PDF/editor launcher | Node `fs`, `fs.watch`, `si.blockDevices()`, `si.fsSize()`, `mime-types`, `file-icons.json` (1,664 icons), `file-icons-match.js` (2,415 lines) | `fs.watch` debounced to 1000ms tick + CWD change |
| `keyboard.class.js` | 1,291 | On-screen tactile & hardware-mirrored virtual keyboard + shortcuts + dead keys | 19 `kb_layouts/*.json`, DOM `keydown`/`keyup`/touch/mouse events | Event-driven; 400ms hold delay, 70ms repeat, 100ms blink |
| `modal.class.js` | 186 | Draggable augmented-UI modal manager (`info`, `warning`, `error`, `custom`) | `nanoid`, `augmented-ui`, mouse/touch drag listeners | Event-driven |
| `audiofx.class.js` | 73 | Sound effects controller (13 WAV assets) with no-op Proxy fallback | `howler` (`Howl`, `Howler`) | Event-driven (stdout throttled >30ms) |
| `clock.class.js` | 54 | Digital `HH:MM:SS` clock (12h/24h) | JS `Date` | 1000ms |
| `sysinfo.class.js` | 139 | Year/Date, Uptime (`DdHH:MM`), OS Type, Battery/Power status | `os.platform()`, `os.uptime()`, `si.battery()` | Date: midnight; Uptime: 60s; Battery: 3s |
| `hardwareInspector.class.js` | 51 | System Manufacturer, Model, Chassis type | `si.system()`, `si.chassis()` | 20s (static hardware info polled needlessly!) |
| `cpuinfo.class.js` | 190 | CPU brand, dual core-bank SmoothieCharts, Temp/Cores, Min/Max GHz, Task count | `si.cpu()`, `si.currentLoad()`, `si.cpuTemperature()`, `si.processes()`, `smoothie` | Load: 500ms (30 FPS chart); Speed: 1s; Temp: 2s; Tasks: 5s |
| `ramwatcher.class.js` | 90 | Shuffled 40×11 (440-dot) RAM map (Active/Available/Free) + Swap progress bar | `si.mem()` | 1500ms |
| `toplist.class.js` | 246 | Top 5 processes widget + clickable 8-column sortable Active Processes modal | `si.processes()` | Toplist: 2s; Modal: 1s while open |
| `netstat.class.js` | 186 | Interface status, Online/Offline, external IPv4, TCP port-80 ping, GeoIP loader | `si.networkInterfaces()`, `https://myexternalip.com/json`, TCP `net.Socket` connect, `geolite2-redist` + `maxmind` | 2s (external IP every 10th tick = 20s) |
| `locationGlobe.class.js` | 241 | 3D rotating hex-tiled globe, 6 satellites, endpoint pin/marker, ESTABLISHED connection pins | `encom-globe.js` (Three.js r68+ bundle), `grid.json` (3,937 tiles), `si.networkConnections()`, `netstat.geoLookup` | Render: ~30 FPS (`setTimeout` + `rAF`); Loc: 1s; Conns: 3s |
| `conninfo.class.js` | 96 | Dual mirrored upload/download SmoothieCharts (MB/s) + total OUT/IN bytes | `si.networkStats(iface)`, `smoothie`, `pretty-bytes` | Poll: 1s; Chart render: 40 FPS |
| `fuzzyFinder.class.js` | 135 | Modal fuzzy filename search in current directory (`Ctrl+Shift+F`) | `fsDisp.cwd` | Event-driven |
| `docReader.class.js` | 96 | Modal PDF viewer with zoom (50%–200%) & prev/next pagination | `pdfjs-dist` (`pdf.js` + `pdf.worker.js`) | Event-driven |
| `mediaPlayer.class.js` | 182 | Custom-skinned HTML5 `<audio>`/`<video>` player modal with scrub/volume/fullscreen | Chromium HTML5 media decoders + `file-icons.json` | Event-driven (`timeupdate`) |
| `updateChecker.class.js` | 74 | Checks GitHub `/repos/GitSquared/edex-ui/releases/latest` at startup | Node `https`, `Modal` | Once at startup |

---

## 5. Performance Bottlenecks in Original eDEX-UI

Analyzing the codebase reveals why eDEX-UI routinely consumes **350–700 MB RAM** and **10–25% continuous CPU** even while idle (visible even in the official reference screenshots where `edex-ui` processes consume 16–23% CPU!):

1. **Multi-Process Electron + Cluster Bloat**: Electron Main + Chromium GPU + Chromium Renderer + up to 7 forked Node.js `_multithread.js` cluster processes (on a 4-thread CPU: 3 Node worker processes!) each carry a full V8 heap (~30–60 MB each).
2. **Duplicate System Polling**:
   - `cpuinfo.class.js` polls `si.processes()` every 5s solely for `data.all` while `toplist.class.js` independently polls `si.processes()` every 2s (and 1s in modal).
   - `hardwareInspector.class.js` re-polls immutable DMI/chassis info (`si.system()` + `si.chassis()`) every 20 seconds forever.
   - `cpuinfo.class.js` calls full `si.cpu()` every 1s just to update current/max speed.
   - `systeminformation` on Linux spawns external shell subcommands (`ps`, `lsof`, `ss`/`netstat`, `dmidecode`, `df`) under the hood for several calls.
3. **Per-Second Subprocess Forking in Terminal**: `terminal.class.js` calls `child_process.exec("ps -o comm --no-headers --sort=+pid -g ${pid} | tail -1")` after terminal output every 1s (and `lsof` on macOS).
4. **Local WebSocket Serialization Loop**: Every keystroke and PTY output chunk travels `node-pty` → Main process → `ws` WebSocket TCP loopback → Chromium Renderer → `xterm.js`.
5. **Continuous High-Frequency Canvas/DOM Redraws**:
   - 4 independent `SmoothieChart` animation loops (2× CPU at 30 FPS, 2× Net at 40 FPS) + Three.js WebGL globe at 30 FPS + `xterm-addon-webgl` canvas.
   - 440 individual DOM `<div>` elements mutated via `setAttribute` every 1.5s for the RAM dot matrix.
   - `file-icons-match.js` evaluates up to **2,415 sequential JavaScript `RegExp.test()` calls per file** in a directory!

---

## 6. Upstream Bugs & Quirks Identified (Not to Reproduce in ZERTA)

During code inspection, we identified several concrete upstream bugs in eDEX-UI v2.2.8:

1. **`ws` `verifyClient` Set `.length` Bug (`terminal.class.js:413`)**: `this.wss.clients` is a JS `Set` (`.size`, not `.length`), so `this.wss.clients.length >= 1` is always `false` — failing to enforce single-client exclusivity (see `SECURITY_ANALYSIS.md`).
2. **Malformed Keyboard Layout JSON (`src/assets/kb_layouts/en-WORKMAN.json:434`)**: Missing closing `}` or comma around line 434 causes strict JSON parsers to fail.
3. **Stuck Cedilla Dead Key (`keyboard.class.js:433`)**: Sets `this.container.dataset.isNextCedilla = "true"` instead of `"false"` after applying cedilla, locking cedilla permanently on.
4. **ReferenceError in On-Screen Shell Shortcuts (`keyboard.class.js:369`)**: `let fn = (cut.linebreak) ? writelr : write;` omits string quotes around `"writelr"` / `"write"`, crashing when triggered from the virtual keyboard.
5. **Nord Theme Key Mismatch (`src/assets/themes/nord.json:12-19`)**: Uses `lightBlack`..`lightWhite` instead of `brightBlack`..`brightWhite` expected by `terminal.class.js:116-123`, silently dropping bright ANSI palette overrides.
6. **Uncaught Exception in RAM Watcher (`ramwatcher.class.js:40`)**: `if (data.free + data.used !== data.total) throw ...` throws fatal errors on kernels/configurations where memory accounting diverges.
7. **Inverted Disk Usage Fallback Math (`filesystem.class.js:516`)**: Fallback computes `(fsBlock.size / fsBlock.used) * 100` instead of `(fsBlock.used / fsBlock.size) * 100`.
8. **Window Geometry Aspect-Ratio Bug (`_renderer.js:1138`)**: When `size[0] < size[1]`, sets width to `size[1]` and height to `size[1] * 9 / 16` abruptly; also hardcodes `960x540` on `leave-full-screen`.
9. **Double PDF Document Load (`docReader.class.js:8,88`)**: Calls `pdfjsLib.getDocument(path)` twice independently.
10. **Theme Change Requires Full Page Reload (`_renderer.js:560`)**: Forces `window.location.reload(true)`, tearing down and re-attaching UI state rather than live theme hot-swapping.

---

## 7. Key Architectural Takeaways for ZERTA

- **Single Native Process**: Replacing Electron + Chromium + Node cluster + WebSocket PTY servers with a single Rust binary (`eframe`/`egui`/`wgpu` + `tokio` + `portable-pty` + `alacritty_terminal`) eliminates ~80% of memory overhead and the entire Electron/WebSocket attack surface.
- **Unified Telemetry Service**: A single async monitoring engine reading Linux `/proc` & `/sys` + `sysinfo` once per cadence and publishing immutable `Arc` snapshots removes all duplicate polling and subprocess forks.
- **Native WGSL Globe**: Re-implementing ENCOM Globe's exact 3,937-tile sphere, depth-fog shader, intro sweep, pins, markers, and 6 satellites directly in WGSL via `egui_wgpu::Callback` achieves 100% visual fidelity at a fraction of WebGL's cost.
- **Zero-Arbitrary-CSS Declarative Layouts**: All 6 layout variations achieved via `injectCSS` across the 21 built-in themes can be faithfully modeled as strongly typed, safe layout presets (`Standard`, `NoType`, `Disrupted`, `FullType`, `TypeLeft`, `Focus`).
