import type { BiText } from '../i18n/translations'

export const BUILTIN_THEMES_5 = [
  'verdamt-obsidian',
  'nord-slate',
  'midnight-amber',
  'stealth-mono',
  'crimson-watch',
] as const

export const LAYOUT_PRESETS: { name: string; shortcut: string; desc: BiText }[] = [
  {
    name: 'Command',
    shortcut: 'Ctrl+Shift+B',
    desc: {
      en: 'Default windowed-first VERDAMT Obsidian layout: Top Tactical Bar (~34px with FS/WIN & Minimize), wide (~76%) terminal with antique-gold corner brackets, collapsible right Inspector Rail (SYS | GLOBE | FILES | RADAR), and slim notice-aware bottom strip.',
      id: 'Layout default windowed-first VERDAMT Obsidian: Top Tactical Bar (~34px + tombol FS/WIN & Minimize), terminal lega (~76%) dengan siku sudut antique-gold, Inspector Rail kanan lipat (SYS | GLOBE | FILES | RADAR), dan status bar bawah dengan antrean notice.',
    },
  },
  {
    name: 'Zen',
    shortcut: 'Ctrl+Shift+Z',
    desc: {
      en: 'Distraction-free 100% full-width terminal mode that folds the Inspector Rail, pauses 3D Globe GPU redraws & PSS scans, and condenses alerts into a minimal floating pill while keeping tabs & Command Palette instant.',
      id: 'Mode fokus terminal 100% lebar penuh yang melipat Inspector Rail, mem-pause render GPU Globe 3D & scan PSS, serta meringkas notifikasi ke pill mengambang sambil menjaga tab & Command Palette tetap instan.',
    },
  },
]

export const INSPECTOR_TABS: { name: string; title: BiText; desc: BiText }[] = [
  {
    name: 'SYS',
    title: { en: 'System & Net Telemetry', id: 'Telemetri Sistem & Jaringan' },
    desc: {
      en: 'Non-blocking dual-bank CPU charts, 440-dot RAM matrix + Swap, selective Linux PSS Top Processes (with honest * RSS fallback), DMI hardware, and mirrored traffic sparklines.',
      id: 'Grafik CPU dual-bank non-blocking, matriks RAM 440-dot + Swap, Top Processes PSS Linux selektif (indikator * RSS jujur), hardware DMI, dan grafik trafik jaringan cermin.',
    },
  },
  {
    name: 'GLOBE',
    title: { en: 'On-Demand 3D WGSL Globe', id: 'Globe 3D WGSL On-Demand' },
    desc: {
      en: '3,937-tile high-contrast Obsidian 3D WGSL Globe with graticule rings, 6 orbiting satellites, and offline `/proc/net/tcp*` active peer list. GPU orbit pauses automatically when hidden.',
      id: 'Globe 3D WGSL Obsidian 3.937 tile kontras tinggi dengan ring graticule, 6 satelit orbit, dan daftar peer `/proc/net/tcp*` offline. Orbit GPU otomatis pause saat tersembunyi.',
    },
  },
  {
    name: 'FILES',
    title: { en: 'CWD Filesystem Explorer', id: 'Explorer Filesystem CWD' },
    desc: {
      en: 'Live `notify`-synced directory browser (10k-entry cap), 1,664 SVG icons, Grid/List/Disks views, fail-closed shell-input cd guard, and TOCTOU-bounded built-in Text/Image/SVG/PDF viewers.',
      id: 'Browser direktori sinkron `notify` (batas 10k entri), 1.664 ikon SVG, mode Grid/List/Disks, fail-closed guard cd PTY, dan viewer bawaan Text/Image/SVG/PDF anti-TOCTOU.',
    },
  },
  {
    name: 'RADAR',
    title: { en: 'Security Cockpit Posture', id: 'Radar Postur Keamanan' },
    desc: {
      en: 'Displays active foreground PTY process, fail-closed shell quoting status, allowlist paste filter, offline-first `0 NET PORTS` posture, best-effort redaction status, and quick actions.',
      id: 'Menampilkan proses foreground PTY aktif, status fail-closed shell guard, filter paste allowlist, postur offline-first `0 NET PORTS`, status redaksi best-effort, dan aksi cepat.',
    },
  },
]

