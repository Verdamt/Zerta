# ZERTA — Performance, Render & Resource Benchmark Results

**Measurement Date:** 2026-12-25  
**Commit Baseline:** `v0.1.5` (post-`v0.1.4` `spawn_blocking` telemetry offload + HiDPI pixel-snapping, snapshot/metrics caching, and single-pass terminal batching; remains the measured reference baseline through `v0.1.11`, which further reduced idle `/proc` PSS probing and background network repaints)  
**Policy:** Every metric below was measured directly on the target Linux reference workstation with zero fabricated or extrapolated numbers. Unmeasured scenarios are stated explicitly under *Verification Scope & Caveats*.

---

## 1. Reference Test Environment

| Component | Profile |
|---|---|
| **OS / Display** | Debian/Ubuntu-based Linux x86_64 · Wayland |
| **CPU Class** | Low-power Dual-Core Mobile x86_64 (2 physical cores / 4 logical threads) |
| **GPU Backend** | Integrated Mesa OpenGL 4.6 Core Profile (`wgpu` GL backend) |
| **Memory Class** | 4 GiB RAM class (with zram + disk swap; `0 kB` swap used by ZERTA) |
| **Storage** | Standard mechanical HDD |
| **Toolchain** | Rust `>= 1.95` stable toolchain + LLD linker |

---

## 2. Binary Footprint

Built with `--release --config 'profile.release.lto=false' --config 'profile.release.codegen-units=16'` (`opt-level = 3`, `strip = "symbols"` — keeping build memory comfortably within 4 GiB RAM):

| Artifact | Measured Size | Notes |
|---|---|---|
| `target/release/zerta` | **39 MB** *(Phase 8 baseline; **36–39 MB** default / **43 MB** with `--features audio` in `0.1.3+`)* | Single native binary bundling SIL OFL-1.1 fonts (Saira + Fira Mono/Code), 1,664 SVG file icons, 5 curated themes (`v0.1.3+`; 19 keyboard layouts & 21 legacy themes removed), 3,937-tile 3D Obsidian globe mesh, 13 WAV SFX cues, `hayro` PDF renderer, `resvg` SVG rasterizer, `alacritty_terminal`, `wgpu`, and bundled SQLite 3 |
| `target/debug/zerta` | **178 MB** | With `debug = "line-tables-only"` on workspace crates & `debug = 0` on external dependencies (down from 630 MB with full DWARF `debug = 2`) |
| Reference eDEX-UI v2.2.8 | ~250–300 MB | Electron 12 + Chromium 89 + Node.js 14 runtime footprint |

---

## 3. Optimized Microbenchmarks & Render Frame Pacing (`crates/app/examples/phase8_bench.rs`)

Executed offline via:
```bash
cargo run --offline --release \
  --config 'profile.release.lto=false' \
  --config 'profile.release.codegen-units=16' \
  --example phase8_bench
```

| Benchmark | Iterations | Mean (µs) | p50 (µs) | p95 (µs) | p99 (µs) | Derived Throughput / Target Check |
|---|---:|---:|---:|---:|---:|---|
| `icon_match_1000_files` | 50 | 845.76 | 830.55 | 949.26 | 977.18 | **0.831 µs/file** (p50) — **6.0× faster** than `< 5 µs/file` target (1,664 icons / 2,415 rules) |
| `terminal_parse_1mb_ansi` | 15 | 17,537.95 | 17,409.31 | 18,236.61 | 18,367.30 | **57.4 MiB/s** sustained TrueColor/256-color VT parsing in `alacritty_terminal` |
| `ram_440_update_10k` | 100 | 337.97 | 341.27 | 373.80 | 399.50 | **34.1 ns/update** (p50) for 440-dot RAM quantization |
| `color_filter_16_x100` | 100 | 50.81 | 42.30 | 76.85 | 85.09 | **0.42 µs/palette** (p50) for full 16-slot ANSI `colorFilter` pipeline |
| `layout_solver_24_cases` | 200 | 0.39 | 0.39 | 0.39 | 0.42 | **0.02 µs/solve** (p50) across `Command` & `Zen` presets × rail states × 6 resolutions |
| `globe_mesh_parse_3937_tiles` | 15 | 6,083.57 | 5,902.77 | 6,529.97 | 7,308.74 | **5.90 ms** one-time parse of 3,937 geodesic hex/pent tiles (15,745 triangles) |
| `fuzzy_search_1000_entries` | 100 | 109.28 | 98.22 | 151.06 | 204.81 | **98.2 µs** (< 0.1 ms) top-5 prefix-prioritized ranking over 1,000 entries |
| **`egui_terminal_frame_120x36`** | 50 | **219.82** | **210.33** | **240.17** | **244.22** | **0.21 ms/frame** p50 (~4,755 CPU FPS, 1.25× fractional HiDPI, layout + tessellation) |
| **`egui_full_hud_1080p_frame`** | 40 | **758.65** | **747.83** | **847.17** | **990.94** | **0.75 ms/frame** p50 / **0.99 ms** p99 (**4.5%** of 16.67 ms 60 FPS CPU budget; layout + tessellation) |

