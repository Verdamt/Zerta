import { type KeyboardEvent, type PointerEvent, useRef, useState } from 'react'
import {
  ArrowLeft,
  ArrowRight,
  Command,
  Cpu,
  FolderTree,
  Globe,
  Palette,
  Terminal,
} from 'lucide-react'
import { RevealInView } from '../components/MotionPrimitives'
import { handleSpotlight, PedimentRule, SectionEyebrow } from '../components/SiliconPrimitives'
import { useApp } from '../context/AppContext'

export function CapabilitiesSection() {
  const { lang } = useApp()
  const [activeIdx, setActiveIdx] = useState(0)
  const pointerStartRef = useRef<{ x: number; y: number } | null>(null)

  const modules = [
    {
      code: '01',
      icon: Terminal,
      name: '5-Tab PTY',
      spec: 'portable-pty · alacritty_terminal',
      brief: 'OSC 4/10/11/12 · undercurl',
    },
    {
      code: '02',
      icon: Cpu,
      name: 'System Telemetry',
      spec: 'spawn_blocking · 440-dot RAM',
      brief: 'Linux PSS · 2-bank CPU',
    },
    {
      code: '03',
      icon: Globe,
      name: '3D WGSL Globe',
      spec: 'wgpu · 3,937 tiles',
      brief: 'On-demand GPU pause',
    },
    {
      code: '04',
      icon: FolderTree,
      name: 'CWD Filesystem',
      spec: '1,664 SVGs · hayro PDF',
      brief: '0.831 µs/file · 64 MiB cap',
    },
    {
      code: '05',
      icon: Command,
      name: 'Command & Zen',
      spec: 'Ctrl+Shift+P · Rail · F11',
      brief: 'Windowed-first titlebar',
    },
    {
      code: '06',
      icon: Palette,
      name: '5 Live Themes',
      spec: 'SIL OFL-1.1 · 13 WAV SFX',
      brief: 'Zero-restart hot-switch',
    },
  ]

  const slides = [
    {
      num: '01',
      tab: lang === 'id' ? 'PTY & HUD' : 'PTY & HUD',
      eyebrow: lang === 'id' ? 'Mesin Terminal' : 'Terminal Engine',
      title:
        lang === 'id'
          ? 'PTY in-process dengan fidelitas terminal modern.'
          : 'In-process PTY with modern terminal fidelity.',
      body:
        lang === 'id'
          ? 'Lima tab PTY langsung di dalam proses tanpa WebSocket localhost. Mendukung TrueColor 24-bit, sinkron tema OSC 4/10/11/12, undercurl bergelombang, dan layout Command/Zen yang lega.'
          : 'Five concurrent PTY tabs running directly in-process with zero localhost WebSockets. Supports 24-bit TrueColor, OSC 4/10/11/12 theme queries, wavy undercurl, and clean Command/Zen layouts.',
      pills: ['0 Net Ports', 'OSC 4/10/11/12', '57.4 MiB/s ANSI'],
    },
    {
      num: '02',
      tab: lang === 'id' ? 'Telemetri & 3D' : 'Telemetry & 3D',
      eyebrow: lang === 'id' ? 'Inspector Rail' : 'Inspector Rail',
      title:
        lang === 'id'
          ? 'Telemetri real-time yang hanya bekerja saat dilihat.'
          : 'Real-time telemetry that sleeps when hidden.',
      body:
        lang === 'id'
          ? 'Inspector Rail lipat (SYS | GLOBE | FILES | RADAR) menggabungkan matriks RAM 440 titik, scan PSS Linux selektif, dan Globe 3D WGSL 3.937 tile yang otomatis pause saat tab tertutup.'
          : 'The collapsible Inspector Rail (SYS | GLOBE | FILES | RADAR) combines a 440-dot RAM matrix, selective Linux PSS memory reporting, and a 3,937-tile 3D WGSL globe that pauses GPU redraws off-tab.',
      pills: ['<1 ms DRM Pre-Probe', '0.75 ms 1080p HUD', 'On-Demand WGSL'],
    },
    {
      num: '03',
      tab: lang === 'id' ? 'Keamanan' : 'Security',
      eyebrow: lang === 'id' ? 'Offline-First & Fail-Closed' : 'Offline-First & Fail-Closed',
      title:
        lang === 'id'
          ? 'Nol kode unsafe. Nol port jaringan listening.'
          : 'Zero unsafe code. Zero listening network ports.',
      body:
        lang === 'id'
          ? 'Seluruh 9 crate menerapkan #![forbid(unsafe_code)], probe jaringan mati default, guard klik folder fail-closed, viewer anti-TOCTOU, serta 1 juta iterasi fuzzing ANSI di CI.'
          : 'All 9 workspace crates enforce #![forbid(unsafe_code)] with strict offline-first defaults, fail-closed shell-cd guards, TOCTOU-bounded file viewers, and 1M-iteration CI ANSI fuzzing.',
      pills: ['9 Crates · 0 Unsafe', '149 / 149 Tests', '0 RustSec Advisories'],
    },
    {
      num: '04',
      tab: lang === 'id' ? 'Visi 0.2.x' : '0.2.x Horizon',
      eyebrow: lang === 'id' ? 'Blueprint Terbit' : 'Published Blueprints',
      title:
        lang === 'id'
          ? 'Berikutnya: Guardrails & Causal Provenance agen AI.'
          : 'Next: AI-agent guardrails & causal provenance.',
      body:
        lang === 'id'
          ? 'Fondasi 0.1.x telah tuntas di v0.1.11. Lini 0.2.0 akan membuka gerbang hook Claude Code lewat Unix socket lokal 0600, attribution multi-sinyal, Split Panes, dan graf Gurita.'
          : 'The 0.1.x foundation is complete at v0.1.11. The 0.2.0 line brings a local 0600 Unix-socket Claude Code hook gate, multi-signal attribution, Split Panes, and the Gurita lineage graph.',
      pills: ['v0.2.0 PreToolUse Gate', 'docs/ Blueprints', 'Strict SemVer'],
    },
  ]

  const total = slides.length
  const goPrev = () => setActiveIdx((prev) => (prev - 1 + total) % total)
  const goNext = () => setActiveIdx((prev) => (prev + 1) % total)

  const handlePointerDown = (e: PointerEvent<HTMLDivElement>) => {
    const target = e.target as HTMLElement | null
    if (target?.closest('button, a')) return
    pointerStartRef.current = { x: e.clientX, y: e.clientY }
  }

  const handlePointerUp = (e: PointerEvent<HTMLDivElement>) => {
    const start = pointerStartRef.current
    pointerStartRef.current = null
    if (!start) return
    const dx = e.clientX - start.x
    const dy = e.clientY - start.y
    if (Math.abs(dx) > 44 && Math.abs(dx) > Math.abs(dy) * 1.35) {
      if (dx < 0) goNext()
      else goPrev()
    }
  }

  const handleTabKeyDown = (e: KeyboardEvent<HTMLButtonElement>) => {
    if (e.key === 'ArrowRight') {
      e.preventDefault()
      goNext()
    } else if (e.key === 'ArrowLeft') {
      e.preventDefault()
      goPrev()
    }
  }

  return (
    <section id="capabilities" className="relative z-10 pb-14 sm:pb-24">
      <div className="mx-auto max-w-7xl px-4 pt-4 sm:px-10 lg:px-12">
        <RevealInView className="mx-auto flex max-w-2xl flex-col items-center text-center">
          <SectionEyebrow
            index="II"
            label={lang === 'id' ? 'Kapabilitas Inti' : 'Core Capabilities'}
          />
          <h2
            className="font-editorial mt-5 text-4xl font-normal leading-[1.06] sm:text-5xl lg:text-[3.45rem]"
            style={{ color: 'var(--ink)', textShadow: '0 4px 28px rgba(0, 0, 0, 0.92)' }}
          >
            {lang === 'id' ? (
              <>
                Enam modul terpadu,{' '}
                <em className="italic" style={{ color: 'var(--gold-bright)' }}>
                  tanpa kebisingan.
                </em>
              </>
            ) : (
              <>
                Six integrated modules,{' '}
                <em className="italic" style={{ color: 'var(--gold-bright)' }}>
                  zero bloat.
                </em>
              </>
            )}
          </h2>
          <PedimentRule />
        </RevealInView>

        <div className="mt-10 space-y-6 sm:mt-12 sm:space-y-7">
          {/* 1. Pure Sponsor-Style Running 6-Module Marquee (exact VERDAMT portal card) */}
          <RevealInView>
            <div
              className="studio-plate project-showcase-plate spotlight-surface overflow-hidden rounded-xl"
              onMouseMove={handleSpotlight}
            >
              <div
                className="flex items-center justify-between gap-3 border-b px-4 py-2.5 font-mono text-[10px] uppercase tracking-[0.18em] sm:px-6"
                style={{
                  borderColor: 'var(--border)',
                  backgroundColor: 'rgba(6, 6, 8, 0.82)',
                  color: 'var(--muted)',
                }}
              >
                <div className="flex items-center gap-2">
                  <span
                    aria-hidden="true"
                    className="h-1.5 w-1.5 rounded-full"
                    style={{ backgroundColor: 'var(--gold-bright)' }}
                  />
                  <span style={{ color: 'var(--ink-2)' }}>
                    {lang === 'id' ? 'Enam Modul Terpadu' : 'Six Integrated Modules'}
                  </span>
                </div>
                <span className="hidden sm:inline">PTY · Telemetry · WGSL · Files · Palette · Themes</span>
                <span className="sm:hidden">06 Modules</span>
              </div>

              <div className="ticker-surface marquee-mask w-full min-w-0" aria-label="Six integrated ZERTA modules">
                <div className="marquee-track stack-marquee-track">
                  {[0, 1].map((half) => (
                    <div
                      key={half}
                      className="flex shrink-0 items-stretch"
                      aria-hidden={half === 1 ? true : undefined}
                    >
                      {modules.map((mod) => {
                        const Icon = mod.icon
                        return (
                          <div key={`${half}-${mod.code}`} className="flex shrink-0 items-center">
                            <div className="ticker-item flex items-center gap-3 px-4 py-4 sm:gap-4 sm:px-9 sm:py-5.5">
                              <div className="flex items-center gap-2.5 whitespace-nowrap">
                                <Icon className="h-4 w-4 shrink-0" style={{ color: 'var(--gold)' }} />
                                <span className="font-mono text-[10px]" style={{ color: 'var(--muted)' }}>
                                  {mod.code}
                                </span>
                                <span className="font-mono text-sm font-semibold sm:text-base" style={{ color: 'var(--ink)' }}>
                                  {mod.name}
                                </span>
                              </div>
                              <span
                                aria-hidden="true"
                                className="h-7 w-px shrink-0"
                                style={{ backgroundColor: 'var(--border)' }}
                              />
                              <div className="whitespace-nowrap">
                                <div className="text-xs font-medium sm:text-[13px]" style={{ color: 'var(--gold)' }}>
                                  {mod.spec}
                                </div>
                                <div className="mt-0.5 font-mono text-[10.5px]" style={{ color: 'var(--muted)' }}>
                                  {mod.brief}
                                </div>
                              </div>
                            </div>
                            <span
                              aria-hidden="true"
                              className="h-1.5 w-1.5 shrink-0 rotate-45"
                              style={{ backgroundColor: 'var(--gold)', opacity: 0.55 }}
                            />
                          </div>
                        )
                      })}
                    </div>
                  ))}
                </div>
              </div>
            </div>
          </RevealInView>

          {/* 2. Clickable & Swipeable 01–04 Feature Deck (mirrors verdamt.github.io Principles deck) */}
          <RevealInView delay={0.05}>
            <div
              className="studio-plate project-showcase-plate spotlight-surface overflow-hidden rounded-xl"
              onMouseMove={handleSpotlight}
              onPointerDown={handlePointerDown}
              onPointerUp={handlePointerUp}
              onPointerCancel={() => {
                pointerStartRef.current = null
              }}
            >
              <div
                role="tablist"
                aria-label="ZERTA capability highlights"
                className="grid grid-cols-2 border-b lg:grid-cols-4"
                style={{
                  borderColor: 'var(--border)',
                  backgroundColor: 'rgba(6, 6, 8, 0.82)',
                }}
              >
                {slides.map((s, idx) => {
                  const selected = idx === activeIdx
                  const borderCls =
                    idx === 0
                      ? ''
                      : idx === 1
                        ? 'border-l'
                        : idx === 2
                          ? 'border-t lg:border-t-0 lg:border-l'
                          : 'border-t border-l lg:border-t-0'
                  return (
                    <button
                      key={s.num}
                      type="button"
                      role="tab"
                      aria-selected={selected}
                      onClick={() => setActiveIdx(idx)}
                      onKeyDown={handleTabKeyDown}
                      className={`relative flex items-center gap-2.5 px-3.5 py-3 text-left transition-colors cursor-pointer sm:px-5 sm:py-3.5 ${borderCls}`}
                      style={{
                        borderColor: 'rgba(200, 174, 116, 0.14)',
                        backgroundColor: selected ? 'rgba(200, 174, 116, 0.09)' : 'transparent',
                      }}
                    >
                      <span
                        className="font-mono text-[11px] font-semibold tracking-[0.14em]"
                        style={{ color: selected ? 'var(--gold-bright)' : 'var(--muted)' }}
                      >
                        {s.num}
                      </span>
                      <span
                        className="min-w-0 truncate text-xs font-medium sm:text-[13px]"
                        style={{ color: selected ? '#ffffff' : 'var(--ink-2)' }}
                      >
                        {s.tab}
                      </span>
                      {selected && (
                        <span
                          aria-hidden="true"
                          className="pointer-events-none absolute right-3 bottom-0 left-3 h-[1.5px]"
                          style={{
                            background:
                              'linear-gradient(90deg, transparent, var(--gold-bright), transparent)',
                          }}
                        />
                      )}
                    </button>
                  )
                })}
              </div>

              <div className="relative z-10 p-4 sm:p-8 lg:p-10">
                <div className="grid min-w-0 grid-cols-1 items-center overflow-hidden">
                  {slides.map((s, idx) => {
                    const isActive = idx === activeIdx
                    const offsetClass = isActive
                      ? 'pointer-events-auto translate-x-0 opacity-100'
                      : idx < activeIdx
                        ? 'pointer-events-none -translate-x-[104%] opacity-0'
                        : 'pointer-events-none translate-x-[104%] opacity-0'
                    return (
                      <div
                        key={s.num}
                        role="tabpanel"
                        aria-hidden={!isActive}
                        inert={!isActive}
                        className={`swipe-slide-panel col-start-1 row-start-1 w-full min-w-0 ${offsetClass}`}
                      >
                        <div className="flex flex-col justify-between gap-6 md:flex-row md:items-center md:gap-10">
                          <div className="min-w-0 max-w-3xl">
                            <div className="inline-flex items-center gap-2.5 font-mono text-[11px] tracking-[0.18em] uppercase">
                              <span style={{ color: 'var(--gold-bright)' }}>{s.eyebrow}</span>
                              <span
                                aria-hidden="true"
                                className="h-px w-6"
                                style={{ backgroundColor: 'rgba(255, 255, 255, 0.26)' }}
                              />
                              <span style={{ color: 'var(--muted)' }}>ZERTA STANDARD</span>
                            </div>

                            <h3
                              className="font-editorial mt-3.5 text-3xl font-normal leading-[1.1] sm:text-4xl lg:text-[2.6rem]"
                              style={{ color: '#ffffff' }}
                            >
                              {s.title}
                            </h3>

                            <p
                              className="mt-4 text-sm leading-[1.76] sm:text-[15.5px]"
                              style={{ color: 'var(--ink-2)' }}
                            >
                              {s.body}
                            </p>

                            <div className="mt-5 flex flex-wrap gap-2">
                              {s.pills.map((pill) => (
                                <span
                                  key={pill}
                                  className="rounded-md border px-2.5 py-1 font-mono text-[11px]"
                                  style={{
                                    backgroundColor: 'rgba(255, 255, 255, 0.03)',
                                    borderColor: 'var(--border)',
                                    color: 'var(--gold-bright)',
                                  }}
                                >
                                  {pill}
                                </span>
                              ))}
                            </div>
                          </div>

                          <div
                            aria-hidden="true"
                            className="hidden shrink-0 select-none font-editorial text-[6.5rem] leading-none lg:block"
                            style={{ color: 'rgba(200, 174, 116, 0.08)' }}
                          >
                            {s.num}
                          </div>
                        </div>
                      </div>
                    )
                  })}
                </div>

                {/* Bottom Controls Bar */}
                <div
                  className="mt-7 flex items-center justify-between gap-2 border-t pt-4 sm:mt-8 sm:pt-5"
                  style={{ borderColor: 'var(--border)' }}
                >
                  <div className="flex items-center gap-2 font-mono text-[11px]">
                    <span style={{ color: 'var(--muted)' }}>
                      0{activeIdx + 1} / 0{total}
                    </span>
                    <div className="flex items-center gap-1.5">
                      {slides.map((s, idx) => (
                        <button
                          key={s.num}
                          type="button"
                          onClick={() => setActiveIdx(idx)}
                          aria-label={`Slide ${s.num}`}
                          className="h-1.5 rounded-full transition-all cursor-pointer"
                          style={{
                            width: idx === activeIdx ? '18px' : '6px',
                            backgroundColor: idx === activeIdx ? 'var(--gold-bright)' : 'rgba(200, 174, 116, 0.26)',
                          }}
                        />
                      ))}
                    </div>
                  </div>

                  <div className="flex shrink-0 items-center gap-2">
                    <button
                      type="button"
                      onClick={goPrev}
                      className="group inline-flex items-center gap-1.5 rounded-md border px-3 py-1.5 font-mono text-[11px] font-medium transition-all cursor-pointer hover:border-[var(--gold)] hover:bg-[var(--gold-soft)]"
                      style={{
                        backgroundColor: '#09090b',
                        borderColor: 'var(--border-strong)',
                        color: 'var(--ink)',
                      }}
                    >
                      <ArrowLeft className="h-3.5 w-3.5 transition-transform group-hover:-translate-x-0.5" style={{ color: 'var(--gold)' }} />
                      <span>Prev</span>
                    </button>
                    <button
                      type="button"
                      onClick={goNext}
                      className="group inline-flex items-center gap-1.5 rounded-md border px-3.5 py-1.5 font-mono text-[11px] font-medium transition-all cursor-pointer hover:border-[var(--gold-bright)] hover:bg-[var(--gold-soft)]"
                      style={{
                        backgroundColor: '#12110e',
                        borderColor: 'var(--gold-ring)',
                        color: 'var(--gold-bright)',
                      }}
                    >
                      <span>{lang === 'id' ? 'Lanjut' : 'Next'}</span>
                      <ArrowRight className="h-3.5 w-3.5 transition-transform group-hover:translate-x-0.5" />
                    </button>
                  </div>
                </div>
              </div>
            </div>
          </RevealInView>
        </div>
      </div>
    </section>
  )
}
