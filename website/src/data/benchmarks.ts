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
  os: 'Linux Mint 22.3 (Zena) · Wayland',
  kernel: 'Linux 7.0.0-56-generic x86_64',
  cpu: 'Intel Core i5-4210U @ 1.70 GHz (2c/4t Haswell)',
  gpu: 'Mesa Intel HD Graphics 4400 (HSW GT2) [Gl]',
  ram: '3.7 GiB Physical RAM + 1.9 GiB zram0 + 7.6 GiB Swap',
  storage: 'Spinning HDD (/dev/sda, ROTA=1)',
  toolchain: 'rustc 1.100.0 · LLD 23.1.5',
}

export const COMPARISON_BARS = [
  {
    label: { en: 'Binary Footprint (MB)', id: 'Ukuran Binary (MB)' },
    zertaValue: 43,
    zertaLabel: '43 MB (with audio) / 39 MB (core)',
    legacyValue: 280,
    legacyLabel: '~250–300 MB (Electron 12 + Chromium)',
    unit: 'MB',
  },
  {
    label: { en: 'Live Desktop GUI Memory (MiB RSS)', id: 'Memori GUI Desktop Live (MiB RSS)' },
    zertaValue: 142.8,
    zertaLabel: '142.8 MiB RSS (137.5 MiB PSS, 0 kB Swap)',
    legacyValue: 550,
    legacyLabel: '~450–700 MiB (Electron multi-process)',
    unit: 'MiB',
  },
  {
    label: { en: 'Post-Adapter Engine Startup (ms)', id: 'Init Engine Pasca-Adapter (ms)' },
    zertaValue: 118,
    zertaLabel: '118 ms (fonts + 3D WGSL globe + PTY)',
    legacyValue: 2400,
    legacyLabel: '~2,000–3,500 ms (Chromium + Node boot)',
    unit: 'ms',
  },
]

export const MICROBENCH_ROWS: MicroBenchRow[] = [
  {
    name: 'icon_match_1000_files',
    iterations: 50,
    meanUs: '815.37',
    p50Us: '795.65',
    p95Us: '928.13',
    p99Us: '988.59',
    summary: {
      en: '0.796 µs/file (6.3× faster than < 5 µs target across 1,664 SVG icons)',
      id: '0.796 µs/file (6.3× lebih cepat dari target < 5 µs pada 1.664 ikon SVG)',
    },
  },
  {
    name: 'terminal_parse_1mb_ansi',
    iterations: 15,
    meanUs: '17,015.41',
    p50Us: '17,110.50',
    p95Us: '17,393.89',
    p99Us: '17,448.90',
    summary: {
      en: '58.4 MiB/s sustained 24-bit TrueColor VT stream in alacritty_terminal',
      id: '58.4 MiB/s parsing stream VT TrueColor 24-bit di alacritty_terminal',
    },
  },
  {
    name: 'ram_440_update_10k',
    iterations: 100,
    meanUs: '336.25',
    p50Us: '321.87',
    p95Us: '374.18',
    p99Us: '399.29',
    summary: {
      en: '32.2 ns/update for 440-dot RAM matrix quantization',
      id: '32.2 ns/update untuk kuantisasi matriks RAM 440 titik',
    },
  },
  {
    name: 'color_filter_16_x100',
    iterations: 100,
    meanUs: '44.06',
    p50Us: '43.61',
    p95Us: '49.04',
    p99Us: '49.10',
    summary: {
      en: '0.44 µs/palette for full 16-slot ANSI colorFilter pipeline',
      id: '0.44 µs/palet untuk pipeline lengkap 16-slot ANSI colorFilter',
    },
  },
  {
    name: 'layout_solver_36_cases',
    iterations: 200,
    meanUs: '1.24',
    p50Us: '1.13',
    p95Us: '1.72',
    p99Us: '1.92',
    summary: {
      en: '0.03 µs/solve across 6 layout presets × 6 viewport resolutions',
      id: '0.03 µs/kalkulasi pada 6 preset layout × 6 resolusi layar',
    },
  },
  {
    name: 'globe_mesh_parse_3937_tiles',
    iterations: 15,
    meanUs: '6,023.09',
    p50Us: '5,910.12',
    p95Us: '6,350.59',
    p99Us: '7,370.75',
    summary: {
      en: '5.91 ms one-time parse of 3,937 ENCOM hex/pent tiles (15,745 triangles)',
      id: '5.91 ms sekali parse untuk 3.937 tile ENCOM (15.745 segitiga)',
    },
  },
  {
    name: 'fuzzy_search_1000_entries',
    iterations: 100,
    meanUs: '100.59',
    p50Us: '94.69',
    p95Us: '114.75',
    p99Us: '138.69',
    summary: {
      en: '94.7 µs (< 0.1 ms) prefix-prioritized top-5 ranking over 1,000 files',
      id: '94.7 µs (< 0.1 ms) peringkat top-5 prioritas prefix di 1.000 file',
    },
  },
]
