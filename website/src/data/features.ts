import type { BiText } from '../i18n/translations'

export const BUILTIN_THEMES_5 = [
  'verdamt-obsidian',
  'nord-slate',
  'midnight-amber',
  'stealth-mono',
  'crimson-watch',
] as const

export const LAYOUT_PRESETS: { name: string; desc: BiText }[] = [
  {
    name: 'Command',
    desc: {
      en: 'Default VERDAMT Obsidian workspace: Top Tactical Bar (~34px), wide (~76%) full-height terminal with antique-gold corner brackets, collapsible right Inspector Rail (SYS | GLOBE | FILES | RADAR), and slim bottom status strip.',
      id: 'Workspace default VERDAMT Obsidian: Top Tactical Bar (~34px), terminal lega (~76%) dengan siku sudut antique-gold, Inspector Rail kanan lipat (SYS | GLOBE | FILES | RADAR), dan status bar bawah tipis.',
    },
  },
  {
    name: 'Zen',
    desc: {
      en: 'Distraction-free 100% full-width terminal mode (Ctrl+Shift+Z) that collapses the Inspector Rail, pauses 3D Globe GPU redraws, and hides the bottom status strip while keeping tabs & Command Palette accessible.',
      id: 'Mode fokus terminal 100% lebar penuh (Ctrl+Shift+Z) yang melipat Inspector Rail, mem-pause render GPU Globe 3D, dan menyembunyikan status strip bawah sambil menjaga tab & Command Palette tetap cepat diakses.',
    },
  },
]

export const INSPECTOR_TABS: { name: string; title: BiText; desc: BiText }[] = [
  {
    name: 'SYS',
    title: { en: 'System & Net Telemetry', id: 'Telemetri Sistem & Jaringan' },
    desc: {
      en: 'Dual-bank CPU charts, 440-dot RAM matrix + Swap, clickable Top Processes, hardware summary, and mirrored network traffic sparkline.',
      id: 'Grafik CPU dual-bank, matriks RAM 440-dot + Swap, Top Processes interaktif, ringkasan hardware, dan grafik trafik jaringan cermin.',
    },
  },
  {
    name: 'GLOBE',
    title: { en: 'On-Demand 3D WGSL Globe', id: 'Globe 3D WGSL On-Demand' },
    desc: {
      en: '3,937-tile Obsidian 3D WGSL Globe + endpoint/peer table. GPU 30 FPS orbit runs strictly while this tab is visibly open.',
      id: 'Globe 3D WGSL Obsidian 3.937 tile + tabel endpoint/peer. Orbit GPU 30 FPS hanya aktif saat tab ini benar-benar terbuka.',
    },
  },
  {
    name: 'FILES',
    title: { en: 'CWD Filesystem Explorer', id: 'Explorer Filesystem CWD' },
    desc: {
      en: 'Live notify-synced directory browser with 1,664 SVG icons, Grid/List toggle, Disks view, non-shell PTY cd guard, and safe built-in viewers.',
      id: 'Browser direktori sinkron notify dengan 1.664 ikon SVG, mode Grid/List, Disks view, guard cd non-shell PTY, dan viewer bawaan aman.',
    },
  },
  {
    name: 'RADAR',
    title: { en: 'Security Cockpit Posture', id: 'Radar Postur Keamanan' },
    desc: {
      en: 'Displays active foreground PTY process, shell quoting guard status, strict allowlist paste filter, offline-first network port posture, and quick actions.',
      id: 'Menampilkan proses foreground PTY aktif, status shell quoting guard, filter paste allowlist ketat, postur offline-first, dan aksi cepat.',
    },
  },
]

