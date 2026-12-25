import { useEffect, useState } from 'react'
import { ArrowDown, ArrowUpRight, Menu, X } from 'lucide-react'
import { AnimatePresence, motion } from 'motion/react'
import { useApp } from '../context/AppContext'
import { PORTAL_URL, REPO_URL, WORKSPACE_VERSION } from '../data/releases'
import {
  pick,
  SECTION_NAV,
  SECTION_ORDER,
  SECTION_ROMAN,
  type SectionId,
} from '../i18n/translations'
import { ScrollProgressBar } from './MotionPrimitives'

const EASE_NAV: [number, number, number, number] = [0.22, 1, 0.36, 1]

export function Navbar() {
  const { lang, toggleLang, activeSection, scrollToSection } = useApp()
  const [menuOpen, setMenuOpen] = useState(false)

  const handleNav = (id: SectionId) => {
    setMenuOpen(false)
    scrollToSection(id)
  }

  // Close mobile drawer on Escape
  useEffect(() => {
    if (!menuOpen) return
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setMenuOpen(false)
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [menuOpen])

  return (
    <header
      className="sticky top-0 z-40 border-b backdrop-blur-2xl"
      style={{
        backgroundColor: 'rgba(5, 5, 7, 0.88)',
        borderColor: 'rgba(200, 174, 116, 0.2)',
      }}
    >
      {/* Subtle Top Champagne-Gold Specular Hairline */}
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-x-0 top-0 h-px"
        style={{
          background:
            'linear-gradient(90deg, transparent 8%, rgba(230, 209, 158, 0.26) 50%, transparent 92%)',
        }}
      />

      <div className="mx-auto flex h-[64px] max-w-[1380px] items-center justify-between gap-3 px-4 sm:h-[72px] sm:px-10 lg:px-14">
        {/* Left: Machined VERDAMT / ZERTA Brand Lockup */}
        <div className="flex min-w-0 shrink-0 items-center gap-2.5 sm:gap-3">
          <a
            href="#top"
            onClick={(e) => {
              e.preventDefault()
              setMenuOpen(false)
              window.scrollTo({ top: 0, behavior: 'smooth' })
            }}
            className="group relative flex h-8.5 w-8.5 shrink-0 items-center justify-center overflow-hidden rounded-lg border p-0.5 transition-colors hover:border-[var(--gold-bright)] sm:h-9 sm:w-9"
            style={{
              backgroundColor: '#09090b',
              borderColor: 'var(--gold-ring)',
              boxShadow: '0 0 18px -8px rgba(200, 174, 116, 0.45)',
            }}
          >
            <img
              src="./assets/zerta-emblem-64.png"
              alt="ZERTA"
              width={36}
              height={36}
              className="h-full w-full rounded-[5px] object-contain transition-transform duration-300 group-hover:scale-105"
            />
          </a>

          <div className="flex items-center gap-1.5 sm:gap-2">
            <a
              href={PORTAL_URL}
              className="font-mono text-[11.5px] font-semibold tracking-[0.2em] transition-colors hover:text-[var(--gold-bright)] sm:text-[12.5px] sm:tracking-[0.22em]"
              style={{ color: 'var(--muted)' }}
              title="VERDAMT Open-Source Labs Portal"
            >
              VERDAMT
            </a>
            <span
              aria-hidden="true"
              className="font-mono text-xs"
              style={{ color: 'var(--border-strong)' }}
            >
              /
            </span>
            <a
              href="#top"
              onClick={(e) => {
                e.preventDefault()
                setMenuOpen(false)
                window.scrollTo({ top: 0, behavior: 'smooth' })
              }}
              className="font-mono text-[11.5px] font-semibold tracking-[0.18em] sm:text-[12.5px] sm:tracking-[0.22em]"
              style={{ color: 'var(--ink)' }}
            >
              ZERTA
            </a>
            <span
              className="ml-1 hidden rounded border px-1.5 py-0.5 font-mono text-[9.5px] tracking-[0.1em] xl:inline-block"
              style={{
                backgroundColor: 'rgba(200, 174, 116, 0.08)',
                borderColor: 'rgba(200, 174, 116, 0.24)',
                color: 'var(--gold-bright)',
              }}
            >
              v{WORKSPACE_VERSION}
            </span>
          </div>
        </div>

        {/* Center: Machined Obsidian & Gold Roman-Numeral Navigation Rail (Desktop) */}
        <nav
          className="hidden items-center rounded-lg border p-1 md:flex"
          style={{
            backgroundColor: 'rgba(10, 10, 12, 0.92)',
            borderColor: 'rgba(200, 174, 116, 0.2)',
            boxShadow: '0 1px 0 rgba(230, 209, 158, 0.07) inset',
          }}
          aria-label="Main navigation"
        >
          {SECTION_ORDER.map((id) => {
            const active = activeSection === id
            return (
              <a
                key={id}
                href={`#${id}`}
                onClick={(e) => {
                  e.preventDefault()
                  handleNav(id)
                }}
                aria-current={active ? 'location' : undefined}
                className="relative flex items-center gap-1.5 whitespace-nowrap rounded-md px-3.5 py-1.5 text-[12.5px] transition-colors lg:px-4"
                style={{
                  color: active ? 'var(--ink)' : 'var(--ink-2)',
                  fontWeight: active ? 500 : 400,
                }}
              >
                {active && (
                  <motion.span
                    layoutId="zerta-nav-capsule"
                    transition={{ type: 'spring', stiffness: 400, damping: 34 }}
                    className="pointer-events-none absolute inset-0 -z-10 rounded-md border"
                    style={{
                      backgroundColor: 'rgba(200, 174, 116, 0.12)',
                      borderColor: 'rgba(200, 174, 116, 0.36)',
                    }}
                  >
                    <span
                      aria-hidden="true"
                      className="absolute top-[-1px] right-3 left-3 h-[1.5px]"
                      style={{
                        background:
                          'linear-gradient(90deg, transparent, var(--gold-bright), transparent)',
                      }}
                    />
                  </motion.span>
                )}
                <span
                  className="font-mono text-[10px] tracking-[0.12em]"
                  style={{
                    color: active ? 'var(--gold-bright)' : 'var(--muted)',
                  }}
                >
                  {SECTION_ROMAN[id]}
                </span>
                <span>{pick(SECTION_NAV[id], lang)}</span>
              </a>
            )
          })}
        </nav>

        {/* Right: Segmented EN / ID Switch + GitHub + Mobile Menu Trigger */}
        <div className="flex shrink-0 items-center gap-2">
          <button
            type="button"
            onClick={toggleLang}
            aria-label="Toggle Language EN / ID"
            className="inline-flex items-center rounded-md border p-0.5 font-mono text-[10.5px] transition-colors hover:border-[var(--gold)] cursor-pointer"
            style={{
              backgroundColor: '#09090b',
              borderColor: 'rgba(200, 174, 116, 0.22)',
            }}
          >
            <span
              className="rounded-[4px] px-2 py-1 transition-colors"
              style={{
                backgroundColor: lang === 'en' ? 'rgba(200, 174, 116, 0.16)' : 'transparent',
                color: lang === 'en' ? 'var(--gold-bright)' : 'var(--muted)',
                fontWeight: lang === 'en' ? 600 : 400,
              }}
            >
              EN
            </span>
            <span
              className="rounded-[4px] px-2 py-1 transition-colors"
              style={{
                backgroundColor: lang === 'id' ? 'rgba(200, 174, 116, 0.16)' : 'transparent',
                color: lang === 'id' ? 'var(--gold-bright)' : 'var(--muted)',
                fontWeight: lang === 'id' ? 600 : 400,
              }}
            >
              ID
            </span>
          </button>

          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="hidden items-center gap-1.5 rounded-md border px-3.5 py-1.5 text-xs font-medium transition-colors hover:border-[var(--gold-bright)] hover:bg-[var(--gold-soft)] sm:inline-flex"
            style={{
              backgroundColor: '#09090b',
              borderColor: 'var(--border-strong)',
              color: 'var(--ink)',
            }}
          >
            <span>GitHub</span>
            <ArrowUpRight className="h-3.5 w-3.5" style={{ color: 'var(--gold-bright)' }} />
          </a>

          <button
            type="button"
            onClick={() => setMenuOpen((v) => !v)}
            aria-label="Toggle menu"
            aria-expanded={menuOpen}
            className="flex h-9 w-9 items-center justify-center rounded-md border transition-colors hover:border-[var(--gold)] md:hidden cursor-pointer"
            style={{
              backgroundColor: menuOpen ? 'rgba(200, 174, 116, 0.12)' : '#09090b',
              borderColor: menuOpen ? 'var(--gold-ring)' : 'rgba(200, 174, 116, 0.24)',
              color: menuOpen ? 'var(--gold-bright)' : 'var(--ink)',
            }}
          >
            {menuOpen ? <X className="h-4 w-4" /> : <Menu className="h-4 w-4" />}
          </button>
        </div>
      </div>

      {/* Structured Obsidian & Gold Mobile Drawer + Dim Backdrop */}
      <AnimatePresence>
        {menuOpen && (
          <>
            <motion.div
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.2 }}
              onClick={() => setMenuOpen(false)}
              className="fixed inset-0 top-[64px] z-30 bg-black/70 backdrop-blur-xs md:hidden"
              aria-hidden="true"
            />
            <motion.div
              initial={{ opacity: 0, y: -8 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -8 }}
              transition={{ duration: 0.22, ease: EASE_NAV }}
              className="relative z-40 border-t px-4 pt-4 pb-5 md:hidden"
              style={{
                backgroundColor: 'rgba(7, 7, 9, 0.98)',
                borderColor: 'rgba(200, 174, 116, 0.22)',
                boxShadow: '0 24px 54px -16px rgba(0, 0, 0, 0.96)',
              }}
            >
              {/* Drawer Status Strip */}
              <div className="mb-3 flex items-center justify-between font-mono text-[10px] tracking-[0.16em] uppercase">
                <span style={{ color: 'var(--muted)' }}>
                  ZERTA v{WORKSPACE_VERSION} · NAVIGATION
                </span>
                <span className="inline-flex items-center gap-1.5" style={{ color: 'var(--gold-bright)' }}>
                  <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: 'var(--ok)' }} />
                  <span>0 NET PORTS</span>
                </span>
              </div>

              {/* 2x2 Architectural Section Plate Grid */}
              <div className="grid grid-cols-2 gap-2">
                {SECTION_ORDER.map((id) => {
                  const active = activeSection === id
                  return (
                    <a
                      key={id}
                      href={`#${id}`}
                      onClick={(e) => {
                        e.preventDefault()
                        handleNav(id)
                      }}
                      className="flex flex-col justify-between rounded-lg border p-3 transition-colors"
                      style={{
                        backgroundColor: active ? 'rgba(200, 174, 116, 0.11)' : '#0b0b0d',
                        borderColor: active ? 'var(--gold-ring)' : 'rgba(200, 174, 116, 0.16)',
                      }}
                    >
                      <div className="flex items-center justify-between">
                        <span
                          className="font-mono text-[10.5px] font-semibold tracking-[0.14em]"
                          style={{ color: active ? 'var(--gold-bright)' : 'var(--gold)' }}
                        >
                          {SECTION_ROMAN[id]}
                        </span>
                        <span
                          aria-hidden="true"
                          className="h-1.5 w-1.5 rotate-45 border"
                          style={{
                            backgroundColor: active ? 'var(--gold-bright)' : 'transparent',
                            borderColor: active ? 'var(--gold-bright)' : 'rgba(200, 174, 116, 0.35)',
                          }}
                        />
                      </div>
                      <span
                        className="mt-2.5 text-sm font-medium"
                        style={{ color: active ? 'var(--ink)' : 'var(--ink-2)' }}
                      >
                        {pick(SECTION_NAV[id], lang)}
                      </span>
                    </a>
                  )
                })}
              </div>

              {/* Symmetrical Bottom Action Bar */}
              <div
                className="mt-3.5 grid grid-cols-2 gap-2 border-t pt-3.5"
                style={{ borderColor: 'rgba(200, 174, 116, 0.16)' }}
              >
                <button
                  type="button"
                  onClick={() => handleNav('download')}
                  className="col-span-2 inline-flex items-center justify-center gap-2 rounded-md px-4 py-2.5 text-xs font-semibold cursor-pointer"
                  style={{ backgroundColor: 'var(--btn-bg)', color: 'var(--btn-fg)' }}
                >
                  <span>
                    {lang === 'id' ? `Unduh ZERTA v${WORKSPACE_VERSION}` : `Download ZERTA v${WORKSPACE_VERSION}`}
                  </span>
                  <ArrowDown className="h-3.5 w-3.5" />
                </button>

                <a
                  href={REPO_URL}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center justify-center gap-1.5 rounded-md border px-3 py-2 font-mono text-[11px]"
                  style={{
                    backgroundColor: '#0b0b0d',
                    borderColor: 'var(--border-strong)',
                    color: 'var(--ink)',
                  }}
                >
                  <span>GitHub</span>
                  <ArrowUpRight className="h-3.5 w-3.5" style={{ color: 'var(--gold)' }} />
                </a>

                <a
                  href={PORTAL_URL}
                  className="inline-flex items-center justify-center gap-1.5 rounded-md border px-3 py-2 font-mono text-[11px]"
                  style={{
                    backgroundColor: '#0b0b0d',
                    borderColor: 'var(--border)',
                    color: 'var(--ink-2)',
                  }}
                >
                  <span>VERDAMT Portal</span>
                  <ArrowUpRight className="h-3.5 w-3.5" style={{ color: 'var(--gold)' }} />
                </a>
              </div>
            </motion.div>
          </>
        )}
      </AnimatePresence>

      <ScrollProgressBar />
    </header>
  )
}
