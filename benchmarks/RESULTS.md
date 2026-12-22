# ZERTA — Phase 8 Performance & Resource Benchmark Results

**Measurement Date:** 2026-12-22  
**Commit Baseline:** Phase 7 (`3feea94`) + Phase 8 benchmark & security harness  
**Policy:** Every metric below was measured directly on the target Linux workstation with zero fabricated or extrapolated numbers. Unmeasured scenarios are stated explicitly under *Verification Scope & Caveats*.

---

## 1. Host Workstation Specifications

| Component | Measured Value |
|---|---|
| **OS** | Linux Mint 22.3 (Zena), Wayland (`ubuntu:GNOME`) |
| **Kernel** | `Linux 7.0.0-56-generic #56~24.04.1-Ubuntu SMP PREEMPT_DYNAMIC x86_64` |
| **CPU** | Intel(R) Core(TM) i5-4210U @ 1.70 GHz (2 physical cores / 4 logical threads, Haswell) |
| **GPU** | Mesa Intel(R) HD Graphics 4400 (HSW GT2), OpenGL 4.6 Core Profile (Mesa 25.2.8) |
| **RAM / Swap** | 3.7 GiB physical RAM + 1.9 GiB `zram0` + 7.6 GiB disk swap (`/dev/sda7`) |
| **Storage** | Spinning HDD (`/dev/sda`, `ROTA=1`) |
| **Toolchain** | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0`, `LLD 23.1.5` |

---

## 2. Binary Footprint

Built with `--release --config 'profile.release.lto=false' --config 'profile.release.codegen-units=16'` (`opt-level = 3`, `strip = "symbols"` — keeping build memory safely within 3.7 GiB RAM):

| Artifact | Measured Size | Notes |
|---|---|---|
| `target/release/zerta` | **39 MB** | Single native binary bundling SIL OFL-1.1 fonts (Saira + Fira Mono/Code), 1,664 SVG file icons, 19 keyboard layouts, 21 themes, 3,937-tile 3D ENCOM globe mesh, 13 WAV SFX cues, `hayro` PDF renderer, `resvg` SVG rasterizer, `alacritty_terminal`, `wgpu`, and bundled SQLite 3 |
| `target/debug/zerta` | **178 MB** | With `debug = "line-tables-only"` on workspace crates & `debug = 0` on external dependencies (down from 630 MB with full DWARF `debug = 2`) |
| Reference eDEX-UI v2.2.8 | ~250–300 MB | Electron 12 + Chromium 89 + Node.js 14 runtime footprint |

---

## 3. Optimized Microbenchmarks (`crates/app/examples/phase8_bench.rs`)

Executed offline via:
```bash
cargo run --offline --release \
  --config 'profile.release.lto=false' \
  --config 'profile.release.codegen-units=16' \
  --example phase8_bench
