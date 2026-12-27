# ZERTA — Complete Feature Inventory & Parity Matrix

> [!NOTE]
> **Historical Phase 2 Reference Baseline:** This parity matrix tracks original eDEX-UI v2.2.8 capabilities mapped during Phase 2 design. Starting in `v0.1.3` through **`v0.1.11`**, ZERTA intentionally evolved beyond legacy eDEX-UI parity by removing the on-screen virtual keyboard (`KB-01`..`KB-07`), consolidating the 21 themes / 6 presets into **5 curated VERDAMT Obsidian themes** and **`Command` / `Zen` layouts** with a collapsible Inspector Rail, adding the `Ctrl+Shift+P` Command Palette, switching to windowed-first defaults (`v0.1.10`), and adding OSC 4/10/11/12 + undercurl fidelity (`v0.1.11`). See [`docs/USER_GUIDE.md`](USER_GUIDE.md) and [`CHANGELOG.md`](../CHANGELOG.md) for current `v0.1.11` features.

**Document Status:** Historical Baseline (Phase 2 — Upstream Parity Matrix)  
**Target:** 100% functional feature coverage and visual fidelity relative to eDEX-UI v2.2.8, rebranded strictly as **ZERTA**, with documented security and legal improvements where original mechanisms are unsafe or non-redistributable.

### Parity Status Legend
- **Exact Native Parity**: Reimplemented natively in Rust with equivalent UX, behavior, and appearance.
- **Security-Hardened Equivalent**: Same user-facing capability, engineered without the original's security vulnerability (e.g., direct PTY instead of unauthenticated WebSocket; safe quoting instead of raw shell string interpolation).
- **Legally Clean Equivalent**: Same aesthetic/functional role while respecting copyright/licensing (e.g., OFL-1.1 font default in place of proprietary House Industries United Sans; ZERTA branding).
- **Enhanced (Opt-In)**: Requested in ZERTA specification (e.g., GPU monitoring where supported) without disturbing default layout parity.

---

## A. Terminal & Multi-Session Shell

