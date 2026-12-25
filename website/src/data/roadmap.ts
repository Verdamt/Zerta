import type { BiText } from '../i18n/translations'

export interface RoadmapMilestone {
  version: string
  stage: 'shipped' | 'next' | 'planned' | 'horizon'
  stageLabel: BiText
  title: BiText
  summary: BiText
  items: BiText[]
  honestNote: BiText
}

export const ROADMAP_MILESTONES: RoadmapMilestone[] = [
  {
    version: 'v0.1.x (v0.1.11)',
    stage: 'shipped',
    stageLabel: { en: 'SHIPPED · FROZEN LINE', id: 'RILIS · LINI STABIL' },
    title: {
      en: 'Foundation, Terminal Fidelity & Audit Hardening',
      id: 'Fondasi, Fidelitas Terminal & Hardening Audit',
    },
    summary: {
      en: 'Consolidated Rust-native desktop terminal: 9 crates with 0 unsafe code, 149/149 workspace tests (+12 audio), 1M-iter CI ANSI fuzzing, windowed-first UX, OSC 4/10/11/12 & undercurl, <1ms GPU pre-probe, and Linux packages.',
      id: 'Terminal desktop native Rust terkonsolidasi: 9 crate dengan 0 unsafe code, 149/149 test workspace (+12 audio), fuzzing ANSI 1M iterasi di CI, UX windowed-first, OSC 4/10/11/12 & undercurl, pra-probe GPU <1ms, serta paket Linux.',
    },
    items: [
      { en: 'Lock-safe deferred PTY replies, OSC 4/10/11/12 theme sync, CSI 14t & DECSET 1004', id: 'Balasan PTY bebas-lock, sinkron tema OSC 4/10/11/12, CSI 14t & DECSET 1004' },
      { en: 'Selective Linux PSS telemetry, fail-closed cd guard & TOCTOU-safe viewers', id: 'Telemetri PSS Linux selektif, fail-closed cd guard & viewer anti-TOCTOU' },
      { en: '5 blueprint specs published in docs/ for the 0.2.0–0.4.0 line', id: '5 dokumen spesifikasi blueprint terbit di docs/ untuk lini 0.2.0–0.4.0' },
    ],
    honestNote: {
      en: 'Verified in the live binary today. Zero AI agent hooks are bundled yet.',
      id: 'Terverifikasi di binary rilis hari ini. Belum memuat hook agen AI.',
    },
  },
  {
    version: 'v0.2.0',
    stage: 'next',
    stageLabel: { en: 'NEXT · SPEC PUBLISHED', id: 'BERIKUTNYA · SPEC TERBIT' },
    title: {
      en: 'Claude Code Hook Gate, Local 0600 IPC & Timeline',
      id: 'Gerbang Hook Claude Code, IPC Lokal 0600 & Timeline',
    },
    summary: {
      en: 'First defensive AI-agent guardrail milestone: hardened `$XDG_RUNTIME_DIR/zerta/` (`0600`) Unix socket with `SO_PEERCRED` + per-PTY HMAC nonce, Claude Code `PreToolUse` adapter, and a read-only activity timeline.',
      id: 'Milestone guardrail agen AI pertama: Unix domain socket `$XDG_RUNTIME_DIR/zerta/` (`0600`) ber-`SO_PEERCRED` + nonce HMAC per-PTY, adapter `PreToolUse` Claude Code, dan timeline aktivitas read-only.',
    },
    items: [
      { en: '3-tier Gate: Safe (logged) · Watch (alert) · RequireApproval (interactive prompt)', id: 'Gerbang 3 tingkat: Safe (dicatat) · Watch (alert) · RequireApproval (konfirmasi)' },
      { en: 'Fail-closed deny inside ZERTA sessions; automatic pass-through outside ZERTA', id: 'Fail-closed tolak di dalam sesi ZERTA; otomatis pass-through di luar ZERTA' },
      { en: 'Bounded 64 KiB JSON IPC frames, timeouts & approval rate-limiting', id: 'Batas payload JSON IPC 64 KiB, timeout & rate-limit popup approval' },
    ],
    honestNote: {
      en: 'Blueprint in docs/provenance-model.md — human-in-the-loop safety net, not a kernel sandbox.',
      id: 'Blueprint di docs/provenance-model.md — jaring pengaman human-in-the-loop, bukan sandbox kernel.',
    },
  },
  {
    version: 'v0.2.1 – v0.2.2',
    stage: 'planned',
    stageLabel: { en: 'PLANNED · ERGONOMICS & POLICY', id: 'TERENCANA · ERGONOMI & POLICY' },
    title: {
      en: 'Multi-Signal Attribution, Risk Policy & Split Panes',
      id: 'Attribution Multi-Sinyal, Policy Kategori Risiko & Split Panes',
    },
    summary: {
      en: 'Three-signal human-vs-agent attribution (PTY source, shell preexec + OSC 133, rootless cgroup v2 / procfs), semantic TOML policy categories, plus daily-driver Split Panes, Scrollback Search, OSC 8 URLs & Kitty `CSI u`.',
      id: 'Attribution 3-sinyal manusia-vs-agen (input PTY, shell preexec + OSC 133, cgroup v2 rootless / procfs), policy TOML berbasis kategori risiko, ditambah Split Panes, Scrollback Search, URL OSC 8 & Kitty `CSI u`.',
    },
    items: [
      { en: 'Argument-normalized risk categories (`privilege_escalation`, `recursive_delete`, `fetch_to_shell`)', id: 'Kategori risiko ternormalisasi (`privilege_escalation`, `recursive_delete`, `fetch_to_shell`)' },
      { en: 'In-window Split Panes with TIOCSWINSZ reflow & opt-in tab/CWD Workspace Restore', id: 'Split Panes dalam jendela dengan reflow TIOCSWINSZ & Workspace Restore opt-in' },
      { en: 'Paste Guardrail + Production SSH Alert banner', id: 'Paste Guardrail + banner peringatan Production SSH' },
    ],
    honestNote: {
      en: 'Explicitly documented as anti-accident heuristics; unknown ancestry falls back to Origin::Unknown.',
      id: 'Didokumentasikan jujur sebagai heuristik anti-kecelakaan; asal tak pasti jatuh ke Origin::Unknown.',
    },
  },
  {
    version: 'v0.3.0 – v0.4.0',
    stage: 'horizon',
    stageLabel: { en: 'HORIZON · LINEAGE & ENFORCE', id: 'HORIZON · LINEAGE & ENFORCE' },
    title: {
      en: 'Gurita Causal Graph, Offline IPtoASN & Opt-In eBPF Sensor',
      id: 'Graf Kausal Gurita, IPtoASN Offline & Sensor eBPF Opt-In',
    },
    summary: {
      en: 'Collapse entire agent trees by `root_id` in the Gurita lineage panel, track unique workspace file writes via `inotify`, add optional <1.5 MB Public Domain IPtoASN for the 3D Globe, and introduce an opt-in privileged `zerta-sensor` helper for true kernel enforcement.',
      id: 'Ringkas seluruh pohon aksi agen per `root_id` di panel Gurita, rekam file unik yang berubah via `inotify`, tambah dataset Public Domain IPtoASN <1,5 MB opsional untuk Globe 3D, serta helper opsional `zerta-sensor` untuk enforcement kernel sejati.',
    },
    items: [
      { en: 'Gurita lineage panel (`Fork` / `Exec` / `Net` edges) + Agent Inspector', id: 'Panel lineage Gurita (edge `Fork` / `Exec` / `Net`) + Agent Inspector' },
      { en: 'Headless `--monitor-json` NDJSON export & opt-in redacted `history.db` (`0600`)', id: 'Ekspor NDJSON `--monitor-json` & `history.db` teredaksi (`0600`) opt-in' },
      { en: 'ADR-001: separate `zerta-sensor` binary keeps all 9 core crates 0-unsafe & rootless', id: 'ADR-001: binary terpisah `zerta-sensor` menjaga 9 crate inti tetap 0-unsafe & rootless' },
    ],
    honestNote: {
      en: 'Only actions stopped by hooks or v0.4.0 kernel enforcement are labeled "blocked"; alerts remain "detected".',
      id: 'Hanya aksi yang benar-benar dihentikan hook atau enforcement v0.4.0 yang berlabel "diblokir".',
    },
  },
]
