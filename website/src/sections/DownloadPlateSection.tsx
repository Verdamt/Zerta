import { useEffect, useState } from 'react'
import { ArrowUpRight, Check, Copy, Download, Terminal } from 'lucide-react'
import { RevealInView } from '../components/MotionPrimitives'
import { handleSpotlight, PedimentRule, SectionEyebrow } from '../components/SiliconPrimitives'
import { useApp } from '../context/AppContext'
import {
  AUR_DOCS_URL,
  FALLBACK_RELEASE,
  fetchLatestRelease,
  type ReleaseInfo,
  REPO_URL,
} from '../data/releases'

type InstallTab = 'deb' | 'tarball' | 'appimage' | 'aur' | 'source'

export function DownloadPlateSection() {
  const { lang } = useApp()
  const [release, setRelease] = useState<ReleaseInfo>(FALLBACK_RELEASE)
  const [tab, setTab] = useState<InstallTab>('deb')
  const [copied, setCopied] = useState(false)

  useEffect(() => {
    const ac = new AbortController()
    fetchLatestRelease(ac.signal).then(setRelease)
    return () => ac.abort()
  }, [])

  const cleanVer = release.tag.replace(/^v/, '')

  const formats: Record<
    InstallTab,
    { label: string; code: string; url: string; cta: string }
  > = {
    deb: {
      label: '.deb',
      code: `curl -fLO ${release.deb.downloadUrl}
sudo apt install ./${release.deb.name}
zerta`,
      url: release.deb.downloadUrl,
      cta: `${lang === 'id' ? 'Unduh' : 'Download'} ${release.deb.name}`,
    },
    tarball: {
      label: '.tar.gz',
      code: `curl -fLO ${release.tarball.downloadUrl}
tar -xzf ${release.tarball.name} && cd zerta-${cleanVer}-linux-x86_64
./install.sh && zerta`,
      url: release.tarball.downloadUrl,
      cta: `${lang === 'id' ? 'Unduh' : 'Download'} ${release.tarball.name}`,
    },
    appimage: {
      label: 'AppImage',
      code: release.appimage
        ? `curl -fLO ${release.appimage.downloadUrl}
chmod +x ${release.appimage.name} && ./${release.appimage.name}`
        : `git clone ${REPO_URL}.git && cd Zerta
cargo build --release --features audio --bin zerta
./packaging/build-appimage.sh target/release/zerta`,
      url: release.appimage?.downloadUrl ?? release.releaseUrl,
      cta: release.appimage
        ? `${lang === 'id' ? 'Unduh' : 'Download'} ${release.appimage.name}`
        : 'GitHub Releases',
    },
    aur: {
      label: 'Arch AUR',
      code: `git clone ${REPO_URL}.git
cd Zerta/packaging/aur/zerta-bin && makepkg -si`,
      url: AUR_DOCS_URL,
      cta: 'packaging/aur/',
    },
    source: {
      label: 'Cargo',
      code: `git clone ${REPO_URL}.git && cd Zerta
cargo build --release --features audio --bin zerta
./scripts/install-local-desktop.sh`,
      url: REPO_URL,
      cta: 'GitHub Repository',
    },
  }

  const current = formats[tab]

  const copyCode = () => {
    navigator.clipboard?.writeText(current.code).catch(() => {})
    setCopied(true)
    window.setTimeout(() => setCopied(false), 1500)
  }

  return (
    <section id="download" className="relative z-10 pb-16 sm:pb-24">
      <div className="mx-auto max-w-4xl px-4 pt-4 sm:px-10 lg:px-12">
        <RevealInView>
          <div
            onMouseMove={handleSpotlight}
            className="crest-frame project-showcase-plate spotlight-surface flex flex-col items-center rounded-xl px-4 py-7 text-center sm:p-11"
          >
            <span aria-hidden="true" className="crest-corner crest-corner-tl" />
            <span aria-hidden="true" className="crest-corner crest-corner-tr" />
            <span aria-hidden="true" className="crest-corner crest-corner-bl" />
            <span aria-hidden="true" className="crest-corner crest-corner-br" />

            <SectionEyebrow
              index="IV"
              label={lang === 'id' ? 'Unduh untuk Linux' : 'Install for Linux'}
            />

            <h2
              className="font-editorial mt-4 text-3xl font-normal sm:text-4xl lg:text-[2.95rem]"
              style={{ color: 'var(--ink)', textShadow: '0 4px 24px rgba(0, 0, 0, 0.9)' }}
            >
              {lang === 'id' ? (
                <>
                  ZERTA {release.tag} —{' '}
                  <em className="italic" style={{ color: 'var(--gold-bright)' }}>
                    siap dalam hitungan detik.
                  </em>
                </>
              ) : (
                <>
                  ZERTA {release.tag} —{' '}
                  <em className="italic" style={{ color: 'var(--gold-bright)' }}>
                    ready in seconds.
                  </em>
                </>
              )}
            </h2>

            <PedimentRule className="mt-5" />

            {/* Clean Format Tabs */}
            <div className="mt-7 flex flex-wrap items-center justify-center gap-1.5" role="tablist">
              {(Object.keys(formats) as InstallTab[]).map((key) => {
                const active = tab === key
                return (
                  <button
                    key={key}
                    type="button"
                    role="tab"
                    aria-selected={active}
                    onClick={() => setTab(key)}
                    className="rounded-md border px-3.5 py-1.5 font-mono text-xs transition-colors cursor-pointer"
                    style={{
                      backgroundColor: active ? 'var(--gold-soft)' : 'rgba(6, 6, 8, 0.85)',
                      borderColor: active ? 'var(--gold-ring)' : 'var(--border)',
                      color: active ? 'var(--gold-bright)' : 'var(--ink-2)',
                      fontWeight: active ? 600 : 400,
                    }}
                  >
                    {formats[key].label}
                  </button>
                )
              })}
            </div>

            {/* Compact Copyable Code Plate */}
            <div
              className="mt-5 w-full min-w-0 overflow-hidden rounded-lg border text-left"
              style={{ backgroundColor: '#050507', borderColor: 'var(--border)' }}
            >
              <div
                className="flex items-center justify-between border-b px-4 py-2"
                style={{ borderColor: 'var(--border)' }}
              >
                <div className="flex items-center gap-2 font-mono text-[11px]" style={{ color: 'var(--muted)' }}>
                  <Terminal className="h-3.5 w-3.5" style={{ color: 'var(--gold)' }} />
                  <span>bash</span>
                </div>
                <button
                  type="button"
                  onClick={copyCode}
                  className="inline-flex items-center gap-1.5 rounded border px-2.5 py-0.5 font-mono text-[10.5px] transition-colors hover:bg-[var(--subtle)] cursor-pointer"
                  style={{ borderColor: 'var(--border)', color: 'var(--ink-2)' }}
                >
                  {copied ? (
                    <>
                      <Check className="h-3 w-3" style={{ color: 'var(--ok)' }} />
                      <span style={{ color: 'var(--ok)' }}>{lang === 'id' ? 'Tersalin' : 'Copied'}</span>
                    </>
                  ) : (
                    <>
                      <Copy className="h-3 w-3" />
                      <span>{lang === 'id' ? 'Salin' : 'Copy'}</span>
                    </>
                  )}
                </button>
              </div>
              <pre className="overflow-x-auto p-3.5 font-mono text-[10.5px] leading-relaxed sm:p-4 sm:text-xs" style={{ color: 'var(--ink)' }}>
                <code>{current.code}</code>
              </pre>
            </div>

            {/* Primary Action Row — Symmetrical 2-Col Mobile Grid matching verdamt.github.io */}
            <div className="mt-6 grid w-full max-w-[360px] grid-cols-2 gap-2 sm:mt-7 sm:flex sm:w-auto sm:max-w-none sm:flex-wrap sm:items-center sm:justify-center sm:gap-3">
              <a
                href={current.url}
                target="_blank"
                rel="noreferrer"
                className="col-span-2 inline-flex items-center justify-center gap-2 rounded-md px-5 py-2.5 text-xs font-medium transition-opacity hover:opacity-90"
                style={{ backgroundColor: 'var(--btn-bg)', color: 'var(--btn-fg)' }}
              >
                <Download className="h-3.5 w-3.5 shrink-0" />
                <span className="truncate">{current.cta}</span>
              </a>

              <a
                href={release.checksumsUrl}
                target="_blank"
                rel="noreferrer"
                className="inline-flex min-w-0 items-center justify-center gap-1 rounded-md border px-2.5 py-2.5 font-mono text-[11px] whitespace-nowrap transition-colors hover:border-[var(--gold)] hover:bg-[var(--gold-soft)] sm:gap-1.5 sm:px-4 sm:text-xs"
                style={{ borderColor: 'var(--border-strong)', color: 'var(--ink)' }}
              >
                <span>SHA256SUMS</span>
                <ArrowUpRight className="h-3 w-3 shrink-0 sm:h-3.5 sm:w-3.5" style={{ color: 'var(--gold)' }} />
              </a>

              <a
                href={`${REPO_URL}/blob/main/docs/INSTALL.md`}
                target="_blank"
                rel="noreferrer"
                className="inline-flex min-w-0 items-center justify-center gap-1 rounded-md border px-2.5 py-2.5 font-mono text-[11px] whitespace-nowrap transition-colors hover:border-[var(--gold)] hover:bg-[var(--gold-soft)] sm:gap-1.5 sm:px-4 sm:text-xs"
                style={{ borderColor: 'var(--border)', color: 'var(--ink-2)' }}
              >
                <span>Install Guide</span>
                <ArrowUpRight className="h-3 w-3 shrink-0 sm:h-3.5 sm:w-3.5" style={{ color: 'var(--gold)' }} />
              </a>
            </div>
          </div>
        </RevealInView>
      </div>
    </section>
  )
}
