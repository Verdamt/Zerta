export type Lang = 'en' | 'id'

export type SectionId = 'cockpit' | 'capabilities' | 'specs' | 'download'

export interface BiText {
  en: string
  id: string
}

export function pick(text: BiText, lang: Lang): string {
  return lang === 'id' ? text.id : text.en
}

export const SECTION_ORDER: SectionId[] = ['cockpit', 'capabilities', 'specs', 'download']

export const SECTION_ROMAN: Record<SectionId, string> = {
  cockpit: 'I',
  capabilities: 'II',
  specs: 'III',
  download: 'IV',
}

export const SECTION_NAV: Record<SectionId, BiText> = {
  cockpit: { en: 'Cockpit', id: 'Kokpit' },
  capabilities: { en: 'Capabilities', id: 'Kapabilitas' },
  specs: { en: 'Architecture', id: 'Arsitektur' },
  download: { en: 'Download', id: 'Unduh' },
}