| ID | Feature | Original Behavior (eDEX-UI v2.2.8) | ZERTA Parity Strategy | Target Phase |
|---|---|---|---|---|
| `TERM-01` | Real PTY shell integration | `node-pty` spawning configured shell (`bash` / `powershell.exe`) with `--login` default or custom `shellArgs` | **Security-Hardened Equivalent**: In-process `portable-pty` paired with `alacritty_terminal` (zero localhost WebSockets) | Phase 5 |
| `TERM-02` | Clean login shell environment | `shell-env` + `TERM=xterm-256color`, `COLORTERM=truecolor`, `TERM_PROGRAM`, custom `env` overrides | **Exact Native Parity**: Captures login env; exports `TERM=xterm-256color`, `COLORTERM=truecolor`, `TERM_PROGRAM=ZERTA`, `TERM_PROGRAM_VERSION` | Phase 5 |
| `TERM-03` | Multiple sessions & 5 slanted tabs | 1 primary tab (`MAIN SHELL` / `MAIN - <proc>`) + 4 spawnable tabs (`EMPTY` → `#N - <proc>`), skewed `35°` tab headers | **Exact Native Parity**: Up to 5 concurrent sessions with identical skewed tab strip; clicking `EMPTY` spawns new session in current CWD | Phase 5 |
| `TERM-04` | Session lifecycle & primary exit | Closing primary tab exits app; closing tabs 2–5 resets slot to `EMPTY` and switches to previous active tab | **Exact Native Parity**: Preserved (with configurable guard against accidental exit if desired) | Phase 5 |
| `TERM-05` | Dynamic resize & refit | `FitAddon` + aspect-ratio col/row heuristics, resizes PTY `TIOCSWINSZ` on window/panel resize | **Exact Native Parity**: Exact cell-metric calculation from actual monospace glyph metrics in `egui`/`alacritty_terminal` | Phase 5 |
| `TERM-06` | Full ANSI, 256-color & TrueColor | `xterm.js` VT100/xterm-256color/24-bit RGB, curses/TUI apps (`nvim`, `ranger`, `htop`, `cmatrix`, `neofetch`), mouse events | **Exact Native Parity**: `alacritty_terminal` full VT/CSI/OSC/SGR/alt-screen/mouse-reporting support | Phase 5 |
| `TERM-07` | Terminal color filter pipeline | Default `grayscale().mix(themeColor, 0.3)` for base 16 ANSI colors; customizable `colorFilter` chains (`negate`, `grayscale`, `lighten`, `darken`, `saturate`, `desaturate`, `whiten`, `blacken`, `fade`, `opaquer`, `rotate`, `mix`) | **Exact Native Parity**: Pure-Rust color transform pipeline matching `color` JS math on all 16 ANSI slots | Phase 5 |
| `TERM-08` | Unicode, wide glyphs & font ligatures | `xterm-addon-ligatures`, Fira Mono (Nerd Font) / Fira Code | **Exact Native Parity**: UTF-8 / East-Asian wide-char support + shaping/ligature support when using Fira Code | Phase 5 |
| `TERM-09` | Scrollback & mouse/touch scroll | 1,500 lines scrollback, mouse wheel and touch drag vertical scrolling | **Exact Native Parity**: Configurable scrollback (default 1,500 lines), mouse wheel + touch scroll | Phase 5 |
| `TERM-10` | Cursor styles & blinking | `block`, `underline`, `bar` styles + `cursorBlink` toggle | **Exact Native Parity**: Full theme-driven cursor rendering | Phase 5 |
| `TERM-11` | Clipboard copy & paste | `Ctrl+Shift+C` (copies selection & clears), `Ctrl+Shift+V` (pastes clipboard into PTY) | **Exact Native Parity**: Native Wayland/X11 clipboard (`arboard`/`egui` clipboard) + bracketed paste safety | Phase 5 |
| `TERM-12` | Live CWD & foreground process tracking | Linux `/proc/<pid>/cwd` + `ps` subprocess every 1s; falls back to detached mode if unreadable | **Security-Hardened Equivalent**: Direct `/proc/<pid>/cwd` + `tcgetpgrp` / `/proc/<fg_pid>/comm` without spawning `ps`/`lsof` | Phase 5 |
| `TERM-13` | Welcome banner | Bold line on Tab 0: `Welcome to eDEX-UI vX.Y.Z - Electron v...` | **Legally Clean Equivalent**: Bold line on Tab 0: `Welcome to ZERTA v0.1.0 - Rust Native` | Phase 5 |
| `TERM-14` | Experimental IP-to-Globe hook | Regex scans terminal output for IPv4 addresses and adds temporary 3s connected marker on globe when `experimentalGlobeFeatures` enabled | **Exact Native Parity** (opt-in setting, disabled by default) | Phase 6 |

---

## B. System Monitoring (`PANEL | SYSTEM` — Left Column)

