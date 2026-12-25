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
  const [scrolled, setScrolled] = useState(false)

  const handleNav = (id: SectionId) => {
    setMenuOpen(false)
    scrollToSection(id)
  }

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 18)
    onScroll()
    window.addEventListener('scroll', onScroll, { passive: true })
    return () => window.removeEventListener('scroll', onScroll)
  }, [])

  useEffect(() => {
    if (!menuOpen) return
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setMenuOpen(false)
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [menuOpen])

  return (
    <>
      <header className={`nav-obsidian sticky top-0 z-40 ${scrolled ? 'nav-obsidian-scrolled' : ''}`}>
        {/* Subtle Champagne-Gold Top Hairline */}
        <div
          aria-hidden="true"
          className="pointer-events-none absolute inset-x-0 top-0 h-px"
          style={{
            background:
              'linear-gradient(90deg, transparent 8%, rgba(230, 209, 158, 0.26) 50%, transparent 92%)',
          }}
        />

        <div className="mx-auto flex h-[64px] max-w-[1380px] items-center justify-between gap-3 px-4 sm:h-[72px] sm:px-10 lg:px-14">
          {/* Left: Machined Obsidian VERDAMT / ZERTA Brand Lockup */}
          <div className="flex min-w-0 shrink-0 items-center gap-2.5 sm:gap-3">
            <a
              href="#top"
              onClick={(e) => {
                e.preventDefault()
                setMenuOpen(false)
                window.scrollTo({ top: 0, behavior: 'smooth' })
              }}
              className="nav-obsidian-control group relative flex h-8.5 w-8.5 shrink-0 items-center justify-center overflow-hidden rounded-lg p-0.5 transition-all hover:border-[var(--gold-bright)] sm:h-9 sm:w-9"
              style={{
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

          {/* Center: Dark Obsidian & Gold Roman-Numeral Navigation Rail (Desktop) */}
          <nav
            className="nav-obsidian-rail hidden items-center rounded-lg p-1 md:flex"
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
                      className="nav-obsidian-active pointer-events-none absolute inset-0 -z-10 rounded-md"
                    >
                      <span
                        aria-hidden="true"
                        className="absolute top-[-1px] right-3 left-3 h-[1.5px]"
                        style={{
                          background:
                            'linear-gradient(90deg, transparent, rgba(230, 209, 158, 0.85), transparent)',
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

          {/* Right: Segmented EN | ID + GitHub + Mobile Menu Button */}
          <div className="flex shrink-0 items-center gap-2">
            <button
              type="button"
              onClick={toggleLang}
              aria-label="Toggle Language EN / ID"
              className="nav-obsidian-control inline-flex items-center rounded-md p-0.5 font-mono text-[10.5px] transition-colors hover:border-[var(--gold-bright)] cursor-pointer"
            >
              <span
                className="rounded-[4px] px-2 py-1 transition-colors"
                style={{
                  backgroundColor: lang === 'en' ? 'rgba(200, 174, 116, 0.18)' : 'transparent',
                  color: lang === 'en' ? 'var(--gold-bright)' : 'var(--muted)',
                  fontWeight: lang === 'en' ? 600 : 400,
                }}
              >
                EN
              </span>
              <span
                className="rounded-[4px] px-2 py-1 transition-colors"
                style={{
                  backgroundColor: lang === 'id' ? 'rgba(200, 174, 116, 0.18)' : 'transparent',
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
              className="nav-obsidian-control hidden items-center gap-1.5 rounded-md px-3.5 py-1.5 text-xs font-medium transition-all hover:border-[var(--gold-bright)] hover:bg-[rgba(200,174,116,0.1)] sm:inline-flex"
              style={{ color: 'var(--ink)' }}
            >
              <span>GitHub</span>
              <ArrowUpRight className="h-3.5 w-3.5" style={{ color: 'var(--gold-bright)' }} />
            </a>

            <button
              type="button"
              onClick={() => setMenuOpen((v) => !v)}
              aria-label="Toggle menu"
              aria-expanded={menuOpen}
              className={`flex h-9 w-9 items-center justify-center rounded-md transition-all hover:border-[var(--gold-bright)] md:hidden cursor-pointer ${
                menuOpen ? 'nav-obsidian-active' : 'nav-obsidian-control'
              }`}
              style={{
                color: menuOpen ? 'var(--gold-bright)' : 'var(--ink)',
              }}
            >
              {menuOpen ? <X className="h-4 w-4" /> : <Menu className="h-4 w-4" />}
            </button>
          </div>
        </div>

        <ScrollProgressBar />
      </header>

      {/* Sibling Overlay so Gold Glass Drawer blurs live page pixels without Backdrop Root clipping */}
      <AnimatePresence>
        {menuOpen && (
          <>
            <motion.div
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.2 }}
              onClick={() => setMenuOpen(false)}
              className="fixed inset-0 top-[64px] z-40 bg-black/40 backdrop-blur-[5px] md:hidden"
              aria-hidden="true"
            />
            <motion.div
              initial={{ opacity: 0, y: -10 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -10 }}
              transition={{ duration: 0.22, ease: EASE_NAV }}
              className="nav-gold-glass-drawer fixed inset-x-3 top-[74px] z-50 max-h-[calc(100dvh-86px)] overflow-y-auto rounded-2xl px-4 pt-4 pb-4 md:hidden"
            >
              {/* Drawer Status Strip */}
              <div className="relative z-10 mb-3 flex items-center justify-between gap-2 font-mono text-[9.5px] tracking-[0.13em] uppercase">
                <span
                  className="min-w-0 truncate font-semibold"
                  style={{
                    color: '#fff6de',
                    textShadow: '0 1px 6px rgba(0, 0, 0, 0.45)',
                  }}
                >
                  ZERTA v{WORKSPACE_VERSION} · MENU
                </span>
                <span
                  className="inline-flex shrink-0 items-center gap-1.5 whitespace-nowrap rounded-full border px-2 py-0.5 text-[9.5px]"
                  style={{
                    backgroundColor: 'rgba(14, 11, 6, 0.48)',
                    borderColor: 'rgba(252, 232, 176, 0.36)',
                    color: '#fae7b6',
                  }}
                >
                  <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: 'var(--ok)' }} />
                  <span>0 NET PORTS</span>
                </span>
              </div>

              {/* 2x2 Gold Glassmorphic Section Grid */}
              <div className="relative z-10 grid grid-cols-2 gap-2.5">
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
                      className={`flex flex-col justify-between rounded-xl p-3 transition-all ${
                        active ? 'nav-gold-glass-tile-active' : 'nav-gold-glass-tile'
                      }`}
                    >
                      <div className="flex items-center justify-between">
                        <span
                          className="font-mono text-[10.5px] font-semibold tracking-[0.14em]"
                          style={{ color: active ? '#fff4d2' : '#f3d998' }}
                        >
                          {SECTION_ROMAN[id]}
                        </span>
                        <span
                          aria-hidden="true"
                          className="h-1.5 w-1.5 rotate-45 border"
                          style={{
                            backgroundColor: active ? '#fff4d2' : 'transparent',
                            borderColor: active ? '#fff4d2' : 'rgba(252, 232, 176, 0.55)',
                          }}
                        />
                      </div>
                      <span
                        className="mt-2.5 text-sm font-medium"
                        style={{
                          color: active ? '#ffffff' : '#f9f2e1',
                          textShadow: '0 1px 4px rgba(0, 0, 0, 0.35)',
                        }}
                      >
                        {pick(SECTION_NAV[id], lang)}
                      </span>
                    </a>
                  )
                })}
              </div>

              {/* Symmetrical Gold Glass Bottom Action Bar */}
              <div
                className="relative z-10 mt-3.5 grid grid-cols-2 gap-2 border-t pt-3.5"
                style={{ borderColor: 'rgba(255, 240, 198, 0.28)' }}
              >
                <button
                  type="button"
                  onClick={() => handleNav('download')}
                  className="nav-gold-glass-cta col-span-2 inline-flex items-center justify-center gap-2 rounded-xl px-4 py-2.5 text-xs font-semibold transition-transform active:scale-[0.99] cursor-pointer"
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
                  className="nav-gold-glass-btn inline-flex items-center justify-center gap-1.5 rounded-xl px-3 py-2 font-mono text-[11px] font-medium"
                  style={{ color: '#fffaf0' }}
                >
                  <span>GitHub</span>
                  <ArrowUpRight className="h-3.5 w-3.5" style={{ color: '#f7df9f' }} />
                </a>

                <a
                  href={PORTAL_URL}
                  className="nav-gold-glass-btn inline-flex items-center justify-center gap-1.5 rounded-xl px-3 py-2 font-mono text-[11px] font-medium"
                  style={{ color: '#f6ebd2' }}
                >
                  <span>VERDAMT Portal</span>
                  <ArrowUpRight className="h-3.5 w-3.5" style={{ color: '#f7df9f' }} />
                </a>
              </div>
            </motion.div>
          </>
        )}
      </AnimatePresence>
    </>
  )
}
