import { useState } from 'react'
import { ArrowDown, ArrowUpRight } from 'lucide-react'
import { AnimatePresence, motion } from 'motion/react'
import { ChipDieBackground } from '../components/ChipDieBackground'
import { handleSpotlight } from '../components/SiliconPrimitives'
import { OBSIDIAN_GOLD, useApp } from '../context/AppContext'
import { REPO_URL, WORKSPACE_VERSION } from '../data/releases'

const EASE_ATELIER: [number, number, number, number] = [0.22, 1, 0.36, 1]

interface HeroPlateItem {
  id: 'insignia' | 'gui'
  num: string
  tabLabel: string
  plateTitle: string
  metaRight: string
  src: string
  alt: string
  matBg: string
  caption: { en: string; id: string }
}

export function HeroSection() {
  const { lang, scrollToSection } = useApp()
  const [plateIdx, setPlateIdx] = useState(0)

  const plates: HeroPlateItem[] = [
    {
      id: 'insignia',
      num: '00',
      tabLabel: lang === 'id' ? 'INSIGNIA' : 'INSIGNIA',
      plateTitle: 'PLATE 00 // ZERTA INSIGNIA',
      metaRight: `v${WORKSPACE_VERSION} · GPL-3.0`,
      src: './assets/zerta-insignia-512.png',
      alt: 'ZERTA Original Winged Laurel Insignia',
      matBg: '#0a0a0b',
      caption: {
        en: 'Original engraved ZERTA laurel crest — VERDAMT Obsidian & Antique Gold.',
        id: 'Insignia asli ZERTA berukir emas antik — identitas VERDAMT Obsidian.',
      },
    },
    {
      id: 'gui',
      num: '01',
      tabLabel: 'GUI ICON',
      plateTitle: 'PLATE 01 // DESKTOP GUI ICON',
      metaRight: 'LINUX APP ICON',
      src: './assets/zerta-emblem-512.png',
      alt: 'ZERTA Desktop GUI Application Icon',
      matBg: '#060608',
      caption: {
        en: 'Native Linux desktop launcher icon bundled across .deb, AppImage & tarball.',
        id: 'Ikon aplikasi desktop GUI native Linux di paket .deb, AppImage & tarball.',
      },
    },
  ]

  const current = plates[plateIdx]

  const heroFacts = [
    {
      value: '36–43 MB',
      label: lang === 'id' ? 'Binary Native' : 'Native Binary',
      detail: 'Zero Electron · Zero Node.js',
    },
    {
      value: '142.8 MiB',
      label: 'Wayland GUI RSS',
      detail: '137.2 MiB PSS · 0 kB Swap',
    },
    {
      value: '0 Net Ports',
      label: 'Offline-First',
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
      {/* Sharpened & Expanded Obsidian-Gold Silicon Processor Die Background */}
      <ChipDieBackground />

      <div className="relative z-10 mx-auto max-w-[1380px] px-5 pt-10 pb-12 sm:px-10 sm:pt-22 sm:pb-24 lg:px-14 lg:pt-26 lg:pb-28">
        <div className="grid gap-y-7 sm:gap-y-9 lg:grid-cols-12 lg:grid-rows-[auto_auto] lg:gap-x-14 lg:gap-y-10">
          {/* 1. Left Editorial Typography Column */}
          <div className="min-w-0 lg:col-span-7 lg:col-start-1 lg:row-start-1 lg:self-end">
            <motion.div
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.5, ease: EASE_ATELIER }}
              className="flex items-center gap-2.5 sm:gap-3.5"
            >
              <span
                aria-hidden="true"
                className="h-px w-6 shrink-0 sm:w-9"
                style={{ backgroundColor: 'var(--gold)' }}
              />
              <span
                className="font-mono text-[10px] font-medium tracking-[0.14em] uppercase sm:text-[11px] sm:tracking-[0.24em]"
                style={{ color: 'var(--gold-bright)' }}
              >
                VERDAMT // ZERTA v{WORKSPACE_VERSION} · LINUX X86_64
              </span>
            </motion.div>

            <motion.h1
              initial={{ opacity: 0, y: 16 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.08, ease: EASE_ATELIER }}
              className="font-editorial mt-5 text-[42px] leading-[1.03] font-normal sm:mt-7 sm:text-[68px] lg:text-[84px] lg:leading-[0.99]"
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
              className="mt-5 max-w-xl text-[14.5px] leading-[1.7] sm:mt-7 sm:text-[17.5px] sm:leading-[1.74]"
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
              className="mt-7 grid grid-cols-2 gap-2.5 sm:mt-9 sm:flex sm:flex-wrap sm:items-center sm:gap-3.5"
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
                  backgroundColor: 'rgba(10, 10, 12, 0.88)',
                  borderColor: 'var(--border-strong)',
                  color: 'var(--ink)',
                }}
              >
                <span className="sm:hidden">GitHub (@Verdamt)</span>
                <span className="hidden sm:inline">GitHub (Verdamt/Zerta)</span>
                <ArrowUpRight className="h-3.5 w-3.5 shrink-0 sm:h-4 sm:w-4" style={{ color: 'var(--gold)' }} />
              </a>
            </motion.div>
          </div>

          {/* 2. Observatory Crest Frame — Strictly 2 Plates: 00 INSIGNIA & 01 GUI ICON */}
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
                className="flex min-w-0 items-center justify-between gap-2 border-b px-3.5 py-3 font-mono text-[9.5px] tracking-[0.06em] sm:px-5 sm:py-3.5 sm:text-[10.5px] sm:tracking-[0.14em]"
                style={{ borderColor: 'var(--border)' }}
              >
                <span className="flex min-w-0 items-center gap-1.5 truncate" style={{ color: 'var(--gold-bright)' }}>
                  <span className="h-1.5 w-1.5 shrink-0 rounded-full" style={{ backgroundColor: 'var(--gold)' }} />
                  <span className="truncate">{current.plateTitle}</span>
                </span>
                <span className="shrink-0 whitespace-nowrap" style={{ color: 'var(--muted)' }}>
                  {current.metaRight}
                </span>
              </div>

              {/* Centered Artwork Stage (click cycles between Original Insignia & GUI Icon) */}
              <div className="p-4 sm:p-8">
                <button
                  type="button"
                  onClick={() => setPlateIdx((i) => (i + 1) % plates.length)}
                  title={lang === 'id' ? 'Klik untuk ganti Insignia / GUI Icon' : 'Click to toggle Insignia / GUI Icon'}
                  className="group relative flex aspect-square w-full items-center justify-center overflow-hidden rounded-lg border transition-colors duration-300 cursor-pointer"
                  style={{
                    backgroundColor: current.matBg,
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
                      stroke={OBSIDIAN_GOLD.hex}
                      strokeOpacity="0.28"
                      strokeWidth="0.8"
                      strokeDasharray="2 7"
                    />
                    <line x1="160" y1="6" x2="160" y2="16" stroke={OBSIDIAN_GOLD.hex} strokeOpacity="0.55" strokeWidth="1" />
                    <line x1="160" y1="304" x2="160" y2="314" stroke={OBSIDIAN_GOLD.hex} strokeOpacity="0.55" strokeWidth="1" />
                    <line x1="6" y1="160" x2="16" y2="160" stroke={OBSIDIAN_GOLD.hex} strokeOpacity="0.55" strokeWidth="1" />
                    <line x1="304" y1="160" x2="314" y2="160" stroke={OBSIDIAN_GOLD.hex} strokeOpacity="0.55" strokeWidth="1" />
                  </svg>

                  <AnimatePresence mode="wait">
                    <motion.img
                      key={current.id}
                      src={current.src}
                      alt={current.alt}
                      width={512}
                      height={512}
                      initial={{ opacity: 0, scale: 0.96 }}
                      animate={{ opacity: 1, scale: 1 }}
                      exit={{ opacity: 0, scale: 1.02 }}
                      transition={{ duration: 0.28, ease: EASE_ATELIER }}
                      className={`relative z-10 object-contain transition-transform duration-500 group-hover:scale-[1.03] ${
                        current.id === 'insignia' ? 'h-[88%] w-[88%]' : 'h-[76%] w-[76%]'
                      }`}
                    />
                  </AnimatePresence>
                </button>

                <div className="mt-4 flex flex-col items-start gap-3 sm:mt-5 sm:min-h-[2.4rem] sm:flex-row sm:items-center sm:justify-between">
                  <p className="text-xs leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                    {lang === 'id' ? current.caption.id : current.caption.en}
                  </p>
                  <button
                    type="button"
                    onClick={() => scrollToSection('cockpit')}
                    className="inline-flex shrink-0 items-center gap-1 rounded-md border px-3 py-1.5 font-mono text-[10.5px] font-medium transition-colors hover:border-[var(--gold)] hover:bg-[var(--gold-soft)] cursor-pointer sm:px-2.5 sm:py-1"
                    style={{ borderColor: 'var(--border-strong)', color: 'var(--gold-bright)' }}
                  >
                    <span>{lang === 'id' ? 'Coba HUD' : 'Try HUD'}</span>
                    <ArrowDown className="h-3 w-3" />
                  </button>
                </div>
              </div>

              {/* Strictly 2-Tab Selector: 00 INSIGNIA | 01 GUI ICON */}
              <div
                className="grid grid-cols-2 divide-x border-t font-mono text-[11px]"
                style={{ borderColor: 'var(--border)' }}
                role="tablist"
                aria-label="ZERTA Emblem Plates"
              >
                {plates.map((pl, idx) => {
                  const active = idx === plateIdx
                  return (
                    <button
                      key={pl.id}
                      type="button"
                      role="tab"
                      aria-selected={active}
                      onClick={() => setPlateIdx(idx)}
                      className="relative flex items-center justify-center gap-2 px-3 py-3 transition-colors cursor-pointer hover:text-[var(--ink)]"
                      style={{
                        backgroundColor: active ? 'var(--gold-soft)' : 'transparent',
                        color: active ? 'var(--gold-bright)' : 'var(--muted)',
                        fontWeight: active ? 600 : 400,
                      }}
                    >
                      {active && (
                        <span
                          aria-hidden="true"
                          className="absolute top-0 right-5 left-5 h-[1.5px]"
                          style={{ backgroundColor: 'var(--gold)' }}
                        />
                      )}
                      <span style={{ opacity: active ? 1 : 0.6 }}>{pl.num}</span>
                      <span>{pl.tabLabel}</span>
                    </button>
                  )
                })}
              </div>
            </div>
          </motion.div>

          {/* 3. Studio Colophon Box */}
          <motion.div
            initial={{ opacity: 0, y: 12 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.55, delay: 0.28, ease: EASE_ATELIER }}
            className="min-w-0 lg:col-span-7 lg:col-start-1 lg:row-start-2 lg:self-start"
          >
            <div
              className="studio-plate spotlight-surface grid grid-cols-3 divide-x rounded-lg font-mono backdrop-blur-md"
              style={{
                backgroundColor: 'rgba(10, 10, 12, 0.88)',
                borderColor: 'var(--border)',
              }}
              onMouseMove={handleSpotlight}
            >
              <div className="px-2.5 py-3 sm:px-5 sm:py-4">
                <div className="text-[9px] uppercase tracking-[0.12em] sm:text-[10.5px] sm:tracking-[0.14em]" style={{ color: 'var(--gold)' }}>
                  {lang === 'id' ? 'Mesin' : 'Engine'}
                </div>
                <div className="mt-1 whitespace-nowrap text-[11px] font-medium sm:mt-1.5 sm:text-xs" style={{ color: 'var(--ink)' }}>
                  <span className="sm:hidden">Rust · 9 Crates</span>
                  <span className="hidden sm:inline">Rust · 9 Crates</span>
                </div>
              </div>
              <div className="px-2.5 py-3 sm:px-5 sm:py-4" style={{ borderColor: 'var(--border)' }}>
                <div className="text-[9px] uppercase tracking-[0.12em] sm:text-[10.5px] sm:tracking-[0.14em]" style={{ color: 'var(--gold)' }}>
                  {lang === 'id' ? 'Postur' : 'Posture'}
                </div>
                <div className="mt-1 whitespace-nowrap text-[11px] font-medium sm:mt-1.5 sm:text-xs" style={{ color: 'var(--ink)' }}>
                  <span className="sm:hidden">0 Unsafe</span>
                  <span className="hidden sm:inline">0 Unsafe · 0 Ports</span>
                </div>
              </div>
              <div className="px-2.5 py-3 sm:px-5 sm:py-4" style={{ borderColor: 'var(--border)' }}>
                <div className="text-[9px] uppercase tracking-[0.12em] sm:text-[10.5px] sm:tracking-[0.14em]" style={{ color: 'var(--gold)' }}>
                  {lang === 'id' ? 'Lisensi' : 'License'}
                </div>
                <div className="mt-1 whitespace-nowrap text-[11px] font-medium sm:mt-1.5 sm:text-xs" style={{ color: 'var(--ink)' }}>
                  <span className="sm:hidden">GPL-3.0</span>
                  <span className="hidden sm:inline">GPL-3.0-only</span>
                </div>
              </div>
            </div>
          </motion.div>
        </div>
      </div>

      {/* 8-Item Full-Bleed Sponsor-Style Marquee Strip */}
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
