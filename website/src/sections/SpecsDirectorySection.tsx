import { useEffect, useRef, useState } from 'react'
import { ArrowUpRight, ChevronLeft, ChevronRight, ShieldCheck } from 'lucide-react'
import { RevealInView } from '../components/MotionPrimitives'
import { handleSpotlight, PedimentRule, SectionEyebrow } from '../components/SiliconPrimitives'
import { useApp } from '../context/AppContext'
import { REPO_URL } from '../data/releases'

type MobileSpecTab = 'benchmarks' | 'crates'

export function SpecsDirectorySection() {
  const { lang } = useApp()
  const [mobileTab, setMobileTab] = useState<MobileSpecTab>('benchmarks')
  const [benchSlide, setBenchSlide] = useState(0)
  const [benchPaused, setBenchPaused] = useState(false)
  const dragStartX = useRef<number | null>(null)
  const resumeTimerRef = useRef<number | null>(null)

  useEffect(() => {
    return () => {
      if (resumeTimerRef.current !== null) {
        window.clearTimeout(resumeTimerRef.current)
      }
    }
  }, [])

  useEffect(() => {
    if (benchPaused) return
    if (typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
      return
    }
    const id = window.setInterval(() => {
      setBenchSlide((s) => (s + 1) % 3)
    }, 4500)
    return () => window.clearInterval(id)
  }, [benchPaused])

  const pauseBriefly = () => {
    if (resumeTimerRef.current !== null) {
      window.clearTimeout(resumeTimerRef.current)
    }
    setBenchPaused(true)
    resumeTimerRef.current = window.setTimeout(() => {
      setBenchPaused(false)
      resumeTimerRef.current = null
    }, 5500)
  }

  const goPrevBench = () => {
    pauseBriefly()
    setBenchSlide((s) => (s + 2) % 3)
  }

  const goNextBench = () => {
    pauseBriefly()
    setBenchSlide((s) => (s + 1) % 3)
  }

  const goToBench = (idx: number) => {
    pauseBriefly()
    setBenchSlide(idx)
  }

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
    metric: lang === 'id' ? 'Port Jaringan, Unsafe & Pra-Probe' : 'Net Ports, Unsafe & Pre-Probe',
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

  const roadmapNodes: {
    ver: string
    stage: 'shipped' | 'next' | 'planned' | 'horizon'
    status: string
    plan: string
    doc: string
    href: string
  }[] = [
    {
      ver: 'v0.1.11',
      stage: 'shipped',
      status: lang === 'id' ? 'RILIS' : 'SHIPPED',
      plan: lang === 'id'
        ? 'Fondasi 9 crate 0-unsafe, PTY in-process & 149/149 test.'
        : '9-crate 0-unsafe foundation, in-process PTY & 149/149 tests.',
      doc: 'CHANGELOG.md',
      href: `${REPO_URL}/blob/main/CHANGELOG.md`,
    },
    {
      ver: 'v0.2.0',
      stage: 'next',
      status: lang === 'id' ? 'BERIKUTNYA' : 'NEXT',
      plan: lang === 'id'
        ? 'Socket lokal 0600 & gerbang persetujuan Claude Code.'
        : 'Local 0600 socket & Claude Code approval gate.',
      doc: 'provenance-model.md',
      href: `${REPO_URL}/blob/main/docs/provenance-model.md`,
    },
    {
      ver: 'v0.2.1–0.2.2',
      stage: 'planned',
      status: lang === 'id' ? 'TERENCANA' : 'PLANNED',
      plan: lang === 'id'
        ? 'Atribusi 3-sinyal, kebijakan risiko TOML & Split Panes.'
        : '3-signal attribution, TOML risk policy & Split Panes.',
      doc: 'policy-format.md',
      href: `${REPO_URL}/blob/main/docs/policy-format.md`,
    },
    {
      ver: 'v0.3.0–0.4.0',
      stage: 'horizon',
      status: 'HORIZON',
      plan: lang === 'id'
        ? 'Graf lineage Gurita & helper sensor eBPF opt-in.'
        : 'Gurita lineage graph & opt-in eBPF sensor helper.',
      doc: 'ebpf-architecture-adr.md',
      href: `${REPO_URL}/blob/main/docs/ebpf-architecture-adr.md`,
    },
  ]

  const renderBenchCarousel = (compactHeader = false) => (
    <div className="flex h-full flex-col justify-between space-y-3.5">
      <div
        className="overflow-hidden rounded-lg border select-none"
        style={{
          backgroundColor: 'rgba(6, 6, 8, 0.84)',
          borderColor: 'var(--border)',
          touchAction: 'pan-y',
        }}
        onMouseEnter={() => setBenchPaused(true)}
        onMouseLeave={() => setBenchPaused(false)}
        onPointerDown={(e) => {
          dragStartX.current = e.clientX
          if (e.pointerType === 'touch') pauseBriefly()
        }}
        onPointerUp={(e) => {
          const startX = dragStartX.current
          dragStartX.current = null
          if (startX === null) return
          const dx = e.clientX - startX
          if (dx < -36) goNextBench()
          else if (dx > 36) goPrevBench()
        }}
        onPointerCancel={() => {
          dragStartX.current = null
        }}
      >
        {/* Slide Header with Pair Indicator + Dots + Prev/Next Buttons */}
        <div
          className="flex items-center justify-between gap-2 border-b px-3.5 py-2.5 font-mono text-[10px]"
          style={{
            borderColor: 'var(--border-subtle)',
            backgroundColor: 'rgba(10, 10, 12, 0.92)',
          }}
        >
          <span className="flex items-center gap-2" style={{ color: 'var(--gold-bright)' }}>
            <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: 'var(--gold-bright)' }} />
            <span>{benchPairs[benchSlide].label} / 06</span>
            {!compactHeader && (
              <span className="hidden xl:inline" style={{ color: 'var(--muted)' }}>
                · {lang === 'id' ? 'Geser atau klik panah' : 'Swipe or use arrows'}
              </span>
            )}
          </span>

          <div className="flex items-center gap-2">
            <div className="flex items-center gap-1.5" role="tablist" aria-label="Benchmark slides">
              {benchPairs.map((pair, idx) => (
                <button
                  key={pair.label}
                  type="button"
                  role="tab"
                  aria-selected={benchSlide === idx}
                  aria-label={`Benchmarks ${pair.label}`}
                  onClick={() => goToBench(idx)}
                  className="h-1.5 rounded-full transition-all cursor-pointer"
                  style={{
                    width: benchSlide === idx ? '18px' : '6px',
                    backgroundColor: benchSlide === idx ? 'var(--gold-bright)' : 'rgba(200, 174, 116, 0.28)',
                  }}
                />
              ))}
            </div>

            <div className="flex items-center gap-1">
              <button
                type="button"
                onClick={goPrevBench}
                aria-label={lang === 'id' ? 'Slide benchmark sebelumnya' : 'Previous benchmark slide'}
                className="inline-flex h-6 w-6 items-center justify-center rounded border transition-colors hover:border-[var(--gold)] hover:bg-[var(--gold-soft)] cursor-pointer"
                style={{ borderColor: 'var(--border)', color: 'var(--ink-2)' }}
              >
                <ChevronLeft className="h-3.5 w-3.5" />
              </button>
              <button
                type="button"
                onClick={goNextBench}
                aria-label={lang === 'id' ? 'Slide benchmark berikutnya' : 'Next benchmark slide'}
                className="inline-flex h-6 w-6 items-center justify-center rounded border transition-colors hover:border-[var(--gold)] hover:bg-[var(--gold-soft)] cursor-pointer"
                style={{ borderColor: 'var(--border)', color: 'var(--ink-2)' }}
              >
                <ChevronRight className="h-3.5 w-3.5" />
              </button>
            </div>
          </div>
        </div>

        {/* Sliding 2-Metric Track */}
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
                  <div key={row.num} className="p-4 sm:px-5 sm:py-4">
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
                      className="tabular mt-1 font-mono text-xl font-semibold tracking-tight sm:text-[22px]"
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

      {/* Compact Safety & Startup Guarantee Bar */}
      <div
        className="rounded-lg border px-3.5 py-3"
        style={{
          backgroundColor: 'rgba(111, 195, 154, 0.05)',
          borderColor: 'rgba(111, 195, 154, 0.24)',
        }}
      >
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <ShieldCheck className="h-4 w-4 shrink-0" style={{ color: 'var(--ok)' }} />
            <span className="text-xs font-medium" style={{ color: 'var(--ink)' }}>
              {safetyBench.metric}
            </span>
          </div>
          <span
            className="rounded border px-2 py-0.5 font-mono text-[10.5px] font-semibold"
            style={{
              backgroundColor: 'var(--ok-soft)',
              borderColor: 'rgba(111, 195, 154, 0.3)',
              color: 'var(--ok)',
            }}
          >
            {safetyBench.zerta}
          </span>
        </div>
        <div className="mt-2 flex flex-wrap items-center justify-between gap-x-3 gap-y-1 font-mono text-[10px]">
          <span style={{ color: 'var(--ink-2)' }}>{safetyBench.note}</span>
          <span style={{ color: 'var(--muted)' }}>vs {safetyBench.ref}</span>
        </div>
      </div>

      <p className="text-[11px] leading-relaxed" style={{ color: 'var(--muted)' }}>
        {lang === 'id'
          ? 'Pembanding (vs) mengukur ZERTA terhadap workstation Electron / xterm.js WebSocket (mis. eDEX-UI).'
          : 'Comparison labels (vs) measure ZERTA against Electron / xterm.js WebSocket workstations (e.g. eDEX-UI).'}
      </p>
    </div>
  )

  const renderCratesPanel = () => (
    <div className="flex h-full flex-col gap-3.5">
      {/* Minimalist Lightweight 9-Segment Integrity Bar */}
      <div
        className="flex flex-1 flex-col justify-between rounded-lg border p-4 sm:p-5"
        style={{
          backgroundColor: 'rgba(6, 6, 8, 0.84)',
          borderColor: 'rgba(111, 195, 154, 0.22)',
        }}
      >
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div>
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

            <div className="mt-3 flex items-baseline gap-2.5">
              <span
                className="tabular font-mono text-3xl font-semibold leading-none sm:text-[34px]"
                style={{ color: 'var(--ok)' }}
              >
                0
              </span>
              <div>
                <div className="font-mono text-xs font-semibold uppercase tracking-[0.12em]" style={{ color: 'var(--ink)' }}>
                  {lang === 'id' ? 'Blok Unsafe' : 'Unsafe Blocks'}
                </div>
                <div className="font-mono text-[10px]" style={{ color: 'var(--muted)' }}>
                  9 / 9 crates · 100% safe Rust
                </div>
              </div>
            </div>
          </div>

          <div className="flex flex-wrap gap-1.5 font-mono text-[10px]">
            <span
              className="rounded border px-2 py-1"
              style={{ borderColor: 'var(--border)', color: 'var(--gold-bright)' }}
            >
              149/149 tests
            </span>
            <span
              className="rounded border px-2 py-1"
              style={{ borderColor: 'rgba(111, 195, 154, 0.28)', color: 'var(--ok)' }}
            >
              0 RustSec
            </span>
          </div>
        </div>

        {/* 9-Segment Precision Bar with Lightweight GPU Scan Beam */}
        <div className="mt-4">
          <div className="relative overflow-hidden rounded-md p-0.5">
            <div className="grid grid-cols-9 gap-1.5" aria-label="9 safe Rust workspace crates">
              {crateRows.map((c) => (
                <div key={c.num} className="space-y-1 text-center">
                  <div
                    className="h-2.5 w-full rounded-[3px] border"
                    style={{
                      backgroundColor: 'rgba(111, 195, 154, 0.22)',
                      borderColor: 'rgba(111, 195, 154, 0.48)',
                    }}
                    title={`${c.pkg} (${c.guard})`}
                  />
                  <div className="font-mono text-[8.5px]" style={{ color: 'var(--muted)' }}>
                    {c.num}
                  </div>
                </div>
              ))}
            </div>

            {/* Subtle single light sweep across the 9 verified crate bars */}
            <div
              aria-hidden="true"
              className="crate-scan-beam pointer-events-none absolute top-0.5 left-0 h-2.5 w-1/4 rounded-full"
              style={{
                background:
                  'linear-gradient(90deg, transparent 0%, rgba(230, 209, 158, 0.65) 50%, transparent 100%)',
              }}
            />
          </div>
        </div>

        <p className="mt-3 text-xs leading-relaxed" style={{ color: 'var(--ink-2)' }}>
          {lang === 'id'
            ? 'Keamanan memori ditegakkan di level compiler pada seluruh 9 crate inti — tanpa blok unsafe.'
            : 'Compile-time memory safety enforced across all 9 core crates — zero unsafe blocks.'}
        </p>
      </div>

      {/* Running Sponsor-Style Marquee of all 9 Crates */}
      <div
        className="overflow-hidden rounded-lg border"
        style={{
          backgroundColor: 'rgba(6, 6, 8, 0.84)',
          borderColor: 'var(--border)',
        }}
      >
        <div
          className="flex items-center justify-between gap-2 border-b px-3.5 py-2 font-mono text-[10px] uppercase tracking-[0.16em]"
          style={{
            borderColor: 'var(--border-subtle)',
            backgroundColor: 'rgba(10, 10, 12, 0.92)',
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
                    <div className="ticker-item flex items-center gap-4 px-5 py-4 sm:px-6 sm:py-4.5">
                      <div className="whitespace-nowrap">
                        <div className="flex items-center gap-1.5 font-mono text-[9.5px]">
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
                        className="max-w-[260px] text-xs leading-snug sm:max-w-[300px]"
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
  )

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

          {/* 1. MEASURED NUMBERS CARD — Desktop: 2 Side-by-Side Containers (Left: Benchmarks | Right: 9 Crates); Mobile: 2 Tabs */}
          <div
            className="studio-plate project-showcase-plate spotlight-surface mt-8 overflow-hidden rounded-xl sm:mt-10"
            onMouseMove={handleSpotlight}
          >
            {/* Mobile / Tablet 2-Tab Header (< lg) */}
            <div
              className="flex items-center justify-between gap-3 border-b px-3.5 py-3 lg:hidden"
              style={{
                borderColor: 'var(--border)',
                backgroundColor: 'rgba(6, 6, 8, 0.84)',
              }}
            >
              <div className="grid w-full grid-cols-2 gap-1.5 sm:flex sm:w-auto" role="tablist">
                {[
                  { id: 'benchmarks' as const, label: lang === 'id' ? 'Benchmark' : 'Benchmarks' },
                  { id: 'crates' as const, label: lang === 'id' ? '9 Crate Rust' : '9 Rust Crates' },
                ].map((t) => {
                  const active = mobileTab === t.id
                  return (
                    <button
                      key={t.id}
                      type="button"
                      role="tab"
                      aria-selected={active}
                      onClick={() => setMobileTab(t.id)}
                      className="rounded-md border px-3 py-1.5 text-center font-mono text-[11px] transition-colors cursor-pointer"
                      style={{
                        backgroundColor: active ? 'var(--gold-soft)' : 'transparent',
                        borderColor: active ? 'var(--gold-ring)' : 'transparent',
                        color: active ? 'var(--gold-bright)' : 'var(--ink-2)',
                        fontWeight: active ? 600 : 400,
                      }}
                    >
                      {t.label}
                    </button>
                  )
                })}
              </div>

              <a
                href={
                  mobileTab === 'benchmarks'
                    ? `${REPO_URL}/blob/main/benchmarks/RESULTS.md`
                    : `${REPO_URL}/blob/main/SECURITY.md`
                }
                target="_blank"
                rel="noreferrer"
                className="hidden shrink-0 items-center gap-1 font-mono text-[11px] hover:underline sm:inline-flex"
                style={{ color: 'var(--muted)' }}
              >
                <span>{mobileTab === 'benchmarks' ? 'RESULTS.md' : 'SECURITY.md'}</span>
                <ArrowUpRight className="h-3 w-3" />
              </a>
            </div>

            {/* Mobile / Tablet Active Panel (< lg) */}
            <div className="p-4 sm:p-5 lg:hidden">
              {mobileTab === 'benchmarks' ? renderBenchCarousel(true) : renderCratesPanel()}

              <div className="mt-4 border-t pt-3 text-right sm:hidden" style={{ borderColor: 'var(--border-subtle)' }}>
                <a
                  href={
                    mobileTab === 'benchmarks'
                      ? `${REPO_URL}/blob/main/benchmarks/RESULTS.md`
                      : `${REPO_URL}/blob/main/SECURITY.md`
                  }
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-1 font-mono text-[11px]"
                  style={{ color: 'var(--gold)' }}
                >
                  <span>{mobileTab === 'benchmarks' ? 'benchmarks/RESULTS.md' : 'SECURITY.md'}</span>
                  <ArrowUpRight className="h-3 w-3" />
                </a>
              </div>
            </div>

            {/* Desktop Unified Split Card (lg+): Left = Benchmarks | Right = 9 Rust Crates */}
            <div className="hidden lg:block">
              <div
                className="grid grid-cols-2 divide-x border-b"
                style={{
                  borderColor: 'var(--border)',
                  backgroundColor: 'rgba(6, 6, 8, 0.84)',
                }}
              >
                <div className="flex items-center justify-between gap-2 px-6 py-3 font-mono text-[10.5px]">
                  <span className="flex items-center gap-2 uppercase tracking-[0.16em]" style={{ color: 'var(--gold-bright)' }}>
                    <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: 'var(--gold-bright)' }} />
                    <span>{lang === 'id' ? 'Benchmark' : 'Benchmarks'}</span>
                  </span>
                  <a
                    href={`${REPO_URL}/blob/main/benchmarks/RESULTS.md`}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-1 transition-colors hover:text-[var(--gold-bright)]"
                    style={{ color: 'var(--muted)' }}
                  >
                    <span>benchmarks/RESULTS.md</span>
                    <ArrowUpRight className="h-3 w-3" />
                  </a>
                </div>

                <div
                  className="flex items-center justify-between gap-2 px-6 py-3 font-mono text-[10.5px]"
                  style={{ borderColor: 'var(--border)' }}
                >
                  <span className="flex items-center gap-2 uppercase tracking-[0.16em]" style={{ color: 'var(--gold-bright)' }}>
                    <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: 'var(--ok)' }} />
                    <span>{lang === 'id' ? '9 Crate Rust' : '9 Rust Crates'}</span>
                  </span>
                  <a
                    href={`${REPO_URL}/blob/main/SECURITY.md`}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-1 transition-colors hover:text-[var(--gold-bright)]"
                    style={{ color: 'var(--muted)' }}
                  >
                    <span>SECURITY.md</span>
                    <ArrowUpRight className="h-3 w-3" />
                  </a>
                </div>
              </div>

              <div
                className="grid grid-cols-2 divide-x"
                style={{ borderColor: 'var(--border-subtle)' }}
              >
                <div className="min-w-0 p-6">{renderBenchCarousel(false)}</div>
                <div className="min-w-0 p-6" style={{ borderColor: 'var(--border-subtle)' }}>
                  {renderCratesPanel()}
                </div>
              </div>
            </div>
          </div>

          {/* 2. WHAT IT'S BUILT FOR CARD */}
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

          {/* 3. CONNECTED ROADMAP TIMELINE CARD (Below "What it's built for" — Desktop Horizontal Line + Mobile Vertical Line) */}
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
                <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: 'var(--ok)' }} />
                <span>Roadmap</span>
              </span>
              <a
                href={`${REPO_URL}/tree/main/docs`}
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center gap-1 transition-colors hover:text-[var(--gold-bright)]"
                style={{ color: 'var(--muted)' }}
              >
                <span>docs/</span>
                <ArrowUpRight className="h-3 w-3" />
              </a>
            </div>

            {/* Desktop Horizontal Connected Timeline (md+) */}
            <div className="hidden p-6 md:block">
              <div className="relative">
                {/* Continuous connecting thread ("tali") across all 4 version nodes */}
                <div
                  aria-hidden="true"
                  className="pointer-events-none absolute top-[9px] right-[12%] left-[12%] h-px"
                  style={{
                    background:
                      'linear-gradient(90deg, var(--ok) 0%, var(--gold-bright) 36%, rgba(200, 174, 116, 0.38) 72%, rgba(200, 174, 116, 0.18) 100%)',
                  }}
                />

                <div className="relative grid grid-cols-4 gap-5">
                  {roadmapNodes.map((node) => {
                    const isShipped = node.stage === 'shipped'
                    const isNext = node.stage === 'next'
                    const dotColor = isShipped
                      ? 'var(--ok)'
                      : isNext
                        ? 'var(--gold-bright)'
                        : 'var(--gold)'
                    return (
                      <div key={node.ver} className="flex flex-col items-center text-center">
                        {/* Node bead sitting directly on the connecting line */}
                        <div
                          className="relative z-10 flex h-[19px] w-[19px] items-center justify-center rounded-full border"
                          style={{
                            backgroundColor: '#070709',
                            borderColor: dotColor,
                            boxShadow: isShipped
                              ? '0 0 12px rgba(111, 195, 154, 0.45)'
                              : isNext
                                ? '0 0 10px rgba(230, 209, 158, 0.35)'
                                : 'none',
                          }}
                        >
                          <span
                            className="h-2 w-2 rounded-full"
                            style={{
                              backgroundColor: isShipped || isNext ? dotColor : 'transparent',
                              border: isShipped || isNext ? 'none' : `1px solid ${dotColor}`,
                            }}
                          />
                        </div>

                        <div className="mt-3.5 flex items-center gap-2">
                          <span className="font-mono text-xs font-semibold" style={{ color: 'var(--ink)' }}>
                            {node.ver}
                          </span>
                          <span
                            className="rounded border px-1.5 py-0.5 font-mono text-[9px]"
                            style={{
                              borderColor: isShipped ? 'rgba(111, 195, 154, 0.34)' : 'var(--border)',
                              backgroundColor: isShipped ? 'var(--ok-soft)' : 'transparent',
                              color: isShipped ? 'var(--ok)' : 'var(--gold)',
                            }}
                          >
                            {node.status}
                          </span>
                        </div>

                        <p className="mt-2 text-xs leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                          {node.plan}
                        </p>

                        <a
                          href={node.href}
                          target="_blank"
                          rel="noreferrer"
                          className="mt-2.5 inline-flex items-center gap-0.5 font-mono text-[10.5px] hover:underline"
                          style={{ color: 'var(--gold-bright)' }}
                        >
                          <span>{node.doc}</span>
                          <ArrowUpRight className="h-3 w-3" />
                        </a>
                      </div>
                    )
                  })}
                </div>
              </div>
            </div>

            {/* Mobile Vertical Connected Timeline (< md) */}
            <div className="p-4 sm:p-5 md:hidden">
              <div className="relative pl-7">
                {/* Vertical connecting thread ("tali") from first node down to last */}
                <div
                  aria-hidden="true"
                  className="pointer-events-none absolute top-2.5 bottom-4 left-[9px] w-px"
                  style={{
                    background:
                      'linear-gradient(180deg, var(--ok) 0%, var(--gold-bright) 36%, rgba(200, 174, 116, 0.38) 72%, rgba(200, 174, 116, 0.16) 100%)',
                  }}
                />

                <div className="space-y-5">
                  {roadmapNodes.map((node) => {
                    const isShipped = node.stage === 'shipped'
                    const isNext = node.stage === 'next'
                    const dotColor = isShipped
                      ? 'var(--ok)'
                      : isNext
                        ? 'var(--gold-bright)'
                        : 'var(--gold)'
                    return (
                      <div key={node.ver} className="relative">
                        {/* Node bead sitting on vertical thread */}
                        <div
                          className="absolute top-0.5 -left-7 flex h-[19px] w-[19px] items-center justify-center rounded-full border"
                          style={{
                            backgroundColor: '#070709',
                            borderColor: dotColor,
                            boxShadow: isShipped
                              ? '0 0 10px rgba(111, 195, 154, 0.4)'
                              : isNext
                                ? '0 0 8px rgba(230, 209, 158, 0.3)'
                                : 'none',
                          }}
                        >
                          <span
                            className="h-2 w-2 rounded-full"
                            style={{
                              backgroundColor: isShipped || isNext ? dotColor : 'transparent',
                              border: isShipped || isNext ? 'none' : `1px solid ${dotColor}`,
                            }}
                          />
                        </div>

                        <div className="flex flex-wrap items-center gap-2">
                          <span className="font-mono text-xs font-semibold" style={{ color: 'var(--ink)' }}>
                            {node.ver}
                          </span>
                          <span
                            className="rounded border px-1.5 py-0.5 font-mono text-[9.5px]"
                            style={{
                              borderColor: isShipped ? 'rgba(111, 195, 154, 0.34)' : 'var(--border)',
                              backgroundColor: isShipped ? 'var(--ok-soft)' : 'transparent',
                              color: isShipped ? 'var(--ok)' : 'var(--gold)',
                            }}
                          >
                            {node.status}
                          </span>
                        </div>

                        <p className="mt-1.5 text-xs leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                          {node.plan}
                        </p>

                        <a
                          href={node.href}
                          target="_blank"
                          rel="noreferrer"
                          className="mt-1.5 inline-flex items-center gap-0.5 font-mono text-[10px] hover:underline"
                          style={{ color: 'var(--gold-bright)' }}
                        >
                          <span>{node.doc}</span>
                          <ArrowUpRight className="h-3 w-3" />
                        </a>
                      </div>
                    )
                  })}
                </div>
              </div>
            </div>
          </div>
        </RevealInView>
      </div>
    </section>
  )
}