export const SHORTCUTS_LIST: { keys: string; action: string; desc: BiText }[] = [
  {
    keys: 'Ctrl + Shift + P',
    action: 'COMMAND_PALETTE',
    desc: {
      en: 'Open centered Command Palette (themes, layouts, rail tabs, fullscreen/minimize — keeps Ctrl+K free for shell)',
      id: 'Buka Command Palette terpusat (tema, layout, tab rail, fullscreen/minimize — Ctrl+K tetap lolos ke shell)',
    },
  },
  {
    keys: 'Ctrl + Shift + B',
    action: 'TOGGLE_RAIL',
    desc: {
      en: 'Collapse or expand right Inspector Rail (keeps Ctrl+B free for tmux/vim)',
      id: 'Lipat atau buka Inspector Rail kanan (Ctrl+B tetap lolos ke tmux/vim)',
    },
  },
  {
    keys: 'Ctrl + Shift + Z',
    action: 'TOGGLE_ZEN',
    desc: {
      en: 'Toggle distraction-free Zen Focus layout (keeps Ctrl+Z free for SIGTSTP)',
      id: 'Beralih mode Zen Focus penuh (Ctrl+Z tetap lolos untuk SIGTSTP)',
    },
  },
  {
    keys: 'Ctrl + Shift + C / V',
    action: 'COPY / PASTE',
    desc: {
      en: 'Copy selection / strict allowlist bracketed paste (`Ctrl+C`/`X`/`V` pass cleanly to shell)',
      id: 'Salin seleksi / bracketed paste allowlist ketat (`Ctrl+C`/`X`/`V` langsung ke shell)',
    },
  },
  {
    keys: 'Ctrl + 1 .. 5 / Tab',
    action: 'TAB_1..5 / CYCLE',
    desc: {
      en: 'Focus, spawn (`EMPTY`), or cycle through 5 concurrent PTY tabs',
      id: 'Fokus, buat baru (`EMPTY`), atau pindah antar 5 tab PTY bersamaan',
    },
  },
  {
    keys: 'Ctrl + Shift + F',
    action: 'FUZZY_SEARCH',
    desc: {
      en: 'Open CWD FuzzyFinder with POSIX/fish-quoted path insertion',
      id: 'Buka FuzzyFinder CWD dengan sisipan path POSIX/fish aman',
    },
  },
  {
    keys: 'Ctrl + Shift + L / H',
    action: 'FS_LIST / DOTFILES',
    desc: {
      en: 'Toggle Filesystem Grid vs List view / show or hide dotfiles',
      id: 'Ganti tampilan Filesystem Grid vs List / tampilkan atau sembunyikan dotfile',
    },
  },
  {
    keys: 'Ctrl + Shift + M',
    action: 'TOGGLE_PASSWORD_AUDIO_MASK',
    desc: {
      en: 'Mute keystroke SFX while typing sensitive passwords',
      id: 'Senyapkan SFX ketikan saat mengetik password sensitif',
    },
  },
  {
    keys: 'Ctrl + Shift + T / S / K',
    action: 'THEMES / SETTINGS / KEYS',
    desc: {
      en: 'Live hot-switch 5 themes, inspect network privacy & custom fonts, or edit shortcuts',
      id: 'Ganti live 5 tema, inspeksi privasi jaringan & font kustom, atau atur shortcut',
    },
  },
  {
    keys: 'F11 (bare)',
    action: 'FULLSCREEN',
    desc: {
      en: 'Toggle Fullscreen / Windowed unconditionally (`Shift+F11`/`Ctrl+F11` pass cleanly to PTY)',
      id: 'Beralih Fullscreen / Windowed kapan saja (`Shift+F11`/`Ctrl+F11` tetap lolos ke PTY)',
    },
  },
]

export const CLI_FLAGS: { flag: string; desc: BiText }[] = [
  { flag: '--windowed', desc: { en: 'Force resizable windowed mode with native OS titlebar (now default in v0.1.10+)', id: 'Jalankan mode jendela resizable dengan titlebar OS (kini default di v0.1.10+)' } },
  { flag: '--renderer <auto|vulkan|opengl>', desc: { en: 'Override wgpu backend (`auto` runs <1ms DRM pre-probe & caches per GPU+kernel)', id: 'Pilih backend wgpu (`auto` jalankan pra-probe DRM <1ms & cache per GPU+kernel)' } },
  { flag: '--nointro', desc: { en: 'Skip sub-second VERDAMT Obsidian emblem calibration intro', id: 'Lewati boot screen kalibrasi emblem <0.9 detik' } },
  { flag: '--theme <name>', desc: { en: 'Override theme for current session (`verdamt-obsidian`, `nord-slate`, etc.)', id: 'Ganti tema sesi ini (`verdamt-obsidian`, `nord-slate`, dll.)' } },
  { flag: '--nocursor', desc: { en: 'Hide mouse pointer inside the ZERTA HUD', id: 'Sembunyikan kursor mouse di dalam antarmuka ZERTA' } },
  { flag: '--config-dir <path>', desc: { en: 'Use an isolated configuration & SQLite state directory', id: 'Gunakan direktori konfigurasi & state SQLite terpisah' } },
  { flag: '--check-config', desc: { en: 'Headlessly validate config, themes, shortcuts & SQLite state', id: 'Validasi config, tema, shortcut & SQLite tanpa membuka GUI' } },
  { flag: '--print-privacy-report', desc: { en: 'Print active outbound network policy transparency report', id: 'Cetak laporan transparansi kebijakan jaringan keluar' } },
]
