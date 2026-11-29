import { test } from 'node:test'
import assert from 'node:assert/strict'
import { currentDownloadVersion, isCurrentDownload } from '../src/lib/current-downloads'
import type { ReleaseAvailability } from '../src/functions/releases.server'

const release = (version: string): ReleaseAvailability => ({ status: 'available', version, publishedAt: '2026-11-29T00:00:00Z', releaseUrl: 'https://example.test/release', installer: { url: 'https://example.test/installer.msi', sizeBytes: 1 } })

test('blocks known-bad and older releases even before correction assets are published', () => {
  assert.equal(currentDownloadVersion({ police: release('0.1.6'), lawyers: release('0.1.5') }), '0.1.7')
  assert.equal(isCurrentDownload(release('0.1.6')), false)
  assert.equal(isCurrentDownload(release('0.1.5')), false)
  assert.equal(isCurrentDownload({ status: 'unavailable' }), false)
  assert.equal(isCurrentDownload({ status: 'missing' }), false)
})

test('unlocks updated apps individually while others await publication', () => {
  const releases = { police: release('0.1.7'), dpp: release('0.1.6'), courts: { status: 'missing' as const } }
  const current = currentDownloadVersion(releases)
  assert.equal(current, '0.1.7')
  assert.equal(isCurrentDownload(releases.police, current), true)
  assert.equal(isCurrentDownload(releases.dpp, current), false)
  assert.equal(isCurrentDownload(releases.courts, current), false)
})

test('uses the newest published version and compares version numbers numerically', () => {
  const current = currentDownloadVersion({ police: release('0.1.10'), dpp: release('0.1.9') })
  assert.equal(current, '0.1.10')
  assert.equal(isCurrentDownload(release('0.1.9'), current), false)
  assert.equal(isCurrentDownload(release('0.1.10'), current), true)
  assert.equal(isCurrentDownload(release('0.2.0'), current), true)
})
