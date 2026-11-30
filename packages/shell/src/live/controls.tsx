import { WindowControls } from '@pleadli/ui/window-controls'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { useEffect, useState, useSyncExternalStore } from 'react'
import { useLabels } from './context'

export type ControlsLabels = { group: string; close: string; minimize: string; maximize: string }

// One native maximization observer for the frame, controls and resize handles.
// Coalesce resize events instead of making an IPC request for every event.
let maximizedSnapshot = false
let stopWatching: (() => void) | undefined
const frameListeners = new Set<() => void>()

function watchMaximized() {
  if (typeof window === 'undefined' || !isTauri()) return () => {}
  const frame = getCurrentWindow()
  let disposed = false
  let revision = 0
  let timer: ReturnType<typeof setTimeout> | undefined
  let unlisten: (() => void) | undefined
  const refresh = async () => {
    const request = ++revision
    try {
      const next = await frame.isMaximized()
      if (disposed || request !== revision || next === maximizedSnapshot) return
      maximizedSnapshot = next
      frameListeners.forEach((notify) => notify())
    } catch {
      // Keep the last known state during native window teardown.
    }
  }
  const schedule = () => {
    ++revision
    if (timer !== undefined) clearTimeout(timer)
    timer = setTimeout(() => void refresh(), 80)
  }
  void frame.onResized(schedule).then((stop) => {
    if (disposed) stop()
    else { unlisten = stop; void refresh() }
  }).catch(() => {})
  void refresh()
  return () => {
    disposed = true
    if (timer !== undefined) clearTimeout(timer)
    unlisten?.()
  }
}

function subscribeMaximized(notify: () => void) {
  frameListeners.add(notify)
  if (frameListeners.size === 1) stopWatching = watchMaximized()
  return () => {
    frameListeners.delete(notify)
    if (frameListeners.size === 0) {
      stopWatching?.()
      stopWatching = undefined
      maximizedSnapshot = false
    }
  }
}

const getMaximized = () => maximizedSnapshot
const getServerMaximized = () => false
export function useWindowMaximized() {
  return useSyncExternalStore(subscribeMaximized, getMaximized, getServerMaximized)
}

/** The window buttons. Tauri's window-state plugin owns size, position and
 * maximize restoration; these only observe window state and send native
 * actions. Usable outside the shell too (a sign in screen), with its own labels. */
export const DesktopControls = ({ labels, className }: { labels: ControlsLabels; className?: string }) => {
  const desktop = typeof window !== 'undefined' && isTauri()
  const [focused, setFocused] = useState(true)
  const maximized = useWindowMaximized()

  useEffect(() => {
    if (!desktop) return
    const frame = getCurrentWindow()
    let disposed = false
    const stops: (() => void)[] = []
    const keep = (stop: () => void) => (disposed ? stop() : stops.push(stop))
    void frame.isFocused().then((value) => { if (!disposed) setFocused(value) }).catch(() => {})
    void frame.onFocusChanged(({ payload }) => { if (!disposed) setFocused(payload) }).then(keep).catch(() => {})
    return () => {
      disposed = true
      stops.forEach((stop) => stop())
    }
  }, [desktop])

  if (!desktop) return null
  const frame = getCurrentWindow()
  return (
    <WindowControls
      className={className}
      focused={focused}
      maximized={maximized}
      labels={labels}
      onClose={() => void frame.close()}
      onMinimize={() => void frame.minimize()}
      onToggleMaximize={() => void frame.toggleMaximize()}
    />
  )
}

/** The same buttons inside the shell, labelled from the app's `labels()`. */
export const Controls = ({ className }: { className?: string }) => <DesktopControls labels={useLabels().controls} className={className} />
