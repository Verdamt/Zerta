export interface ReleaseAssetInfo {
  name: string
  sizeBytes?: number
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

export const WORKSPACE_VERSION = '0.1.11'
export const REPO_URL = 'https://github.com/Verdamt/Zerta'
export const PORTAL_URL = 'https://verdamt.github.io/'
export const RELEASES_URL = 'https://github.com/Verdamt/Zerta/releases/latest'
export const RELEASES_API = 'https://api.github.com/repos/Verdamt/Zerta/releases/latest'
export const AUR_DOCS_URL = 'https://github.com/Verdamt/Zerta/tree/main/packaging/aur'

export const FALLBACK_RELEASE: ReleaseInfo = {
  tag: `v${WORKSPACE_VERSION}`,
  title: `ZERTA v${WORKSPACE_VERSION}`,
  releaseUrl: RELEASES_URL,
  publishedAt: '2026-12-25',
  deb: {
    name: `zerta_${WORKSPACE_VERSION}_amd64.deb`,
    downloadUrl: `${REPO_URL}/releases/download/v${WORKSPACE_VERSION}/zerta_${WORKSPACE_VERSION}_amd64.deb`,
    downloads: 0,
  },
  tarball: {
    name: `zerta-${WORKSPACE_VERSION}-linux-x86_64.tar.gz`,
    downloadUrl: `${REPO_URL}/releases/download/v${WORKSPACE_VERSION}/zerta-${WORKSPACE_VERSION}-linux-x86_64.tar.gz`,
    downloads: 0,
  },
  appimage: {
    name: `zerta-${WORKSPACE_VERSION}-x86_64.AppImage`,
    downloadUrl: `${REPO_URL}/releases/download/v${WORKSPACE_VERSION}/zerta-${WORKSPACE_VERSION}-x86_64.AppImage`,
    downloads: 0,
  },
  checksumsUrl: `${REPO_URL}/releases/download/v${WORKSPACE_VERSION}/SHA256SUMS.txt`,
  live: false,
}

export function formatMiB(bytes?: number): string {
  if (!bytes || bytes <= 0) return '~15–19 MB'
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