export const SHORTCUTS_14: { keys: string; action: string; desc: BiText }[] = [
  {
    keys: 'Ctrl + Shift + P',
    action: 'COMMAND_PALETTE',
    desc: {
      en: 'Open centered Command Palette (themes, layouts, rail tabs, tools — keeps Ctrl+K free for bash/zsh)',
      id: 'Buka Command Palette terpusat (tema, layout, tab rail, alat — menjaga Ctrl+K tetap lolos ke bash/zsh)',
    },
  },
  {
    keys: 'Ctrl + Shift + B',
    action: 'TOGGLE_RAIL',
    desc: {
      en: 'Collapse or expand right Inspector Rail (keeps Ctrl+B free for tmux/vim)',
      id: 'Lipat atau buka Inspector Rail kanan (menjaga Ctrl+B tetap lolos ke tmux/vim)',
    },
  },
  {
    keys: 'Ctrl + Shift + Z',
    action: 'TOGGLE_ZEN',
    desc: {
      en: 'Toggle distraction-free Zen Focus layout (keeps Ctrl+Z free for SIGTSTP)',
      id: 'Beralih mode Zen Focus penuh (menjaga Ctrl+Z tetap lolos untuk SIGTSTP)',
    },
  },
  {
    keys: 'Ctrl + Shift + C',
    action: 'COPY',
    desc: { en: 'Copy terminal selection & clear highlight', id: 'Salin seleksi terminal & bersihkan highlight' },
  },
  {
    keys: 'Ctrl + Shift + V',
    action: 'PASTE',
    desc: {
      en: 'Strict allowlist bracketed-paste safely into PTY',
      id: 'Paste clipboard via allowlist ketat (bracketed paste) ke PTY',
    },
  },
  {
    keys: 'Ctrl + 1 .. 5',
    action: 'TAB_1..5',
    desc: { en: 'Focus or spawn terminal tab slot 1–5', id: 'Fokus atau buka tab terminal slot 1–5' },
  },
  {
    keys: 'Ctrl + Tab / Shift+Tab',
    action: 'NEXT / PREV TAB',
    desc: { en: 'Cycle through active terminal sessions', id: 'Berpindah antar sesi terminal yang aktif' },
  },
  {
    keys: 'Ctrl + Shift + F',
    action: 'FUZZY_SEARCH',
    desc: { en: 'Open CWD FuzzyFinder with POSIX/fish-quoted insert', id: 'Buka FuzzyFinder CWD dengan sisipan path POSIX/fish aman' },
  },
  {
    keys: 'Ctrl + Shift + L',
    action: 'FS_LIST_VIEW',
    desc: { en: 'Toggle Filesystem Grid vs List view', id: 'Ganti tampilan Filesystem Grid vs List' },
  },
  {
    keys: 'Ctrl + Shift + H',
    action: 'FS_DOTFILES',
    desc: { en: 'Show or hide dotfiles in Filesystem panel', id: 'Tampilkan atau sembunyikan dotfile di Filesystem' },
  },
  {
    keys: 'Ctrl + Shift + M',
    action: 'TOGGLE_PASSWORD_AUDIO_MASK',
    desc: { en: 'Toggle Password Audio Mask Mode (mutes keystroke SFX)', id: 'Aktifkan Password Audio Mask Mode (senyapkan SFX ketikan)' },
  },
  {
    keys: 'Ctrl + Shift + T',
    action: 'THEMES',
    desc: { en: 'Live hot-switch 5 curated themes & Command/Zen modes', id: 'Ganti live 5 tema terkurasi & mode Command/Zen tanpa restart' },
  },
  {
    keys: 'Ctrl + Shift + S',
    action: 'SETTINGS',
    desc: { en: 'Open Settings & Network Privacy Inspector', id: 'Buka Pengaturan & Inspektor Privasi Jaringan' },
  },
  {
    keys: 'Ctrl + Shift + K',
    action: 'SHORTCUTS',
    desc: { en: 'Inspect & customize keyboard shortcuts', id: 'Lihat & sesuaikan pintasan keyboard' },
  },
  {
    keys: 'F11',
    action: 'FULLSCREEN',
    desc: { en: 'Toggle Fullscreen / Windowed mode', id: 'Beralih mode Fullscreen / Windowed' },
  },
]

export const CLI_FLAGS: { flag: string; desc: BiText }[] = [
  { flag: '--windowed', desc: { en: 'Start in windowed mode instead of fullscreen', id: 'Jalankan dalam mode jendela (bukan fullscreen)' } },
  { flag: '--renderer <auto|vulkan|opengl>', desc: { en: 'Override wgpu backend (use `opengl` on older integrated GPUs)', id: 'Pilih backend wgpu (pakai `opengl` di GPU terintegrasi generasi lama)' } },
  { flag: '--nointro', desc: { en: 'Skip sub-second VERDAMT Obsidian emblem boot screen', id: 'Lewati boot screen kalibrasi emblem <1 detik' } },
  { flag: '--theme <name>', desc: { en: 'Override theme for current session (e.g., `verdamt-obsidian`, `nord-slate`)', id: 'Ganti tema untuk sesi ini (misal `verdamt-obsidian`, `nord-slate`)' } },
  { flag: '--nocursor', desc: { en: 'Hide mouse pointer inside the ZERTA HUD', id: 'Sembunyikan kursor mouse di dalam antarmuka ZERTA' } },
  { flag: '--config-dir <path>', desc: { en: 'Use an isolated config & SQLite state directory', id: 'Gunakan direktori konfigurasi & state SQLite terpisah' } },
  { flag: '--check-config', desc: { en: 'Headlessly verify config, theme, shortcuts & SQLite state', id: 'Validasi config, tema, shortcut & SQLite tanpa GUI' } },
  { flag: '--print-privacy-report', desc: { en: 'Print active outbound network policy transparency report', id: 'Cetak laporan transparansi kebijakan jaringan keluar' } },
]
