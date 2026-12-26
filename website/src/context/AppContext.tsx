import React, { createContext, useCallback, useContext, useEffect, useState } from 'react'
import { type Lang, SECTION_ORDER, type SectionId } from '../i18n/translations'

export type { Lang, SectionId }

export const OBSIDIAN_GOLD = {
  id: 'verdamt-obsidian',
  label: 'VERDAMT Obsidian',
  hex: '#c8ae74',
  brightHex: '#e3ce9d',
  rgb: '200, 174, 116',
} as const

const LEGACY_HASH_MAP: Record<string, SectionId> = {
  '#cockpit': 'cockpit',
  '#capabilities': 'capabilities',
  '#subsystems': 'capabilities',
  '#features': 'capabilities',
  '#/features': 'capabilities',
  '#specs': 'specs',
  '#security': 'specs',
  '#architecture': 'specs',
  '#/architecture': 'specs',
  '#benchmarks': 'specs',
  '#/benchmarks': 'specs',
  '#roadmap': 'specs',
  '#download': 'download',
  '#/download': 'download',
  '#/install': 'download',
}

function readInitialLang(): Lang {
  try {
    const saved = localStorage.getItem('verdamt-lang') || localStorage.getItem('zerta-lang')
    if (saved === 'en' || saved === 'id') return saved
  } catch {
    // ignore storage failures
  }
  return 'en'
}

interface AppContextValue {
  lang: Lang
  toggleLang: () => void
  activeSection: SectionId
  scrollToSection: (id: SectionId) => void
}

const AppContext = createContext<AppContextValue | null>(null)

export function AppProvider({ children }: { children: React.ReactNode }) {
  const [lang, setLang] = useState<Lang>('en')
  const [activeSection, setActiveSection] = useState<SectionId>('cockpit')

  useEffect(() => {
    const saved = readInitialLang()
    if (saved !== 'en') setLang(saved)
  }, [])

  const toggleLang = useCallback(() => {
    setLang((prev) => {
      const next: Lang = prev === 'en' ? 'id' : 'en'
      document.documentElement.setAttribute('lang', next)
      try {
        localStorage.setItem('verdamt-lang', next)
        localStorage.setItem('zerta-lang', next)
      } catch {
        // ignore
      }
      return next
    })
  }, [])

  const scrollToSection = useCallback((id: SectionId) => {
    setActiveSection(id)
    window.dispatchEvent(new CustomEvent('verdamt:mount-sections'))
    const tryScroll = (attempts: number) => {
      const el = document.getElementById(id)
      if (el) {
        el.scrollIntoView({ behavior: 'smooth', block: 'start' })
        try {
          window.history.replaceState(null, '', `#${id}`)
        } catch {
          // ignore
        }
      } else if (attempts > 0) {
        window.setTimeout(() => tryScroll(attempts - 1), 80)
      }
    }
    tryScroll(25)
  }, [])

  useEffect(() => {
    document.documentElement.setAttribute('lang', lang)
    document.documentElement.removeAttribute('data-theme')
  }, [lang])

  useEffect(() => {
    const raw = window.location.hash.trim().toLowerCase()
    const mapped = LEGACY_HASH_MAP[raw]
    if (mapped) {
      const timer = window.setTimeout(() => {
        const el = document.getElementById(mapped)
        if (el) el.scrollIntoView({ behavior: 'instant', block: 'start' })
        setActiveSection(mapped)
      }, 60)
      return () => window.clearTimeout(timer)
    }
  }, [])

  useEffect(() => {
    let raf = 0
    const updateActive = () => {
      raf = 0
      let current: SectionId = 'cockpit'
      for (const id of SECTION_ORDER) {
        const el = document.getElementById(id)
        if (el && el.getBoundingClientRect().top <= 160) {
          current = id
        }
      }
      setActiveSection((prev) => (prev === current ? prev : current))
    }

    const onScroll = () => {
      if (!raf) raf = window.requestAnimationFrame(updateActive)
    }

    updateActive()
    window.addEventListener('scroll', onScroll, { passive: true })
    return () => {
      if (raf) window.cancelAnimationFrame(raf)
      window.removeEventListener('scroll', onScroll)
    }
  }, [])

  return (
    <AppContext.Provider value={{ lang, toggleLang, activeSection, scrollToSection }}>
      {children}
    </AppContext.Provider>
  )
}

export function useApp() {
  const ctx = useContext(AppContext)
  if (!ctx) throw new Error('useApp must be used inside AppProvider')
  return ctx
}
