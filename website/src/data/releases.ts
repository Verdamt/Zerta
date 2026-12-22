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
  deb: 'a1121200639fded4378e9268dd1eb4a182635780a2815a9875eef415f9825930',
  tarball: 'd2b36ab9e175b35ad96ecfcebd10191932ffe9a583a23f9b9ff453c156b96bfa',
}

export const FALLBACK_RELEASE: ReleaseInfo = {
  tag: 'v0.1.0',
  title: 'ZERTA v0.1.0',
  releaseUrl: 'https://github.com/Verdamt/Zerta/releases/tag/v0.1.0',
  publishedAt: '2026-12-22',
  deb: {
    name: 'zerta_0.1.0_amd64.deb',
    sizeBytes: 15_702_832,
    downloadUrl: 'https://github.com/Verdamt/Zerta/releases/download/v0.1.0/zerta_0.1.0_amd64.deb',
    downloads: 0,
  },
  tarball: {
    name: 'zerta-0.1.0-linux-x86_64.tar.gz',
    sizeBytes: 19_400_000,
    downloadUrl: 'https://github.com/Verdamt/Zerta/releases/download/v0.1.0/zerta-0.1.0-linux-x86_64.tar.gz',
    downloads: 0,
  },
  checksumsUrl: 'https://github.com/Verdamt/Zerta/releases/download/v0.1.0/SHA256SUMS.txt',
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
