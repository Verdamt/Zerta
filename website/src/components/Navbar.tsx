import { useState } from 'react'
import { Menu, X } from 'lucide-react'
import { motion } from 'motion/react'
import { useApp, ZERTA_THEMES } from '../context/AppContext'
import { PORTAL_URL } from '../data/releases'
import { pick, SECTION_NAV, SECTION_ORDER, type SectionId } from '../i18n/translations'
import { ScrollProgressBar } from './MotionPrimitives'

export function Navbar() {
  const { lang, toggleLang, theme, setTheme, activeSection, scrollToSection } = useApp()
  const [menuOpen, setMenuOpen] = useState(false)

  const handleNav = (id: SectionId) => {
    setMenuOpen(false)
    scrollToSection(id)
  }

  return (
    <header
      className="sticky top-0 z-40 border-b backdrop-blur-xl"
      style={{
        backgroundColor: 'rgba(5, 6, 9, 0.84)',
        borderColor: 'var(--border)',
      }}
    >
      <div className="mx-auto flex h-[68px] max-w-7xl items-center justify-between gap-4 px-5 sm:px-8 lg:px-12">
        {/* Unified VERDAMT / ZERTA Brand Breadcrumb */}
        <div className="flex shrink-0 items-center gap-2.5">
          <a
            href={PORTAL_URL}
            className="hidden font-mono text-[11px] font-medium tracking-[0.18em] uppercase transition-colors hover:text-[var(--ink)] sm:inline"
            style={{ color: 'var(--muted)' }}
            title="VERDAMT Open-Source Labs Portal"
          >
            VERDAMT
          </a>
          <span
            aria-hidden="true"
            className="hidden font-mono text-xs sm:inline"
            style={{ color: 'var(--border-strong)' }}
          >
            /
          </span>
          <a
            href="#cockpit"
            onClick={(e) => {
              e.preventDefault()
              handleNav('cockpit')
            }}
            className="flex items-center gap-2.5 transition-opacity hover:opacity-90"
          >
            <img
              src="./assets/zerta-emblem-64.png"
              alt="ZERTA"
              width={32}
              height={32}
              className="h-8 w-8 rounded-lg object-contain"
            />
            <span
              className="font-display text-[16px] font-medium tracking-[0.12em]"
              style={{ color: 'var(--ink)' }}
            >
              ZERTA
            </span>
          </a>
        </div>

        {/* Single-Page Anchor Navigation with Spring Silicon Pill */}
        <nav className="hidden items-center gap-0.5 md:flex" aria-label="Section navigation">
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
                className="relative whitespace-nowrap rounded-full px-3.5 py-1.5 text-[13px] transition-colors"
                style={{
                  color: active ? 'var(--ink)' : 'var(--muted)',
                  fontWeight: active ? 600 : 400,
                }}
              >
                {active && (
                  <motion.span
                    layoutId="zerta-bus-pill"
                    transition={{ type: 'spring', stiffness: 380, damping: 32 }}
                    className="absolute inset-0 -z-10 rounded-full border"
                    style={{
                      backgroundColor: 'var(--accent-soft)',
                      borderColor: 'var(--accent-ring)',
                    }}
                  />
                )}
                {pick(SECTION_NAV[id].label, lang)}
              </a>
            )
          })}
        </nav>

        {/* Live 5-Theme Processor Accent Switcher + EN/ID Toggle */}
        <div className="flex shrink-0 items-center gap-2">
          <div
            className="hidden items-center gap-1.5 rounded-full border px-2.5 py-1.5 lg:flex"
            style={{ backgroundColor: 'var(--surface)', borderColor: 'var(--border)' }}
            role="group"
            aria-label="Live ZERTA Theme"
          >
            {ZERTA_THEMES.map((t) => {
              const selected = theme === t.id
              return (
                <button
                  key={t.id}
                  type="button"
                  onClick={() => setTheme(t.id)}
                  title={`${t.label} theme`}
                  aria-label={`Switch to ${t.label} theme`}
                  aria-pressed={selected}
                  className="h-3 w-3 rounded-full transition-transform cursor-pointer"
                  style={{
                    backgroundColor: t.hex,
                    opacity: selected ? 1 : 0.36,
                    transform: selected ? 'scale(1.18)' : 'scale(1)',
                    boxShadow: selected ? `0 0 0 2px var(--bg), 0 0 0 3.5px ${t.hex}` : 'none',
                  }}
                />
              )
            })}
          </div>

          <button
            type="button"
            onClick={toggleLang}
            aria-label="Toggle Language EN / ID"
            className="inline-flex items-center gap-1 rounded-full border px-3 py-1.5 font-mono text-[11px] transition-colors hover:bg-[var(--subtle)] cursor-pointer"
            style={{
              backgroundColor: 'var(--surface)',
              borderColor: 'var(--border)',
              color: 'var(--muted)',
            }}
          >
            <span
              style={{
                color: lang === 'en' ? 'var(--ink)' : 'var(--muted)',
                fontWeight: lang === 'en' ? 600 : 400,
              }}
            >
              EN
            </span>
            <span aria-hidden="true">/</span>
            <span
              style={{
                color: lang === 'id' ? 'var(--ink)' : 'var(--muted)',
                fontWeight: lang === 'id' ? 600 : 400,
              }}
            >
              ID
            </span>
          </button>

          <button
            type="button"
            onClick={() => setMenuOpen((v) => !v)}
            aria-label="Toggle menu"
            className="flex h-9 w-9 items-center justify-center rounded-full border md:hidden cursor-pointer"
            style={{
              backgroundColor: 'var(--surface)',
              borderColor: 'var(--border)',
              color: 'var(--ink)',
            }}
          >
            {menuOpen ? <X className="h-4 w-4" /> : <Menu className="h-4 w-4" />}
          </button>
        </div>
      </div>

      {/* Mobile Drawer */}
      {menuOpen && (
        <div
          className="border-t px-6 py-4 md:hidden"
          style={{ backgroundColor: 'rgba(5, 6, 9, 0.96)', borderColor: 'var(--border)' }}
        >
          <div className="flex flex-col gap-1">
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
                  className="flex items-center justify-between rounded-lg px-3.5 py-2.5 text-sm transition-colors"
                  style={{
                    backgroundColor: active ? 'var(--accent-soft)' : 'transparent',
                    color: active ? 'var(--ink)' : 'var(--ink-2)',
                    fontWeight: active ? 600 : 400,
                  }}
                >
                  <span>{pick(SECTION_NAV[id].label, lang)}</span>
                  <span className="font-mono text-[10px]" style={{ color: 'var(--accent)' }}>
                    BUS {SECTION_NAV[id].bus}
                  </span>
                </a>
              )
            })}
          </div>
          <div
            className="mt-4 flex items-center justify-between border-t pt-3.5"
            style={{ borderColor: 'var(--border)' }}
          >
            <span className="font-mono text-[11px] uppercase" style={{ color: 'var(--muted)' }}>
              {lang === 'id' ? 'Tema Silicon HUD' : 'Silicon HUD Theme'}
            </span>
            <div className="flex items-center gap-2.5">
              {ZERTA_THEMES.map((t) => (
                <button
                  key={t.id}
                  type="button"
                  onClick={() => setTheme(t.id)}
                  aria-label={`Switch to ${t.label} theme`}
                  className="h-4 w-4 rounded-full cursor-pointer"
                  style={{
                    backgroundColor: t.hex,
                    opacity: theme === t.id ? 1 : 0.4,
                    boxShadow: theme === t.id ? `0 0 0 2px var(--bg), 0 0 0 3.5px ${t.hex}` : 'none',
                  }}
                />
              ))}
            </div>
          </div>
        </div>
      )}

      <ScrollProgressBar />
    </header>
  )
}
