import { useState } from 'react'
import { ArrowUpRight, Menu, X } from 'lucide-react'
import { useApp, ZERTA_THEMES } from '../context/AppContext'
import { PORTAL_URL, REPO_URL } from '../data/releases'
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
        backgroundColor: 'color-mix(in srgb, var(--bg) 86%, transparent)',
        borderColor: 'var(--border)',
      }}
    >
      <div className="mx-auto flex h-[70px] max-w-7xl items-center justify-between gap-4 px-6 sm:px-10 lg:px-12">
        {/* Unified VERDAMT / ZERTA Monogram & Wordmark */}
        <div className="flex shrink-0 items-center gap-3">
          <a
            href="#top"
            onClick={(e) => {
              e.preventDefault()
              window.scrollTo({ top: 0, behavior: 'smooth' })
            }}
            className="flex items-center gap-3 transition-opacity hover:opacity-90"
          >
            <img
              src="./assets/zerta-emblem-64.png"
              alt="ZERTA"
              width={34}
              height={34}
              className="h-8.5 w-8.5 rounded-md border object-cover"
              style={{ borderColor: 'var(--gold-ring)' }}
            />
          </a>
          <div className="flex items-baseline gap-2">
            <a
              href={PORTAL_URL}
              className="font-mono text-[13px] font-semibold tracking-[0.22em] transition-colors hover:text-[var(--gold-bright)]"
              style={{ color: 'var(--muted)' }}
              title="VERDAMT Open-Source Labs Portal"
            >
              VERDAMT
            </a>
            <span aria-hidden="true" className="font-mono text-xs" style={{ color: 'var(--border-strong)' }}>
              /
            </span>
            <a
              href="#top"
              onClick={(e) => {
                e.preventDefault()
                window.scrollTo({ top: 0, behavior: 'smooth' })
              }}
              className="font-mono text-[13px] font-semibold tracking-[0.2em]"
              style={{ color: 'var(--ink)' }}
            >
              ZERTA
            </a>
          </div>
        </div>

        {/* Quiet 4-Item Architectural Navigation */}
        <nav className="hidden items-center gap-1.5 md:flex" aria-label="Main navigation">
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
                className="rounded-md px-3.5 py-2 text-[13px] tracking-wide transition-colors hover:bg-[var(--gold-soft)] hover:text-[var(--ink)]"
                style={{
                  color: active ? 'var(--ink)' : 'var(--ink-2)',
                  backgroundColor: active ? 'var(--gold-soft)' : 'transparent',
                }}
              >
                {pick(SECTION_NAV[id], lang)}
              </a>
            )
          })}
        </nav>

        {/* Sharp Architectural Controls (5 Theme Dots + EN/ID + GitHub) */}
        <div className="flex shrink-0 items-center gap-2">
          <div
            className="hidden items-center gap-1.5 rounded-md border px-2.5 py-1.5 lg:flex"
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
                  className="h-2.5 w-2.5 rounded-full transition-transform cursor-pointer"
                  style={{
                    backgroundColor: t.hex,
                    opacity: selected ? 1 : 0.35,
                    transform: selected ? 'scale(1.2)' : 'scale(1)',
                  }}
                />
              )
            })}
          </div>

          <button
            type="button"
            onClick={toggleLang}
            aria-label="Toggle Language EN / ID"
            className="inline-flex items-center gap-1 rounded-md border px-3 py-1.5 font-mono text-[11px] transition-colors hover:border-[var(--gold)] hover:bg-[var(--gold-soft)] cursor-pointer"
            style={{
              backgroundColor: 'var(--surface)',
              borderColor: 'var(--border)',
              color: 'var(--muted)',
            }}
          >
            <span
              style={{
                color: lang === 'en' ? 'var(--gold-bright)' : 'var(--muted)',
                fontWeight: lang === 'en' ? 600 : 400,
              }}
            >
              EN
            </span>
            <span aria-hidden="true">/</span>
            <span
              style={{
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
            className="hidden items-center gap-1.5 rounded-md border px-3.5 py-1.5 text-xs font-medium transition-colors hover:border-[var(--gold)] hover:bg-[var(--gold-soft)] sm:inline-flex"
            style={{
              backgroundColor: 'var(--surface)',
              borderColor: 'var(--border-strong)',
              color: 'var(--ink)',
            }}
          >
            <span>GitHub</span>
            <ArrowUpRight className="h-3.5 w-3.5" style={{ color: 'var(--gold)' }} />
          </a>

          <button
            type="button"
            onClick={() => setMenuOpen((v) => !v)}
            aria-label="Toggle menu"
            className="flex h-9 w-9 items-center justify-center rounded-md border md:hidden cursor-pointer"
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
          style={{ backgroundColor: 'var(--bg)', borderColor: 'var(--border)' }}
        >
          <div className="flex flex-col gap-1">
            {SECTION_ORDER.map((id) => (
              <a
                key={id}
                href={`#${id}`}
                onClick={(e) => {
                  e.preventDefault()
                  handleNav(id)
                }}
                className="rounded-md px-3.5 py-2.5 text-sm transition-colors hover:bg-[var(--gold-soft)]"
                style={{ color: activeSection === id ? 'var(--ink)' : 'var(--ink-2)' }}
              >
                {pick(SECTION_NAV[id], lang)}
              </a>
            ))}
            <div
              className="mt-2 flex items-center justify-between border-t px-3.5 pt-3.5 pb-1"
              style={{ borderColor: 'var(--border)' }}
            >
              <span className="font-mono text-[11px] uppercase" style={{ color: 'var(--muted)' }}>
                {lang === 'id' ? 'Tema' : 'Theme'}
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
                    }}
                  />
                ))}
              </div>
            </div>
          </div>
        </div>
      )}

      <ScrollProgressBar />
    </header>
  )
}
