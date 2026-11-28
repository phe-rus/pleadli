import { useInstallation, useMe } from '@/features/session'
import { WorkspaceShell as Shell } from '@pleadli/shell'
import type { FC, PropsWithChildren } from 'react'
import { shellConfig } from './config'

/** The Police workspace. What is open is remembered on this machine, for this
 * installation and for this officer: a command never reopens a station's tabs, and
 * the officer who signs in next never inherits the tabs the last one left open. */
export const WorkspaceShell: FC<PropsWithChildren> = ({ children }) => {
  const { data: installation } = useInstallation()
  const { data: me } = useMe()
  return (
    <Shell config={shellConfig} storageKey={`pleadli:police:workspace:v2:${installation?.mode ?? ''}:${installation?.name ?? ''}:${me?.officerId ?? ''}`}>
      {children}
    </Shell>
  )
}
