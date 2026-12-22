import type { Lang, PageRoute } from '../context/AppContext'

export interface BiText {
  en: string
  id: string
}

export function pick(text: BiText, lang: Lang): string {
  return lang === 'id' ? text.id : text.en
}

export const NAV_COPY: Record<PageRoute, BiText> = {
  overview: { en: 'Overview', id: 'Ringkasan' },
  architecture: { en: 'Architecture', id: 'Arsitektur' },
  features: { en: 'Features', id: 'Fitur' },
  benchmarks: { en: 'Benchmarks', id: 'Benchmark' },
  download: { en: 'Download', id: 'Unduh' },
}

export const PAGE_ORDER: PageRoute[] = [
  'overview',
  'architecture',
  'features',
  'benchmarks',
  'download',
]
