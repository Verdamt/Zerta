import { ArrowUpRight } from 'lucide-react'
import { useApp } from '../context/AppContext'
import { PORTAL_URL, REPO_URL, WORKSPACE_VERSION } from '../data/releases'
import { pick, SECTION_NAV, SECTION_ORDER } from '../i18n/translations'

export function Footer() {
  const { lang, scrollToSection } = useApp()

  return (
    <footer
      className="relative z-10 border-t py-10 backdrop-blur-[2px] sm:py-14"
      style={{
        borderColor: 'rgba(200, 174, 116, 0.16)',
        backgroundColor: 'rgba(5, 5, 7, 0.68)',
      }}
    >
      <div className="mx-auto max-w-7xl px-5 sm:px-10 lg:px-12">
        <div className="flex flex-col justify-between gap-6 sm:flex-row sm:items-center sm:gap-8">
          <div className="flex items-center gap-3.5">
            <img
              src="./assets/zerta-emblem-128.webp"
              alt="ZERTA"
              width={38}
              height={38}
              loading="lazy"
              decoding="async"
              className="h-9.5 w-9.5 rounded-md border object-cover"
              style={{ borderColor: 'var(--gold-ring)' }}
            />
            <div>
              <div
                className="font-mono text-sm font-semibold tracking-[0.2em]"
                style={{ color: 'var(--ink)' }}
              >
                ZERTA v{WORKSPACE_VERSION}
              </div>
              <div className="mt-0.5 text-xs" style={{ color: 'var(--muted)' }}>
                {'VERDAMT · '}
                <a
                  href="https://github.com/Verdamt"
                  target="_blank"
                  rel="author noreferrer"
                  className="font-medium underline decoration-transparent underline-offset-4 transition-colors hover:text-[var(--gold-bright)] hover:decoration-current"
                  style={{ color: 'var(--ink-2)' }}
                >
                  Samasta Baskara
                </a>
                {' · GPL-3.0-only'}
              </div>
            </div>
          </div>

          <div
            className="flex flex-wrap items-center gap-6 text-xs sm:text-[13px]"
            style={{ color: 'var(--muted)' }}
          >
            {SECTION_ORDER.map((id) => (
              <button
                key={id}
                type="button"
                onClick={() => scrollToSection(id)}
                className="transition-colors hover:text-[var(--gold-bright)] cursor-pointer"
              >
                {pick(SECTION_NAV[id], lang)}
              </button>
            ))}
            <a
              href={PORTAL_URL}
              className="inline-flex items-center gap-1 transition-colors hover:text-[var(--gold-bright)]"
            >
              <span>VERDAMT Portal</span>
              <ArrowUpRight className="h-3.5 w-3.5" />
            </a>
            <a
              href={REPO_URL}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1 transition-colors hover:text-[var(--gold-bright)]"
            >
              <span>GitHub</span>
              <ArrowUpRight className="h-3.5 w-3.5" />
            </a>
          </div>
        </div>

        <p
          className="mt-9 border-t pt-6 text-xs leading-relaxed"
          style={{ borderColor: 'var(--border)', color: 'var(--muted)' }}
        >
          {lang === 'id'
            ? 'ZERTA adalah terminal open-source Rust-native untuk Linux x86_64 (GPL-3.0, 9 crate, 0 kode unsafe, 0 port jaringan listening) di bawah VERDAMT. Situs statis tanpa analitik atau panggilan API runtime.'
            : 'ZERTA is a public open-source Rust terminal for Linux x86_64 (GPL-3.0, 9 crates, 0 unsafe code, 0 listening ports) under VERDAMT. Static site with zero analytics or runtime API fetches.'}
        </p>
      </div>
    </footer>
  )
}