| ID | Feature | Original Behavior (eDEX-UI v2.2.8) | ZERTA Parity Strategy | Target Phase |
|---|---|---|---|---|
| `SYS-01` | Digital Clock (`mod_clock`) | `HH : MM : SS` in `United Sans Light` (`4vh`), 24h default or 12h with `AM`/`PM` suffix, 1s update | **Exact Native Parity** (with OFL squared-sans default font) | Phase 6 |
| `SYS-02` | Sysinfo Bar (`mod_sysinfo`) | 4 columns: Year + `MON DD`, `UPTIME` (`DdHH:MM` with 50%-opacity separators), `TYPE` (`linux`/`macOS`/`win`), `POWER` (`CHARGE`/`WIRED`/`XX%`/`ON`) | **Exact Native Parity**: Direct `/proc/uptime` + `/sys/class/power_supply` (or `starship-battery`) | Phase 6 |
| `SYS-03` | Hardware Inspector (`mod_hardwareInspector`) | 3 columns: `MANUFACTURER`, `MODEL` (deduplicated against manufacturer/chassis, trimmed to 2 words), `CHASSIS` | **Exact Native Parity**: Cached once at startup from `/sys/class/dmi/id/` (no needless 20s polling) | Phase 6 |
| `SYS-04` | CPU Usage Dual-Bank Charts (`mod_cpuinfo`) | Header `CPU USAGE` + truncated CPU brand; 2 streaming line charts splitting cores `#1..N/2` and `#(N/2+1)..N` with per-core traces (`1.7px`), `Avg. XX%` readouts, 500ms sampling | **Exact Native Parity**: High-precision 60 FPS interpolated ring-buffer chart matching SmoothieChart scroll speed (`50 ms/px`) | Phase 6 |
| `SYS-05` | CPU Footer Telemetry | 4 stats under dashed rule: `TEMP` (`XX°C`, or `CORES` on Windows), `SPD` (`X.XXGHz`), `MAX` (`X.XXGHz`), `TASKS` (total process count) | **Exact Native Parity**: `/sys/class/hwmon` / `sysinfo::Components` + `/proc/cpuinfo` / `cpufreq` + process count | Phase 6 |
| `SYS-06` | RAM 440-Dot Matrix (`mod_ramwatcher`) | Header `MEMORY` + `USING X.X OUT OF Y.Y GiB`; 40×11 shuffled dot grid with 3 states: Active (`1.0` alpha), Available/Cached (`0.3` alpha), Free (`0.1` alpha), 1.5s cadence | **Exact Native Parity**: Fixed deterministic/session-shuffled 440-cell grid rendered in single GPU draw call (no 440 DOM nodes) | Phase 6 |
| `SYS-07` | Swap Usage Bar | `SWAP` label + animated progress bar with right endcap tick + `X.X GiB` text | **Exact Native Parity**: Reads `/proc/meminfo` / `sysinfo` swap metrics | Phase 6 |
| `SYS-08` | Top 5 Processes (`mod_toplist`) | Header `TOP PROCESSES` + `PID \| NAME \| CPU \| MEM`; top 5 sorted by `(cpu*100 + mem)`, optional thread/same-name aggregation (`excludeThreadsFromToplist`), 2s update | **Exact Native Parity**: Single shared process snapshot (eliminates duplicate `processes()` polling) | Phase 6 |
| `SYS-09` | Active Processes Modal | Clicking `mod_toplist` opens draggable modal with 8 sortable columns (`PID`, `Name`, `User`, `CPU`, `Memory`, `State`, `Started`, `Runtime DD:HH:MM:SS`), ascending/descending/default 3-state toggle, 1s live refresh | **Security-Hardened Equivalent**: Native egui table (zero HTML injection from malicious process names) | Phase 6 |
| `SYS-10` | GPU Telemetry (where supported) | Not present in eDEX-UI v2.2.8 (explicitly requested in ZERTA prompt Section 6.B) | **Enhanced (Opt-In)**: Read Linux DRM/hwmon (`/sys/class/drm/card*/device/hwmon`) & optional NVML; surfaced in Hardware Inspector / dedicated tooltip or toggleable sub-row without breaking 100% default layout fidelity | Phase 6 |

---

## C. Network Monitoring (`PANEL | NETWORK` — Right Column)

