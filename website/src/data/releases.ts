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
export const AUR_DOCS_URL = 'https://github.com/Verdamt/Zerta/tree/main/packaging/aur'

export const STATIC_RELEASE: ReleaseInfo = {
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
