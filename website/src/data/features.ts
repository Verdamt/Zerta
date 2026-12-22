import type { BiText } from '../i18n/translations'

export const BUILTIN_THEMES_21 = [
  'tron',
  'tron-notype',
  'tron-disrupted',
  'tron-fulltype',
  'tron-typeleft',
  'tron-colorfilter',
  'blade',
  'nord',
  'matrix',
  'red',
  'apollo',
  'apollo-notype',
  'interstellar',
  'chalkboard',
  'chalkboard-notype',
  'chalkboard-ligatures',
  'cyborg',
  'cyborg-focus',
  'navy',
  'navy-notype',
  'navy-disrupted',
] as const

export const LAYOUT_PRESETS: { name: string; desc: BiText }[] = [
  {
    name: 'Standard',
    desc: {
      en: 'Balanced 3-column upper HUD (System · Terminal · Network) + Filesystem & Virtual Keyboard below.',
      id: 'HUD atas 3 kolom seimbang (System · Terminal · Network) + Filesystem & Keyboard Virtual di bawah.',
    },
  },
  {
    name: 'NoType',
    desc: {
      en: 'Hides the virtual keyboard and expands the Filesystem panel across the full bottom row.',
      id: 'Menyembunyikan keyboard virtual dan memperluas panel Filesystem penuh di baris bawah.',
    },
  },
  {
    name: 'Disrupted',
    desc: {
      en: 'Places System and Network monitors side-by-side on the left, shifting the Terminal right.',
      id: 'Menempatkan monitor System & Network berdampingan di kiri dan menggeser Terminal ke kanan.',
    },
  },
  {
    name: 'FullType',
    desc: {
      en: 'Hides the Filesystem pane so the Virtual Keyboard spans full width for touch/compact workflows.',
      id: 'Menyembunyikan Filesystem agar Keyboard Virtual membentang penuh untuk layar sentuh/ringkas.',
    },
  },
  {
    name: 'TypeLeft',
    desc: {
      en: 'Swaps the bottom panels so the Virtual Keyboard sits on the left and Filesystem on the right.',
      id: 'Menukar panel bawah sehingga Keyboard Virtual berada di kiri dan Filesystem di kanan.',
    },
  },
  {
    name: 'Focus',
    desc: {
      en: 'Maximizes terminal height for coding/TUI sessions while keeping System, Network & Filesystem live.',
      id: 'Memaksimalkan tinggi terminal untuk coding/TUI sambil mempertahankan System, Network & Filesystem.',
    },
  },
]

export const KEYBOARD_LAYOUTS_19 = [
  'en-US',
  'en-GB',
  'en-DVORAK',
  'en-COLEMAK',
  'en-WORKMAN',
  'en-NORMAN',
  'de-DE',
  'fr-FR',
  'fr-BEPO',
  'es-ES',
  'es-LAT',
  'it-IT',
  'pt-BR',
  'da-DK',
  'sv-SE',
  'hu-HU',
  'nl-BE',
  'tr-TR-Q',
  'tr-TR-F',
] as const

export const DEAD_KEY_MODES_13 = [
  'Circumflex (^)',
  'Trema (¨)',
  'Acute (´)',
  'Grave (`)',
  'Caron (ˇ)',
  'Bar (/)',
  'Breve (˘)',
  'Tilde (~)',
  'Macron (¯)',
  'Cedilla (¸)',
  'Overring (°)',
  'Greek (αβγ)',
  'Iota-subscript',
] as const

export const SHORTCUTS_14: { keys: string; action: string; desc: BiText }[] = [
  {
    keys: 'Ctrl + Shift + C',
    action: 'COPY',
    desc: { en: 'Copy terminal selection & clear highlight', id: 'Salin seleksi terminal & bersihkan highlight' },
  },
  {
    keys: 'Ctrl + Shift + V',
    action: 'PASTE',
    desc: { en: 'Bracketed-paste clipboard safely into PTY', id: 'Paste clipboard secara aman (bracketed paste) ke PTY' },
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
    desc: { en: 'Open CWD FuzzyFinder with POSIX-quoted insert', id: 'Buka FuzzyFinder CWD dengan sisipan path POSIX aman' },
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
    keys: 'Ctrl + Shift + P',
    action: 'KB_PASSMODE',
    desc: { en: 'Toggle Virtual Keyboard Password Mode (50% dim, silent)', id: 'Aktifkan Password Mode Keyboard (redup 50%, senyap)' },
  },
  {
    keys: 'Ctrl + Shift + T',
    action: 'THEMES',
    desc: { en: 'Live hot-switch 21 themes & 6 presets without restart', id: 'Ganti live 21 tema & 6 preset tanpa restart shell' },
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
  { flag: '--nointro', desc: { en: 'Skip 85-line ZERTA boot log & glitch intro', id: 'Lewati boot log 85 baris & animasi glitch intro' } },
  { flag: '--theme <name>', desc: { en: 'Override theme for current session (e.g., `blade`, `nord`)', id: 'Ganti tema untuk sesi ini (misal `blade`, `nord`)' } },
  { flag: '--nocursor', desc: { en: 'Hide mouse pointer inside the ZERTA HUD', id: 'Sembunyikan kursor mouse di dalam antarmuka ZERTA' } },
  { flag: '--config-dir <path>', desc: { en: 'Use an isolated config & SQLite state directory', id: 'Gunakan direktori konfigurasi & state SQLite terpisah' } },
  { flag: '--check-config', desc: { en: 'Headlessly verify config, theme, shortcuts & SQLite state', id: 'Validasi config, tema, shortcut & SQLite tanpa GUI' } },
  { flag: '--print-privacy-report', desc: { en: 'Print active outbound network policy transparency report', id: 'Cetak laporan transparansi kebijakan jaringan keluar' } },
]
