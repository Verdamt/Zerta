import { useState } from 'react'
import { ArrowUpRight, ShieldCheck } from 'lucide-react'
import { RevealInView } from '../components/MotionPrimitives'
import { handleSpotlight, PedimentRule, SectionEyebrow } from '../components/SiliconPrimitives'
import { useApp } from '../context/AppContext'
import { REPO_URL } from '../data/releases'

type SpecTab = 'benchmarks' | 'crates' | 'roadmap'

export function SpecsDirectorySection() {
  const { lang } = useApp()
  const [tab, setTab] = useState<SpecTab>('benchmarks')

  const benchCards = [
    {
      num: '01',
      metric: lang === 'id' ? 'Ukuran Binary' : 'Binary Footprint',
      zerta: '36–43 MB',
      ref: '~250–300 MB (Electron)',
      note: 'Core 36–39 MB · +audio 43 MB',
    },
    {
      num: '02',
      metric: lang === 'id' ? 'Memori GUI Wayland' : 'Live Wayland GUI RAM',
      zerta: '142.8 MiB RSS',
      ref: '~450–700 MiB',
      note: '137.2 MiB PSS · 0 kB Swap',
    },
    {
      num: '03',
      metric: lang === 'id' ? 'Frame Terminal (HiDPI)' : 'Terminal Frame (1.25×)',
      zerta: '0.21 ms p50',
      ref: 'Chromium repaint',
      note: '120×36 headless tessellation',
    },
    {
      num: '04',
      metric: lang === 'id' ? 'Frame HUD Penuh 1080p' : 'Full 1080p HUD Frame',
      zerta: '0.75 ms p50',
      ref: '16.67 ms 60 FPS budget',
      note: '4.5% of CPU frame budget',
    },
    {
      num: '05',
      metric: lang === 'id' ? 'Parser ANSI TrueColor' : 'TrueColor ANSI Stream',
      zerta: '57.4 MiB/s',
      ref: 'xterm.js WebSocket',
      note: '1M-iter CI fuzzing verified',
    },
    {
      num: '06',
      metric: lang === 'id' ? 'Ikon File & Viewer' : 'File Icons & Viewers',
      zerta: '0.831 µs/file',
      ref: 'Electron JS file tree',
      note: '1,664 SVGs · hayro PDF · TOCTOU-safe',
    },
  ]

  const safetyBench = {
    metric: lang === 'id' ? 'Port Jaringan, Unsafe & Pra-Probe' : 'Net Ports, Unsafe Code & Pre-Probe',
    zerta: '0 Ports · 0 Unsafe',
    ref: '0.0.0.0:3000..3005 WS',
    note: '149/149 tests · 0 RustSec · <1 ms drm_preprobe',
  }

  const crateRows = [
    { num: '01', layer: 'Entry', pkg: 'zerta-app', scope: lang === 'id' ? 'CLI, panic hook teredaksi, pra-probe DRM <1ms (drm_preprobe)' : 'CLI, redacted panic hook, <1ms DRM pre-probe (drm_preprobe)', guard: '0 unsafe' },
    { num: '02', layer: 'Core', pkg: 'zerta-core', scope: lang === 'id' ? 'colorFilter 12-op, SQLite StateDb, AudioService' : '12-op colorFilter, bundled SQLite StateDb, Audio', guard: '0 unsafe' },
    { num: '03', layer: 'Security', pkg: 'zerta-security', scope: lang === 'id' ? 'POSIX quoting, TOCTOU guard, PrivacyPolicy, redaksi' : 'POSIX quoting, TOCTOU guard, PrivacyPolicy, redaction', guard: '0 unsafe' },
    { num: '04', layer: 'Config', pkg: 'zerta-configuration', scope: lang === 'id' ? 'TOML config, 5 tema, shortcut parser, atomic 0600' : 'TOML config, 5 themes, shortcut parser, atomic 0600', guard: '0 unsafe' },
    { num: '05', layer: 'UI / GPU', pkg: 'zerta-ui', scope: lang === 'id' ? 'HUD Obsidian, HiDPI snap, undercurl, Globe 3D WGSL' : 'Obsidian HUD, HiDPI snap, undercurl, 3D WGSL Globe', guard: '0 unsafe' },
    { num: '06', layer: 'Terminal', pkg: 'zerta-terminal', scope: lang === 'id' ? '5 tab PTY, OSC 4/10/11/12, decset_1004, CSI 14t, pgrp teardown' : '5 PTY tabs, OSC 4/10/11/12, decset_1004, CSI 14t, pgrp teardown', guard: '0 unsafe' },
    { num: '07', layer: 'Telemetry', pkg: 'zerta-system-monitor', scope: lang === 'id' ? 'Actor Tokio spawn_blocking, RAM 440-dot, Linux PSS/RSS/Swap' : 'spawn_blocking Tokio actor, 440-dot RAM, Linux PSS/RSS/Swap', guard: '0 unsafe' },
    { num: '08', layer: 'Network', pkg: 'zerta-network-monitor', scope: lang === 'id' ? 'Offline-first stats, /proc/net/tcp* + .mmdb GeoIP lokal, opt-in rustls' : 'Offline-first stats, /proc/net/tcp* + local .mmdb GeoIP, opt-in rustls', guard: '0 unsafe' },
    { num: '09', layer: 'Files', pkg: 'zerta-filesystem', scope: lang === 'id' ? 'notify watcher (10k cap), 1.664 SVG (0.831 µs/file), hayro PDF' : 'notify watcher (10k cap), 1,664 SVGs (0.831 µs/file), hayro PDF', guard: '0 unsafe' },
  ]

  const roadmapRows: {
    ver: string
    status: string
    scope: string
    gloss?: string
    doc: string
    href: string
  }[] = [
    {
      ver: 'v0.1.11',
      status: lang === 'id' ? 'RILIS' : 'SHIPPED',
      scope:
        lang === 'id'
          ? 'Fondasi 9 crate, OSC 4/10/11/12, undercurl, PSS selektif, 149/149 test'
          : '9-crate foundation, OSC 4/10/11/12, undercurl, selective PSS, 149/149 tests',
      doc: 'CHANGELOG.md',
      href: `${REPO_URL}/blob/main/CHANGELOG.md`,
    },
    {
      ver: 'v0.2.0',
      status: lang === 'id' ? 'BERIKUTNYA' : 'NEXT · SPEC',
      scope:
        lang === 'id'
          ? 'Unix socket 0600 (SO_PEERCRED) + Gerbang hook Claude Code PreToolUse + Timeline'
          : 'Local 0600 Unix socket (SO_PEERCRED) + Claude Code PreToolUse gate + Timeline',
      gloss:
        lang === 'id'
          ? 'Menahan panggilan tool Claude Code berisiko lewat socket lokal privat 0600 untuk meminta persetujuan eksplisit operator sebelum dieksekusi.'
          : 'Pauses risky Claude Code tool calls inside ZERTA over a private 0600 local socket so you can approve or deny them before execution.',
      doc: 'provenance-model.md',
      href: `${REPO_URL}/blob/main/docs/provenance-model.md`,
    },
    {
      ver: 'v0.2.1–0.2.2',
      status: lang === 'id' ? 'TERENCANA' : 'PLANNED',
      scope:
        lang === 'id'
          ? 'Attribution 3-sinyal + OSC 133 + TOML risk policy + Split Panes + Kitty CSI u'
          : '3-signal attribution + OSC 133 + TOML risk policy + Split Panes + Kitty CSI u',
      doc: 'policy-format.md',
      href: `${REPO_URL}/blob/main/docs/policy-format.md`,
    },
    {
      ver: 'v0.3.0–0.4.0',
      status: 'HORIZON',
      scope:
        lang === 'id'
          ? 'Graf lineage Gurita, IPtoASN offline, helper zerta-sensor eBPF opt-in (ADR-001)'
          : 'Gurita lineage graph, offline IPtoASN, opt-in zerta-sensor eBPF helper (ADR-001)',
      gloss:
        lang === 'id'
          ? 'Graf Gurita memetakan pohon sebab-akibat dari tiap agen AI ke subproses, penulisan file, dan koneksi jaringan yang dipicunya dalam satu sesi.'
          : 'Gurita maps the causal tree from each AI agent to every subprocess, file write, and network connection it triggers in a session.',
      doc: 'ebpf-architecture-adr.md',
      href: `${REPO_URL}/blob/main/docs/ebpf-architecture-adr.md`,
    },
  ]

  const tabItems: { id: SpecTab; label: string; shortLabel: string }[] = [
    { id: 'benchmarks', label: lang === 'id' ? 'Benchmark' : 'Benchmarks', shortLabel: lang === 'id' ? 'Benchmark' : 'Benchmarks' },
    { id: 'crates', label: lang === 'id' ? '9 Crate Rust' : '9 Rust Crates', shortLabel: '9 Crates' },
    { id: 'roadmap', label: 'Roadmap 0.2.x', shortLabel: 'Roadmap' },
  ]

  const docHref =
    tab === 'benchmarks'
      ? `${REPO_URL}/blob/main/benchmarks/RESULTS.md`
      : tab === 'crates'
        ? `${REPO_URL}/blob/main/SECURITY.md`
        : `${REPO_URL}/tree/main/docs`

  const docLabel =
    tab === 'benchmarks' ? 'benchmarks/RESULTS.md' : tab === 'crates' ? 'SECURITY.md' : 'docs/ blueprints'

  return (
    <section id="specs" className="relative z-10 pb-14 sm:pb-24">
      <div className="mx-auto max-w-7xl px-4 pt-4 sm:px-10 lg:px-12">
        <RevealInView>
          <div className="mx-auto flex max-w-2xl flex-col items-center text-center">
            <SectionEyebrow
              label={lang === 'id' ? 'Arsitektur & Benchmark' : 'Architecture & Benchmarks'}
            />
            <h2
              className="font-editorial mt-5 text-3xl font-normal leading-[1.08] sm:text-4xl lg:text-[3.05rem]"
              style={{ color: 'var(--ink)', textShadow: '0 4px 28px rgba(0, 0, 0, 0.92)' }}
            >
              {lang === 'id' ? (
                <>
                  Angka terukur, struktur crate,{' '}
                  <em className="italic" style={{ color: 'var(--gold-bright)' }}>
                    dan rencana berikutnya.
                  </em>
                </>
              ) : (
                <>
                  Measured numbers, crate layout,{' '}
                  <em className="italic" style={{ color: 'var(--gold-bright)' }}>
                    and what&apos;s next.
                  </em>
                </>
              )}
            </h2>
            <PedimentRule />
          </div>

          <div
            className="studio-plate project-showcase-plate spotlight-surface mt-8 overflow-hidden rounded-xl sm:mt-10"
            onMouseMove={handleSpotlight}
          >
            {/* 3-Tab Directory Header */}
            <div
              className="flex flex-col gap-3 border-b px-3.5 py-3 sm:flex-row sm:items-center sm:justify-between sm:px-6"
              style={{
                borderColor: 'var(--border)',
                backgroundColor: 'rgba(6, 6, 8, 0.82)',
              }}
            >
              <div className="grid w-full grid-cols-3 gap-1.5 sm:flex sm:w-auto sm:items-center" role="tablist">
                {tabItems.map((t) => {
                  const active = tab === t.id
                  return (
                    <button
                      key={t.id}
                      type="button"
                      role="tab"
                      aria-selected={active}
                      onClick={() => setTab(t.id)}
                      className="rounded-md border px-2 py-1.5 text-center font-mono text-[11px] transition-colors cursor-pointer sm:px-3"
                      style={{
                        backgroundColor: active ? 'var(--gold-soft)' : 'transparent',
                        borderColor: active ? 'var(--gold-ring)' : 'transparent',
                        color: active ? 'var(--gold-bright)' : 'var(--ink-2)',
                        fontWeight: active ? 600 : 400,
                      }}
                    >
                      <span className="sm:hidden">{t.shortLabel}</span>
                      <span className="hidden sm:inline">{t.label}</span>
                    </button>
                  )
                })}
              </div>

              <a
                href={docHref}
                target="_blank"
                rel="noreferrer"
                className="hidden items-center gap-1 font-mono text-[11px] transition-colors hover:text-[var(--gold-bright)] sm:inline-flex"
                style={{ color: 'var(--muted)' }}
              >
                <span>{docLabel}</span>
                <ArrowUpRight className="h-3 w-3" />
              </a>
            </div>

            <div className="p-4 sm:p-6">
              {/* TAB 1: BENCHMARKS — Visual Metric Cards + Full-Width Safety Strip */}
              {tab === 'benchmarks' && (
                <div className="space-y-3.5">
                  <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
                    {benchCards.map((row) => (
                      <div
                        key={row.metric}
                        className="flex flex-col justify-between rounded-lg border p-4 transition-colors hover:border-[var(--gold-ring)]"
                        style={{
                          backgroundColor: 'rgba(6, 6, 8, 0.78)',
                          borderColor: 'var(--border)',
                        }}
                      >
                        <div>
                          <div className="flex items-center justify-between gap-2 font-mono text-[10px]">
                            <span style={{ color: 'var(--muted)' }}>{row.num}</span>
                            <span
                              className="truncate rounded border px-1.5 py-0.5 text-[9.5px]"
                              style={{
                                backgroundColor: 'rgba(255, 255, 255, 0.02)',
                                borderColor: 'var(--border-subtle)',
                                color: 'var(--muted)',
                              }}
                            >
                              vs {row.ref}
                            </span>
                          </div>

                          <div className="mt-2.5 text-xs font-medium" style={{ color: 'var(--ink-2)' }}>
                            {row.metric}
                          </div>

                          <div
                            className="tabular mt-1 font-mono text-xl font-semibold tracking-tight sm:text-[22px]"
                            style={{ color: 'var(--gold-bright)' }}
                          >
                            {row.zerta}
                          </div>
                        </div>

                        <div
                          className="mt-3.5 border-t pt-2.5 font-mono text-[10.5px]"
                          style={{ borderColor: 'var(--border-subtle)', color: 'var(--muted)' }}
                        >
                          {row.note}
                        </div>
                      </div>
                    ))}
                  </div>

                  {/* Full-width Safety & Startup Guarantee Bar */}
                  <div
                    className="flex flex-col justify-between gap-2.5 rounded-lg border px-4 py-3.5 sm:flex-row sm:items-center"
                    style={{
                      backgroundColor: 'rgba(111, 195, 154, 0.05)',
                      borderColor: 'rgba(111, 195, 154, 0.24)',
                    }}
                  >
                    <div className="flex flex-wrap items-center gap-2.5">
                      <ShieldCheck className="h-4 w-4 shrink-0" style={{ color: 'var(--ok)' }} />
                      <span className="text-xs font-medium" style={{ color: 'var(--ink)' }}>
                        {safetyBench.metric}
                      </span>
                      <span
                        className="rounded border px-2 py-0.5 font-mono text-[11px] font-semibold"
                        style={{
                          backgroundColor: 'var(--ok-soft)',
                          borderColor: 'rgba(111, 195, 154, 0.3)',
                          color: 'var(--ok)',
                        }}
                      >
                        {safetyBench.zerta}
                      </span>
                    </div>
                    <div className="flex flex-wrap items-center gap-x-3 gap-y-1 font-mono text-[10.5px]">
                      <span style={{ color: 'var(--ink-2)' }}>{safetyBench.note}</span>
                      <span style={{ color: 'var(--muted)' }}>vs {safetyBench.ref}</span>
                    </div>
                  </div>

                  <p className="pt-1 text-xs leading-relaxed" style={{ color: 'var(--muted)' }}>
                    {lang === 'id'
                      ? 'Kolom pembanding (vs) mengukur ZERTA terhadap workstation Electron / xterm.js WebSocket (mis. eDEX-UI).'
                      : 'Comparison labels (vs) measure ZERTA against Electron / xterm.js WebSocket workstations (e.g. eDEX-UI).'}
                  </p>
                </div>
              )}

              {/* TAB 2: 9 RUST CRATES — Clean 3×3 Workspace Architecture Grid */}
              {tab === 'crates' && (
                <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
                  {crateRows.map((c) => (
                    <div
                      key={c.pkg}
                      className="flex flex-col justify-between rounded-lg border p-4 transition-colors hover:border-[var(--gold-ring)]"
                      style={{
                        backgroundColor: 'rgba(6, 6, 8, 0.78)',
                        borderColor: 'var(--border)',
                      }}
                    >
                      <div>
                        <div className="flex items-center justify-between gap-2 font-mono text-[10px]">
                          <div className="flex items-center gap-2">
                            <span style={{ color: 'var(--muted)' }}>{c.num}</span>
                            <span
                              className="rounded border px-1.5 py-0.5 uppercase tracking-[0.08em]"
                              style={{
                                borderColor: 'var(--border-subtle)',
                                color: 'var(--ink-2)',
                              }}
                            >
                              {c.layer}
                            </span>
                          </div>
                          <span
                            className="rounded border px-1.5 py-0.5"
                            style={{
                              backgroundColor: 'var(--ok-soft)',
                              borderColor: 'rgba(111, 195, 154, 0.28)',
                              color: 'var(--ok)',
                            }}
                          >
                            {c.guard}
                          </span>
                        </div>

                        <div
                          className="mt-2.5 font-mono text-sm font-semibold"
                          style={{ color: 'var(--gold-bright)' }}
                        >
                          {c.pkg}
                        </div>

                        <p className="mt-1.5 text-xs leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                          {c.scope}
                        </p>
                      </div>
                    </div>
                  ))}
                </div>
              )}

              {/* TAB 3: ROADMAP 0.2.x — Responsive Structured Rows */}
              {tab === 'roadmap' && (
                <div className="divide-y" style={{ borderColor: 'var(--border-subtle)' }}>
                  {roadmapRows.map((r) => (
                    <div
                      key={r.ver}
                      className="flex flex-col gap-2 py-3.5 first:pt-1 last:pb-1 md:flex-row md:items-start md:justify-between md:gap-6"
                    >
                      <div className="flex shrink-0 items-center gap-3 md:w-48">
                        <span className="font-mono text-xs font-semibold" style={{ color: 'var(--ink)' }}>
                          {r.ver}
                        </span>
                        <span
                          className="rounded border px-1.5 py-0.5 font-mono text-[10px]"
                          style={{
                            borderColor: r.ver === 'v0.1.11' ? 'rgba(111, 195, 154, 0.3)' : 'var(--border)',
                            backgroundColor: r.ver === 'v0.1.11' ? 'var(--ok-soft)' : 'transparent',
                            color: r.ver === 'v0.1.11' ? 'var(--ok)' : 'var(--gold)',
                          }}
                        >
                          {r.status}
                        </span>
                      </div>

                      <div className="min-w-0 flex-1">
                        <div className="text-xs leading-relaxed sm:text-sm" style={{ color: 'var(--ink-2)' }}>
                          {r.scope}
                        </div>
                        {r.gloss && (
                          <div className="mt-1 text-xs leading-relaxed" style={{ color: 'var(--muted)' }}>
                            {r.gloss}
                          </div>
                        )}
                      </div>

                      <a
                        href={r.href}
                        target="_blank"
                        rel="noreferrer"
                        className="inline-flex shrink-0 items-center gap-1 self-start font-mono text-[11px] hover:underline"
                        style={{ color: 'var(--gold-bright)' }}
                      >
                        <span>{r.doc}</span>
                        <ArrowUpRight className="h-3 w-3" />
                      </a>
                    </div>
                  ))}
                </div>
              )}

              {/* Mobile source doc link */}
              <div className="mt-4 border-t pt-3 text-right sm:hidden" style={{ borderColor: 'var(--border-subtle)' }}>
                <a
                  href={docHref}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-1 font-mono text-[11px]"
                  style={{ color: 'var(--gold)' }}
                >
                  <span>{docLabel}</span>
                  <ArrowUpRight className="h-3 w-3" />
                </a>
              </div>
            </div>
          </div>

          {/* Concise bottom card: What it's built for (Who it's for + vs Alacritty/Kitty/Ghostty) */}
          <div
            className="studio-plate project-showcase-plate spotlight-surface mt-5 overflow-hidden rounded-xl"
            onMouseMove={handleSpotlight}
          >
            <div
              className="flex items-center justify-between gap-2 border-b px-4 py-2.5 font-mono text-[10px] uppercase tracking-[0.18em] sm:px-6"
              style={{
                borderColor: 'var(--border)',
                backgroundColor: 'rgba(6, 6, 8, 0.82)',
                color: 'var(--ink-2)',
              }}
            >
              <span className="flex items-center gap-2">
                <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: 'var(--gold-bright)' }} />
                <span>{lang === 'id' ? 'Dibuat untuk apa' : "What it's built for"}</span>
              </span>
              <span className="hidden sm:inline" style={{ color: 'var(--muted)' }}>
                Linux x86_64 · Offline-First
              </span>
            </div>

            <div
              className="grid grid-cols-1 divide-y md:grid-cols-2 md:divide-x md:divide-y-0"
              style={{ borderColor: 'var(--border-subtle)' }}
            >
              <div className="p-4 sm:p-6">
                <div className="font-mono text-[10.5px] font-semibold uppercase tracking-[0.14em]" style={{ color: 'var(--gold-bright)' }}>
                  {lang === 'id' ? 'Untuk siapa' : "Who it's for"}
                </div>
                <p className="mt-2 text-xs leading-[1.7] sm:text-[13.5px]" style={{ color: 'var(--ink-2)' }}>
                  {lang === 'id'
                    ? 'Developer dan operator Linux yang ingin terminal cepat, pantauan sistem live, dan preview file lokal menyatu di satu jendela offline.'
                    : 'Linux developers and operators who want a fast terminal, live system telemetry, and local file previews in one offline window.'}
                </p>
              </div>

              <div className="p-4 sm:p-6" style={{ borderColor: 'var(--border-subtle)' }}>
                <div className="font-mono text-[10.5px] font-semibold uppercase tracking-[0.14em]" style={{ color: 'var(--gold-bright)' }}>
                  {lang === 'id'
                    ? 'Bedanya dari Alacritty, Kitty, atau Ghostty'
                    : 'Compared to Alacritty, Kitty, or Ghostty'}
                </div>
                <p className="mt-2 text-xs leading-[1.7] sm:text-[13.5px]" style={{ color: 'var(--ink-2)' }}>
                  {lang === 'id'
                    ? 'Terminal minimalis memberi shell cepat yang berdiri sendiri. ZERTA memakai alacritty_terminal lalu menambahkan rail telemetri dan file lipat dalam satu binary Rust tanpa Electron — pas kalau malas bolak-balik antara htop, ss, dan file manager.'
                    : 'Minimal native terminals give you a fast shell on its own. ZERTA builds on alacritty_terminal and adds a collapsible telemetry and file rail in the same zero-Electron Rust binary — handy when you prefer one window over juggling htop, ss, and a file manager.'}
                </p>
              </div>
            </div>
          </div>
        </RevealInView>
      </div>
    </section>
  )
}
