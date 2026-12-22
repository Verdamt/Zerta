# ZERTA — Dependency, Asset & Licensing Analysis

**Document Status:** Updated through Phase 7 (Filesystem, Virtual Keyboard, Viewers, Boot Choreography & Optional Native Audio Verified)  
**ZERTA License Obligation:** GNU General Public License v3.0 (`GPL-3.0`), preserving original copyright and attribution notices for all derivative/reused components from eDEX-UI.

---

## 1. Original eDEX-UI Dependency Audit & Native Rust Replacements

### 1.1 Original Runtime Dependencies (`edex-ui-reference/src/package.json`)

| Original npm Package | Version | Role in eDEX-UI | ZERTA Rust Replacement | Improvement / Note |
|---|---|---|---|---|
| `electron` + `@electron/remote` | `12.1.0` / `1.2.2` | Chromium + Node desktop shell | `eframe` + `egui` + `wgpu` | Eliminates Chromium/V8 (~400 MB RAM) and RCE surface |
| `node-pty` | `0.10.1` | Native C++ PTY binding | `portable-pty` (from WezTerm) | Pure-Rust PTY API, maintained, cross-platform |
| `ws` | `7.5.5` | Localhost WebSocket PTY bridge | **REMOVED** (in-process channels) | Eliminates Critical `SEC-REF-01` network RCE |
| `xterm` + 4 addons (`attach`, `fit`, `ligatures`, `webgl`) | `4.14.1` | Browser terminal emulator | `alacritty_terminal` (+ `vte`) + native egui/wgpu grid painter | Battle-tested native VT/ANSI emulator, zero JS overhead |
| `systeminformation` + `osx-temperature-sensor` | `5.9.7` | OS telemetry via Node & shell commands | `sysinfo` + direct Linux `/proc` & `/sys` readers | Zero subprocess spawning, shared single collector |
| `smoothie` | `1.35.0` | HTML5 Canvas streaming charts | Custom `zerta-ui` ring-buffer `Painter` charts | Exact visual parity, GPU-batched, zero canvas GC |
| `augmented-ui` | `1.1.2` | CSS clip-path chamfered borders | Custom `zerta-ui` polygon border renderer | Exact 45° clip & notch polygons natively |
| `howler` | `2.2.3` | WebAudio SFX playback | `rodio` + `symphonia` (or `cpal` feature-gated) | Native low-latency audio mixer (see Section 4 for ALSA dev dep) |
| `color` | `3.2.1` | ANSI color filter math (`grayscale`/`mix`/`rotate`) | Pure-Rust HSL/RGB color module in `zerta-core` | Exact parity with `colorFilter` pipeline, zero deps |
| `maxmind` + `geolite2-redist` | `4.3.2` / `2.0.4` | GeoIP `.mmdb` reader + auto-downloader | `maxminddb` (local DB only; no silent downloads) | Privacy-safe, zero network surprises |
| `pdfjs-dist` | `2.11.338` | PDF document viewer | `hayro` (pure Rust) or optional `pdfium-render` | See Section 2.2 tradeoffs |
| `mime-types` | `2.1.33` | File extension → MIME lookup | `mime_guess` + content magic (`infer`) | Faster and safer binary detection |
| `pretty-bytes` | `5.6.0` | Human-readable byte formatting | Pure-Rust formatter (`humansize` or ~20 LoC in `core`) | Zero overhead |
| `shell-env` + `which` + `username` | `3.0.1` / `2.0.2` / `5.1.0` | Shell PATH/env, executable lookup, username | `which` + `whoami` + login env probe | Native Rust |
| `signale` | `1.4.0` | Console logging | `tracing` + `tracing-subscriber` | Structured, redacted, async-safe logging |
| `nanoid` | `3.1.30` | Modal/IPC IDs | Atomic `u64` monotonic IDs / `uuid` | Zero collisions, zero crypto confusion |
| `tail` | `2.2.4` | Unused in active `src/` (legacy dep) | **REMOVED** | Dead dependency eliminated |

