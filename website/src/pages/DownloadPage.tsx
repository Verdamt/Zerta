import { useEffect, useState } from 'react'
import {
  ArrowUpRight,
  Check,
  Copy,
  Download,
  FileArchive,
  HardDriveDownload,
  Package,
  ShieldCheck,
  Terminal,
} from 'lucide-react'
import { RevealInView } from '../components/MotionPrimitives'
import { useApp } from '../context/AppContext'
import { CLI_FLAGS } from '../data/features'
import {
  FALLBACK_RELEASE,
  FALLBACK_SHA256,
  fetchLatestRelease,
  formatMiB,
  type ReleaseInfo,
  REPO_URL,
} from '../data/releases'
import { pick } from '../i18n/translations'

type InstallTab = 'deb' | 'tarball' | 'appimage' | 'source'

export function DownloadPage() {
  const { lang } = useApp()
  const [release, setRelease] = useState<ReleaseInfo>(FALLBACK_RELEASE)
  const [tab, setTab] = useState<InstallTab>('deb')
  const [copiedId, setCopiedId] = useState<string | null>(null)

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
    {
      id: 'deb',
      label: lang === 'id' ? 'Desktop GUI (.deb)' : 'Desktop GUI (.deb)',
      badge: 'Ubuntu / Mint / Debian',
    },
    {
      id: 'tarball',
      label: 'Portable (.tar.gz)',
      badge: lang === 'id' ? 'Tanpa sudo' : 'No sudo',
    },
    {
      id: 'appimage',
      label: 'AppImage / AppDir',
      badge: 'Universal Linux',
    },
    {
      id: 'source',
      label: 'Source (Cargo)',
      badge: 'Rust 1.95+',
    },
  ]

  const snippets: Record<InstallTab, { title: string; note: string; code: string; primaryUrl?: string; primaryLabel?: string; size?: string }> = {
    deb: {
      title: lang === 'id' ? 'Paket Debian / Ubuntu / Linux Mint (.deb)' : 'Debian / Ubuntu / Linux Mint Package (.deb)',
      note:
        lang === 'id'
          ? 'Paling direkomendasikan untuk desktop Linux. Langsung mendaftarkan binary /usr/bin/zerta, ikon 16–512px, menu aplikasi ZERTA, dan fitur audio SFX native (libasound2).'
          : 'Recommended for Linux desktop users. Installs /usr/bin/zerta, 16–512px Hicolor icons, ZERTA launcher entry, and native ALSA audio SFX.',
      code: `# 1. Download ${release.deb.name} (${formatMiB(release.deb.sizeBytes)})
curl -fLO ${release.deb.downloadUrl}

# 2. Install system-wide
sudo apt install ./${release.deb.name}

# 3. Launch (use --renderer opengl on older integrated GPUs)
zerta --renderer opengl --windowed`,
      primaryUrl: release.deb.downloadUrl,
      primaryLabel: `${lang === 'id' ? 'Unduh' : 'Download'} ${release.deb.name}`,
      size: formatMiB(release.deb.sizeBytes),
    },
    tarball: {
      title: lang === 'id' ? 'Arsip Portable Linux x86_64 (.tar.gz)' : 'Portable Linux x86_64 Archive (.tar.gz)',
      note:
        lang === 'id'
          ? 'Cocok untuk semua distro Linux x86_64 tanpa hak root/sudo. Menyertakan script ./install.sh dan ./uninstall.sh ke ~/.local.'
          : 'Works across Linux x86_64 distributions with zero sudo privileges. Includes clean ./install.sh and ./uninstall.sh scripts for ~/.local.',
      code: `curl -fLO ${release.tarball.downloadUrl}
tar -xzf ${release.tarball.name}
cd zerta-${release.tag.replace(/^v/, '')}-linux-x86_64
./install.sh

zerta --renderer opengl --windowed`,
      primaryUrl: release.tarball.downloadUrl,
      primaryLabel: `${lang === 'id' ? 'Unduh' : 'Download'} ${release.tarball.name}`,
      size: formatMiB(release.tarball.sizeBytes),
    },
    appimage: {
      title: 'AppImage / Portable AppDir',
      note: release.appimage
        ? lang === 'id'
          ? 'File .AppImage siap jalan langsung dari GitHub Releases.'
          : 'Self-contained .AppImage available directly from GitHub Releases.'
        : lang === 'id'
          ? 'Repository menyertakan packaging/build-appimage.sh dan workflow GitHub Actions otomatis (release.yml) yang membungkus ZERTA.AppDir dengan appimagetool.'
          : 'Repository includes packaging/build-appimage.sh and automated GitHub Actions (release.yml) to wrap ZERTA.AppDir with appimagetool.',
      code: release.appimage
        ? `curl -fLO ${release.appimage.downloadUrl}
chmod +x ${release.appimage.name}
./${release.appimage.name} --renderer opengl --windowed`
        : `git clone ${REPO_URL}.git && cd Zerta
cargo build --release --features audio --bin zerta
./packaging/build-appimage.sh target/release/zerta
# Run directly or wrap with appimagetool:
./dist/ZERTA.AppDir/AppRun --renderer opengl --windowed`,
      primaryUrl: release.appimage?.downloadUrl ?? release.releaseUrl,
      primaryLabel: release.appimage
        ? `${lang === 'id' ? 'Unduh' : 'Download'} ${release.appimage.name}`
        : lang === 'id'
          ? 'Lihat Halaman Releases'
          : 'View GitHub Releases',
      size: release.appimage ? formatMiB(release.appimage.sizeBytes) : 'AppDir script',
    },
    source: {
      title: lang === 'id' ? 'Build dari Source (Rust 1.95+)' : 'Build from Source (Rust 1.95+)',
      note:
        lang === 'id'
          ? 'Tambahkan --features audio (butuh libasound2-dev) untuk 13 suara SFX native. Tersedia juga konfigurasi hemat RAM untuk laptop 4 GiB.'
          : 'Enable --features audio (requires libasound2-dev) for all 13 embedded WAV SFX cues. Includes a low-RAM build invocation for 4 GiB machines.',
      code: `git clone ${REPO_URL}.git
cd Zerta

# Full optimized build with native ALSA audio SFX:
cargo build --release --features audio --bin zerta

# Low-RAM workstation build (4 GiB RAM / HDD safe):
cargo build --release --features audio \\
  --config 'profile.release.lto=false' \\
  --config 'profile.release.codegen-units=16' \\
  -j 1 --bin zerta

# Register local desktop launcher & icons (~/.local):
./scripts/install-local-desktop.sh`,
      primaryUrl: REPO_URL,
      primaryLabel: lang === 'id' ? 'Buka Repository GitHub' : 'Open GitHub Repository',
      size: 'Rust 1.95+',
    },
  }

  const current = snippets[tab]
  const shaBlock = `${FALLBACK_SHA256.deb}  zerta_0.1.2_amd64.deb\n${FALLBACK_SHA256.tarball}  zerta-0.1.2-linux-x86_64.tar.gz\n${FALLBACK_SHA256.appimage}  zerta-0.1.2-x86_64.AppImage`

  return (
    <div>
      {/* Hero & Release Hub */}
      <section className="border-b" style={{ borderColor: 'var(--border)' }}>
        <div className="mx-auto max-w-7xl px-6 py-16 sm:px-10 sm:py-20 lg:px-12">
          <div className="flex flex-col justify-between gap-6 lg:flex-row lg:items-end">
            <div className="max-w-3xl">
              <div className="flex flex-wrap items-center gap-2">
                <span
                  className="inline-flex items-center gap-1.5 rounded-full border px-3 py-1 font-mono text-[11px]"
                  style={{
                    backgroundColor: 'var(--accent-soft)',
                    borderColor: 'var(--accent-ring)',
                    color: 'var(--accent)',
                  }}
                >
                  <HardDriveDownload className="h-3.5 w-3.5" />
                  <span>
                    {release.tag} · {release.publishedAt} ·{' '}
                    {release.live ? 'GitHub Releases Live' : 'Verified Release Manifest'}
                  </span>
                </span>
              </div>

              <h1 className="mt-5 font-display text-3xl font-medium sm:text-5xl" style={{ color: 'var(--ink)' }}>
                {lang === 'id' ? 'Unduh & instal ZERTA untuk Linux.' : 'Download & install ZERTA for Linux.'}
              </h1>
              <p className="mt-4 text-base leading-relaxed sm:text-lg" style={{ color: 'var(--ink-2)' }}>
                {lang === 'id'
                  ? 'Pilih format paket desktop yang paling cocok. Semua paket rilis dikompilasi native dengan audio SFX dan diverifikasi checksum SHA-256.'
                  : 'Choose your preferred Linux desktop format. All official release packages ship native ALSA audio SFX and SHA-256 checksums.'}
              </p>
            </div>

            <a
              href={release.releaseUrl}
              target="_blank"
              rel="noreferrer"
              className="inline-flex shrink-0 items-center gap-1.5 self-start rounded-lg border px-4 py-2.5 text-xs font-medium transition-colors hover:bg-[var(--subtle)] lg:self-end"
              style={{
                backgroundColor: 'var(--surface)',
                borderColor: 'var(--border-strong)',
                color: 'var(--ink)',
              }}
            >
              <Package className="h-3.5 w-3.5" style={{ color: 'var(--accent)' }} />
              <span>GitHub Releases ({release.tag})</span>
              <ArrowUpRight className="h-3.5 w-3.5" />
            </a>
          </div>

          {/* Interactive Download Format Toggle */}
          <div className="zerta-card mt-10 rounded-2xl p-6 sm:p-8">
            <div className="flex flex-wrap gap-2 border-b pb-5" style={{ borderColor: 'var(--border)' }} role="tablist">
              {tabs.map((item) => {
                const active = tab === item.id
                return (
                  <button
                    key={item.id}
                    type="button"
                    role="tab"
                    aria-selected={active}
                    onClick={() => setTab(item.id)}
                    className="inline-flex items-center gap-2 rounded-lg border px-4 py-2.5 text-xs font-medium transition-colors cursor-pointer sm:text-sm"
                    style={{
                      backgroundColor: active ? 'var(--subtle)' : 'var(--code-bg)',
                      borderColor: active ? 'var(--accent-ring)' : 'var(--border)',
                      color: active ? 'var(--ink)' : 'var(--ink-2)',
                    }}
                  >
                    <span>{item.label}</span>
                    <span
                      className="hidden rounded px-1.5 py-0.5 font-mono text-[10px] sm:inline"
                      style={{
                        backgroundColor: active ? 'var(--accent-soft)' : 'transparent',
                        color: active ? 'var(--accent)' : 'var(--muted)',
                      }}
                    >
                      {item.badge}
                    </span>
                  </button>
                )
              })}
            </div>

            <div className="mt-6 grid gap-6 lg:grid-cols-[1.1fr_1.4fr]">
              <div className="flex flex-col justify-between gap-5">
                <div>
                  <h2 className="font-display text-xl font-medium" style={{ color: 'var(--ink)' }}>
                    {current.title}
                  </h2>
                  <p className="mt-2.5 text-sm leading-relaxed" style={{ color: 'var(--ink-2)' }}>
                    {current.note}
                  </p>
                </div>

                <div className="flex flex-wrap items-center gap-3">
                  {current.primaryUrl && (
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
                  )}
                  {current.size && (
                    <span
                      className="rounded-lg border px-3 py-2 font-mono text-xs"
                      style={{
                        backgroundColor: 'var(--code-bg)',
                        borderColor: 'var(--border)',
                        color: 'var(--accent)',
                      }}
                    >
                      {current.size}
                    </span>
                  )}
                </div>
              </div>

              {/* Copyable Terminal Block */}
              <div
                className="overflow-hidden rounded-xl border"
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

          {/* SHA-256 Verification Card */}
          <RevealInView className="mt-6">
            <div className="zerta-card rounded-2xl p-6">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex items-center gap-2">
                  <ShieldCheck className="h-4 w-4" style={{ color: 'var(--ok)' }} />
                  <h3 className="font-display text-base font-medium" style={{ color: 'var(--ink)' }}>
                    {lang === 'id' ? 'Verifikasi Integritas SHA-256' : 'SHA-256 Checksum Verification'}
                  </h3>
                </div>
                <div className="flex items-center gap-2">
                  <a
                    href={release.checksumsUrl}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-1.5 rounded-md border px-3 py-1 font-mono text-[11px] transition-colors hover:bg-[var(--subtle)]"
                    style={{ borderColor: 'var(--border)', color: 'var(--ink-2)' }}
                  >
                    <FileArchive className="h-3 w-3" />
                    <span>SHA256SUMS.txt</span>
                    <ArrowUpRight className="h-3 w-3" />
                  </a>
                  <button
                    type="button"
                    onClick={() => copyText('sha', shaBlock)}
                    className="inline-flex items-center gap-1.5 rounded-md border px-3 py-1 font-mono text-[11px] transition-colors hover:bg-[var(--subtle)] cursor-pointer"
                    style={{ borderColor: 'var(--border)', color: 'var(--ink-2)' }}
                  >
                    {copiedId === 'sha' ? (
                      <>
                        <Check className="h-3 w-3" style={{ color: 'var(--ok)' }} />
                        <span style={{ color: 'var(--ok)' }}>{lang === 'id' ? 'Tersalin' : 'Copied'}</span>
                      </>
                    ) : (
                      <>
                        <Copy className="h-3 w-3" />
                        <span>{lang === 'id' ? 'Salin SHA-256' : 'Copy SHA-256'}</span>
                      </>
                    )}
                  </button>
                </div>
              </div>
              <pre
                className="mt-3 overflow-x-auto rounded-lg border p-3.5 font-mono text-[11px] leading-relaxed"
                style={{
                  backgroundColor: 'var(--code-bg)',
                  borderColor: 'var(--border)',
                  color: 'var(--ink-2)',
                }}
              >
                <code>{shaBlock}</code>
              </pre>
            </div>
          </RevealInView>
        </div>
      </section>

      {/* CLI Flags Reference */}
      <section className="mx-auto max-w-7xl px-6 py-16 sm:px-10 lg:px-12">
        <RevealInView>
          <h2 className="font-display text-2xl font-medium sm:text-3xl" style={{ color: 'var(--ink)' }}>
            {lang === 'id' ? 'Referensi Flag CLI' : 'CLI Flags Reference'}
          </h2>
          <p className="mt-2 text-sm" style={{ color: 'var(--ink-2)' }}>
            {lang === 'id'
              ? 'Semua opsi baris perintah yang didukung oleh binary zerta.'
              : 'All command-line flags supported by the native zerta binary.'}
          </p>

          <div className="mt-6 overflow-x-auto rounded-xl border" style={{ borderColor: 'var(--border)' }}>
            <table className="w-full text-left text-sm">
              <thead style={{ backgroundColor: 'var(--surface)' }}>
                <tr className="border-b font-mono text-xs" style={{ borderColor: 'var(--border)', color: 'var(--muted)' }}>
                  <th className="px-4 py-3">Flag</th>
                  <th className="px-4 py-3">{lang === 'id' ? 'Deskripsi' : 'Description'}</th>
                </tr>
              </thead>
              <tbody className="divide-y" style={{ borderColor: 'var(--border)' }}>
                {CLI_FLAGS.map((f) => (
                  <tr key={f.flag} style={{ backgroundColor: 'var(--bg)' }}>
                    <td className="whitespace-nowrap px-4 py-3 font-mono text-xs" style={{ color: 'var(--accent)' }}>
                      {f.flag}
                    </td>
                    <td className="px-4 py-3 text-xs sm:text-sm" style={{ color: 'var(--ink-2)' }}>
                      {pick(f.desc, lang)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </RevealInView>
      </section>
    </div>
  )
}
