import React, { createContext, useCallback, useContext, useEffect, useState } from 'react'

export type Lang = 'en' | 'id'
export type PageRoute = 'overview' | 'architecture' | 'features' | 'benchmarks' | 'download'
export type ZertaThemeId =
  | 'verdamt-obsidian'
  | 'nord-slate'
  | 'midnight-amber'
  | 'stealth-mono'
  | 'crimson-watch'

export const ZERTA_THEMES: { id: ZertaThemeId; label: string; hex: string }[] = [
  { id: 'verdamt-obsidian', label: 'Obsidian', hex: '#c8af7e' },
  { id: 'nord-slate', label: 'Nord Slate', hex: '#88c0d0' },
  { id: 'midnight-amber', label: 'Amber', hex: '#e0a458' },
  { id: 'stealth-mono', label: 'Stealth', hex: '#b8c2cc' },
  { id: 'crimson-watch', label: 'Crimson', hex: '#e05252' },
]

const HASH_TO_PAGE: Record<string, PageRoute> = {
  '': 'overview',
  '#/': 'overview',
  '#overview': 'overview',
  '#/overview': 'overview',
  '#/architecture': 'architecture',
  '#/features': 'features',
  '#/benchmarks': 'benchmarks',
  '#/download': 'download',
  '#/install': 'download',
}

export const PAGE_TO_HASH: Record<PageRoute, string> = {
  overview: '#/',
  architecture: '#/architecture',
  features: '#/features',
  benchmarks: '#/benchmarks',
  download: '#/download',
}

function readHashPage(): PageRoute {
  const h = window.location.hash.trim().toLowerCase()
  return HASH_TO_PAGE[h] ?? 'overview'
}

function readInitialLang(): Lang {
  try {
    const saved = localStorage.getItem('zerta-lang')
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
  setTheme: (next: ZertaThemeId) => void
  page: PageRoute
  navigate: (next: PageRoute) => void
}

const AppContext = createContext<AppContextValue | null>(null)

export function AppProvider({ children }: { children: React.ReactNode }) {
  const [lang, setLang] = useState<Lang>(readInitialLang)
  const [theme, setThemeState] = useState<ZertaThemeId>(readInitialTheme)
  const [page, setPage] = useState<PageRoute>(readHashPage)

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

  const navigate = useCallback((next: PageRoute) => {
    const targetHash = PAGE_TO_HASH[next]
    if (window.location.hash !== targetHash) {
      window.location.hash = targetHash
    }
    setPage(next)
    window.scrollTo({ top: 0, left: 0, behavior: 'instant' })
  }, [])

  useEffect(() => {
    document.documentElement.setAttribute('lang', lang)
    document.documentElement.setAttribute('data-theme', theme)
  }, [lang, theme])

  useEffect(() => {
    window.scrollTo({ top: 0, left: 0, behavior: 'instant' })
  }, [page])

  useEffect(() => {
    const onHashChange = () => {
      setPage(readHashPage())
      window.scrollTo({ top: 0, left: 0, behavior: 'instant' })
    }
    window.addEventListener('hashchange', onHashChange)
    return () => window.removeEventListener('hashchange', onHashChange)
  }, [])

  return (
    <AppContext.Provider value={{ lang, toggleLang, theme, setTheme, page, navigate }}>
      {children}
    </AppContext.Provider>
  )
}

export function useApp() {
  const ctx = useContext(AppContext)
  if (!ctx) throw new Error('useApp must be used inside AppProvider')
  return ctx
}
