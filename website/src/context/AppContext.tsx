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
  hex: string
  brightHex: string
  rgb: string
}

export const ZERTA_THEMES: ZertaThemeMeta[] = [
  {
    id: 'verdamt-obsidian',
    label: 'Obsidian',
    hex: '#c8ae74',
    brightHex: '#e4ce9c',
    rgb: '200, 174, 116',
  },
  {
    id: 'nord-slate',
    label: 'Nord Slate',
    hex: '#88c0d0',
    brightHex: '#b2dce7',
    rgb: '136, 192, 208',
  },
  {
    id: 'midnight-amber',
    label: 'Amber',
    hex: '#e0a458',
    brightHex: '#f2c484',
    rgb: '224, 164, 88',
  },
  {
    id: 'stealth-mono',
    label: 'Stealth',
    hex: '#c4cdd6',
    brightHex: '#e5ecf2',
    rgb: '196, 205, 214',
  },
  {
    id: 'crimson-watch',
    label: 'Crimson',
    hex: '#e05858',
    brightHex: '#f48989',
    rgb: '224, 88, 88',
  },
]

const LEGACY_HASH_MAP: Record<string, SectionId> = {
  '': 'cockpit',
  '#/': 'cockpit',
  '#overview': 'cockpit',
  '#/overview': 'cockpit',
  '#cockpit': 'cockpit',
  '#subsystems': 'subsystems',
  '#features': 'subsystems',
  '#/features': 'subsystems',
  '#security': 'security',
  '#architecture': 'security',
  '#/architecture': 'security',
  '#benchmarks': 'benchmarks',
  '#/benchmarks': 'benchmarks',
  '#roadmap': 'roadmap',
  '#download': 'download',
  '#/download': 'download',
  '#/install': 'download',
}

function readInitialLang(): Lang {
  try {
    const saved = localStorage.getItem('zerta-lang') || localStorage.getItem('verdamt-lang')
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

  // Support deep links & legacy multi-page hashes cleanly on initial load
  useEffect(() => {
    const raw = window.location.hash.trim().toLowerCase()
    const mapped = LEGACY_HASH_MAP[raw]
    if (mapped && mapped !== 'cockpit') {
      const timer = window.setTimeout(() => {
        const el = document.getElementById(mapped)
        if (el) el.scrollIntoView({ behavior: 'instant', block: 'start' })
        setActiveSection(mapped)
      }, 60)
      return () => window.clearTimeout(timer)
    }
  }, [])

  // Lightweight scrollspy tracking which silicon bus section is currently focused
  useEffect(() => {
    const onScroll = () => {
      const probe = window.scrollY + 140
      let current: SectionId = 'cockpit'
      for (const id of SECTION_ORDER) {
        const el = document.getElementById(id)
        if (el && el.offsetTop <= probe) {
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