*(Build-only root dependencies `electron-builder`, `electron-rebuild`, `clean-css`, `terser`, `node-json-minify`, `node-abi`, `cson-parser` are all replaced natively by `cargo` + Linux packaging tooling.)*

---

## 2. Third-Party Asset Licensing Audit (eDEX-UI Reference)

Per Prompt Section 5 and Section 10, every bundled asset category in `edex-ui-reference` was audited directly from its source/binary metadata:

| Asset Category | Files in Reference | Inspected License / Copyright | Legal Reuse Status for ZERTA |
|---|---|---|---|
| **Core Source & Themes / KB Layouts / Boot Log** | `src/assets/themes/*.json` (21), `kb_layouts/*.json` (19), `boot_log.txt` | **GPL-3.0** — Copyright © 2017–2021 Gabriel "Squared" Saillard | **Allowed under GPL-3.0** with copyright notice & modification notice preserved (ZERTA rebranded) |
| **Audio Sound Effects** | `src/assets/audio/*.wav` (13 files, 2.1 MB total) | **GPL-3.0** (in repository; composed by IceWolf for eDEX-UI v2.1+) | **Allowed under GPL-3.0** with attribution to IceWolf & Gabriel Saillard preserved |
| **Terminal Fonts (`fira_mono`, `fira_code`)** | `fira_mono.woff2` (`FuraMono NF` v3.111), `fira_code.woff2` (v1.207) | **SIL Open Font License 1.1 (OFL-1.1)** — Mozilla Foundation, Telefonica S.A., Carrois Corporate, Nikita Prokopov | **Allowed** — redistribute original `.ttf`/`.otf` (note: `egui` loads `.ttf`/`.otf`, not `.woff2`, so we use official OFL `.ttf` releases or decompress OFL woff2 with OFL license preserved) |
| **UI Display Fonts (`united_sans_light`, `united_sans_medium`)** | `united_sans_light.woff2`, `united_sans_medium.woff2` | **PROPRIETARY / COMMERCIAL** — `Copyright 2006 House Industries / Brand Design Co., Inc. All Rights Reserved.` (Tal Leming, `houseindustries.com/license`) | **DO NOT REDISTRIBUTE!** Replaced as approved with **Saira** (`Saira Medium` / `Saira Light`, **SIL OFL-1.1**), retaining **Fira Code** & **Fira Mono** (SIL OFL-1.1) for terminals and allowing user-installed custom fonts in `~/.config/zerta/fonts/`. |
| **ENCOM Globe Data & Shader Logic** | `src/assets/misc/grid.json` (3,937 tiles), `src/assets/vendor/encom-globe.js` | **MIT License** — Rob "arscan" Scanlon (`encom-globe`), Three.js (MIT), hexasphere.js (MIT), Pusher Color (MIT) | **Allowed** — MIT is GPL-3.0 compatible; preserve Rob Scanlon MIT copyright notice in `THIRD_PARTY_NOTICES.md` |
| **File Icons Bundle** | `src/assets/icons/file-icons.json` (1,664 SVGs) generated from 6 git submodules | Mixed open licenses: `file-icons/atom` & `source` (MIT), `Font-Awesome` brands (CC-BY-4.0), `DevOpicons` (MIT), `MFixx` (MIT), `bytesize-icons` (MIT), plus custom eDEX SVGs (GPL-3.0) | **Allowed with attribution** — verify CC-BY-4.0 / MIT notices in `THIRD_PARTY_NOTICES.md` (GPL-3.0 is compatible with MIT; for CC-BY-4.0 icons, include attribution notice and consider pure-MIT/GPL fallback set if strict GPL-only cleanliness is preferred) |
| **Branding / Logos** | `media/logo.png`, `logo.svg`, `icon.icns`, `icon.ico`, `linuxIcons/*` | eDEX-UI product branding | **DO NOT REUSE** — ZERTA requires independent ZERTA branding & icons |

---

## 3. Recommended Rust Crate Stack & License Compatibility

