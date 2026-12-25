import type { BiText } from '../i18n/translations'

export interface MicroBenchRow {
  name: string
  iterations: number
  meanUs: string
  p50Us: string
  p95Us: string
  p99Us: string
  summary: BiText
}

export const HOST_SPECS = {
  environment: 'Linux x86_64 · Wayland',
  cpu: 'Dual-Core Mobile x86_64 (2c / 4t)',
  gpu: 'Integrated Mesa OpenGL 4.6 (wgpu GL)',
  memory: '4 GiB RAM Class (0 kB Swap used)',
  storage: 'Standard Mechanical HDD',
  toolchain: 'Rust 1.95+ · LLD · #![forbid(unsafe_code)]',
}

export const COMPARISON_BARS = [
  {
    label: { en: 'Binary Footprint (MB)', id: 'Ukuran Binary (MB)' },
    zertaValue: 43,
    zertaLabel: '36–39 MB (core) / 43 MB (--features audio)',
    legacyValue: 280,
    legacyLabel: '~250–300 MB (Electron 12 + Chromium)',
    unit: 'MB',
  },
  {
    label: { en: 'Live Desktop GUI Memory (MiB RSS)', id: 'Memori GUI Desktop Live (MiB RSS)' },
    zertaValue: 142.8,
    zertaLabel: '142.8 MiB RSS (137.2–137.5 MiB PSS, 0 kB Swap)',
    legacyValue: 550,
    legacyLabel: '~450–700 MiB (Electron multi-process)',
    unit: 'MiB',
  },
  {
    label: { en: 'Post-Adapter Engine Init (ms)', id: 'Init Engine Pasca-Adapter (ms)' },
    zertaValue: 118,
    zertaLabel: '118 ms (<1 ms DRM pre-probe + fonts + WGSL + PTY)',
    legacyValue: 2400,
    legacyLabel: '~2,000–3,500 ms (Chromium + Node boot)',
    unit: 'ms',
  },
]

export const MICROBENCH_ROWS: MicroBenchRow[] = [
  {
    name: 'egui_terminal_frame_120x36',
    iterations: 50,
    meanUs: '219.82',
    p50Us: '210.33',
    p95Us: '240.17',
    p99Us: '244.22',
    summary: {
      en: '0.21 ms/frame p50 (~4,755 CPU FPS, 1.25× HiDPI layout + tessellation)',
      id: '0.21 ms/frame p50 (~4.755 CPU FPS, layout + teselasi HiDPI 1,25×)',
    },
  },
  {
    name: 'egui_full_hud_1080p_frame',
    iterations: 40,
    meanUs: '758.65',
    p50Us: '747.83',
    p95Us: '847.17',
    p99Us: '990.94',
    summary: {
      en: '0.75 ms/frame p50 / 0.99 ms p99 (4.5% of 16.67 ms 60 FPS CPU budget)',
      id: '0.75 ms/frame p50 / 0.99 ms p99 (4,5% dari budget CPU 16,67 ms 60 FPS)',
    },
  },
  {
    name: 'terminal_parse_1mb_ansi',
    iterations: 15,
    meanUs: '17,537.95',
    p50Us: '17,409.31',
    p95Us: '18,236.61',
    p99Us: '18,367.30',
    summary: {
      en: '57.4 MiB/s sustained 24-bit TrueColor VT stream in alacritty_terminal',
      id: '57.4 MiB/s parsing stream VT TrueColor 24-bit di alacritty_terminal',
    },
  },
  {
    name: 'icon_match_1000_files',
    iterations: 50,
    meanUs: '845.76',
    p50Us: '830.55',
    p95Us: '949.26',
    p99Us: '977.18',
    summary: {
      en: '0.831 µs/file across 1,664 embedded SVG icons (6.0× faster than < 5 µs target)',
      id: '0.831 µs/file pada 1.664 ikon SVG bawaan (6.0× lebih cepat dari target < 5 µs)',
    },
  },
  {
    name: 'ram_440_update_10k',
    iterations: 100,
    meanUs: '337.97',
    p50Us: '341.27',
    p95Us: '373.80',
    p99Us: '399.50',
    summary: {
      en: '34.1 ns/update for 440-dot RAM matrix quantization',
      id: '34.1 ns/update untuk kuantisasi matriks RAM 440 titik',
    },
  },
  {
    name: 'color_filter_16_x100',
    iterations: 100,
    meanUs: '50.81',
    p50Us: '42.30',
    p95Us: '76.85',
    p99Us: '85.09',
    summary: {
      en: '0.42 µs/palette for full 16-slot ANSI colorFilter pipeline',
      id: '0.42 µs/palet untuk pipeline lengkap 16-slot ANSI colorFilter',
    },
  },
  {
    name: 'layout_solver_24_cases',
    iterations: 200,
    meanUs: '0.39',
    p50Us: '0.39',
    p95Us: '0.39',
    p99Us: '0.42',
    summary: {
      en: '0.02 µs/solve across Command & Zen presets × rail states × 6 viewports',
      id: '0.02 µs/kalkulasi pada preset Command & Zen × status rail × 6 resolusi layar',
    },
  },
  {
    name: 'globe_mesh_parse_3937_tiles',
    iterations: 15,
    meanUs: '6,083.57',
    p50Us: '5,902.77',
    p95Us: '6,529.97',
    p99Us: '7,308.74',
    summary: {
      en: '5.90 ms one-time parse of 3,937 hex/pent tiles (15,745 triangles)',
      id: '5.90 ms sekali parse untuk 3.937 tile hex/pent (15.745 segitiga)',
    },
  },
  {
    name: 'fuzzy_search_1000_entries',
    iterations: 100,
    meanUs: '109.28',
    p50Us: '98.22',
    p95Us: '151.06',
    p99Us: '204.81',
    summary: {
      en: '98.2 µs (< 0.1 ms) prefix-prioritized top-5 ranking over 1,000 files',
      id: '98.2 µs (< 0.1 ms) peringkat top-5 prioritas prefix di 1.000 file',
    },
  },
]
