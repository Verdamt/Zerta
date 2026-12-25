import { useEffect, useState } from 'react'
import {
  ArrowUpRight,
  Check,
  ChevronDown,
  ChevronUp,
  Copy,
  Download,
  FileArchive,
  HardDriveDownload,
  Package,
  ShieldCheck,
  Terminal,
} from 'lucide-react'
import { RevealInView } from '../components/MotionPrimitives'
import { InlineCodeText, SectionHeader } from '../components/SiliconPrimitives'
import { useApp } from '../context/AppContext'
import { CLI_FLAGS } from '../data/features'
import {
  AUR_DOCS_URL,
  FALLBACK_RELEASE,
  fetchLatestRelease,
  formatMiB,
  type ReleaseInfo,
  REPO_URL,
} from '../data/releases'
import { pick } from '../i18n/translations'

type InstallTab = 'deb' | 'tarball' | 'appimage' | 'aur' | 'source'

export function DownloadSection() {
  const { lang } = useApp()
  const [release, setRelease] = useState<ReleaseInfo>(FALLBACK_RELEASE)
  const [tab, setTab] = useState<InstallTab>('deb')
  const [copiedId, setCopiedId] = useState<string | null>(null)
  const [showCliFlags, setShowCliFlags] = useState(false)

  useEffect(() => {
    const ac = new AbortController()
    fetchLatestRelease(ac.signal).then(setRelease)
    return () => ac.abort()
  }, [])

  const copyText = (id: string, text: string) => {
    navigator.clipboard?.writeText(text).catch(() => {})
    setCopiedId(id)
    window.setTimeout(() => setCopiedId((cur) => (cur === id ? null : cur)), 1600)
  }

  const tabs: { id: InstallTab; label: string; badge: string }[] = [
    { id: 'deb', label: '.deb', badge: 'Ubuntu / Debian / Mint' },
    { id: 'tarball', label: '.tar.gz', badge: lang === 'id' ? 'Tanpa sudo' : 'No sudo' },
    { id: 'appimage', label: 'AppImage', badge: 'Universal Linux' },
    { id: 'aur', label: 'Arch AUR', badge: 'PKGBUILD' },
    { id: 'source', label: 'Cargo', badge: 'Rust 1.95+' },
  ]

  const cleanVer = release.tag.replace(/^v/, '')

  const snippets: Record<
    InstallTab,
    {
      title: string
      note: string
      code: string
      primaryUrl: string
      primaryLabel: string
      size: string
    }
  > = {
    deb: {
      title: lang === 'id' ? 'Paket Debian / Ubuntu / Linux Mint (.deb)' : 'Debian / Ubuntu / Linux Mint (.deb)',
      note:
        lang === 'id'
          ? 'Rekomendasi utama untuk desktop Linux. Memasang /usr/bin/zerta, ikon winged emblem 16–512px, menu aplikasi ZERTA, dan audio SFX native (libasound2).'
          : 'Recommended for Linux desktop users. Installs /usr/bin/zerta, 16–512px winged emblem icons, desktop launcher, and native ALSA audio SFX.',
      code: `# 1. Download ${release.deb.name} + SHA256SUMS.txt
curl -fLO ${release.deb.downloadUrl}
curl -fLO ${release.checksumsUrl}
sha256sum --ignore-missing -c SHA256SUMS.txt

# 2. Install & launch (windowed-first + <1ms DRM auto-probe)
sudo apt install ./${release.deb.name}
zerta`,
      primaryUrl: release.deb.downloadUrl,
      primaryLabel: `${lang === 'id' ? 'Unduh' : 'Download'} ${release.deb.name}`,
      size: formatMiB(release.deb.sizeBytes),
    },
    tarball: {
      title: lang === 'id' ? 'Arsip Portable Linux x86_64 (.tar.gz)' : 'Portable Linux x86_64 Tarball (.tar.gz)',
      note:
        lang === 'id'
          ? 'Jalan di semua distro Linux x86_64 tanpa hak root/sudo. Dilengkapi ./install.sh dan ./uninstall.sh bersih ke ~/.local.'
          : 'Works across Linux x86_64 distros with zero sudo privileges. Ships with clean ./install.sh and ./uninstall.sh scripts targeting ~/.local.',
      code: `curl -fLO ${release.tarball.downloadUrl}
tar -xzf ${release.tarball.name}
cd zerta-${cleanVer}-linux-x86_64
./install.sh

zerta`,
      primaryUrl: release.tarball.downloadUrl,
      primaryLabel: `${lang === 'id' ? 'Unduh' : 'Download'} ${release.tarball.name}`,
      size: formatMiB(release.tarball.sizeBytes),
    },
    appimage: {
      title: 'Universal Linux AppImage',
      note:
        lang === 'id'
          ? 'Satu berkas portabel siap jalan di Fedora, openSUSE, dan distro Linux x86_64 modern tanpa instalasi paket sistem.'
          : 'Single self-contained portable executable for Fedora, openSUSE, and modern x86_64 Linux desktops with zero system package installation.',
      code: release.appimage
        ? `curl -fLO ${release.appimage.downloadUrl}
chmod +x ${release.appimage.name}
./${release.appimage.name}`
        : `git clone ${REPO_URL}.git && cd Zerta
cargo build --release --features audio --bin zerta
./packaging/build-appimage.sh target/release/zerta`,
      primaryUrl: release.appimage?.downloadUrl ?? release.releaseUrl,
      primaryLabel: release.appimage
        ? `${lang === 'id' ? 'Unduh' : 'Download'} ${release.appimage.name}`
        : lang === 'id'
          ? 'Buka GitHub Releases'
          : 'View GitHub Releases',
      size: release.appimage ? formatMiB(release.appimage.sizeBytes) : 'AppDir script',
    },
    aur: {
      title: 'Arch Linux AUR PKGBUILD Templates',
      note:
        lang === 'id'
          ? 'Template PKGBUILD upstream untuk zerta-bin (binary rilis) dan zerta-git (build dari main) dikelola resmi di packaging/aur/ lengkap dengan optdepends libxkbcommon-x11.'
          : 'Official upstream PKGBUILD templates for zerta-bin (release binary) and zerta-git (main branch source build) are maintained in packaging/aur/ with libxkbcommon-x11 optdepends.',
      code: `git clone ${REPO_URL}.git
cd Zerta/packaging/aur/zerta-bin
makepkg -si

# Or build latest main from source:
cd ../zerta-git && makepkg -si`,
      primaryUrl: AUR_DOCS_URL,
      primaryLabel: lang === 'id' ? 'Lihat packaging/aur/' : 'View packaging/aur/',
      size: 'zerta-bin / zerta-git',
    },
    source: {
      title: lang === 'id' ? 'Build dari Source (Rust 1.95+)' : 'Build from Source (Rust 1.95+)',
      note:
        lang === 'id'
          ? 'Tambahkan --features audio (membutuhkan libasound2-dev) untuk 13 cue SFX WAV. Tersedia resep build hemat RAM untuk mesin 4 GiB.'
          : 'Enable --features audio (requires libasound2-dev) for all 13 embedded WAV SFX cues. Includes a low-RAM single-job recipe for 4 GiB hosts.',
      code: `git clone ${REPO_URL}.git && cd Zerta

# Standard release build with native ALSA audio SFX:
cargo build --release --features audio --bin zerta

# Low-RAM workstation build (4 GiB RAM / HDD safe):
cargo build --release --features audio \\
  --config 'profile.release.lto=false' \\
  --config 'profile.release.codegen-units=16' \\
  -j 1 --bin zerta

./scripts/install-local-desktop.sh`,
      primaryUrl: REPO_URL,
      primaryLabel: lang === 'id' ? 'Buka Repositori GitHub' : 'Open GitHub Repository',
      size: 'Rust 1.95+',
    },
  }

  const current = snippets[tab]
  const verifyCmd = `curl -fLO ${release.checksumsUrl}\nsha256sum --ignore-missing -c SHA256SUMS.txt`

  return (
    <section id="download" className="relative z-10 pt-14 pb-20 sm:pt-18 sm:pb-24">
      <div className="mx-auto max-w-7xl px-5 sm:px-8 lg:px-12">
        <RevealInView>
          <div className="flex flex-col justify-between gap-6 lg:flex-row lg:items-end">
            <SectionHeader
              bus="05"
              eyebrow={lang === 'id' ? 'Unduh & Instalasi Linux' : 'Download & Linux Packaging'}
              title={
                lang === 'id'
                  ? 'Pasang ZERTA dalam hitungan detik. Terverifikasi SHA-256.'
                  : 'Install ZERTA in seconds. SHA-256 verified.'
              }
              subtitle={
                lang === 'id'
                  ? 'Tersedia paket .deb, portable .tar.gz tanpa sudo, AppImage universal, template Arch AUR, dan build source Rust 1.95+.'
                  : 'Available as .deb, rootless portable .tar.gz, universal AppImage, upstream Arch AUR PKGBUILDs, or Rust 1.95+ source builds.'
              }
            />

            <div className="flex flex-wrap items-center gap-2.5 self-start lg:self-end">
              <span
                className="inline-flex items-center gap-1.5 rounded-full border px-3 py-1.5 font-mono text-[11px]"
                style={{
                  backgroundColor: 'var(--accent-soft)',
                  borderColor: 'var(--accent-ring)',
                  color: 'var(--accent-bright)',
                }}
              >
                <HardDriveDownload className="h-3.5 w-3.5" />
                <span>
                  {release.tag} · {release.publishedAt} ·{' '}
                  {release.live ? 'GitHub API Live' : 'Release Manifest'}
                </span>
              </span>

              <a
                href={release.releaseUrl}
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center gap-1.5 rounded-lg border px-3.5 py-1.5 text-xs font-medium backdrop-blur-md transition-colors hover:bg-[var(--subtle)]"
                style={{
                  backgroundColor: 'var(--surface-glass)',
                  borderColor: 'var(--border-strong)',
                  color: 'var(--ink)',
                }}
              >
                <Package className="h-3.5 w-3.5" style={{ color: 'var(--accent)' }} />
                <span>Releases</span>
                <ArrowUpRight className="h-3.5 w-3.5" />
              </a>
            </div>
          </div>
        </RevealInView>

        {/* Interactive Format Hub */}
        <RevealInView className="mt-9">
          <div className="ic-card overflow-hidden rounded-2xl">
            <div className="ic-pin-border-top w-full" />
            <div className="p-6 sm:p-8">
              <div
                className="flex flex-wrap gap-2 border-b pb-5"
                style={{ borderColor: 'var(--border)' }}
                role="tablist"
              >
                {tabs.map((item) => {
                  const active = tab === item.id
                  return (
                    <button
                      key={item.id}
                      type="button"
                      role="tab"
                      aria-selected={active}
                      onClick={() => setTab(item.id)}
                      className="inline-flex items-center gap-2 rounded-lg border px-3.5 py-2 text-xs font-medium transition-colors cursor-pointer sm:text-sm"
                      style={{
                        backgroundColor: active ? 'var(--accent-soft)' : 'var(--code-bg)',
                        borderColor: active ? 'var(--accent-ring)' : 'var(--border)',
                        color: active ? 'var(--ink)' : 'var(--ink-2)',
                      }}
                    >
                      <span>{item.label}</span>
                      <span
                        className="hidden rounded px-1.5 py-0.5 font-mono text-[10px] sm:inline"
                        style={{
                          backgroundColor: active ? 'rgba(0,0,0,0.28)' : 'transparent',
                          color: active ? 'var(--accent-bright)' : 'var(--muted)',
                        }}
                      >
                        {item.badge}
                      </span>
                    </button>
                  )
                })}
              </div>

              <div className="mt-6 grid min-w-0 gap-6 lg:grid-cols-[minmax(0,1.05fr)_minmax(0,1.45fr)]">
                <div className="flex min-w-0 flex-col justify-between gap-5">
                  <div>
                    <h3 className="font-display text-xl font-medium" style={{ color: 'var(--ink)' }}>
                      {current.title}
                    </h3>
                    <p className="mt-2.5 text-sm leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                      {current.note}
                    </p>
                  </div>

                  <div className="flex flex-wrap items-center gap-3">
                    <a
                      href={current.primaryUrl}
                      target="_blank"
                      rel="noreferrer"
                      className="inline-flex items-center gap-2 rounded-lg px-5 py-3 text-sm font-semibold transition-opacity hover:opacity-90"
                      style={{ backgroundColor: 'var(--btn-bg)', color: 'var(--btn-fg)' }}
                    >
                      <Download className="h-4 w-4" />
                      <span>{current.primaryLabel}</span>
                    </a>
                    <span
                      className="rounded-lg border px-3 py-2 font-mono text-xs"
                      style={{
                        backgroundColor: 'var(--code-bg)',
                        borderColor: 'var(--border)',
                        color: 'var(--accent-bright)',
                      }}
                    >
                      {current.size}
                    </span>
                  </div>
                </div>

                {/* Copyable Terminal Block */}
                <div
                  className="min-w-0 overflow-hidden rounded-xl border"
                  style={{ backgroundColor: 'var(--code-bg)', borderColor: 'var(--border)' }}
                >
                  <div
                    className="flex items-center justify-between border-b px-4 py-2.5"
                    style={{ borderColor: 'var(--border)' }}
                  >
                    <div className="flex items-center gap-2 font-mono text-[11px]" style={{ color: 'var(--muted)' }}>
                      <Terminal className="h-3.5 w-3.5" style={{ color: 'var(--accent)' }} />
                      <span>bash</span>
                    </div>
                    <button
                      type="button"
                      onClick={() => copyText('snippet', current.code)}
                      className="inline-flex items-center gap-1.5 rounded-md border px-2.5 py-1 font-mono text-[11px] transition-colors hover:bg-[var(--subtle)] cursor-pointer"
                      style={{ borderColor: 'var(--border)', color: 'var(--ink-2)' }}
                    >
                      {copiedId === 'snippet' ? (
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
                  <pre className="overflow-x-auto p-4 font-mono text-xs leading-relaxed" style={{ color: 'var(--ink)' }}>
                    <code>{current.code}</code>
                  </pre>
                </div>
              </div>
            </div>
          </div>
        </RevealInView>

        {/* Honest SHA-256 Verification + Expandable CLI Flags */}
        <div className="mt-5 grid min-w-0 gap-5 lg:grid-cols-2">
          <RevealInView className="min-w-0">
            <div className="ic-card h-full min-w-0 overflow-hidden rounded-2xl p-6">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <ShieldCheck className="h-4 w-4" style={{ color: 'var(--ok)' }} />
                  <h3 className="font-display text-base font-medium" style={{ color: 'var(--ink)' }}>
                    {lang === 'id' ? 'Verifikasi Integritas SHA-256' : 'SHA-256 Release Verification'}
                  </h3>
                </div>
                <div className="flex items-center gap-2">
                  <a
                    href={release.checksumsUrl}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-1 rounded-md border px-2.5 py-1 font-mono text-[11px] transition-colors hover:bg-[var(--subtle)]"
                    style={{ borderColor: 'var(--border)', color: 'var(--accent-bright)' }}
                  >
                    <FileArchive className="h-3 w-3" />
                    <span>SHA256SUMS.txt</span>
                    <ArrowUpRight className="h-3 w-3" />
                  </a>
                  <button
                    type="button"
                    onClick={() => copyText('verify', verifyCmd)}
                    className="inline-flex items-center gap-1 rounded-md border px-2.5 py-1 font-mono text-[11px] transition-colors hover:bg-[var(--subtle)] cursor-pointer"
                    style={{ borderColor: 'var(--border)', color: 'var(--ink-2)' }}
                  >
                    {copiedId === 'verify' ? (
                      <Check className="h-3 w-3" style={{ color: 'var(--ok)' }} />
                    ) : (
                      <Copy className="h-3 w-3" />
                    )}
                    <span>{copiedId === 'verify' ? (lang === 'id' ? 'Tersalin' : 'Copied') : 'Copy'}</span>
                  </button>
                </div>
              </div>
              <pre
                className="mt-3.5 overflow-x-auto rounded-lg border p-3.5 font-mono text-[11px] leading-relaxed"
                style={{ backgroundColor: 'var(--code-bg)', borderColor: 'var(--border)', color: 'var(--ink-2)' }}
              >
                <code>{verifyCmd}</code>
              </pre>
            </div>
          </RevealInView>

          <RevealInView delay={0.05} className="min-w-0">
            <div className="ic-card h-full min-w-0 overflow-hidden rounded-2xl p-6">
              <div className="flex items-center justify-between gap-2">
                <h3 className="font-display text-base font-medium" style={{ color: 'var(--ink)' }}>
                  {lang === 'id' ? 'Referensi Flag CLI (zerta --help)' : 'CLI Flags Reference (zerta --help)'}
                </h3>
                <button
                  type="button"
                  onClick={() => setShowCliFlags((v) => !v)}
                  className="inline-flex items-center gap-1 rounded-md border px-2.5 py-1 font-mono text-[11px] transition-colors hover:bg-[var(--subtle)] cursor-pointer"
                  style={{ borderColor: 'var(--border)', color: 'var(--accent)' }}
                >
                  <span>
                    {showCliFlags
                      ? lang === 'id'
                        ? 'Ringkas'
                        : 'Compact'
                      : lang === 'id'
                        ? `Semua (${CLI_FLAGS.length})`
                        : `All (${CLI_FLAGS.length})`}
                  </span>
                  {showCliFlags ? <ChevronUp className="h-3.5 w-3.5" /> : <ChevronDown className="h-3.5 w-3.5" />}
                </button>
              </div>

              <div className="mt-3.5 space-y-2">
                {(showCliFlags ? CLI_FLAGS : CLI_FLAGS.slice(0, 4)).map((f) => (
                  <div
                    key={f.flag}
                    className="flex flex-col gap-0.5 rounded-lg border px-3 py-2 sm:flex-row sm:items-baseline sm:justify-between sm:gap-4"
                    style={{ backgroundColor: 'var(--code-bg)', borderColor: 'var(--border)' }}
                  >
                    <code className="shrink-0 font-mono text-[11px]" style={{ color: 'var(--accent-bright)' }}>
                      {f.flag}
                    </code>
                    <span className="text-[11.5px] sm:text-right" style={{ color: 'var(--ink-2)' }}>
                      <InlineCodeText text={pick(f.desc, lang)} />
                    </span>
                  </div>
                ))}
              </div>
            </div>
          </RevealInView>
        </div>
      </div>
    </section>
  )
}
