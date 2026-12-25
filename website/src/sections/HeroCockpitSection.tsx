import { ArrowRight, ArrowUpRight, Cpu, Download, Lock, ShieldCheck } from 'lucide-react'
import { HudPreview } from '../components/HudPreview'
import { ParallaxFloat, StaggerGrid, StaggerItem } from '../components/MotionPrimitives'
import { useApp } from '../context/AppContext'
import { REPO_URL, WORKSPACE_VERSION } from '../data/releases'

export function HeroCockpitSection() {
  const { lang, scrollToSection } = useApp()

  const proofMetrics = [
    {
      code: 'BIN',
      value: '36–43 MB',
      label: lang === 'id' ? 'Single Binary Native' : 'Single Native Binary',
      sub:
        lang === 'id'
          ? '36–39 MB core · 43 MB + audio SFX, font & 1.664 ikon SVG'
          : '36–39 MB core · 43 MB with audio SFX, fonts & 1,664 SVGs',
    },
    {
      code: 'MEM',
      value: '142.8 MiB',
      label: lang === 'id' ? 'Live Wayland GUI RSS' : 'Live Wayland GUI RSS',
      sub:
        lang === 'id'
          ? '137.2–137.5 MiB PSS · 0 kB swap di laptop kelas 4 GiB'
          : '137.2–137.5 MiB PSS · 0 kB swap on a 4 GiB RAM class host',
    },
    {
      code: 'NET',
      value: '0 Net Ports',
      label: lang === 'id' ? 'Tanpa Port Jaringan' : 'Zero Listening Net Ports',
      sub:
        lang === 'id'
          ? '0 port TCP/UDP, PTY in-process, strict offline-first'
          : '0 TCP/UDP ports, in-process PTY, strict offline-first',
    },
    {
      code: 'QA',
      value: '149 / 149',
      label: lang === 'id' ? 'Test & Audit Lulus' : 'Tests & Security Gates',
      sub:
        lang === 'id'
          ? '+12 audio · 9 crate 0 unsafe · 1M iter ANSI fuzz CI'
          : '+12 audio · 9 crates 0 unsafe · 1M-iter CI ANSI fuzzing',
    },
  ]

  return (
    <section id="cockpit" className="relative z-10 pt-12 pb-8 sm:pt-16 sm:pb-12">
      <div className="mx-auto max-w-7xl px-5 sm:px-8 lg:px-12">
        {/* Centered Architectural Silicon Die Hero Header */}
        <div className="mx-auto flex max-w-4xl flex-col items-center text-center">
          {/* Beveled Winged Emblem Mounted in a Micro-Socket */}
          <div className="relative mb-6 flex items-center justify-center">
            <div
              aria-hidden="true"
              className="absolute -inset-3 rounded-3xl border opacity-45"
              style={{
                borderColor: 'var(--border-strong)',
                background:
                  'radial-gradient(circle, rgba(var(--accent-rgb), 0.16) 0%, transparent 72%)',
              }}
            />
            <div
              className="relative flex h-20 w-20 items-center justify-center rounded-2xl border p-1.5 sm:h-24 sm:w-24"
              style={{
                backgroundColor: '#07090f',
                borderColor: 'var(--accent-ring)',
                boxShadow: '0 14px 36px -12px rgba(0,0,0,0.9), 0 0 28px -10px rgba(var(--accent-rgb), 0.35)',
              }}
            >
              <img
                src="./assets/zerta-emblem-256.png"
                alt="ZERTA Emblem"
                width={84}
                height={84}
                className="h-full w-full rounded-xl object-contain"
              />
            </div>
          </div>

          {/* Hardware Telemetry Badges */}
          <div className="flex flex-wrap items-center justify-center gap-2">
            <span
              className="inline-flex items-center gap-1.5 rounded-full border px-3 py-1 font-mono text-[11px] font-medium"
              style={{
                backgroundColor: 'var(--accent-soft)',
                borderColor: 'var(--accent-ring)',
                color: 'var(--accent-bright)',
              }}
            >
              <Cpu className="h-3.5 w-3.5" />
              <span>v{WORKSPACE_VERSION} · Linux x86_64 · Rust Native</span>
            </span>
            <span
              className="inline-flex items-center gap-1.5 rounded-full border px-3 py-1 font-mono text-[11px]"
              style={{
                backgroundColor: 'var(--surface-glass)',
                borderColor: 'var(--border)',
                color: 'var(--ink-2)',
              }}
            >
              <Lock className="h-3 w-3" style={{ color: 'var(--accent)' }} />
              <span>9 Crates · forbid(unsafe_code)</span>
            </span>
            <span
              className="inline-flex items-center gap-1.5 rounded-full border px-3 py-1 font-mono text-[11px]"
              style={{
                backgroundColor: 'var(--ok-soft)',
                borderColor: 'rgba(111, 195, 154, 0.28)',
                color: 'var(--ok)',
              }}
            >
              <ShieldCheck className="h-3 w-3" />
              <span>0 Listening Net Ports</span>
            </span>
          </div>

          <h1
            className="mt-6 font-display text-4xl font-medium tracking-tight sm:text-5xl lg:text-[60px] lg:leading-[1.05]"
            style={{ color: 'var(--ink)' }}
          >
            {lang === 'id'
              ? 'Terminal kokpit keamanan native Rust. Zero Electron.'
              : 'A Rust-native security cockpit terminal. Zero Electron.'}
          </h1>

          <p
            className="mt-5 max-w-2xl text-base leading-relaxed sm:text-lg"
            style={{ color: 'var(--ink-2)' }}
          >
            {lang === 'id'
              ? 'ZERTA menyatukan terminal PTY 5-tab, Inspector Rail lipat (telemetri sistem & Linux PSS, Globe 3D WGSL on-demand, explorer CWD + viewer aman, radar postur), dan Command Palette dalam satu binary offline-first bertema VERDAMT Obsidian — dibangun untuk performa tajam hari ini dan guardrails agen AI di lini 0.2.x.'
              : 'ZERTA unifies a 5-tab PTY terminal, collapsible Inspector Rail (live system & Linux PSS telemetry, on-demand 3D WGSL Obsidian Globe, CWD file viewers, posture radar), and Command Palette in one offline-first VERDAMT Obsidian binary — engineered for crisp daily performance today and AI-agent guardrails in 0.2.x.'}
          </p>

          {/* Primary Actions */}
          <div className="mt-8 flex flex-wrap items-center justify-center gap-3">
            <button
              type="button"
              onClick={() => scrollToSection('download')}
              className="inline-flex items-center gap-2 rounded-lg px-5 py-3 text-sm font-semibold transition-opacity hover:opacity-90 cursor-pointer"
              style={{ backgroundColor: 'var(--btn-bg)', color: 'var(--btn-fg)' }}
            >
              <Download className="h-4 w-4" />
              <span>
                {lang === 'id' ? `Unduh ZERTA v${WORKSPACE_VERSION}` : `Download ZERTA v${WORKSPACE_VERSION}`}
              </span>
            </button>

            <button
              type="button"
              onClick={() => scrollToSection('security')}
              className="inline-flex items-center gap-2 rounded-lg border px-5 py-3 text-sm font-medium backdrop-blur-md transition-colors hover:bg-[var(--subtle)] cursor-pointer"
              style={{
                backgroundColor: 'var(--surface-glass)',
                borderColor: 'var(--border-strong)',
                color: 'var(--ink)',
              }}
            >
              <span>{lang === 'id' ? 'Inspeksi Keamanan & 9 Crate' : 'Inspect Security & 9 Crates'}</span>
              <ArrowRight className="h-4 w-4" style={{ color: 'var(--accent)' }} />
            </button>

            <a
              href={REPO_URL}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1.5 rounded-lg border px-4 py-3 text-sm backdrop-blur-md transition-colors hover:bg-[var(--subtle)]"
              style={{
                backgroundColor: 'rgba(11, 14, 20, 0.56)',
                borderColor: 'var(--border)',
                color: 'var(--ink-2)',
              }}
            >
              <span>GitHub</span>
              <ArrowUpRight className="h-4 w-4" />
            </a>
          </div>
        </div>

        {/* Centerpiece: Interactive Web Cockpit v2 */}
        <ParallaxFloat offset={14} scaleIn className="mt-12">
          <HudPreview />
        </ParallaxFloat>

        {/* 4 Hardware-Die Telemetry Proof Strips */}
        <StaggerGrid className="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          {proofMetrics.map((m) => (
            <StaggerItem key={m.code}>
              <div className="ic-card h-full rounded-xl p-5">
                <div className="flex items-center justify-between">
                  <span
                    className="font-mono text-[10px] tracking-[0.18em]"
                    style={{ color: 'var(--muted)' }}
                  >
                    REG::{m.code}
                  </span>
                  <span
                    aria-hidden="true"
                    className="h-1.5 w-1.5 rounded-full"
                    style={{ backgroundColor: 'var(--accent)' }}
                  />
                </div>
                <div
                  className="tabular mt-2 font-display text-2xl font-medium"
                  style={{ color: 'var(--accent-bright)' }}
                >
                  {m.value}
                </div>
                <div className="mt-1 text-sm font-semibold" style={{ color: 'var(--ink)' }}>
                  {m.label}
                </div>
                <p className="mt-1.5 text-xs leading-relaxed" style={{ color: 'var(--muted)' }}>
                  {m.sub}
                </p>
              </div>
            </StaggerItem>
          ))}
        </StaggerGrid>
      </div>
    </section>
  )
}
