import type { BiText } from '../i18n/translations'

export interface WorkspaceCrate {
  dir: string
  pkg: string
  role: BiText
  highlights: string[]
}

export const WORKSPACE_CRATES: WorkspaceCrate[] = [
  {
    dir: 'crates/app',
    pkg: 'zerta-app',
    role: {
      en: 'Binary entrypoint (`zerta`), CLI flags, single-instance lock, runtime orchestration, and adversarial integration test suite.',
      id: 'Entrypoint binary (`zerta`), flag CLI, single-instance lock, orkestrasi runtime, dan suite test integrasi keamanan.',
    },
    highlights: ['clap 4.5', 'eframe 0.38.1', 'flock single-instance'],
  },
  {
    dir: 'crates/core',
    pkg: 'zerta-core',
    role: {
      en: 'Shared domain types, 12-op ANSI colorFilter math, RingSeries buffers, SQLite StateDb, and 13-cue AudioService (`--features audio`).',
      id: 'Tipe domain inti, matematika colorFilter 12-op, RingSeries, SQLite StateDb, dan AudioService 13 cue (`--features audio`).',
    },
    highlights: ['rusqlite 0.44 bundled', 'rodio 0.23 optional', 'jiff 1.0'],
  },
  {
    dir: 'crates/security',
    pkg: 'zerta-security',
    role: {
      en: 'POSIX shell quoting (`cd --`), file/symlink/FIFO/size guards, strict offline-first PrivacyPolicy, URL allowlist, and secret redaction.',
      id: 'Quoting POSIX (`cd --`), proteksi file/symlink/FIFO/ukuran, PrivacyPolicy offline-first, validasi URL, dan redaksi log.',
    },
    highlights: ['0 unsafe', 'offline-first policy', 'POSIX round-trip tested'],
  },
  {
    dir: 'crates/configuration',
    pkg: 'zerta-configuration',
    role: {
      en: 'Typed TOML config & 14 shortcuts, 21 built-in themes, safe legacy JSON theme importer, custom font discovery, and atomic writes.',
      id: 'Konfigurasi TOML & 14 shortcut, 21 tema bawaan, importer JSON legacy aman, font kustom, dan penyimpanan atomik.',
    },
    highlights: ['21 themes', '6 layout presets', 'atomic save'],
  },
  {
    dir: 'crates/ui',
    pkg: 'zerta-ui',
    role: {
      en: 'Responsive egui/wgpu HUD, SIL OFL-1.1 typography, chamfered vector chrome, 3D WGSL ENCOM Globe, boot choreography, and modals.',
      id: 'HUD responsif egui/wgpu, tipografi SIL OFL-1.1, chrome vektor chamfer, 3D WGSL ENCOM Globe, boot intro, dan modal.',
    },
    highlights: ['wgpu 30.0', '3,937-tile WGSL globe', '4 aspect ratios'],
  },
  {
    dir: 'crates/terminal',
    pkg: 'zerta-terminal',
    role: {
      en: 'In-process 5-tab PTY pool with zero listening sockets, 1,500-line scrollback, SGR/X10 mouse reporting, and direct `/proc` tracking.',
      id: 'Pool PTY 5 tab in-process dengan 0 listening socket, 1.500 baris scrollback, mouse SGR/X10, dan pelacak `/proc` langsung.',
    },
    highlights: ['portable-pty 0.9', 'alacritty_terminal 0.26', 'zero ws:// sockets'],
  },
  {
    dir: 'crates/system_monitor',
    pkg: 'zerta-system-monitor',
    role: {
      en: 'Unified Tokio telemetry actor: dual-bank CPU, 440-dot RAM matrix, Swap, DMI hardware, battery, optional DRM/hwmon GPU, and processes.',
      id: 'Actor telemetri Tokio terpadu: CPU 2-bank, matriks RAM 440-dot, Swap, DMI hardware, baterai, GPU DRM/hwmon, dan proses.',
    },
    highlights: ['sysinfo 0.40', '440-dot safe quantizer', '8-col sortable modal'],
  },
  {
    dir: 'crates/network_monitor',
    pkg: 'zerta-network-monitor',
    role: {
      en: 'Offline-first interface stats, mirrored RX/TX graphs, `/proc/net/tcp*` peer scanner, local `.mmdb` GeoIP, and opt-in rustls/TCP probes.',
      id: 'Statistik interface offline-first, grafik RX/TX cermin, scanner `/proc/net/tcp*`, GeoIP `.mmdb` lokal, dan probe rustls opsional.',
    },
    highlights: ['rustls 0.23', 'maxminddb 0.34', 'strictly opt-in'],
  },
  {
    dir: 'crates/filesystem',
    pkg: 'zerta-filesystem',
    role: {
      en: 'CWD-synced `notify` watcher, 1,664 SVG icon `resvg` cache, Grid/List/Disks views, FuzzyFinder, Text/Image/SVG/PDF (`hayro`) viewers.',
      id: 'Watcher `notify` sinkron CWD, cache 1.664 ikon SVG `resvg`, Grid/List/Disks, FuzzyFinder, viewer Text/Image/SVG/PDF (`hayro`).',
    },
    highlights: ['notify 9.0', 'resvg 0.51', 'hayro 0.10 PDF'],
  },
  {
    dir: 'crates/keyboard',
    pkg: 'zerta-keyboard',
    role: {
      en: '19 multi-language layouts (repaired `en-WORKMAN`), 13 dead-key modes + Greek, 400ms/70ms hold-repeat, physical mirroring, Password Mode.',
      id: '19 layout multibahasa (`en-WORKMAN` diperbaiki), 13 dead-key + Yunani, hold-repeat 400ms/70ms, mirroring fisik, Password Mode.',
    },
    highlights: ['19 layouts', '13 dead-key modes', 'Password Mode'],
  },
]