```

| Benchmark | Iterations | Mean (µs) | p50 (µs) | p95 (µs) | p99 (µs) | Derived Throughput / Target Check |
|---|---:|---:|---:|---:|---:|---|
| `icon_match_1000_files` | 50 | 815.37 | 795.65 | 928.13 | 988.59 | **0.796 µs/file** (p50) — **6.3× faster** than `< 5 µs/file` target (1,664 icons / 2,415 rules) |
| `terminal_parse_1mb_ansi` | 15 | 17,015.41 | 17,110.50 | 17,393.89 | 17,448.90 | **58.4 MiB/s** sustained TrueColor/256-color VT parsing in `alacritty_terminal` |
| `ram_440_update_10k` | 100 | 336.25 | 321.87 | 374.18 | 399.29 | **32.2 ns/update** (p50) for 440-dot RAM quantization |
| `color_filter_16_x100` | 100 | 44.06 | 43.61 | 49.04 | 49.10 | **0.44 µs/palette** (p50) for full 16-slot ANSI `colorFilter` pipeline |
| `layout_solver_36_cases` | 200 | 1.24 | 1.13 | 1.72 | 1.92 | **0.03 µs/solve** (p50) across all 6 layout presets × 6 resolutions |
| `globe_mesh_parse_3937_tiles` | 15 | 6,023.09 | 5,910.12 | 6,350.59 | 7,370.75 | **5.91 ms** one-time parse of 3,937 geodesic hex/pent tiles (15,745 triangles) |
| `fuzzy_search_1000_entries` | 100 | 100.59 | 94.69 | 114.75 | 138.69 | **94.7 µs** (< 0.1 ms) top-5 prefix-prioritized ranking over 1,000 entries |

- **Headless benchmark process memory** (`/proc/self/smaps_rollup` after running all 7 benchmarks):
  - **RSS:** `24,216 kB` (**23.6 MiB**)
  - **PSS:** `22,323 kB` (**21.8 MiB**)

---

## 4. Cold Bootstrap & Live Wayland GUI Measurements

### 4.1 Headless CLI Bootstrap (`./target/release/zerta --check-config`)
Measured over 5 consecutive invocations (includes config TOML parse, theme validation, 14 shortcuts validation, and SQLite `state.db` schema migration/launch log):
- Run 1 (HDD cold read): **473 ms**
- Runs 2–4 (page-cache warm): **120 ms, 166 ms, 175 ms**
- Run 5: **620 ms** (background HDD contention)

### 4.2 Live Wayland Desktop GUI (`./target/release/zerta --windowed --nointro`)
Measured directly on the host Wayland session (`Mesa Intel(R) HD Graphics 4400 (HSW GT2) [Gl]`):

| Metric | Measured Value | Target (`TESTING_STRATEGY.md`) | Status / Notes |
|---|---|---|---|
| **Live GUI Memory (T = 6s, pre-render init)** | **76.9 MiB RSS** (`78,788 kB`) / **73.3 MiB PSS** (`75,056 kB`) / `15,232 kB` Private_Dirty / `0 kB` Swap | `50 – 150 MB` | **PASS** |
| **Live GUI Memory (T = 16s, full HUD + 3D WGSL Globe + PTY + Monitors)** | **142.8 MiB RSS** (`146,272 kB`) / **137.5 MiB PSS** (`140,792 kB`) / `49,584 kB` Private_Dirty / `0 kB` Swap | `50 – 150 MB` | **PASS** (0 kB swap used) |
| **Listening TCP/UDP Sockets (`ss -tulnp`)** | **0 sockets** (`ZERO_LISTENING_SOCKETS_FOR_ZERTA`) | `0` | **PASS** |
| **Post-Adapter Engine Init** | **~118 ms** (`0.25 ms` fonts + `114 ms` 3D WGSL Globe GPU pipeline + `2.9 ms` PTY `/bin/bash` spawn) | `< 500 ms` | **PASS** |
| **Vulkan→GL Auto Probe Overhead (Haswell)** | **~6.96 s** (`14:23:40.588` → `14:23:47.553`) | `< 500 ms` | **Haswell Driver Finding**: `--renderer auto` triggers Mesa's incomplete Haswell Vulkan probe + `llvmpipe` LLVM init before selecting Intel HD 4400 `[Gl]`. **Recommendation:** Pass `--renderer opengl` (or set `renderer = "opengl"` in `config.toml`) on Haswell GPUs to bypass Vulkan/llvmpipe probing. |
| **CPU during T = 6s..16s (Shader Init + 2s 60 FPS Globe Intro + Initial Icon Raster)** | **17.80%** of 1 logical core (`178` ticks / `10s`) | `< 5%` steady-state idle | Window included initial GL shader compilation, 2s intro animation, and initial directory icon rasterization (not pure post-60s idle). |

---

## 5. Verification Scope & Honest Caveats

- **Measured on target hardware:** All 7 optimized microbenchmarks, release binary size, CLI bootstrap runs, live Wayland GUI RSS/PSS/Swap, live `ss -tulnp` zero-socket audit, and Haswell Vulkan→GL adapter timings.
- **Not separately measured in this automated pass:**
  - Pure 60-second post-warmup steady-state idle CPU % with `--renderer opengl` (second interactive GUI run was canceled prior to completion).
  - 5-tab active GUI workload (`htop` + `cmatrix` + `nvim` + 2× `bash` + Active Processes modal) live RSS and internal frame-time p50/p95/p99 FPS histogram.
  - Full `lto = "thin"` + `codegen-units = 1` release build (reserved for Phase 9 packaging to avoid prolonged LLVM LTO build time on this 3.7 GiB RAM workstation).