All selected crates use permissive licenses (`MIT`, `Apache-2.0`, `BSD-3-Clause`, `ISC`, `MPL-2.0`, `Zlib`) that are **100% compatible with GPL-3.0** distribution.

| Domain | Recommended Crate(s) | Purpose | License | Risk / Notes |
|---|---|---|---|---|
| **GUI Framework** | `eframe 0.38.1`, `egui 0.38.1` (`default-features = false`, `wgpu`/`wayland`/`x11`/`clipboard`) | Desktop window, immediate-mode vector HUD, slanted tabs, modals | MIT / Apache-2.0 | Verified live on Wayland + Intel Haswell via automatic GL fallback (`Mesa Intel HD Graphics 4400 [Gl]`) |
| **GPU / 3D Rendering** | `wgpu 30.0.2`, `egui-wgpu 0.38.1`, `glam 0.34.4`, `bytemuck 1.25.2` | Native GPU UI rendering & 3D WGSL ENCOM Globe shader (3,937 tiles, 15,745 triangles) | MIT / Apache-2.0 | Configured with `wgpu::Backends::PRIMARY \| wgpu::Backends::GL` (auto-selects hardware GL over software `llvmpipe` on Haswell) |
| **Async Runtime** | `tokio 1.55.0` (`rt-multi-thread`, `net`, `time`, `sync`, `io-util`) | Telemetry collectors, async TCP ping, TLS external IP probe, FS watcher bridge | MIT | Bounded worker threads (`1..=4`) |
| **Terminal PTY** | `portable-pty 0.9.0` | Native in-process PTY allocation, `TIOCSWINSZ` resize, `tcgetpgrp` leader lookup | MIT | Zero localhost WebSockets; verified clean in `cargo deny` & `cargo audit` |
| **Terminal Emulator** | `alacritty_terminal 0.26.0` (`vte 0.15.0`) | Full VT100/xterm-256color/truecolor/alt-screen/1,500-line scrollback/selection/mouse modes | Apache-2.0 | Decoupled from Alacritty's renderer; paired with ZERTA's hybrid `egui` cell renderer |
| **System Monitoring** | `sysinfo 0.40.5` | Cross-platform CPU, RAM, swap, disks, processes, components | MIT | Augmented with direct Linux `/proc` & `/sys` helpers (DMI, battery, GPU DRM/hwmon, `cpufreq`, `tpgid`) |
| **Network & GeoIP** | `maxminddb 0.34.0`, `tokio-rustls 0.26.6`, `rustls 0.23.49` (`ring 0.17.14`), `rustls-native-certs 0.8.5`, `rustls-pki-types 1.16.0` | Local `.mmdb` GeoIP lookup; strictly opt-in HTTPS external IP lookup | ISC / MIT / Apache-2.0 | Direct `tokio-rustls` + `ring` avoids `reqwest`/`aws-lc-sys` (no CMake build, no `MIT-0`, no system `libssl-dev`) |
| **Filesystem & Icons** | `notify 9.0.1`, `resvg 0.51.0` (`usvg`, `tiny-skia`), `regex 1.13.2`, `mime_guess 2.0.5`, `infer 0.22.0`, `image 0.25.10` (`png`/`jpeg`/`gif`/`webp`/`bmp`/`ico`) | 1s debounced FS watcher, 1,664-SVG icon rasterizer + LRU cache, O(1)+`RegexSet` icon matcher, native image viewer | CC0-1.0 / MIT / Apache-2.0 | `default-features = false` on `resvg` & `image` avoids fontdb/rayon/avif bloat |
| **PDF Reader** | `hayro 0.10.0` (`vello_cpu 0.4.0`, `hayro-syntax 0.10.0`, `hayro-interpret 0.10.0`) | Pure-Rust in-app PDF reader modal (`FS-14`, 50%–200% zoom, multi-page nav) | Apache-2.0 / MIT | `#![forbid(unsafe_code)]`; avoids shipping a 20 MB C++ `libpdfium.so` |
| **Audio SFX / Media** | `rodio 0.23.0` (`playback`, `wav`, `mp3`, `flac`, `vorbis`, `mp4` via `symphonia 0.5.5`, feature-gated `audio`) | 13 embedded GPL-3.0 WAV UI sound effects + native in-app Audio Media Player modal (`FS-13`) | MIT / Apache-2.0 / MPL-2.0 | Optional `--features audio` (off by default); requires `libasound2-dev` on Linux; verified live with ALSA 1.2.11 |
| **Config & CLI** | `serde`, `toml`, `serde_json`, `clap`, `directories` | TOML config/themes/shortcuts, legacy JSON import, CLI flags, XDG dirs | MIT / Apache-2.0 | Zero hand-rolled parsers |
| **Database** | `rusqlite` (`0.44+`, `features = ["bundled"]`) | SQLite state store (window state, version log, telemetry/bookmarks) | MIT | `bundled` compiles patched SQLite >= 3.54.0 via host `gcc` (remediating `RUSTSEC-2026-0459` / `CVE-2026-119375`); zero system `libsqlite3-dev` needed |
| **Concurrency & Sync** | `parking_lot`, `std::fs::File::try_lock`, `jiff 1.1.1`, `thiserror` | Fast mutexes, zero-dep single-instance lock (Rust 1.89+ stdlib, replaces `fs2`), local/RFC 3339 time (`jiff` replaces unmaintained `chrono` per `RUSTSEC-2026-0543`), errors | MIT / Apache-2.0 / Unlicense | Minimal overhead; clipboard provided via `eframe` `clipboard` feature |
| **Logging** | `tracing`, `tracing-subscriber` | Structured, secret-redacted logging | MIT | File + stderr output |

