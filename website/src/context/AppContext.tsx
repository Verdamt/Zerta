import React, { createContext, useCallback, useContext, useEffect, useState } from 'react'
import { type Lang, SECTION_ORDER, type SectionId } from '../i18n/translations'

export type { Lang, SectionId }

export type ZertaThemeId =
  | 'verdamt-obsidian'
  | 'nord-slate'
  | 'midnight-amber'
  | 'stealth-mono'
  | 'crimson-watch'

export interface ZertaThemeMeta {
  id: ZertaThemeId
  label: string
  short: string
  hex: string
  brightHex: string
  rgb: string
}

export const ZERTA_THEMES: ZertaThemeMeta[] = [
  {
    id: 'verdamt-obsidian',
    label: 'Obsidian',
    short: 'OBS',
    hex: '#c8ae74',
    brightHex: '#e3ce9d',
    rgb: '200, 174, 116',
  },
  {
    id: 'nord-slate',
    label: 'Nord Slate',
    short: 'NORD',
    hex: '#88c0d0',
    brightHex: '#b5dfea',
    rgb: '136, 192, 208',
  },
  {
    id: 'midnight-amber',
    label: 'Amber',
    short: 'AMB',
    hex: '#e0a458',
    brightHex: '#f2c484',
    rgb: '224, 164, 88',
  },
  {
    id: 'stealth-mono',
    label: 'Stealth',
    short: 'MONO',
    hex: '#c2cbd4',
    brightHex: '#e5ecf2',
    rgb: '194, 203, 212',
  },
  {
    id: 'crimson-watch',
    label: 'Crimson',
    short: 'CRIM',
    hex: '#e05858',
    brightHex: '#f48989',
    rgb: '224, 88, 88',
  },
]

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

function readInitialTheme(): ZertaThemeId {
  try {
    const saved = localStorage.getItem('zerta-theme') as ZertaThemeId | null
    if (saved && ZERTA_THEMES.some((t) => t.id === saved)) return saved
  } catch {
    // ignore storage failures
  }
  return 'verdamt-obsidian'
}

interface AppContextValue {
  lang: Lang
  toggleLang: () => void
  theme: ZertaThemeId
  themeMeta: ZertaThemeMeta
  setTheme: (next: ZertaThemeId) => void
  activeSection: SectionId
  scrollToSection: (id: SectionId) => void
}

const AppContext = createContext<AppContextValue | null>(null)

export function AppProvider({ children }: { children: React.ReactNode }) {
  const [lang, setLang] = useState<Lang>(readInitialLang)
  const [theme, setThemeState] = useState<ZertaThemeId>(readInitialTheme)
  const [activeSection, setActiveSection] = useState<SectionId>('cockpit')

  const themeMeta = ZERTA_THEMES.find((t) => t.id === theme) ?? ZERTA_THEMES[0]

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

  const setTheme = useCallback((next: ZertaThemeId) => {
    setThemeState(next)
    document.documentElement.setAttribute('data-theme', next)
    try {
      localStorage.setItem('zerta-theme', next)
    } catch {
      // ignore
    }
  }, [])

  const scrollToSection = useCallback((id: SectionId) => {
    setActiveSection(id)
    const el = document.getElementById(id)
    if (el) {
      el.scrollIntoView({ behavior: 'smooth', block: 'start' })
      try {
        window.history.replaceState(null, '', `#${id}`)
      } catch {
        // ignore
      }
    }
  }, [])

  useEffect(() => {
    document.documentElement.setAttribute('lang', lang)
    document.documentElement.setAttribute('data-theme', theme)
  }, [lang, theme])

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
    const onScroll = () => {
      let current: SectionId = 'cockpit'
      for (const id of SECTION_ORDER) {
        const el = document.getElementById(id)
        if (el && el.getBoundingClientRect().top <= 160) {
          current = id
        }
      }
      setActiveSection(current)
    }

    onScroll()
    window.addEventListener('scroll', onScroll, { passive: true })
    return () => window.removeEventListener('scroll', onScroll)
  }, [])

  return (
    <AppContext.Provider
      value={{
        lang,
        toggleLang,
        theme,
        themeMeta,
        setTheme,
        activeSection,
        scrollToSection,
      }}
    >
      {children}
    </AppContext.Provider>
  )
}

export function useApp() {
  const ctx = useContext(AppContext)
  if (!ctx) throw new Error('useApp must be used inside AppProvider')
  return ctx
}
