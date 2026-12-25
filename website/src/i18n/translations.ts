export type Lang = 'en' | 'id'

export type SectionId =
  | 'cockpit'
  | 'subsystems'
  | 'security'
  | 'benchmarks'
  | 'roadmap'
  | 'download'

export interface BiText {
  en: string
  id: string
}

export function pick(text: BiText, lang: Lang): string {
  return lang === 'id' ? text.id : text.en
}

export const SECTION_ORDER: SectionId[] = [
  'cockpit',
  'subsystems',
  'security',
  'benchmarks',
  'roadmap',
  'download',
]

export const SECTION_NAV: Record<SectionId, { label: BiText; bus: string }> = {
  cockpit: { label: { en: 'Cockpit', id: 'Kokpit' }, bus: '00' },
  subsystems: { label: { en: 'Subsystems', id: 'Subsistem' }, bus: '01' },
  security: { label: { en: 'Security', id: 'Keamanan' }, bus: '02' },
  benchmarks: { label: { en: 'Benchmarks', id: 'Benchmark' }, bus: '03' },
  roadmap: { label: { en: 'Roadmap', id: 'Roadmap' }, bus: '04' },
  download: { label: { en: 'Download', id: 'Unduh' }, bus: '05' },
}
