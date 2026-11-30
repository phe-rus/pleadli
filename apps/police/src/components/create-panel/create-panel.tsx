import * as m from '@/paraglide/messages'
import { Cancel01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Button } from '@pleadli/ui/button'
import { Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerTitle, DrawerTrigger } from '@pleadli/ui/components/drawer'
import { FC, PropsWithChildren, ReactElement, useState } from 'react'

type createPanelProps = PropsWithChildren<{
  /** Omit when the panel is opened purely programmatically (e.g. a table
   * row click) via the controlled `open`/`onOpenChange` props. */
  trigger?: ReactElement
  headings: {
    title: string
    description: string
  }
  open?: boolean
  onOpenChange?: (open: boolean) => void
  /** Set only for forms with real work to lose (a statement, a case
   * narrative, a diary entry): when true, closing with Escape or the Close
   * button asks first, inside the app, instead of silently discarding
   * unsaved input. A programmatic close after a successful save (calling the
   * parent's own `open` setter directly) never goes through this guard, so a
   * save is never blocked by it. */
  isDirty?: boolean
}>

/**
 * The right-hand panel a form opens in. A click outside it does not close it
 * (an accidental click must not lose what was typed); it closes with Escape or
 * its Close button.
 */
export const Createpanel: FC<createPanelProps> = ({ trigger, headings, open, onOpenChange, isDirty = false, children }) => {
  const [confirming, setConfirming] = useState(false)

  const handleOpenChange = (nextOpen: boolean) => {
    if (!nextOpen && isDirty) {
      setConfirming(true)
      return
    }
    onOpenChange?.(nextOpen)
  }

  return (
    <Drawer open={open} onOpenChange={handleOpenChange} swipeDirection="right" disablePointerDismissal>
        {trigger && <DrawerTrigger render={trigger} />}
        <DrawerContent className="rounded-l-none! rounded-r-[var(--shell-radius)]! border-y-0 border-r-0 border-border/35 bg-card! [--drawer-inset:0px] data-[swipe-axis=x]:[--drawer-content-width:var(--panel-width)] data-[swipe-axis=x]:sm:[--drawer-content-width:var(--panel-width)]">
          <div className="panel-header gap-3">
            <div className="flex min-w-0 flex-1 flex-col gap-0.5">
              <DrawerTitle>{headings.title}</DrawerTitle>
              <DrawerDescription>{headings.description}</DrawerDescription>
            </div>
            <DrawerClose render={<Button variant="ghost" size="icon-sm" className="shrink-0" aria-label={m['common.close']()} />}>
              <HugeiconsIcon icon={Cancel01Icon} strokeWidth={2} />
            </DrawerClose>
          </div>
          {children}
          {confirming && (
            // Inside the panel, not a second modal: two modals stacked fight over focus and can hang the window.
            <div role="alertdialog" aria-label={m['common.unsaved_title']()} className="absolute inset-x-0 bottom-0 z-20 flex flex-col gap-3 rounded-t-xl border-t bg-card p-4 shadow-lg">
              <div className="flex flex-col gap-0.5">
                <p className="text-sm font-medium">{m['common.unsaved_title']()}</p>
                <p className="text-xs text-muted-foreground">{m['common.unsaved_discard']()}</p>
              </div>
              <div className="flex justify-end gap-2">
                <Button variant="secondary" autoFocus onClick={() => setConfirming(false)}>
                  {m['common.keep_editing']()}
                </Button>
                <Button
                  variant="destructive"
                  onClick={() => {
                    setConfirming(false)
                    onOpenChange?.(false)
                  }}
                >
                  {m['common.discard']()}
                </Button>
              </div>
            </div>
          )}
        </DrawerContent>
      </Drawer>
  )
}
