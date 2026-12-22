import { useState } from 'react'
import { Menu, X } from 'lucide-react'
import { motion } from 'motion/react'
import {
  PAGE_TO_HASH,
  type PageRoute,
  useApp,
  ZERTA_THEMES,
} from '../context/AppContext'
import { PORTAL_URL } from '../data/releases'
import { NAV_COPY, PAGE_ORDER, pick } from '../i18n/translations'
import { ScrollProgressBar } from './MotionPrimitives'

export function Navbar() {
  const { lang, toggleLang, theme, setTheme, page, navigate } = useApp()
  const [menuOpen, setMenuOpen] = useState(false)

  const handleNav = (next: PageRoute) => {
    setMenuOpen(false)
    navigate(next)
  }

  return (
    <header
      className="sticky top-0 z-40 border-b backdrop-blur-xl"
      style={{
        backgroundColor: 'color-mix(in srgb, var(--bg) 84%, transparent)',
        borderColor: 'var(--border)',
      }}
    >
      <div className="mx-auto flex h-[68px] max-w-7xl items-center justify-between gap-4 px-6 sm:px-10 lg:px-12">
        {/* Unified VERDAMT / ZERTA Brand Breadcrumb */}
        <div className="flex shrink-0 items-center gap-2.5">
          <a
            href={PORTAL_URL}
            className="hidden font-mono text-[11px] font-medium tracking-[0.16em] uppercase transition-colors hover:text-[var(--ink)] sm:inline"
            style={{ color: 'var(--muted)' }}
            title="Verdamt Open-Source Labs Portal"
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
            href="#/"
            onClick={(e) => {
              e.preventDefault()
              handleNav('overview')
            }}
            className="flex items-center gap-2.5 transition-opacity hover:opacity-85"
          >
            <img
              src="./assets/zerta-mark-128.png"
              alt="ZERTA"
              width={32}
              height={32}
              className="h-8 w-8 rounded-lg border object-cover"
              style={{ borderColor: 'var(--border-strong)' }}
            />
            <span
              className="font-display text-[16px] font-medium tracking-[0.08em]"
              style={{ color: 'var(--ink)' }}
            >
              ZERTA
            </span>
          </a>
        </div>

        {/* 5-Item Desktop Navigation with Spring Pill */}
        <nav className="hidden items-center gap-1 md:flex" aria-label="Main navigation">
          {PAGE_ORDER.map((route) => {
            const active = page === route
            return (
              <a
                key={route}
                href={PAGE_TO_HASH[route]}
                onClick={(e) => {
                  e.preventDefault()
                  handleNav(route)
                }}
                aria-current={active ? 'page' : undefined}
                className="relative whitespace-nowrap rounded-full px-4 py-2 text-[13.5px] transition-colors"
                style={{
                  color: active ? 'var(--ink)' : 'var(--muted)',
                  fontWeight: active ? 600 : 400,
                }}
              >
                {active && (
                  <motion.span
                    layoutId="zerta-nav-pill"
                    transition={{ type: 'spring', stiffness: 380, damping: 32 }}
                    className="absolute inset-0 -z-10 rounded-full border"
                    style={{ backgroundColor: 'var(--subtle)', borderColor: 'var(--border)' }}
                  />
                )}
                {pick(NAV_COPY[route], lang)}
              </a>
            )
          })}
        </nav>

        {/* Restrained Theme Dots + Bilingual EN / ID Toggle */}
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
                    opacity: selected ? 1 : 0.38,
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
          style={{ backgroundColor: 'var(--bg)', borderColor: 'var(--border)' }}
        >
          <div className="flex flex-col gap-1.5">
            {PAGE_ORDER.map((route) => {
              const active = page === route
              return (
                <a
                  key={route}
                  href={PAGE_TO_HASH[route]}
                  onClick={(e) => {
                    e.preventDefault()
                    handleNav(route)
                  }}
                  className="rounded-lg px-3.5 py-2.5 text-sm transition-colors"
                  style={{
                    backgroundColor: active ? 'var(--subtle)' : 'transparent',
                    color: active ? 'var(--ink)' : 'var(--ink-2)',
                    fontWeight: active ? 600 : 400,
                  }}
                >
                  {pick(NAV_COPY[route], lang)}
                </a>
              )
            })}
          </div>
          <div className="mt-4 flex items-center justify-between border-t pt-3.5" style={{ borderColor: 'var(--border)' }}>
            <span className="font-mono text-[11px] uppercase" style={{ color: 'var(--muted)' }}>
              {lang === 'id' ? 'Tema HUD' : 'HUD Theme'}
            </span>
            <div className="flex items-center gap-2">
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
