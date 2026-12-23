export interface ReleaseAssetInfo {
  name: string
  sizeBytes: number
  downloadUrl: string
  downloads: number
}

export interface ReleaseInfo {
  tag: string
  title: string
  releaseUrl: string
  publishedAt: string
  deb: ReleaseAssetInfo
  tarball: ReleaseAssetInfo
  appimage?: ReleaseAssetInfo
  checksumsUrl: string
  live: boolean
}

export const REPO_URL = 'https://github.com/Verdamt/Zerta'
export const PORTAL_URL = 'https://verdamt.github.io/'
export const RELEASES_API = 'https://api.github.com/repos/Verdamt/Zerta/releases/latest'

export const FALLBACK_SHA256 = {
  deb: 'ddd3ccf64728ecd32b4196427b3302ffe8611c149c314bdb472d60b3a558f27e',
  tarball: 'f17f75a7a3f4e2de0e7d718fd044b8da89ea2f910d7bc81454e6e26fd215bbe0',
  appimage: 'b816501de99af3fcce5f94f755cb9e3fe7a9ae62f9f2e2a02b5ff15039cb0546',
}

export const FALLBACK_RELEASE: ReleaseInfo = {
  tag: 'v0.1.1',
  title: 'ZERTA v0.1.1',
  releaseUrl: 'https://github.com/Verdamt/Zerta/releases/tag/v0.1.1',
  publishedAt: '2026-12-23',
  deb: {
    name: 'zerta_0.1.1_amd64.deb',
    sizeBytes: 15_628_072,
    downloadUrl: 'https://github.com/Verdamt/Zerta/releases/download/v0.1.1/zerta_0.1.1_amd64.deb',
    downloads: 0,
  },
  tarball: {
    name: 'zerta-0.1.1-linux-x86_64.tar.gz',
    sizeBytes: 19_176_021,
    downloadUrl: 'https://github.com/Verdamt/Zerta/releases/download/v0.1.1/zerta-0.1.1-linux-x86_64.tar.gz',
    downloads: 0,
  },
  appimage: {
    name: 'zerta-0.1.1-x86_64.AppImage',
    sizeBytes: 18_790_904,
    downloadUrl: 'https://github.com/Verdamt/Zerta/releases/download/v0.1.1/zerta-0.1.1-x86_64.AppImage',
    downloads: 0,
  },
  checksumsUrl: 'https://github.com/Verdamt/Zerta/releases/download/v0.1.1/SHA256SUMS.txt',
  live: false,
}

export function formatMiB(bytes: number): string {
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}

interface GhAsset {
  name: string
  size: number
  browser_download_url: string
  download_count: number
}

interface GhRelease {
  tag_name: string
  name: string
  html_url: string
  published_at: string
  assets?: GhAsset[]
}

export async function fetchLatestRelease(signal?: AbortSignal): Promise<ReleaseInfo> {
  try {
    const res = await fetch(RELEASES_API, {
      headers: { Accept: 'application/vnd.github+json' },
      signal,
    })
    if (!res.ok) return FALLBACK_RELEASE
    const data = (await res.json()) as GhRelease
    const assets = data.assets ?? []
    const toInfo = (a?: GhAsset, fb?: ReleaseAssetInfo): ReleaseAssetInfo | undefined =>
      a
        ? {
            name: a.name,
            sizeBytes: a.size,
            downloadUrl: a.browser_download_url,
            downloads: a.download_count,
          }
        : fb

    const deb = toInfo(
      assets.find((a) => a.name.endsWith('.deb')),
      FALLBACK_RELEASE.deb,
    )!
    const tarball = toInfo(
      assets.find((a) => a.name.endsWith('.tar.gz')),
      FALLBACK_RELEASE.tarball,
    )!
    const appimage = toInfo(assets.find((a) => a.name.endsWith('.AppImage')))
    const checksums = assets.find((a) => a.name.includes('SHA256'))

    return {
      tag: data.tag_name || FALLBACK_RELEASE.tag,
      title: data.name || data.tag_name || FALLBACK_RELEASE.title,
      releaseUrl: data.html_url || FALLBACK_RELEASE.releaseUrl,
      publishedAt: (data.published_at || FALLBACK_RELEASE.publishedAt).slice(0, 10),
      deb,
      tarball,
      appimage,
      checksumsUrl: checksums?.browser_download_url ?? FALLBACK_RELEASE.checksumsUrl,
      live: true,
    }
  } catch {
    return FALLBACK_RELEASE
  }
}
