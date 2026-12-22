import { ArrowLeft, ArrowRight } from 'lucide-react'
import { useApp } from '../context/AppContext'
import { NAV_COPY, PAGE_ORDER, pick } from '../i18n/translations'

export function PageFlowNav() {
  const { lang, page, navigate } = useApp()
  const idx = PAGE_ORDER.indexOf(page)
  const prev = idx > 0 ? PAGE_ORDER[idx - 1] : null
  const next = idx >= 0 && idx < PAGE_ORDER.length - 1 ? PAGE_ORDER[idx + 1] : null

  return (
    <div className="mx-auto max-w-7xl px-6 py-12 sm:px-10 lg:px-12">
      <div
        className="flex flex-wrap items-center justify-between gap-4 border-t pt-8"
        style={{ borderColor: 'var(--border)' }}
      >
        {prev ? (
          <button
            type="button"
            onClick={() => navigate(prev)}
            className="inline-flex items-center gap-2 rounded-lg border px-4 py-2.5 text-sm transition-colors hover:bg-[var(--subtle)] cursor-pointer"
            style={{
              backgroundColor: 'var(--surface)',
              borderColor: 'var(--border)',
              color: 'var(--ink-2)',
            }}
          >
            <ArrowLeft className="h-4 w-4" />
            <span>{pick(NAV_COPY[prev], lang)}</span>
          </button>
        ) : (
          <div />
        )}

        {next && (
          <button
            type="button"
            onClick={() => navigate(next)}
            className="inline-flex items-center gap-2 rounded-lg border px-4 py-2.5 text-sm font-medium transition-colors hover:bg-[var(--subtle)] cursor-pointer"
            style={{
              backgroundColor: 'var(--surface)',
              borderColor: 'var(--border-strong)',
              color: 'var(--ink)',
            }}
          >
            <span>{pick(NAV_COPY[next], lang)}</span>
            <ArrowRight className="h-4 w-4" style={{ color: 'var(--accent)' }} />
          </button>
        )}
      </div>
    </div>
  )
}
