"use client"

import * as React from "react"
import { Dialog as DialogPrimitive } from "@base-ui/react/dialog"

import { Cancel01Icon } from "@hugeicons/core-free-icons"
import { HugeiconsIcon } from "@hugeicons/react"

import { Button } from "@pleadli/ui/button"
import { cn } from "@pleadli/ui/lib/utils"

/** Where the sidebar ends, in pixels from the window's left edge (0 when there is none or it is
 * folded away). A sheet starts there, so the sidebar stays whole and clickable beside it. */
function useContentEdge() {
  const [edge, setEdge] = React.useState(0)
  React.useEffect(() => {
    const sidebar = document.querySelector<HTMLElement>(".shell-sidebar")
    if (!sidebar) return
    const read = () => setEdge(Math.round(sidebar.getBoundingClientRect().right))
    read()
    const observer = new ResizeObserver(read)
    observer.observe(sidebar)
    window.addEventListener("resize", read)
    return () => {
      observer.disconnect()
      window.removeEventListener("resize", read)
    }
  }, [])
  return edge
}

type ContentSheetProps = {
  open: boolean
  onOpenChange: (open: boolean) => void
  className?: string
  children: React.ReactNode
  /** A Close button in the corner. Turn off when the content carries its own header with one. */
  showCloseButton?: boolean
} & Omit<DialogPrimitive.Popup.Props, "className" | "children">

/**
 * A large panel anchored to the right edge of the window, 80% of its width by default and never wider than the space beside the sidebar. Unlike a dialog it is not
 * dismissed by a click outside it (an accidental click must not close a paper someone is reading or
 * writing); it closes with Escape or the panel's own Close button.
 */
function ContentSheet({ open, onOpenChange, className, children, showCloseButton = true, ...props }: ContentSheetProps) {
  const edge = useContentEdge()
  return (
    <DialogPrimitive.Root open={open} onOpenChange={onOpenChange} disablePointerDismissal>
      <DialogPrimitive.Portal>
        <DialogPrimitive.Backdrop
          data-slot="content-sheet-overlay"
          style={{ left: edge }}
          className="fixed inset-y-0 right-0 z-50 bg-black/30 duration-150 data-open:animate-in data-open:fade-in-0 data-closed:animate-out data-closed:fade-out-0 print:hidden"
        />
        <DialogPrimitive.Popup
          data-slot="content-sheet"
          style={{ maxWidth: `calc(100vw - ${edge}px)` }}
          className={cn(
            "fixed inset-y-0 right-0 left-auto z-50 flex w-[80vw] flex-col overflow-hidden border-l border-border bg-popover text-xs/relaxed text-popover-foreground shadow-xl outline-none duration-200 data-open:animate-in data-open:slide-in-from-right-8 data-open:fade-in-0 data-closed:animate-out data-closed:slide-out-to-right-8 data-closed:fade-out-0",
            className
          )}
          {...props}
        >
          {children}
          {showCloseButton && (
            <DialogPrimitive.Close render={<Button variant="ghost" size="icon-sm" className="absolute top-3 right-3" />}>
              <HugeiconsIcon icon={Cancel01Icon} strokeWidth={2} />
              <span className="sr-only">Close</span>
            </DialogPrimitive.Close>
          )}
        </DialogPrimitive.Popup>
      </DialogPrimitive.Portal>
    </DialogPrimitive.Root>
  )
}

const ContentSheetTitle = DialogPrimitive.Title

export { ContentSheet, ContentSheetTitle, useContentEdge }
