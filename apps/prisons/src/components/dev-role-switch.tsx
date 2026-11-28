import { HugeiconsIcon } from '@hugeicons/react'
import { CodeIcon } from '@hugeicons/core-free-icons'
import { Button } from '@pleadli/ui/button'
import { useState } from 'react'
import { useHqConfig, useSetDevRole } from '@/features/session'
import { m } from '@/paraglide/messages'

/** Dev builds only (`import.meta.env.DEV`, on top of the underlying Tauri
 * command's own `#[cfg(debug_assertions)]` gate, so a release build never
 * ships this UI to hide). Lets one installation be tested as both a Facility
 * and Head Office without a second real activation code.
 *
 * It lives in Settings only and asks before it flips: it used to sit in the
 * toolbar as a bare switch and was toggled by accident, which changes what the
 * whole application shows and does. */
export function DevRoleSwitch() {
  const { data: hqConfig } = useHqConfig()
  const setDevRole = useSetDevRole()
  const [asking, setAsking] = useState(false)
  const isHeadOffice = hqConfig?.isHeadOffice ?? false
  const target = !isHeadOffice

  return (
    <div className="flex items-center justify-between gap-4 rounded-lg border border-dashed border-border bg-card p-4">
      <div className="flex min-w-0 items-center gap-3">
        <div className="flex size-8 shrink-0 items-center justify-center rounded-md bg-muted text-muted-foreground">
          <HugeiconsIcon icon={CodeIcon} size={16} />
        </div>
        <div className="flex min-w-0 flex-col">
          <h4>{m.ui_dev_role_switch()}</h4>
          <p>{asking ? m.ui_dev_role_confirm({ to: target ? m.ui_head_office() : m.ui_facility() }) : m.ui_dev_builds_only_flips_this_installation()}</p>
        </div>
      </div>
      {asking ? (
        <div className="flex shrink-0 items-center gap-2">
          <Button variant="outline" size="sm" onClick={() => setAsking(false)}>{m.ui_cancel()}</Button>
          <Button
            size="sm"
            disabled={setDevRole.isPending}
            onClick={() => setDevRole.mutate(target, { onSettled: () => setAsking(false) })}
          >
            {m.ui_dev_role_switch_to({ to: target ? m.ui_head_office() : m.ui_facility() })}
          </Button>
        </div>
      ) : (
        <div className="flex shrink-0 items-center gap-2">
          <span className="text-sm text-muted-foreground">{isHeadOffice ? m.ui_head_office() : m.ui_facility()}</span>
          <Button variant="outline" size="sm" onClick={() => setAsking(true)}>{m.ui_dev_role_change()}</Button>
        </div>
      )}
    </div>
  )
}
