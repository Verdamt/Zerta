import { ArrowUpRight } from 'lucide-react'
import { useApp } from '../context/AppContext'
import { PORTAL_URL, REPO_URL, WORKSPACE_VERSION } from '../data/releases'
import { pick, SECTION_NAV, SECTION_ORDER } from '../i18n/translations'

export function Footer() {
  const { lang, scrollToSection } = useApp()

  return (
    <footer
      className="relative z-10 border-t py-14 backdrop-blur-md"
      style={{
        borderColor: 'var(--border)',
        backgroundColor: 'rgba(5, 6, 9, 0.88)',
      }}
    >
      <div className="mx-auto max-w-7xl px-6 sm:px-10 lg:px-12">
        <div className="flex flex-col justify-between gap-8 md:flex-row md:items-center">
          <div className="flex items-center gap-4">
            <img
              src="./assets/zerta-emblem-128.png"
              alt="ZERTA"
              width={44}
              height={44}
              className="h-11 w-11 rounded-xl object-contain"
            />
            <div>
              <div
                className="font-display text-sm font-medium tracking-[0.1em]"
                style={{ color: 'var(--ink)' }}
              >
                ZERTA v{WORKSPACE_VERSION} · VERDAMT
              </div>
              <div className="mt-0.5 text-xs" style={{ color: 'var(--muted)' }}>
                {lang === 'id' ? 'Personal Open-Source Labs oleh ' : 'Personal Open-Source Labs by '}
                <a
                  href="https://github.com/Verdamt"
                  target="_blank"
                  rel="author noreferrer"
                  className="font-medium underline decoration-transparent underline-offset-4 transition-colors hover:text-[var(--ink)] hover:decoration-current"
                  style={{ color: 'var(--ink-2)' }}
                >
                  Samasta Baskara
                </a>
                {' · GPL-3.0-only'}
              </div>
            </div>
          </div>

          <div
            className="flex flex-wrap items-center gap-5 text-xs sm:text-[13px]"
            style={{ color: 'var(--muted)' }}
          >
            {SECTION_ORDER.map((id) => (
              <button
                key={id}
                type="button"
                onClick={() => scrollToSection(id)}
                className="transition-colors hover:text-[var(--ink)] cursor-pointer"
              >
                {pick(SECTION_NAV[id].label, lang)}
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
            ? 'ZERTA adalah proyek independen Rust-native (9 crate, 0 unsafe code) yang terinspirasi dari eDEX-UI (GPL-3.0), dibangun ulang dari nol tanpa Electron/Node.js dengan kebijakan strict offline-first dan 0 port jaringan (TCP/UDP) yang listening. Font bawaan Saira & Fira Mono berlisensi SIL OFL-1.1.'
            : 'ZERTA is an independent Rust-native desktop project (9 crates, 0 unsafe code) inspired by eDEX-UI (GPL-3.0), rebuilt from scratch without Electron or Node.js under strict offline-first defaults and 0 listening network ports (TCP/UDP). Bundled Saira & Fira Mono fonts are licensed under SIL OFL-1.1.'}
        </p>
      </div>
    </footer>
  )
}