### 3.1 Approved Optional Feature Flags (Audio & Video)
1. **Optional `"audio"` Cargo Feature (Disabled by Default)**:
   - Audio playback (`rodio` + `symphonia`) is wired behind an optional Cargo feature `audio` (off by default during initial development) with a trait-based `AudioBackend` (`NullAudioBackend` default, ready for native activation).
   - **Optional Linux Host Dependency**: Building with `--features audio` on Linux requires `libasound2-dev` (ALSA development headers) for `cpal`/`rodio`. Never installed automatically without explicit user approval.
2. **Media & Video Playback (`MediaPlayer` Modal)**:
   - Native in-app **Image Viewer**, **Text Editor**, **Audio Player** (via `audio` feature), and **PDF Reader** (`hayro` pure-Rust renderer, evaluated against feature requirements).
   - **Video Playback**: Default build provides a clean video file preview + one-click option to open in the system's external media player (safe `xdg-open` invocation). Embedded video decoding uses an optional `video` Cargo feature (GStreamer/FFmpeg) and is never mandatory for core ZERTA builds.

---

## 4. Host Toolchain & System Library Status

| Tool / Library | Status | Needed For |
|---|---|---|
| `git 2.43.0`, `rustc 1.100.0`, `cargo 1.100.0`, `gcc`, `pkg-config` | **Installed** | Core Rust compilation + bundled `rusqlite` |
| `wayland-*`, `x11`, `xcb`, `gl`, `egl`, `glesv2`, `vulkan`, `xkbcommon`, `fontconfig`, `freetype2` | **Installed** | `eframe` / `egui` / `wgpu` / `winit` desktop window & GPU rendering |
| `rustup component clippy` & `rustfmt` | **Installed (Phase 3)** | Linting & formatting CI checks |
| `cargo-audit` & `cargo-deny` | **Installed (Phase 3)** | Dependency CVE & license auditing |
| `libasound2-dev` (ALSA headers) | **Installed (1.2.11)** | Enables optional Linux builds with `--features audio` (`rodio`/`cpal`); default build stays zero-ALSA |
| `libgstreamer1.0-dev` / FFmpeg dev | **Optional — Not Installed** | Required only when compiling Linux builds with optional `--features video` |
