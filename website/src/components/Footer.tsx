import { ArrowUpRight } from 'lucide-react'
import { useApp } from '../context/AppContext'
import { PORTAL_URL, REPO_URL } from '../data/releases'
import { NAV_COPY, PAGE_ORDER, pick } from '../i18n/translations'

export function Footer() {
  const { lang, navigate } = useApp()

  return (
    <footer className="border-t py-14" style={{ borderColor: 'var(--border)' }}>
      <div className="mx-auto max-w-7xl px-6 sm:px-10 lg:px-12">
        <div className="flex flex-col justify-between gap-8 sm:flex-row sm:items-center">
          <div className="flex items-center gap-3.5">
            <img
              src="./assets/zerta-mark-128.png"
              alt="ZERTA"
              width={36}
              height={36}
              className="h-9 w-9 rounded-lg border object-cover"
              style={{ borderColor: 'var(--border-strong)' }}
            />
            <div>
              <div className="font-display text-sm font-medium tracking-[0.06em]" style={{ color: 'var(--ink)' }}>
                ZERTA v0.1.0 · VERDAMT
              </div>
              <div className="mt-0.5 text-xs" style={{ color: 'var(--muted)' }}>
                {lang === 'id'
                  ? 'Personal Open-Source Labs oleh '
                  : 'Personal Open-Source Labs by '}
                <a
                  href="https://github.com/Verdamt"
                  target="_blank"
                  rel="author noreferrer"
                  className="font-medium underline decoration-transparent underline-offset-4 transition-colors hover:text-[var(--ink)] hover:decoration-current"
                  style={{ color: 'var(--ink-2)' }}
                >
                  Samasta Baskara
                </a>
                {' · GPL-3.0 License'}
              </div>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-6 text-xs sm:text-[13px]" style={{ color: 'var(--muted)' }}>
            {PAGE_ORDER.map((route) => (
              <button
                key={route}
                type="button"
                onClick={() => navigate(route)}
                className="transition-colors hover:text-[var(--ink)] cursor-pointer"
              >
                {pick(NAV_COPY[route], lang)}
              </button>
            ))}
            <a
              href={PORTAL_URL}
              className="inline-flex items-center gap-1 transition-colors hover:text-[var(--ink)]"
            >
              <span>Verdamt Portal</span>
              <ArrowUpRight className="h-3.5 w-3.5" />
            </a>
            <a
              href={REPO_URL}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1 transition-colors hover:text-[var(--ink)]"
            >
              <span>GitHub</span>
              <ArrowUpRight className="h-3.5 w-3.5" />
            </a>
          </div>
        </div>

        <p
          className="mt-8 border-t pt-5 text-xs leading-relaxed"
          style={{ borderColor: 'var(--border)', color: 'var(--muted)' }}
        >
          {lang === 'id'
            ? 'ZERTA adalah proyek independen Rust-native yang terinspirasi dari eDEX-UI (GPL-3.0), dibangun ulang dari nol tanpa Electron/Node.js dengan kebijakan strict offline-first dan 0 unsafe code. Font bawaan Saira & Fira Mono berlisensi SIL OFL-1.1.'
            : 'ZERTA is an independent Rust-native desktop project inspired by eDEX-UI (GPL-3.0), rebuilt from scratch without Electron or Node.js under strict offline-first privacy defaults and zero unsafe code. Bundled Saira & Fira Mono fonts are licensed under SIL OFL-1.1.'}
        </p>
      </div>
    </footer>
  )
}
