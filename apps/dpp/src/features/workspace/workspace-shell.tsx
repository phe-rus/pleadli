import { useSecurityStatus } from '@/features/security'
import { WorkspaceShell as Shell } from '@pleadli/shell'
import type { FC, PropsWithChildren } from 'react'
import { shellConfig } from './config'

/** The DPP workspace. What is open is remembered on this machine, for the person working: the next
 * person to sign in never inherits the tabs and place the last one left. */
export const WorkspaceShell: FC<PropsWithChildren> = ({ children }) => {
  const { data: status } = useSecurityStatus()
  return (
    <Shell config={shellConfig} storageKey={`pleadli:dpp:workspace:v2:${status?.actor?.id ?? ''}`}>
      {children}
    </Shell>
  )
}
