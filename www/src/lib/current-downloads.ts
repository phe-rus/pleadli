import type { ReleaseAvailability } from '@/functions/releases.server'

// 0.1.6 has a known production startup issue. Never offer it as a fallback.
export const MINIMUM_DESKTOP_RELEASE = '0.1.7'

function compareVersions(left: string, right: string) {
  const a = left.split('.').map(BigInt)
  const b = right.split('.').map(BigInt)
  for (let index = 0; index < 3; index++) {
    if (a[index] !== b[index]) return a[index]! > b[index]! ? 1 : -1
  }
  return 0
}

export function currentDownloadVersion(releases: Record<string, ReleaseAvailability>) {
  return Object.values(releases).reduce((latest, release) =>
    release.status === 'available' && compareVersions(release.version, latest) > 0
      ? release.version : latest, MINIMUM_DESKTOP_RELEASE)
}

export function isCurrentDownload(release: ReleaseAvailability, version = MINIMUM_DESKTOP_RELEASE) {
  return release.status === 'available' && compareVersions(release.version, version) >= 0
}
