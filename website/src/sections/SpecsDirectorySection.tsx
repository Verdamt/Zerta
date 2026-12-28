import { useState } from 'react'
import { ArrowUpRight } from 'lucide-react'
import { RevealInView } from '../components/MotionPrimitives'
import { PedimentRule, SectionEyebrow } from '../components/SiliconPrimitives'
import { useApp } from '../context/AppContext'
import { REPO_URL } from '../data/releases'

type SpecTab = 'benchmarks' | 'crates' | 'roadmap'

export function SpecsDirectorySection() {
  const { lang } = useApp()
  const [tab, setTab] = useState<SpecTab>('benchmarks')

  const benchRows = [
    {
      metric: lang === 'id' ? 'Ukuran Binary' : 'Binary Footprint',
      zerta: '36–43 MB',
      ref: '~250–300 MB (Electron)',
      note: 'Core 36–39 MB · +audio 43 MB',
    },
    {
      metric: lang === 'id' ? 'Memori GUI Wayland' : 'Live Wayland GUI RAM',
      zerta: '142.8 MiB RSS',
      ref: '~450–700 MiB',
      note: '137.2 MiB PSS · 0 kB Swap',
    },
    {
      metric: lang === 'id' ? 'Frame Terminal (HiDPI)' : 'Terminal Frame (1.25×)',
      zerta: '0.21 ms p50',
      ref: 'Chromium repaint',
      note: '120×36 headless tessellation',
    },
    {
      metric: lang === 'id' ? 'Frame HUD Penuh 1080p' : 'Full 1080p HUD Frame',
      zerta: '0.75 ms p50',
      ref: '16.67 ms 60 FPS budget',
      note: '4.5% of CPU frame budget',
    },
    {
      metric: lang === 'id' ? 'Parser ANSI TrueColor' : 'TrueColor ANSI Stream',
      zerta: '57.4 MiB/s',
      ref: 'xterm.js WebSocket',
      note: '1M-iter CI fuzzing verified',
    },
    {
      metric: lang === 'id' ? 'Ikon File & Viewer' : 'File Icons & Viewers',
      zerta: '0.831 µs/file',
      ref: 'Electron JS file tree',
      note: '1,664 SVGs · hayro PDF · TOCTOU-safe',
    },
    {
      metric: lang === 'id' ? 'Port Jaringan & Unsafe' : 'Net Ports & Unsafe Code',
      zerta: '0 Ports · 0 Unsafe',
      ref: '0.0.0.0:3000..3005 WS',
      note: '149/149 tests · 0 RustSec · <1 ms drm_preprobe',
    },
  ]

  const crateRows = [
    { pkg: 'zerta-app', scope: lang === 'id' ? 'CLI, panic hook teredaksi, pra-probe DRM <1ms (drm_preprobe)' : 'CLI, redacted panic hook, <1ms DRM pre-probe (drm_preprobe)', guard: '0 unsafe' },
    { pkg: 'zerta-core', scope: lang === 'id' ? 'colorFilter 12-op, SQLite StateDb, AudioService' : '12-op colorFilter, bundled SQLite StateDb, Audio', guard: '0 unsafe' },
    { pkg: 'zerta-security', scope: lang === 'id' ? 'POSIX quoting, TOCTOU guard, PrivacyPolicy, redaksi' : 'POSIX quoting, TOCTOU guard, PrivacyPolicy, redaction', guard: '0 unsafe' },
    { pkg: 'zerta-configuration', scope: lang === 'id' ? 'TOML config, 5 tema, shortcut parser, atomic 0600' : 'TOML config, 5 themes, shortcut parser, atomic 0600', guard: '0 unsafe' },
    { pkg: 'zerta-ui', scope: lang === 'id' ? 'HUD Obsidian, HiDPI snap, undercurl, Globe 3D WGSL' : 'Obsidian HUD, HiDPI snap, undercurl, 3D WGSL Globe', guard: '0 unsafe' },
    { pkg: 'zerta-terminal', scope: lang === 'id' ? '5 tab PTY, OSC 4/10/11/12, decset_1004, CSI 14t, pgrp teardown' : '5 PTY tabs, OSC 4/10/11/12, decset_1004, CSI 14t, pgrp teardown', guard: '0 unsafe' },
    { pkg: 'zerta-system-monitor', scope: lang === 'id' ? 'Actor Tokio spawn_blocking, RAM 440-dot, Linux PSS/RSS/Swap' : 'spawn_blocking Tokio actor, 440-dot RAM, Linux PSS/RSS/Swap', guard: '0 unsafe' },
    { pkg: 'zerta-network-monitor', scope: lang === 'id' ? 'Offline-first stats, /proc/net/tcp* + .mmdb GeoIP lokal, opt-in rustls' : 'Offline-first stats, /proc/net/tcp* + local .mmdb GeoIP, opt-in rustls', guard: '0 unsafe' },
    { pkg: 'zerta-filesystem', scope: lang === 'id' ? 'notify watcher (10k cap), 1.664 SVG (0.831 µs/file), hayro PDF' : 'notify watcher (10k cap), 1,664 SVGs (0.831 µs/file), hayro PDF', guard: '0 unsafe' },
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

          <div className="studio-plate project-showcase-plate mt-8 overflow-hidden rounded-xl sm:mt-10">
            {/* Equal 3-Tab Directory Header (full-width 3-col on mobile, inline on sm+) */}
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

            {/* Mobile-Native Stacked Directory Rows (zero horizontal clipping!) */}
            <div className="divide-y px-4 py-1 md:hidden" style={{ borderColor: 'var(--border-subtle)' }}>
              {tab === 'benchmarks' &&
                benchRows.map((row) => (
                  <div key={row.metric} className="py-3.5">
                    <div className="flex items-baseline justify-between gap-3">
                      <span className="text-[13px] font-medium" style={{ color: 'var(--ink)' }}>
                        {row.metric}
                      </span>
                      <span
                        className="tabular shrink-0 font-mono text-xs font-semibold"
                        style={{ color: 'var(--gold-bright)' }}
                      >
                        {row.zerta}
                      </span>
                    </div>
                    <div className="mt-1.5 flex flex-wrap items-center justify-between gap-x-3 gap-y-0.5 font-mono text-[10.5px]">
                      <span style={{ color: 'var(--ink-2)' }}>{row.note}</span>
                      <span style={{ color: 'var(--muted)' }}>vs {row.ref}</span>
                    </div>
                  </div>
                ))}

              {tab === 'crates' &&
                crateRows.map((c) => (
                  <div key={c.pkg} className="py-3.5">
                    <div className="flex items-center justify-between gap-2">
                      <span className="font-mono text-xs font-semibold" style={{ color: 'var(--gold-bright)' }}>
                        {c.pkg}
                      </span>
                      <span className="font-mono text-[10.5px]" style={{ color: 'var(--ok)' }}>
                        {c.guard}
                      </span>
                    </div>
                    <p className="mt-1 text-xs leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                      {c.scope}
                    </p>
                  </div>
                ))}

              {tab === 'roadmap' &&
                roadmapRows.map((r) => (
                  <div key={r.ver} className="py-3.5">
                    <div className="flex items-center justify-between gap-2">
                      <div className="flex items-center gap-2">
                        <span className="font-mono text-xs font-semibold" style={{ color: 'var(--ink)' }}>
                          {r.ver}
                        </span>
                        <span
                          className="font-mono text-[10px]"
                          style={{ color: r.ver === 'v0.1.11' ? 'var(--ok)' : 'var(--gold)' }}
                        >
                          {r.status}
                        </span>
                      </div>
                      <a
                        href={r.href}
                        target="_blank"
                        rel="noreferrer"
                        className="inline-flex items-center gap-0.5 font-mono text-[10.5px]"
                        style={{ color: 'var(--gold-bright)' }}
                      >
                        <span>{r.doc}</span>
                        <ArrowUpRight className="h-3 w-3" />
                      </a>
                    </div>
                    <p className="mt-1.5 text-xs leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                      {r.scope}
                    </p>
                    {r.gloss && (
                      <p className="mt-1 text-[11px] leading-relaxed" style={{ color: 'var(--muted)' }}>
                        {r.gloss}
                      </p>
                    )}
                  </div>
                ))}

              {tab === 'benchmarks' && (
                <p className="py-3 text-[11px] leading-relaxed" style={{ color: 'var(--muted)' }}>
                  {lang === 'id'
                    ? 'Kolom referensi membandingkan ZERTA dengan workstation Electron / xterm.js WebSocket. Dibanding terminal native minimalis (Alacritty, Kitty, Ghostty), ZERTA menyatukan Inspector Rail, telemetri lokal, dan viewer file aman dalam satu jendela offline-first.'
                    : 'Reference column compares against Electron / xterm.js WebSocket workstations. Unlike minimal native terminals (Alacritty, Kitty, Ghostty), ZERTA integrates a collapsible Inspector Rail, local telemetry, and built-in file viewers in one offline-first window.'}
                </p>
              )}

              <div className="py-3 text-right">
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

            {/* Desktop Sleek Editorial Table */}
            <div className="hidden overflow-x-auto p-2 sm:p-4 md:block">
              {tab === 'benchmarks' && (
                <table className="w-full text-left text-xs sm:text-sm">
                  <thead>
                    <tr
                      className="border-b font-mono text-[11px] uppercase tracking-[0.12em]"
                      style={{ borderColor: 'var(--border)', color: 'var(--muted)' }}
                    >
                      <th className="py-3 pr-6 pl-3 font-medium">Metric</th>
                      <th className="py-3 pr-6 font-medium">ZERTA v0.1.11</th>
                      <th className="py-3 pr-6 font-medium">Reference</th>
                      <th className="py-3 pr-3 font-medium">Notes</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y" style={{ borderColor: 'var(--border-subtle)' }}>
                    {benchRows.map((row) => (
                      <tr key={row.metric} className="transition-colors hover:bg-[var(--gold-soft)]/50">
                        <td className="py-3.5 pr-6 pl-3 whitespace-nowrap font-medium" style={{ color: 'var(--ink)' }}>
                          {row.metric}
                        </td>
                        <td
                          className="tabular py-3.5 pr-6 whitespace-nowrap font-mono text-xs font-semibold"
                          style={{ color: 'var(--gold-bright)' }}
                        >
                          {row.zerta}
                        </td>
                        <td className="py-3.5 pr-6 whitespace-nowrap font-mono text-xs" style={{ color: 'var(--muted)' }}>
                          {row.ref}
                        </td>
                        <td className="py-3.5 pr-3 text-xs" style={{ color: 'var(--ink-2)' }}>
                          {row.note}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}

              {tab === 'benchmarks' && (
                <p
                  className="mt-3 border-t px-3 pt-3 pb-1 text-xs leading-relaxed"
                  style={{ borderColor: 'var(--border-subtle)', color: 'var(--muted)' }}
                >
                  {lang === 'id'
                    ? 'Kolom referensi membandingkan ZERTA dengan workstation berbasis Electron / xterm.js WebSocket (mis. eDEX-UI). Berbeda dari terminal native minimalis (Alacritty, Kitty, Ghostty), ZERTA menyatukan Inspector Rail lipat, telemetri lokal, dan viewer file bawaan dalam satu jendela offline-first.'
                    : 'Reference column compares ZERTA against Electron / xterm.js WebSocket workstations (e.g. eDEX-UI). Unlike minimal native terminals (Alacritty, Kitty, Ghostty), ZERTA integrates a collapsible Inspector Rail, local telemetry, and built-in file viewers in one offline-first window.'}
                </p>
              )}

              {tab === 'crates' && (
                <table className="w-full text-left text-xs sm:text-sm">
                  <thead>
                    <tr
                      className="border-b font-mono text-[11px] uppercase tracking-[0.12em]"
                      style={{ borderColor: 'var(--border)', color: 'var(--muted)' }}
                    >
                      <th className="py-3 pr-6 pl-3 font-medium">Crate</th>
                      <th className="py-3 pr-6 font-medium">Responsibility</th>
                      <th className="py-3 pr-3 text-right font-medium">Guarantee</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y" style={{ borderColor: 'var(--border-subtle)' }}>
                    {crateRows.map((c) => (
                      <tr key={c.pkg} className="transition-colors hover:bg-[var(--gold-soft)]/50">
                        <td
                          className="py-3.5 pr-6 pl-3 whitespace-nowrap font-mono text-xs font-medium"
                          style={{ color: 'var(--gold-bright)' }}
                        >
                          {c.pkg}
                        </td>
                        <td className="py-3.5 pr-6 text-xs sm:text-sm" style={{ color: 'var(--ink-2)' }}>
                          {c.scope}
                        </td>
                        <td
                          className="py-3.5 pr-3 text-right whitespace-nowrap font-mono text-xs"
                          style={{ color: 'var(--ok)' }}
                        >
                          {c.guard}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}

              {tab === 'roadmap' && (
                <table className="w-full text-left text-xs sm:text-sm">
                  <thead>
                    <tr
                      className="border-b font-mono text-[11px] uppercase tracking-[0.12em]"
                      style={{ borderColor: 'var(--border)', color: 'var(--muted)' }}
                    >
                      <th className="py-3 pr-6 pl-3 font-medium">Line</th>
                      <th className="py-3 pr-6 font-medium">Stage</th>
                      <th className="py-3 pr-6 font-medium">Scope</th>
                      <th className="py-3 pr-3 font-medium">Spec</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y" style={{ borderColor: 'var(--border-subtle)' }}>
                    {roadmapRows.map((r) => (
                      <tr key={r.ver} className="transition-colors hover:bg-[var(--gold-soft)]/50">
                        <td
                          className="py-3.5 pr-6 pl-3 whitespace-nowrap font-mono text-xs font-semibold"
                          style={{ color: 'var(--ink)' }}
                        >
                          {r.ver}
                        </td>
                        <td
                          className="py-3.5 pr-6 whitespace-nowrap font-mono text-[11px]"
                          style={{ color: r.ver === 'v0.1.11' ? 'var(--ok)' : 'var(--gold)' }}
                        >
                          {r.status}
                        </td>
                        <td className="py-3.5 pr-6 text-xs sm:text-sm" style={{ color: 'var(--ink-2)' }}>
                          <div>{r.scope}</div>
                          {r.gloss && (
                            <div className="mt-1 text-xs leading-relaxed" style={{ color: 'var(--muted)' }}>
                              {r.gloss}
                            </div>
                          )}
                        </td>
                        <td className="py-3.5 pr-3 whitespace-nowrap font-mono text-xs">
                          <a
                            href={r.href}
                            target="_blank"
                            rel="noreferrer"
                            className="inline-flex items-center gap-1 hover:underline"
                            style={{ color: 'var(--gold-bright)' }}
                          >
                            <span>{r.doc}</span>
                            <ArrowUpRight className="h-3 w-3" />
                          </a>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>
          </div>
        </RevealInView>
      </div>
    </section>
  )
}
