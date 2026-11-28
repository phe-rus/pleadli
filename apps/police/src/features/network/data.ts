import { api } from '@/lib/api'
import { invoke, isTauri } from '@tauri-apps/api/core'
import {
  localNetworkInfoSchema,
  remoteAccessStatusSchema,
} from './schema'

export async function getRemoteAccessStatus() {
  if (isTauri()) {
    return remoteAccessStatusSchema.parse(await invoke('get_remote_access_status'))
  }
  const settings = await api('/remote-access/settings')
  return remoteAccessStatusSchema.parse({ enabled: settings.enabled })
}

/**
 * Starting/stopping the local server needs a real OS process, so it is
 * only possible from the desktop app itself.
 * The browser dev fallback can only flip the underlying flag, with no
 * server actually starting, which is an honest reflection of
 * what a plain browser session can do.
 */
export async function setRemoteAccessEnabled(enabled: boolean) {
  if (isTauri()) {
    return remoteAccessStatusSchema.parse(await invoke('set_remote_access_enabled', { enabled }))
  }
  const settings = await api('/remote-access/settings', { method: 'PUT', body: JSON.stringify({ enabled }) })
  return remoteAccessStatusSchema.parse({ enabled: settings.enabled })
}

export async function getLocalNetworkInfo() {
  const info = isTauri() ? await invoke('get_local_network_info') : await api('/local-network')
  return localNetworkInfoSchema.parse(info)
}

export async function getLocalPairingQr() {
  if (!isTauri()) return null
  const svg = await invoke('get_local_pairing_qr')
  return typeof svg === 'string' ? svg : null
}

