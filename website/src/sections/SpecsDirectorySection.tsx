import { useEffect, useRef, useState } from 'react'
import { ArrowUpRight, ShieldCheck } from 'lucide-react'
import { RevealInView } from '../components/MotionPrimitives'
import { handleSpotlight, PedimentRule, SectionEyebrow } from '../components/SiliconPrimitives'
import { useApp } from '../context/AppContext'
import { REPO_URL } from '../data/releases'

type SpecTab = 'benchmarks' | 'crates' | 'roadmap'

const CRATE_RING_TICKS = Array.from({ length: 9 }, (_, i) => i * 40)

export function SpecsDirectorySection() {
  const { lang } = useApp()
  const [tab, setTab] = useState<SpecTab>('benchmarks')
  const [benchSlide, setBenchSlide] = useState(0)
  const [benchPaused, setBenchPaused] = useState(false)
  const touchStartX = useRef<number | null>(null)
  const resumeTimerRef = useRef<number | null>(null)

  useEffect(() => {
    return () => {
      if (resumeTimerRef.current !== null) {
        window.clearTimeout(resumeTimerRef.current)
      }
    }
  }, [])

  useEffect(() => {
    if (tab !== 'benchmarks' || benchPaused) return
    if (typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
      return
    }
    const id = window.setInterval(() => {
      setBenchSlide((s) => (s + 1) % 3)
    }, 4000)
    return () => window.clearInterval(id)
  }, [tab, benchPaused])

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

  const benchPairs = [
    { label: '01–02', items: [benchCards[0], benchCards[1]] },
    { label: '03–04', items: [benchCards[2], benchCards[3]] },
    { label: '05–06', items: [benchCards[4], benchCards[5]] },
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
              {/* TAB 1: BENCHMARKS — Mobile Auto-Swipe Pair Card (1-2 -> 3-4 -> 5-6) + Desktop 3×2 Grid */}
              {tab === 'benchmarks' && (
                <div className="space-y-3.5">
                  {/* Mobile sequential 2-in-1 auto-swipe card */}
                  <div
                    className="overflow-hidden rounded-lg border sm:hidden"
                    style={{
                      backgroundColor: 'rgba(6, 6, 8, 0.84)',
                      borderColor: 'var(--border)',
                    }}
                    onTouchStart={(e) => {
                      touchStartX.current = e.touches[0]?.clientX ?? null
                      if (resumeTimerRef.current !== null) {
                        window.clearTimeout(resumeTimerRef.current)
                        resumeTimerRef.current = null
                      }
                      setBenchPaused(true)
                    }}
                    onTouchEnd={(e) => {
                      const startX = touchStartX.current
                      const endX = e.changedTouches[0]?.clientX ?? null
                      if (startX !== null && endX !== null) {
                        const dx = endX - startX
                        if (dx < -36) setBenchSlide((s) => (s + 1) % 3)
                        else if (dx > 36) setBenchSlide((s) => (s + 2) % 3)
                      }
                      touchStartX.current = null
                      resumeTimerRef.current = window.setTimeout(() => {
                        setBenchPaused(false)
                        resumeTimerRef.current = null
                      }, 2500)
                    }}
                  >
                    <div
                      className="flex items-center justify-between border-b px-3.5 py-2 font-mono text-[10px]"
                      style={{
                        borderColor: 'var(--border-subtle)',
                        backgroundColor: 'rgba(10, 10, 12, 0.9)',
                      }}
                    >
                      <span className="flex items-center gap-2" style={{ color: 'var(--gold-bright)' }}>
                        <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: 'var(--gold-bright)' }} />
                        <span>{benchPairs[benchSlide].label} / 06</span>
                      </span>
                      <div className="flex items-center gap-1.5" role="tablist" aria-label="Benchmark slides">
                        {benchPairs.map((pair, idx) => (
                          <button
                            key={pair.label}
                            type="button"
                            role="tab"
                            aria-selected={benchSlide === idx}
                            aria-label={`Benchmarks ${pair.label}`}
                            onClick={() => setBenchSlide(idx)}
                            className="h-1.5 rounded-full transition-all cursor-pointer"
                            style={{
                              width: benchSlide === idx ? '18px' : '6px',
                              backgroundColor: benchSlide === idx ? 'var(--gold-bright)' : 'rgba(200, 174, 116, 0.28)',
                            }}
                          />
                        ))}
                      </div>
                    </div>

                    <div className="overflow-hidden">
                      <div
                        className="flex transition-transform duration-500 ease-out"
                        style={{ transform: `translate3d(-${benchSlide * 100}%, 0, 0)` }}
                      >
                        {benchPairs.map((pair) => (
                          <div
                            key={pair.label}
                            className="w-full shrink-0 divide-y"
                            style={{ borderColor: 'var(--border-subtle)' }}
                          >
                            {pair.items.map((row) => (
                              <div key={row.num} className="p-4">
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
                                <div className="mt-2 text-xs font-medium" style={{ color: 'var(--ink-2)' }}>
                                  {row.metric}
                                </div>
                                <div
                                  className="tabular mt-1 font-mono text-xl font-semibold tracking-tight"
                                  style={{ color: 'var(--gold-bright)' }}
                                >
                                  {row.zerta}
                                </div>
                                <div className="mt-2 font-mono text-[10.5px]" style={{ color: 'var(--muted)' }}>
                                  {row.note}
                                </div>
                              </div>
                            ))}
                          </div>
                        ))}
                      </div>
                    </div>
                  </div>

                  {/* Desktop & Tablet 3×2 Metric Grid */}
                  <div className="hidden grid-cols-2 gap-3 sm:grid lg:grid-cols-3">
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

              {/* TAB 2: 9 RUST CRATES — 2-Card Layout: Top Animated Circular 0-Unsafe Graph + Bottom Running Sponsor Marquee */}
              {tab === 'crates' && (
                <div className="space-y-4">
                  {/* Card 1: Animated Circular Graph — 0 Unsafe across 9/9 Crates */}
                  <div
                    className="flex flex-col items-center gap-5 rounded-lg border p-5 sm:flex-row sm:items-center sm:gap-8 sm:p-6"
                    style={{
                      backgroundColor: 'rgba(6, 6, 8, 0.82)',
                      borderColor: 'rgba(111, 195, 154, 0.24)',
                    }}
                  >
                    {/* Animated Circular Radial Gauge */}
                    <div className="relative flex h-36 w-36 shrink-0 items-center justify-center">
                      <svg
                        viewBox="0 0 144 144"
                        className="h-full w-full"
                        role="img"
                        aria-label={lang === 'id' ? 'Grafik lingkaran 0 unsafe pada 9 dari 9 crate Rust' : 'Circular graph showing 0 unsafe across 9 of 9 Rust crates'}
                      >
                        {/* Outer ambient dashed orbit */}
                        <circle
                          cx="72"
                          cy="72"
                          r="64"
                          fill="none"
                          stroke="rgba(200, 174, 116, 0.2)"
                          strokeWidth="1"
                          strokeDasharray="3 6"
                          className="unsafe-ring-orbit"
                        />

                        {/* 9 radial ticks representing the 9 workspace crates */}
                        {CRATE_RING_TICKS.map((deg) => (
                          <line
                            key={deg}
                            x1="72"
                            y1="10"
                            x2="72"
                            y2="15"
                            stroke="rgba(200, 174, 116, 0.52)"
                            strokeWidth="1.2"
                            transform={`rotate(${deg} 72 72)`}
                          />
                        ))}

                        {/* Base track circle */}
                        <circle
                          cx="72"
                          cy="72"
                          r="52"
                          fill="none"
                          stroke="rgba(111, 195, 154, 0.14)"
                          strokeWidth="6"
                        />

                        {/* Soft pulsing safety aura */}
                        <circle
                          cx="72"
                          cy="72"
                          r="52"
                          fill="none"
                          stroke="rgba(111, 195, 154, 0.34)"
                          strokeWidth="10"
                          className="unsafe-ring-pulse"
                        />

                        {/* Full 100% safe emerald gauge ring */}
                        <circle
                          cx="72"
                          cy="72"
                          r="52"
                          fill="none"
                          stroke="var(--ok)"
                          strokeWidth="5.5"
                          strokeLinecap="round"
                        />

                        {/* Animated orbiting gold telemetry dot */}
                        <g className="unsafe-ring-orbit">
                          <circle cx="72" cy="20" r="3.4" fill="var(--gold-bright)" />
                        </g>
                      </svg>

                      <div className="pointer-events-none absolute inset-0 flex flex-col items-center justify-center text-center font-mono">
                        <span className="tabular text-2xl font-semibold leading-none" style={{ color: 'var(--ok)' }}>
                          0
                        </span>
                        <span
                          className="mt-1 text-[9.5px] font-semibold uppercase tracking-[0.16em]"
                          style={{ color: 'var(--ink)' }}
                        >
                          UNSAFE
                        </span>
                        <span className="mt-0.5 text-[9px]" style={{ color: 'var(--muted)' }}>
                          9 / 9 CRATES
                        </span>
                      </div>
                    </div>

                    {/* Right / Bottom Guarantee Breakdown */}
                    <div className="min-w-0 flex-1 text-center sm:text-left">
                      <span
                        className="inline-flex items-center gap-1.5 rounded border px-2 py-0.5 font-mono text-[10px]"
                        style={{
                          backgroundColor: 'var(--ok-soft)',
                          borderColor: 'rgba(111, 195, 154, 0.3)',
                          color: 'var(--ok)',
                        }}
                      >
                        <ShieldCheck className="h-3 w-3" />
                        <span>#![forbid(unsafe_code)]</span>
                      </span>

                      <h3 className="mt-2.5 text-base font-semibold sm:text-lg" style={{ color: 'var(--ink)' }}>
                        {lang === 'id'
                          ? '100% Rust aman di seluruh 9 crate workspace'
                          : '100% safe Rust across all 9 workspace crates'}
                      </h3>

                      <p className="mt-1.5 text-xs leading-relaxed sm:text-[13px]" style={{ color: 'var(--ink-2)' }}>
                        {lang === 'id'
                          ? 'Larangan blok unsafe ditegakkan di tingkat compiler pada seluruh crate inti, dilengkapi 149/149 test workspace (+12 audio) dan 0 advisory RustSec.'
                          : 'Compile-time safe Rust is enforced across every core crate, backed by 149/149 workspace tests (+12 audio) and 0 RustSec advisories.'}
                      </p>

                      <div className="mt-3.5 flex flex-wrap items-center justify-center gap-2 font-mono text-[10.5px] sm:justify-start">
                        <span
                          className="rounded border px-2.5 py-1"
                          style={{ borderColor: 'var(--border)', color: 'var(--gold-bright)' }}
                        >
                          9 / 9 Crates
                        </span>
                        <span
                          className="rounded border px-2.5 py-1"
                          style={{ borderColor: 'rgba(111, 195, 154, 0.3)', color: 'var(--ok)' }}
                        >
                          0 Unsafe Blocks
                        </span>
                        <span
                          className="rounded border px-2.5 py-1"
                          style={{ borderColor: 'var(--border)', color: 'var(--ink-2)' }}
                        >
                          0 RustSec
                        </span>
                      </div>
                    </div>
                  </div>

                  {/* Card 2: Running Sponsor-Style Marquee of all 9 Crates */}
                  <div
                    className="overflow-hidden rounded-lg border"
                    style={{
                      backgroundColor: 'rgba(6, 6, 8, 0.82)',
                      borderColor: 'var(--border)',
                    }}
                  >
                    <div
                      className="flex items-center justify-between gap-2 border-b px-4 py-2.5 font-mono text-[10px] uppercase tracking-[0.16em]"
                      style={{
                        borderColor: 'var(--border-subtle)',
                        backgroundColor: 'rgba(10, 10, 12, 0.88)',
                        color: 'var(--ink-2)',
                      }}
                    >
                      <span className="flex items-center gap-2">
                        <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: 'var(--gold-bright)' }} />
                        <span>{lang === 'id' ? '9 Crate Workspace' : '9 Workspace Crates'}</span>
                      </span>
                      <span style={{ color: 'var(--ok)' }}>ALL 0 UNSAFE</span>
                    </div>

                    <div className="ticker-surface marquee-mask w-full min-w-0" aria-label="9 Rust workspace crates">
                      <div className="marquee-track crates-marquee-track">
                        {[0, 1].map((half) => (
                          <div
                            key={half}
                            className="flex shrink-0 items-stretch"
                            aria-hidden={half === 1 ? true : undefined}
                          >
                            {crateRows.map((c) => (
                              <div key={`${half}-${c.pkg}`} className="flex shrink-0 items-center">
                                <div className="ticker-item flex items-center gap-4 px-5 py-4 sm:px-7 sm:py-5">
                                  <div className="whitespace-nowrap">
                                    <div className="flex items-center gap-2 font-mono text-[9.5px]">
                                      <span style={{ color: 'var(--muted)' }}>{c.num}</span>
                                      <span
                                        className="rounded border px-1.5 py-0.5 uppercase tracking-[0.06em]"
                                        style={{ borderColor: 'var(--border-subtle)', color: 'var(--ink-2)' }}
                                      >
                                        {c.layer}
                                      </span>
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
                                      className="mt-1.5 font-mono text-sm font-semibold"
                                      style={{ color: 'var(--gold-bright)' }}
                                    >
                                      {c.pkg}
                                    </div>
                                  </div>

                                  <span
                                    aria-hidden="true"
                                    className="h-9 w-px shrink-0"
                                    style={{ backgroundColor: 'var(--border)' }}
                                  />

                                  <div
                                    className="max-w-[270px] text-xs leading-snug sm:max-w-[320px]"
                                    style={{ color: 'var(--ink-2)' }}
                                  >
                                    {c.scope}
                                  </div>
                                </div>

                                <span
                                  aria-hidden="true"
                                  className="h-1.5 w-1.5 shrink-0 rotate-45"
                                  style={{ backgroundColor: 'var(--gold)', opacity: 0.55 }}
                                />
                              </div>
                            ))}
                          </div>
                        ))}
                      </div>
                    </div>
                  </div>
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