| ID | Feature | Original Behavior (eDEX-UI v2.2.8) | ZERTA Parity Strategy | Target Phase |
|---|---|---|---|---|
| `NET-01` | Network Status (`mod_netstat`) | Header `NETWORK STATUS` + `Interface: <iface>`; auto-selects first external `up` IPv4 interface with MAC or honors `settings.iface`; shows `STATE` (`ONLINE`/`OFFLINE`), `IPv4`, `PING` (`XXms`) | **Security-Hardened Equivalent (Offline-First)**: Local interface inspection always active; `allow_ping_probe = false` and `allow_external_ip_lookup = false` by default, both explicitly configurable with clear UI activity indicators | Phase 6 |
| `NET-02` | External IP & GeoIP Resolution | Calls `https://myexternalip.com/json` every 20s and auto-downloads MaxMind GeoLite2 DB via `geolite2-redist` | **Security-Hardened Equivalent (Offline-First)**: Loads only user-provided local `GeoLite2-City.mmdb` (never auto-downloads DBs); external IP lookup disabled by default (`allow_external_ip_lookup = false`) and strictly opt-in | Phase 6 |
| `NET-03` | Connectivity Latency Probe | TCP connect to `pingAddr:80` (default `1.1.1.1`) every 2s with 1900ms timeout | **Security-Hardened Equivalent (Offline-First)**: Async Tokio TCP connect probe disabled by default (`allow_ping_probe = false`); explicitly configurable target host/port and interval | Phase 6 |
| `NET-04` | 3D World View Globe (`mod_globe`) | ENCOM Globe (3,937 hex/pent tiles, depth fog, 2s intro sweep lines + tile drop-in, 45s rotation, 6 orbiting satellites, local endpoint marker+pin, live `ESTABLISHED` peer pins every 3s, `ENDPOINT LAT/LON` header, dimmed `OFFLINE` overlay) | **Exact Native Parity**: Custom WGSL 3D pipeline via `egui_wgpu::Callback` reading `grid.json` tiles + Linux `/proc/net/tcp` & `/proc/net/tcp6` active connection scanner | Phase 6 |
| `NET-05` | Network Traffic Mirrored Charts (`mod_conninfo`) | Header `NETWORK TRAFFIC` + live `UP X.XX DOWN Y.YY` (Mb/s: `bytes_per_sec / 125000`); subheader `TOTAL` + `XX OUT, YY IN`; dual mirrored streaming line graphs (top = up `0..+max`, bottom = down `0..-max`, synchronized Y-axis, grid lines, right-edge numeric labels, `OFFLINE` overlay) | **Exact Native Parity**: Native ring-buffer mirrored chart matching `70 ms/px`, `5000ms` grid lines, 3 vertical sections, synchronized symmetric Y-scale | Phase 6 |

---

## D. Filesystem Visualization & Built-In Viewers (`FILESYSTEM` — Bottom Left)