- **Headless benchmark process memory** (`/proc/self/smaps_rollup` after running all 9 benchmarks including `egui` font atlas & tessellator):
  - **RSS:** `31,612 kB` (**30.9 MiB**)
  - **PSS:** `29,351 kB` (**28.7 MiB**)

---

## 4. Cold Bootstrap & Live Wayland GUI Measurements

### 4.1 Headless CLI Bootstrap (`./target/release/zerta --check-config`)
Measured over 5 consecutive invocations (includes config TOML parse, theme validation, default shortcuts validation [14 at Phase 8 baseline; 17 since `v0.1.4`], and SQLite `state.db` schema migration/launch log):
- Run 1 (HDD cold read): **473 ms**
- Runs 2–4 (page-cache warm): **120 ms, 166 ms, 175 ms**
- Run 5: **620 ms** (background HDD contention)

### 4.2 Live Wayland Desktop GUI (`./target/release/zerta --windowed --nointro`)
Measured directly on a live Wayland desktop session using the Mesa OpenGL (`[Gl]`) hardware backend:

| Metric | Measured Value | Target (`TESTING_STRATEGY.md`) | Status / Notes |
|---|---|---|---|
| **Live GUI Memory (T = 6s, pre-render init)** | **76.9 MiB RSS** (`78,788 kB`) / **73.3 MiB PSS** (`75,056 kB`) / `15,232 kB` Private_Dirty / `0 kB` Swap | `50 – 150 MB` | **PASS** |
| **Live GUI Memory (T = 16s, full HUD + 3D WGSL Globe + PTY + Monitors)** | **142.8 MiB RSS** (`146,272 kB`) / **137.5 MiB PSS** (`140,792 kB`) / `49,584 kB` Private_Dirty / `0 kB` Swap | `50 – 150 MB` | **PASS** (0 kB swap used) |
| **Listening Network Ports (`ss -tulnp`)** | **0 TCP / 0 UDP** (`ZERO_LISTENING_SOCKETS_FOR_ZERTA`) | `0` | **PASS** |
| **Post-Adapter Engine Init** | **~118 ms** (`0.25 ms` fonts + `114 ms` 3D WGSL Globe GPU pipeline + `2.9 ms` PTY `/bin/bash` spawn) | `< 500 ms` | **PASS** |
| **Vulkan→GL Auto Pre-Probe (`v0.1.5`, `L2`)** | **`< 1 ms` pre-probe** (down from `~6.96 s` in `v0.1.0`–`v0.1.4`) | `< 500 ms` | **PASS (`v0.1.5`)**: Linux DRM PCI pre-probe + `StateDb` hardware-fingerprinted auto-backend cache immediately bypasses slow Vulkan + `llvmpipe` ICD enumeration on older integrated GPUs and systems without hardware Vulkan ICDs. Explicit `--renderer vulkan` / `--renderer opengl` remain authoritative. |
| **CPU during T = 6s..16s (Shader Init + 2s 60 FPS Globe Intro + Initial Icon Raster)** | **17.80%** of 1 logical core (`178` ticks / `10s`) | `< 5%` steady-state idle | Window included initial GL shader compilation, 2s intro animation, and initial directory icon rasterization (not pure post-60s idle). |

---

## 5. Verification Scope & Honest Caveats

- **Measured on target hardware (`v0.1.5`):** All 9 optimized microbenchmarks (including headless `egui` layout + tessellation frame-pacing benchmarks at 1.25× HiDPI and 1080p), sub-millisecond `L2` DRM/Vulkan pre-probe test, CLI bootstrap runs, live Wayland GUI RSS/PSS/Swap, and live `ss -tulnp` zero-listening-port audit.
- **Not separately measured in this automated pass:**
  - GPU driver swapchain submit/present latency under a live compositor (the new `egui_terminal_frame_120x36` and `egui_full_hud_1080p_frame` benchmarks measure CPU layout + shape generation + tessellation headlessly).
  - Pure 60-second post-warmup steady-state idle CPU % with `--renderer opengl`.
  - 5-tab active GUI workload (`htop` + `cmatrix` + `nvim` + 2× `bash` + Active Processes modal) live RSS.
  - Full `lto = "thin"` + `codegen-units = 1` release build (handled in CI release runners to avoid prolonged LLVM LTO memory pressure on 4 GiB RAM workstations).
