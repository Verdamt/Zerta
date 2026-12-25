import { ArrowDown, ArrowUpRight } from 'lucide-react'
import { motion } from 'motion/react'
import { ChipDieBackground } from '../components/ChipDieBackground'
import { handleSpotlight } from '../components/SiliconPrimitives'
import { useApp, ZERTA_THEMES } from '../context/AppContext'
import { REPO_URL, WORKSPACE_VERSION } from '../data/releases'

const EASE_ATELIER: [number, number, number, number] = [0.22, 1, 0.36, 1]

export function HeroSection() {
  const { lang, theme, themeMeta, setTheme, scrollToSection } = useApp()

  const heroFacts = [
    {
      value: '36–43 MB',
      label: lang === 'id' ? 'Binary Native' : 'Native Binary',
      detail: lang === 'id' ? 'Zero Electron · Zero Node.js' : 'Zero Electron · Zero Node.js',
    },
    {
      value: '142.8 MiB',
      label: 'Wayland GUI RSS',
      detail: lang === 'id' ? '137.2 MiB PSS · 0 kB Swap' : '137.2 MiB PSS · 0 kB Swap',
    },
    {
      value: '0 Net Ports',
      label: lang === 'id' ? 'Offline-First' : 'Offline-First',
      detail: lang === 'id' ? '0 TCP/UDP · PTY in-process' : '0 TCP/UDP · In-process PTY',
    },
    {
      value: '9 Crates',
      label: '0 Unsafe Code',
      detail: '#![forbid(unsafe_code)]',
    },
    {
      value: '149 / 149',
      label: lang === 'id' ? 'Test Lulus' : 'Tests Passing',
      detail: '+12 audio · 1M ANSI fuzz CI',
    },
    {
      value: '0.21 ms',
      label: lang === 'id' ? 'Render Terminal' : 'Terminal Frame',
      detail: '1.25× HiDPI · 0.75 ms HUD',
    },
    {
      value: '3,937 Tiles',
      label: '3D WGSL Globe',
      detail: lang === 'id' ? 'Auto-pause GPU on-demand' : 'On-demand GPU pause',
    },
    {
      value: '1,664 SVGs',
      label: lang === 'id' ? 'Ikon Filesystem' : 'File Icons',
      detail: '0.831 µs/file · hayro PDF',
    },
  ]

  return (
    <section id="top" className="hero-architectural">
      {/* Living Silicon Processor Die Traces behind Hero */}
      <ChipDieBackground />

      <div className="relative z-10 mx-auto max-w-7xl px-6 pt-14 pb-16 sm:px-10 sm:pt-20 sm:pb-22 lg:px-12 lg:pt-24 lg:pb-24">
        <div className="grid gap-y-8 lg:grid-cols-12 lg:grid-rows-[auto_auto] lg:gap-x-14 lg:gap-y-9">
          {/* 1. Left Editorial Typography Column (mirrors verdamt.github.io) */}
          <div className="min-w-0 lg:col-span-7 lg:col-start-1 lg:row-start-1 lg:self-end">
            <motion.div
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.5, ease: EASE_ATELIER }}
              className="flex items-center gap-3.5"
            >
              <span
                aria-hidden="true"
                className="h-px w-8 shrink-0"
                style={{ backgroundColor: 'var(--gold)' }}
              />
              <span
                className="font-mono text-[11px] font-medium tracking-[0.22em] uppercase"
                style={{ color: 'var(--gold)' }}
              >
                VERDAMT // ZERTA v{WORKSPACE_VERSION} · Linux x86_64
              </span>
            </motion.div>

            <motion.h1
              initial={{ opacity: 0, y: 16 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.08, ease: EASE_ATELIER }}
              className="font-editorial mt-7 text-[48px] leading-[1.01] font-normal sm:text-[66px] lg:text-[78px]"
              style={{ color: 'var(--ink)' }}
            >
              {lang === 'id' ? (
                <>
                  Terminal kokpit Rust,
                  <br />
                  dirancang{' '}
                  <em className="italic" style={{ color: 'var(--gold-bright)' }}>
                    tanpa Electron.
                  </em>
                </>
              ) : (
                <>
                  A Rust-native cockpit
                  <br />
                  terminal,{' '}
                  <em className="italic" style={{ color: 'var(--gold-bright)' }}>
                    zero Electron.
                  </em>
                </>
              )}
            </motion.h1>

            <motion.p
              initial={{ opacity: 0, y: 14 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.55, delay: 0.16, ease: EASE_ATELIER }}
              className="mt-7 max-w-xl text-[15.5px] leading-[1.72] sm:text-[17px]"
              style={{ color: 'var(--ink-2)' }}
            >
              {lang === 'id'
                ? 'Terminal PTY 5-tab, Inspector Rail lipat, Globe 3D WGSL on-demand, dan viewer file aman dalam satu binary Rust offline-first — tanpa port jaringan dan nol kode unsafe.'
                : 'A 5-tab PTY terminal, collapsible Inspector Rail, on-demand 3D WGSL globe, and hardened file viewers inside one offline-first Rust binary — zero listening ports, zero unsafe code.'}
            </motion.p>

            {/* Sharp Architectural Action Row */}
            <motion.div
              initial={{ opacity: 0, y: 14 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.55, delay: 0.24, ease: EASE_ATELIER }}
              className="mt-9 grid grid-cols-2 gap-2.5 sm:flex sm:flex-wrap sm:items-center sm:gap-3.5"
            >
              <button
                type="button"
                onClick={() => scrollToSection('download')}
                className="group inline-flex items-center justify-center gap-1.5 whitespace-nowrap rounded-md px-3 py-3 text-[12.5px] font-medium transition-opacity hover:opacity-90 cursor-pointer sm:gap-2.5 sm:px-6 sm:py-3.5 sm:text-sm"
                style={{ backgroundColor: 'var(--btn-bg)', color: 'var(--btn-fg)' }}
              >
                <span>
                  {lang === 'id' ? `Unduh v${WORKSPACE_VERSION}` : `Download v${WORKSPACE_VERSION}`}
                </span>
                <ArrowDown className="h-3.5 w-3.5 shrink-0 transition-transform group-hover:translate-y-0.5 sm:h-4 sm:w-4" />
              </button>

              <a
                href={REPO_URL}
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center justify-center gap-1.5 whitespace-nowrap rounded-md border px-3 py-3 text-[12.5px] font-medium transition-colors hover:border-[var(--gold)] hover:bg-[var(--gold-soft)] sm:gap-2 sm:px-5 sm:py-3.5 sm:text-sm"
                style={{
                  backgroundColor: 'var(--surface)',
                  borderColor: 'var(--border-strong)',
                  color: 'var(--ink)',
                }}
              >
                <span>GitHub (Verdamt/Zerta)</span>
                <ArrowUpRight className="h-3.5 w-3.5 shrink-0 sm:h-4 sm:w-4" style={{ color: 'var(--gold)' }} />
              </a>
            </motion.div>
          </div>

          {/* 2. Observatory Crest Frame Column (mirrors verdamt.github.io) */}
          <motion.div
            initial={{ opacity: 0, y: 18 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.65, delay: 0.14, ease: EASE_ATELIER }}
            className="min-w-0 lg:col-span-5 lg:col-start-8 lg:row-start-1 lg:row-span-2 lg:self-center"
          >
            <div className="crest-frame spotlight-surface rounded-xl" onMouseMove={handleSpotlight}>
              <span aria-hidden="true" className="crest-corner crest-corner-tl" />
              <span aria-hidden="true" className="crest-corner crest-corner-tr" />
              <span aria-hidden="true" className="crest-corner crest-corner-bl" />
              <span aria-hidden="true" className="crest-corner crest-corner-br" />

              {/* Plate Header Bar */}
              <div
                className="flex items-center justify-between gap-2 border-b px-4 py-3 font-mono text-[10px] tracking-[0.12em] sm:px-5 sm:py-3.5 sm:text-[10.5px] sm:tracking-[0.14em]"
                style={{ borderColor: 'var(--border)' }}
              >
                <span className="flex items-center gap-2 whitespace-nowrap" style={{ color: 'var(--gold)' }}>
                  <span className="h-1.5 w-1.5 shrink-0 rounded-full" style={{ backgroundColor: 'var(--gold)' }} />
                  <span>DIE 00 // ZERTA CREST</span>
                </span>
                <span className="whitespace-nowrap" style={{ color: 'var(--muted)' }}>
                  v{WORKSPACE_VERSION} · GPL-3.0
                </span>
              </div>

              {/* Centered Beveled Winged Emblem Stage with Rotating Orbital Dial */}
              <div className="p-6 sm:p-8">
                <button
                  type="button"
                  onClick={() => {
                    const idx = ZERTA_THEMES.findIndex((t) => t.id === theme)
                    setTheme(ZERTA_THEMES[(idx + 1) % ZERTA_THEMES.length].id)
                  }}
                  title={lang === 'id' ? 'Klik untuk ganti tema live' : 'Click to cycle live themes'}
                  className="group relative flex aspect-square w-full items-center justify-center overflow-hidden rounded-lg border transition-colors duration-300 cursor-pointer"
                  style={{
                    backgroundColor: '#07090e',
                    borderColor: 'var(--border)',
                  }}
                >
                  <svg
                    viewBox="0 0 320 320"
                    aria-hidden="true"
                    className="orbital-ring pointer-events-none absolute inset-0 h-full w-full p-2 opacity-60"
                  >
                    <circle
                      cx="160"
                      cy="160"
                      r="148"
                      fill="none"
                      stroke={themeMeta.hex}
                      strokeOpacity="0.28"
                      strokeWidth="0.8"
                      strokeDasharray="2 7"
                    />
                    <line x1="160" y1="6" x2="160" y2="16" stroke={themeMeta.hex} strokeOpacity="0.55" strokeWidth="1" />
                    <line x1="160" y1="304" x2="160" y2="314" stroke={themeMeta.hex} strokeOpacity="0.55" strokeWidth="1" />
                    <line x1="6" y1="160" x2="16" y2="160" stroke={themeMeta.hex} strokeOpacity="0.55" strokeWidth="1" />
                    <line x1="304" y1="160" x2="314" y2="160" stroke={themeMeta.hex} strokeOpacity="0.55" strokeWidth="1" />
                  </svg>

                  <img
                    src="./assets/zerta-emblem-512.png"
                    alt="ZERTA Winged Terminal Crest"
                    width={512}
                    height={512}
                    className="relative z-10 h-[78%] w-[78%] object-contain transition-transform duration-500 group-hover:scale-[1.03]"
                  />
                </button>

                <div className="mt-4 flex items-center justify-between gap-3">
                  <p className="text-xs leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                    {lang === 'id'
                      ? `Tema aktif: ${themeMeta.label} (${theme}.toml)`
                      : `Active theme: ${themeMeta.label} (${theme}.toml)`}
                  </p>
                  <button
                    type="button"
                    onClick={() => scrollToSection('cockpit')}
                    className="inline-flex shrink-0 items-center gap-1 rounded-md border px-2.5 py-1 font-mono text-[10.5px] font-medium transition-colors hover:border-[var(--gold)] hover:bg-[var(--gold-soft)] cursor-pointer"
                    style={{ borderColor: 'var(--border-strong)', color: 'var(--gold-bright)' }}
                  >
                    <span>{lang === 'id' ? 'Coba HUD' : 'Try HUD'}</span>
                    <ArrowDown className="h-3 w-3" />
                  </button>
                </div>
              </div>

              {/* 5-Theme Hairline Index Selector */}
              <div
                className="grid grid-cols-5 divide-x border-t font-mono text-[10px]"
                style={{ borderColor: 'var(--border)' }}
                role="tablist"
                aria-label="ZERTA Curated Themes"
              >
                {ZERTA_THEMES.map((t) => {
                  const active = t.id === theme
                  return (
                    <button
                      key={t.id}
                      type="button"
                      role="tab"
                      aria-selected={active}
                      onClick={() => setTheme(t.id)}
                      className="relative flex items-center justify-center gap-1 px-1.5 py-3 transition-colors cursor-pointer hover:text-[var(--ink)]"
                      style={{
                        backgroundColor: active ? 'var(--gold-soft)' : 'transparent',
                        color: active ? 'var(--gold-bright)' : 'var(--muted)',
                        fontWeight: active ? 600 : 400,
                      }}
                    >
                      {active && (
                        <span
                          aria-hidden="true"
                          className="absolute top-0 right-2 left-2 h-[1.5px]"
                          style={{ backgroundColor: t.hex }}
                        />
                      )}
                      <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: t.hex }} />
                      <span>{t.short}</span>
                    </button>
                  )
                })}
              </div>
            </div>
          </motion.div>

          {/* 3. Studio Colophon Box (3 crisp facts, matching verdamt.github.io) */}
          <motion.div
            initial={{ opacity: 0, y: 12 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.55, delay: 0.28, ease: EASE_ATELIER }}
            className="min-w-0 lg:col-span-7 lg:col-start-1 lg:row-start-2 lg:self-start"
          >
            <div
              className="studio-plate spotlight-surface grid grid-cols-3 divide-x rounded-lg font-mono backdrop-blur-md"
              style={{
                backgroundColor: 'color-mix(in srgb, var(--surface) 86%, transparent)',
                borderColor: 'var(--border)',
              }}
              onMouseMove={handleSpotlight}
            >
              <div className="px-3 py-3.5 sm:px-5 sm:py-4">
                <div className="text-[9.5px] uppercase tracking-[0.14em] sm:text-[10.5px]" style={{ color: 'var(--gold)' }}>
                  {lang === 'id' ? 'Mesin' : 'Engine'}
                </div>
                <div className="mt-1.5 text-[11px] font-medium leading-snug sm:text-xs" style={{ color: 'var(--ink)' }}>
                  Rust · 9 Crates
                </div>
              </div>
              <div className="px-3 py-3.5 sm:px-5 sm:py-4" style={{ borderColor: 'var(--border)' }}>
                <div className="text-[9.5px] uppercase tracking-[0.14em] sm:text-[10.5px]" style={{ color: 'var(--gold)' }}>
                  {lang === 'id' ? 'Postur' : 'Posture'}
                </div>
                <div className="mt-1.5 text-[11px] font-medium leading-snug sm:text-xs" style={{ color: 'var(--ink)' }}>
                  0 Unsafe · 0 Ports
                </div>
              </div>
              <div className="px-3 py-3.5 sm:px-5 sm:py-4" style={{ borderColor: 'var(--border)' }}>
                <div className="text-[9.5px] uppercase tracking-[0.14em] sm:text-[10.5px]" style={{ color: 'var(--gold)' }}>
                  {lang === 'id' ? 'Lisensi' : 'License'}
                </div>
                <div className="mt-1.5 text-[11px] font-medium leading-snug sm:text-xs" style={{ color: 'var(--ink)' }}>
                  GPL-3.0-only
                </div>
              </div>
            </div>
          </motion.div>
        </div>
      </div>

      {/* 8-Item Full-Bleed Sponsor-Style Marquee Strip (identical to verdamt.github.io) */}
      <div
        className="ticker-surface relative z-10 border-y"
        style={{ borderColor: 'var(--border)' }}
        aria-label={lang === 'id' ? 'Fakta terukur ZERTA' : 'ZERTA verified engineering metrics'}
      >
        <div className="marquee-mask mx-auto max-w-[1680px]">
          <div className="marquee-track">
            {[0, 1].map((half) => (
              <div
                key={half}
                className="flex shrink-0 items-stretch"
                aria-hidden={half === 1 ? true : undefined}
              >
                {heroFacts.map((fact) => (
                  <div key={`${half}-${fact.value}`} className="flex shrink-0 items-center">
                    <div className="ticker-item flex items-center gap-4 px-7 py-5 sm:px-9 sm:py-5.5">
                      <span
                        className="tabular whitespace-nowrap font-mono text-base font-semibold sm:text-lg"
                        style={{ color: 'var(--ink)' }}
                      >
                        {fact.value}
                      </span>
                      <span
                        aria-hidden="true"
                        className="h-7 w-px shrink-0"
                        style={{ backgroundColor: 'var(--border)' }}
                      />
                      <div className="whitespace-nowrap">
                        <div className="text-xs font-medium sm:text-[13px]" style={{ color: 'var(--gold)' }}>
                          {fact.label}
                        </div>
                        <div className="mt-0.5 font-mono text-[10.5px]" style={{ color: 'var(--muted)' }}>
                          {fact.detail}
                        </div>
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
    </section>
  )
}