export interface SecurityMitigation {
  id: string
  severity: 'Critical' | 'High' | 'Medium' | 'Low'
  legacyIssue: BiText
  zertaControl: BiText
  verifiedBy: string
}

export const SECURITY_MITIGATIONS: SecurityMitigation[] = [
  {
    id: 'SEC-REF-01',
    severity: 'Critical',
    legacyIssue: {
      en: 'Unauthenticated PTY WebSocket bound to `0.0.0.0:3000..3005` with broken `Set.length` check.',
      id: 'WebSocket PTY tanpa autentikasi di `0.0.0.0:3000..3005` dengan bug cek `Set.length`.',
    },
    zertaControl: {
      en: 'In-process `portable-pty` + `alacritty_terminal`. Zero TCP or UDP listening sockets opened.',
      id: '`portable-pty` + `alacritty_terminal` langsung di dalam proses. 0 listening socket TCP maupun UDP.',
    },
    verifiedBy: 'phase8_security_audit + live ss -tulnp',
  },
  {
    id: 'SEC-REF-02',
    severity: 'Critical',
    legacyIssue: {
      en: 'Electron `nodeIntegration: true` + unescaped `innerHTML` & inline `onclick` XSS across file editor & toplist.',
      id: 'Electron `nodeIntegration: true` + `innerHTML` & `onclick` XSS tanpa sanitasi di editor file & toplist.',
    },
    zertaControl: {
      en: 'Native `egui`/`wgpu` GPU glyph rendering. No DOM, no HTML parser, no JS runtime, no `eval`.',
      id: 'Rendering glyph GPU native `egui`/`wgpu`. Nol DOM, nol parser HTML, nol runtime JS, nol `eval`.',
    },
    verifiedBy: 'phase8_security_audit (hostile HTML filename test)',
  },
  {
    id: 'SEC-REF-03',
    severity: 'High',
    legacyIssue: {
      en: 'Double-quoted shell interpolation `cd "${name}"` enabling `$(...)` and backtick command injection.',
      id: 'Interpolasi shell kutip ganda `cd "${name}"` yang rentan injeksi `$(...)` dan backtick.',
    },
    zertaControl: {
      en: 'Strict POSIX single-quoting (`shell_quote_posix`) + `cd --` separator + rejection of `\\n`/`\\r`/`\\0`/`ESC`.',
      id: 'Single-quoting POSIX ketat (`shell_quote_posix`) + pemisah `cd --` + penolakan `\\n`/`\\r`/`\\0`/`ESC`.',
    },
    verifiedBy: 'Real `/bin/sh` byte-for-byte round-trip test',
  },
  {
    id: 'SEC-REF-04',
    severity: 'High',
    legacyIssue: {
      en: 'End-of-life Electron 12 / Chromium 89 / Node 14 / `pdfjs-dist` with unpatched CVEs.',
      id: 'Runtime EOL Electron 12 / Chromium 89 / Node 14 / `pdfjs-dist` penuh CVE tidak ditambal.',
    },
    zertaControl: {
      en: 'Current Rust 1.100 ecosystem (`wgpu 30`, `hayro 0.10`, `rusqlite 0.44` bundled SQLite) with automated RustSec audits.',
      id: 'Ekosistem Rust 1.100 modern (`wgpu 30`, `hayro 0.10`, `rusqlite 0.44` SQLite bundled) + audit RustSec otomatis.',
    },
    verifiedBy: 'cargo audit (0 advisories) + cargo deny',
  },
  {
    id: 'SEC-REF-05',
    severity: 'Medium',
    legacyIssue: {
      en: 'Repeated `/bin/sh` spawning of `ps` and `lsof` every second for CWD and foreground process tracking.',
      id: 'Spawning `/bin/sh` untuk `ps` dan `lsof` tiap detik demi melacak CWD dan proses foreground.',
    },
    zertaControl: {
      en: 'Direct Linux `/proc/<pid>/cwd`, `/proc/<pid>/stat` (`tpgid`), and `/proc/<tpgid>/comm` readers.',
      id: 'Pembaca langsung Linux `/proc/<pid>/cwd`, `/proc/<pid>/stat` (`tpgid`), dan `/proc/<tpgid>/comm`.',
    },
    verifiedBy: 'zerta-terminal proc_tracker unit tests',
  },
  {
    id: 'SEC-REF-06',
    severity: 'Medium',
    legacyIssue: {
      en: 'Unsolicited external IP calls, TCP pings, GitHub checks, and auto-downloaded GeoLite2 databases.',
      id: 'Panggilan IP eksternal, TCP ping, cek GitHub, dan auto-download GeoLite2 tanpa izin pengguna.',
    },
    zertaControl: {
      en: 'Strict offline-first `PrivacyPolicy`: all probes & lookups disabled by default; local-only `.mmdb` GeoIP.',
      id: '`PrivacyPolicy` offline-first ketat: seluruh probe mati secara default; GeoIP `.mmdb` hanya file lokal.',
    },
    verifiedBy: 'phase3 + phase6 + --print-privacy-report',
  },
  {
    id: 'SEC-REF-07',
    severity: 'Medium',
    legacyIssue: {
      en: 'Incomplete `_purifyCSS` sanitizer and Node `require()` on user-writable JSON themes.',
      id: 'Sanitizer `_purifyCSS` tidak lengkap dan pemanggilan `require()` pada JSON tema yang bisa diubah user.',
    },
    zertaControl: {
      en: 'Typed TOML themes + declarative 6-value `LayoutPreset`; legacy importer strips arbitrary CSS & `@import`.',
      id: 'Tema TOML bertipe + 6 `LayoutPreset` deklaratif; importer legacy membuang CSS & `@import` berbahaya.',
    },
    verifiedBy: 'All 21 reference JSON themes + hostile CSS test',
  },
  {
    id: 'SEC-REF-08',
    severity: 'Medium',
    legacyIssue: {
      en: 'Unbounded `fs.readFile` vulnerable to OOM crashes or UI hangs on FIFOs, circular symlinks, and huge logs.',
      id: '`fs.readFile` tanpa batas yang rawan OOM atau freeze pada FIFO, symlink melingkar, dan file raksasa.',
    },
    zertaControl: {
      en: 'Pre-read guards reject FIFOs, symlink loops, >10 MiB text, binary files, and block executable/`.desktop` external opens.',
      id: 'Guard menolak FIFO, loop symlink, teks >10 MiB, file biner, serta memblokir eksekusi script/`.desktop` eksternal.',
    },
    verifiedBy: 'phase8_security_audit (mkfifo + loop + 10 MiB)',
  },
  {
    id: 'SEC-REF-09',
    severity: 'Low',
    legacyIssue: {
      en: 'Unconditional overwrite of user themes/keyboards/fonts directories on every boot.',
      id: 'Menimpa folder tema/keyboard/font pengguna secara paksa pada setiap startup.',
    },
    zertaControl: {
      en: 'Atomic temp-file + rename persistence preserving all user customizations under `~/.config/zerta/`.',
      id: 'Penyimpanan atomik temp+rename yang menjaga seluruh kustomisasi pengguna di `~/.config/zerta/`.',
    },
    verifiedBy: 'zerta-configuration atomic write tests',
  },
  {
    id: 'SEC-REF-10',
    severity: 'Low',
    legacyIssue: {
      en: 'Missing log secret redaction and weak random IDs.',
      id: 'Tidak ada redaksi secret pada log dan ID acak lemah.',
    },
    zertaControl: {
      en: 'Structured `tracing` with `LogRedactor` masking tokens, credentials, and sensitive env values.',
      id: 'Logging terstruktur `tracing` + `LogRedactor` menyamarkan token, kredensial, dan env sensitif.',
    },
    verifiedBy: 'zerta-security redaction tests',
  },
]
