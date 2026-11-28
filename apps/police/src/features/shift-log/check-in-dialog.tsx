import * as m from '@/paraglide/messages'
import { Button } from '@pleadli/ui/button'
import { Createpanel } from '@/components/create-panel'
import { t } from '@pleadli/ui/goey-toaster'
import { Input } from '@pleadli/ui/input'
import { useState } from 'react'
import { useCheckInByBadge } from './queries'

export type CheckInDialogProps = {
  open: boolean
  onOpenChange: (open: boolean) => void
}

/** Booking on at the desk: whoever is at the desk types the arriving officer's badge number. */
export function CheckInDialog({ open, onOpenChange }: CheckInDialogProps) {
  const [badgeNumber, setBadgeNumber] = useState('')
  const checkIn = useCheckInByBadge()

  const handleSubmit = async (event: React.FormEvent) => {
    event.preventDefault()
    if (!badgeNumber.trim()) return
    try {
      const result = await checkIn.mutateAsync(badgeNumber.trim())
      t.success(m["shift_log.checked_in"]({ name: result.officerName }))
      setBadgeNumber('')
      onOpenChange(false)
    } catch {
      t.error(m["shift_log.check_in_failed"](), { description: m["shift_log.no_officer"]() })
    }
  }

  return (
    <Createpanel open={open} onOpenChange={onOpenChange} headings={{ title: m["shift_log.check_in"](), description: m["shift_log.check_in_desc"]() }}>
        <form onSubmit={handleSubmit} className="flex items-end gap-2">
          <div className="flex flex-1 flex-col gap-1.5">
            <label htmlFor="check-in-badge" className="text-xs text-muted-foreground">
              {m["common.badge_number"]()}
            </label>
            <Input
              id="check-in-badge"
              value={badgeNumber}
              onChange={(e) => setBadgeNumber(e.target.value)}
              autoFocus
            />
          </div>
          <Button type="submit" size="sm" disabled={!badgeNumber.trim() || checkIn.isPending}>
            {m["shift_log.check_in"]()}
          </Button>
        </form>

    </Createpanel>
  )
}