| ID | Feature | Original Behavior (eDEX-UI v2.2.8) | ZERTA Parity Strategy | Target Phase |
|---|---|---|---|---|
| `FS-01` | CWD-Synchronized Directory Browser | Follows active terminal tab's CWD; watches directory for create/delete/rename events (1s debounce); supports detached navigation when tracking unavailable | **Exact Native Parity**: `notify` crate watcher + clean permission-denied error state (no permanent bricking when entering one unreadable folder) | Phase 7 |
| `FS-02` | Grid View & List View (`Ctrl+Shift+L`) | Grid: `8.5vh × 8.5vh` icon + truncated name; List: 1-row entries with icon, name (32%), type (15%), human size (10%), modified timestamp (38%) | **Exact Native Parity**: Full virtualized grid/list view (smooth even on directories with 10,000+ files!) | Phase 7 |
| `FS-03` | Dotfiles Toggle (`Ctrl+Shift+H`) | Hidden files rendered at 70% opacity when shown, completely hidden when `hideDotfiles=true`; header prepends `dotfiles hidden - ` | **Exact Native Parity** | Phase 7 |
| `FS-04` | Special Sorting & Entries | Folders → Symlinks → Files → Other (alphabetical within group); prepends `Show disks` and `Go up` (unless at root `/`); distinct styling (bold dir, regular file, underlined symlink, italic other) | **Exact Native Parity** | Phase 7 |
| `FS-05` | File-Type SVG Icons | 1,664 SVG icons + 2,415 regex matchers + custom app icons (`themesDir`, `kblayoutsDir`, `theme`, `kblayout`, `settings`, `shortcuts`) | **Exact Native Parity**: Pre-compiled Rust matcher table (`RegexSet` / extension hashmap — 100× faster) + cached `resvg` icon rasterizer tinted with active theme RGB | Phase 7 |
| `FS-06` | Block Devices / Disks View | Clicking `Show disks` displays mounted disks/USB/ROM with double border and `EXIT DISPLAY` footer button; clicking a mount navigates there | **Exact Native Parity**: Reads mounted block devices from `sysinfo::Disks` + `/sys/block/*/removable` | Phase 7 |
| `FS-07` | Mount Space Bar | Footer `Mount <mount> used XX%` + progress bar with scanning animation while calculating (fixes upstream inverted fallback ratio bug) | **Exact Native Parity** | Phase 7 |
| `FS-08` | Click / Modifier Actions | Click dir → `cd` in terminal (or navigate if detached); Shift+Click → insert path into terminal; Ctrl+Click → open in external OS app; Click ZERTA theme/kb/settings → hot-apply or open modal | **Security-Hardened Equivalent**: POSIX shell-escaped quoting (`shlex` / single-quote escaping) for `cd` and path insertion so filenames with `"`, `$()`, backticks, or spaces can NEVER execute arbitrary commands | Phase 7 |
| `FS-09` | Staggered Reveal Animation | Each item fades in with 30ms stagger + `folder.wav` audio tick | **Exact Native Parity** (capped stagger for huge dirs so 500-file folders don't take 15s) | Phase 7 |
| `FS-10` | Fuzzy CWD Search (`Ctrl+Shift+F`) | Draggable modal with search box, top 5 matches (prefix-prioritized), Up/Down/Enter/click selection, inserts quoted path into terminal | **Security-Hardened Equivalent**: Properly shell-escaped path insertion | Phase 7 |
| `FS-11` | Built-in Text File Editor Modal | Clicking UTF-8 text file opens editable textarea modal + `Save to Disk` button | **Security-Hardened Equivalent**: Native egui code/text editor widget with file-size cap (e.g., 10 MB), binary detection, and atomic save (zero XSS) | Phase 7 |
| `FS-12` | Built-in Image Viewer Modal | Clicking image file opens modal displaying image (`max 50vw × 50vh`) | **Exact Native Parity**: `image` crate decoded to egui texture (PNG, JPEG, GIF, WebP, BMP, SVG) | Phase 7 |
| `FS-13` | Built-in Audio/Video Media Player Modal | Custom-skinned play/pause, progress scrub, `HH:MM:SS`, triangular volume wedge, mute, fullscreen auto-hide controls | **Approved Native + Optional Video**: Native Rust audio player (`symphonia`+`rodio` under optional `audio` feature); video defaults to modal preview + external OS media player launcher, with optional `video` (GStreamer/FFmpeg) feature flag (never mandatory) | Phase 7 |
| `FS-14` | Built-in PDF Document Reader Modal | Modal with zoom in/out (50%–200%), prev/next page, page counter (`pdfjs-dist`) | **Exact Native Parity** via pure-Rust `hayro` PDF renderer (evaluated against feature requirements in Phase 7) | Phase 7 |

---

## E. Virtual Keyboard (`KEYBOARD` — Bottom Right)

| ID | Feature | Original Behavior (eDEX-UI v2.2.8) | ZERTA Parity Strategy | Target Phase |
|---|---|---|---|---|
| `KB-01` | 19 Multi-Language Layouts | 19 JSON layouts (`en-US`, `en-GB`, `en-DVORAK`, `en-COLEMAK`, `en-WORKMAN`, `en-NORMAN`, `de-DE`, `fr-FR`, `fr-BEPO`, `es-ES`, `es-LAT`, `it-IT`, `pt-BR`, `da-DK`, `sv-SE`, `hu-HU`, `nl-BE`, `tr-TR-Q`, `tr-TR-F`), 5 rows, 65–66 keys | **Exact Native Parity**: Full support for all 19 layouts (including fixed `en-WORKMAN` JSON) + user custom layouts | Phase 7 |
| `KB-02` | Faithful Key Geometry & Legends | L-shaped ISO split `ENTER` across `row_1`/`row_2`, outlined `SPACEBAR`, SVG arrow icons, corner sub-legends (`h2` shift top-left, `h3` alt bottom-right, `h5` altshift top-right, `h4` fn), dynamic Shift/Caps/Fn legend swap | **Exact Native Parity**: Custom egui keyboard painter preserving exact ratios and active modifier legend swapping | Phase 7 |
| `KB-03` | Physical Keyboard Mirroring | Physical `keydown`/`keyup` highlights matching on-screen key (`active` solid fill → `blink` 100ms), handles AltGr quirk, plays `stdin.wav` / `granted.wav` (Enter) | **Exact Native Parity**: Wired directly to `winit`/egui physical key events | Phase 7 |
| `KB-04` | Mouse & Multi-Touch Input | Click/touch sends key/control sequence to terminal (or active modal input when detached); hold-to-repeat (400ms delay, 70ms repeat); modifier hold for Ctrl/Shift/Alt; toggle for Caps/Fn | **Exact Native Parity** | Phase 7 |
| `KB-05` | 13 Dead-Key Diacritics & Greek Mode | Circumflex, Trema, Acute, Grave, Caron, Bar, Breve, Tilde, Macron, Cedilla (fixing stuck-on bug), Overring, Greek, Iota-subscript | **Exact Native Parity**: Clean finite-state dead-key composer with unit tests for every mapping | Phase 7 |
| `KB-06` | Password Mode (`Ctrl+Shift+P`) | Dims keyboard to 50% opacity, hides cursor over keyboard, suppresses key highlight/blink and stdin/stdout SFX | **Exact Native Parity** | Phase 7 |
| `KB-07` | On-Screen Shortcut Dispatch | Modifier combos pressed on virtual keyboard trigger app shortcuts and shell command shortcuts (fixing upstream unquoted `writelr`/`write` bug) | **Exact Native Parity** | Phase 7 |

---

## F. Visual Effects, Theming, Audio & Windowing

| ID | Feature | Original Behavior (eDEX-UI v2.2.8) | ZERTA Parity Strategy | Target Phase |
|---|---|---|---|---|
| `VIS-01` | 21 Built-in Themes & 6 Layout Presets | 21 themes (`tron`, `blade`, `nord`, `matrix`, `apollo`, `chalkboard`, `cyborg`, `interstellar`, `navy`, `red`, plus `-notype`, `-disrupted`, `-fulltype`, `-typeleft`, `-focus`, `-colorfilter`, `-ligatures` variants) | **Security-Hardened Equivalent**: All 21 themes ported cleanly to TOML (plus legacy JSON importer); 6 layout presets (`Standard`, `NoType`, `Disrupted`, `FullType`, `TypeLeft`, `Focus`) replace unsafe `injectCSS` | Phase 4 |
| `VIS-02` | Live Theme Hot-Switch | Triggered by clicking theme in filesystem or saving settings (originally reloaded whole page) | **Enhanced Parity**: Instant in-memory theme switch with zero terminal session disruption! | Phase 4 |
| `VIS-03` | Boot Log & Title Glitch Intro | 85-line scrolling kernel-style boot log (rebranded for **ZERTA**, preserving Arch Linux Easter egg) + centered `ZERTA` logo flash & horizontal split derezzer glitch animation + `Welcome back, <user>` greeter + staggered panel/keyboard entrance | **Legally Clean Equivalent**: Rebranded `ZERTA` boot sequence & exact animation timings; skippable via `--nointro` or `nointro = true` | Phase 7 |
| `VIS-04` | Augmented-UI Chamfered Chrome | Diagonal `bl-clip`/`tr-clip` on `main_shell` & modals, `bl-rect`/`r-clip` on error modals, `r-rect`/`b-rect` on warning modals, panel title ticks, module top-border corner ticks, dot-grid background | **Exact Native Parity**: Reusable vector polygon border/clip primitives in `crates/ui` | Phase 4 |
| `VIS-05` | Aspect-Ratio Responsive Layouts | Dedicated rules for 16:9 (default), 16:10, 21:9 (64:27), 5:4 & 4:3 (auto-hides filesystem on narrow ratios) | **Exact Native Parity**: Parametric layout solver in `crates/ui` | Phase 4 |
| `VIS-06` | Fullscreen, Windowed & Aspect Lock | `forceFullscreen`, `allowWindowed` (`F11` toggle), `keepGeometry` (16:9 aspect enforcement in windowed mode), `monitor` selection, `nocursor` | **Exact Native Parity** via `winit`/`eframe` viewport commands | Phase 4 |
| `VIS-07` | 13 Audio Sound Effects | `alarm`, `denied`, `error`, `expand`, `folder`, `granted`, `info`, `keyboard`, `panels`, `scan`, `stdin`, `stdout`, `theme` WAV files; `audio`, `audioVolume`, `disableFeedbackAudio` | **Exact Native Parity**: Non-blocking audio mixer thread (gated behind feature/ALSA confirmation; see `DEPENDENCY_ANALYSIS.md`) | Phase 7 |
| `VIS-08` | Multi-Modal Draggable Windows | `info`, `warning`, `error`, `custom` modals with z-ordering, drag-by-titlebar with 50% accent translucent highlight, close blink animation | **Exact Native Parity**: Custom egui Area/Window chrome | Phase 4 |

---

## G. Configuration, Shortcuts & System Integration

| ID | Feature | Original Behavior (eDEX-UI v2.2.8) | ZERTA Parity Strategy | Target Phase |
|---|---|---|---|---|
| `CFG-01` | Persistent Settings (26 keys) | `settings.json` in `userData` + in-app Settings Editor modal (Save, Reload, Restart, Open in External Editor) | **Exact Native Parity**: Typed TOML (`~/.config/zerta/config.toml`) + live Settings modal (no legacy Electron `port` or `experimentalFeatures` needed; adds privacy & GPU options) | Phase 3 / 7 |
| `CFG-02` | Configurable Shortcuts (14 defaults) | `shortcuts.json`: `COPY`, `PASTE`, `NEXT_TAB`, `PREVIOUS_TAB`, `TAB_1..5`, `SETTINGS`, `SHORTCUTS`, `FUZZY_SEARCH`, `FS_LIST_VIEW`, `FS_DOTFILES`, `KB_PASSMODE`, `DEV_DEBUG`, `DEV_RELOAD`, plus custom `shell` command macros | **Security-Hardened Equivalent**: Scoped strictly to focused window (no invasive OS-wide global hotkey hijacking!), persisted in `shortcuts.toml`, viewable/editable in Shortcuts modal | Phase 7 |
| `CFG-03` | Single-Instance Lock | Electron `requestSingleInstanceLock()` | **Exact Native Parity**: File lock (`flock` / `fs2`) in XDG runtime/cache dir | Phase 4 |
| `CFG-04` | Persistent State & Version Log | `lastWindowState.json`, `versions_log.json` | **Exact Native Parity**: Stored atomically in SQLite (`~/.local/share/zerta/state.db`) alongside crash/session metadata | Phase 3 |
| `CFG-05` | CLI Flags | `--nointro`, `--nocursor` | **Exact Native Parity**: `clap` CLI parser (`--nointro`, `--nocursor`, `--theme`, `--windowed`, `--config`, `--version`) | Phase 4 |
| `CFG-06` | Update Checker | Unsolicited HTTPS request to `api.github.com` on every launch | **Security-Hardened Equivalent**: Disabled by default (strictly opt-in privacy setting); if enabled, validates URL scheme (`https://` only) and never interpolates raw HTML | Phase 7 |
