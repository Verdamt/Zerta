import type { BiText } from '../i18n/translations'

export interface WorkspaceCrate {
  code: string
  dir: string
  pkg: string
  role: BiText
  highlights: string[]
}

export const WORKSPACE_CRATES: WorkspaceCrate[] = [
  {
    code: 'DIE-01',
    dir: 'crates/app',
    pkg: 'zerta-app',
    role: {
      en: 'Binary entrypoint (`zerta`), CLI flags, redacted global panic hook, <1ms DRM/Vulkan pre-probe, single-instance lock, and 1M-iter ANSI fuzz harness.',
      id: 'Entrypoint binary (`zerta`), flag CLI, panic hook teredaksi, pra-probe DRM/Vulkan <1ms, single-instance lock, dan harness fuzz ANSI 1M iterasi.',
    },
    highlights: ['clap 4.5', 'eframe / wgpu', 'DRM pre-probe'],
  },
  {
    code: 'DIE-02',
    dir: 'crates/core',
    pkg: 'zerta-core',
    role: {
      en: 'Shared domain types, 12-op ANSI colorFilter math, RingSeries buffers, bundled SQLite StateDb (auto-GPU cache & window state), and 13-cue AudioService.',
      id: 'Tipe domain inti, colorFilter ANSI 12-op, RingSeries, SQLite StateDb bundled (cache auto-GPU & state window), dan AudioService 13 cue.',
    },
    highlights: ['rusqlite bundled', 'rodio optional', 'zero unsafe'],
  },
  {
    code: 'DIE-03',
    dir: 'crates/security',
    pkg: 'zerta-security',
    role: {
      en: 'POSIX & fish shell quoting (`cd --`), TOCTOU-bounded `read_validated_bytes`, symlink/FIFO guards, strict offline-first `PrivacyPolicy`, and best-effort log redaction.',
      id: 'Quoting shell POSIX & fish (`cd --`), `read_validated_bytes` anti-TOCTOU, guard symlink/FIFO, `PrivacyPolicy` offline-first, dan redaksi log best-effort.',
    },
    highlights: ['TOCTOU .take()', 'offline-first', 'fuzz-tested'],
  },
  {
    code: 'DIE-04',
    dir: 'crates/configuration',
    pkg: 'zerta-configuration',
    role: {
      en: 'Typed TOML config & UI-agnostic shortcut parser, conflict-safe legacy migration, 5 curated themes, strict ASCII identifiers, and `0600` fsync atomic writes.',
      id: 'Konfigurasi TOML & parser shortcut bebas-UI, migrasi legacy anti-konflik, 5 tema terkurasi, validasi identifier ketat, dan tulis atomik `0600` + fsync.',
    },
    highlights: ['5 curated themes', '0600 atomic + fsync', 'conflict-safe'],
  },
  {
    code: 'DIE-05',
    dir: 'crates/ui',
    pkg: 'zerta-ui',
    role: {
      en: 'VERDAMT Obsidian HUD, fractional HiDPI pixel snapping, wavy undercurl renderer, collapsible Inspector Rail, Command Palette, HUD notice queue, and on-demand 3D WGSL Globe.',
      id: 'HUD VERDAMT Obsidian, pixel-snapping HiDPI fraksional, render undercurl bergelombang, Inspector Rail lipat, Command Palette, antrean notice HUD, dan Globe 3D WGSL on-demand.',
    },
    highlights: ['wgpu 3D globe', 'HiDPI snap', 'undercurl'],
  },
  {
    code: 'DIE-06',
    dir: 'crates/terminal',
    pkg: 'zerta-terminal',
    role: {
      en: 'In-process 5-tab PTY pool (`portable-pty` + `alacritty_terminal`), lock-safe deferred replies, OSC 4/10/11/12 & CSI 14t queries, DECSET 1004 focus, and process-group teardown.',
      id: 'Pool PTY 5-tab in-process (`portable-pty` + `alacritty_terminal`), balasan PTY bebas-lock, query OSC 4/10/11/12 & CSI 14t, fokus DECSET 1004, dan teardown process-group.',
    },
    highlights: ['0 net ports', 'OSC 4/10/11/12', 'pgrp teardown'],
  },
  {
    code: 'DIE-07',
    dir: 'crates/system_monitor',
    pkg: 'zerta-system-monitor',
    role: {
      en: 'Non-blocking (`spawn_blocking`) Tokio telemetry actor: dual-bank CPU, 440-dot RAM matrix, Swap, DMI hardware, optional DRM/hwmon GPU, and selective Linux PSS process scans.',
      id: 'Actor telemetri Tokio non-blocking (`spawn_blocking`): CPU 2-bank, matriks RAM 440-dot, Swap, hardware DMI, GPU DRM/hwmon, dan scan PSS proses Linux selektif.',
    },
    highlights: ['spawn_blocking', 'Linux PSS / RSS*', '440-dot RAM'],
  },
  {
    code: 'DIE-08',
    dir: 'crates/network_monitor',
    pkg: 'zerta-network-monitor',
    role: {
      en: 'Offline-first interface stats, visibility-gated `/proc/net/tcp*` peer scanner, local `.mmdb` GeoIP, and opt-in cached-root `rustls` HTTPS / TCP probes.',
      id: 'Statistik interface offline-first, scanner peer `/proc/net/tcp*` berbasis visibilitas, GeoIP `.mmdb` lokal, dan probe `rustls` HTTPS/TCP opt-in dengan cache root TLS.',
    },
    highlights: ['rustls cached roots', 'local .mmdb', 'strictly opt-in'],
  },
  {
    code: 'DIE-09',
    dir: 'crates/filesystem',
    pkg: 'zerta-filesystem',
    role: {
      en: 'CWD-synced `notify` watcher, 10,000-entry bounded directory scans, 1,664 SVG icon `resvg` cache, FuzzyFinder, dirty-confirm Text Editor, 64 MiB Image/SVG & `hayro` PDF viewers.',
      id: 'Watcher `notify` sinkron CWD, scan direktori berbatas 10.000 entri, cache 1.664 ikon SVG `resvg`, FuzzyFinder, Text Editor berkonfirmasi, serta viewer Image/SVG 64 MiB & PDF `hayro`.',
    },
    highlights: ['10k cap', '64 MiB anti-bomb', 'hayro pure-Rust PDF'],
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
      en: 'Unauthenticated PTY WebSocket bound to `0.0.0.0:3000..3005` exposing host shells to LAN peers.',
      id: 'WebSocket PTY tanpa autentikasi di `0.0.0.0:3000..3005` yang membuka shell host ke jaringan.',
    },
    zertaControl: {
      en: 'In-process `portable-pty` + `alacritty_terminal` with lock-safe deferred replies and zero listening TCP/UDP network ports.',
      id: '`portable-pty` + `alacritty_terminal` in-process dengan antrean balasan bebas-lock dan 0 port jaringan (TCP/UDP) yang listening.',
    },
    verifiedBy: 'security_policy + ss -tulnp',
  },
  {
    id: 'SEC-REF-02',
    severity: 'Critical',
    legacyIssue: {
      en: 'Electron `nodeIntegration: true` + unescaped `innerHTML` & inline `onclick` XSS in file views & toplist.',
      id: 'Electron `nodeIntegration: true` + `innerHTML` & `onclick` XSS tanpa sanitasi di viewer & toplist.',
    },
    zertaControl: {
      en: 'Native `egui`/`wgpu` GPU glyph rendering — zero DOM, zero HTML parser, zero JS runtime, and `#![forbid(unsafe_code)]` across all 9 crates.',
      id: 'Rendering glyph GPU native `egui`/`wgpu` — nol DOM, nol parser HTML, nol runtime JS, dan `#![forbid(unsafe_code)]` di 9/9 crate.',
    },
    verifiedBy: 'forbid(unsafe_code) + hostile HTML test',
  },
  {
    id: 'SEC-REF-03',
    severity: 'High',
    legacyIssue: {
      en: 'Double-quoted shell interpolation `cd "${name}"` enabling `$(...)` injection and unsolicited command execution.',
      id: 'Interpolasi kutip ganda `cd "${name}"` yang rentan injeksi `$(...)` dan eksekusi perintah setengah ketik.',
    },
    zertaControl: {
      en: 'Strict POSIX/fish single-quoting (`cd --`), control-char rejection, plus fail-closed PTY cursor guard opening detached explorer if shell input is dirty.',
      id: 'Single-quoting POSIX/fish ketat (`cd --`), tolak karakter kontrol, ditambah fail-closed guard baris PTY agar klik folder tak memicu perintah setengah diketik.',
    },
    verifiedBy: 'Real /bin/sh round-trip + fail-closed matrix',
  },
  {
    id: 'SEC-REF-04',
    severity: 'High',
    legacyIssue: {
      en: 'End-of-life Electron 12 / Chromium 89 / Node 14 / `pdfjs-dist` carrying unpatched CVEs.',
      id: 'Runtime EOL Electron 12 / Chromium 89 / Node 14 / `pdfjs-dist` dengan CVE terbuka.',
    },
    zertaControl: {
      en: 'Modern Rust 1.95+ native toolchain with bundled SQLite, pure-Rust `hayro` PDF, automated `cargo audit` & `cargo deny`, plus 1M-iteration CI ANSI fuzzing.',
      id: 'Toolchain Rust 1.95+ modern dengan SQLite bundled, PDF pure-Rust `hayro`, `cargo audit` & `cargo deny` otomatis, plus fuzzing ANSI 1 juta iterasi di CI.',
    },
    verifiedBy: 'cargo audit (0) + ansi_fuzz CI',
  },
  {
    id: 'SEC-REF-05',
    severity: 'Medium',
    legacyIssue: {
      en: 'TOCTOU file size checks and unbounded `read_dir` / `fs.readFile` hangs on FIFOs, huge dirs, or symlink loops.',
      id: 'Cek ukuran file TOCTOU serta `read_dir` / `fs.readFile` tanpa batas pada FIFO, folder raksasa, atau loop symlink.',
    },
    zertaControl: {
      en: '`read_validated_bytes()` (`File::metadata` + `.take(max + 1)`), 10,000-entry directory cap with truncation banner, 64 MiB anti-bomb cap, and blocked `.desktop`/executable opens.',
      id: '`read_validated_bytes()` (`File::metadata` + `.take(max + 1)`), batas 10.000 entri direktori + banner jujur, cap gambar 64 MiB, dan blokir eksekusi `.desktop`.',
    },
    verifiedBy: 'security_policy + TOCTOU swap tests',
  },
  {
    id: 'SEC-REF-06',
    severity: 'Medium',
    legacyIssue: {
      en: 'Unsolicited external IP calls, TCP pings, update checks, and automatic GeoLite2 downloads on boot.',
      id: 'Panggilan IP eksternal, TCP ping, cek update, dan unduhan GeoLite2 otomatis saat boot.',
    },
    zertaControl: {
      en: 'Strict offline-first `PrivacyPolicy` (all outbound probes disabled by default), cached-root opt-in `rustls`, and local-only `.mmdb` GeoIP.',
      id: '`PrivacyPolicy` offline-first ketat (seluruh probe keluar mati default), `rustls` opt-in ber-cache, dan GeoIP `.mmdb` lokal saja.',
    },
    verifiedBy: 'monitoring_integration + --print-privacy-report',
  },
  {
    id: 'SEC-REF-07',
    severity: 'Medium',
    legacyIssue: {
      en: 'Repeated `/bin/sh` spawning of `ps`/`lsof`, orphaned PTY grandchild processes, and blocking `Drop` teardown.',
      id: 'Spawn `/bin/sh` berulang untuk `ps`/`lsof`, proses cucu PTY yatim, dan shutdown blocking.',
    },
    zertaControl: {
      en: 'Direct Linux `/proc` tracking, zero-unsafe `rustix` process-group teardown (`SIGHUP`/`SIGTERM`/`SIGKILL`), and parallel `<= 120 ms` multi-tab `close_all()`.',
      id: 'Pembaca `/proc` langsung, teardown process-group `rustix` bebas-unsafe (`SIGHUP`/`SIGTERM`/`SIGKILL`), dan penutupan paralel 5 tab `<= 120 ms`.',
    },
    verifiedBy: 'terminal_lifecycle + pgrp tests',
  },
  {
    id: 'SEC-REF-08',
    severity: 'Low',
    legacyIssue: {
      en: 'Non-durable config overwrites, raw unredacted crash panics, and permissive identifier strings.',
      id: 'Penulisan config tidak atomik, crash panic mentah tanpa redaksi, dan validasi identifier longgar.',
    },
    zertaControl: {
      en: 'Exclusive `0600` temp+rename + parent-dir `fsync` + dead-PID temp cleanup, best-effort redacted panic hook (`LogRedactor`), and strict ASCII identifier validation rejecting bidi overrides.',
      id: 'Temp eksklusif `0600` + rename + `fsync` direktori + bersih orphan, panic hook teredaksi best-effort (`LogRedactor`), dan validasi identifier ASCII tolak Unicode bidi.',
    },
    verifiedBy: 'zerta-configuration + redaction fuzz tests',
  },
]
