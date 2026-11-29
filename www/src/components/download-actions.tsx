import { Button } from '@pleadli/ui/button'
import { Download01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import type { ReleaseAvailability } from '@/functions/releases.server'
import { getLocale } from '@/paraglide/runtime'
import * as m from '@/paraglide/messages'
import { cn } from '@pleadli/ui/lib/utils'
import { isCurrentDownload, MINIMUM_DESKTOP_RELEASE } from '@/lib/current-downloads'

export function DownloadActions({ name, availability, align = 'center', requiredVersion = MINIMUM_DESKTOP_RELEASE }: { name: string; availability: ReleaseAvailability; align?: 'start' | 'center'; requiredVersion?: string }) {
  const start = align === 'start'
  if (availability.status === 'available' && !isCurrentDownload(availability, requiredVersion)) {
    return (
      <div className={cn('flex flex-col gap-2', start ? 'items-start' : 'items-center')}>
        <Button disabled className={cn(start && 'w-full')}>{m['downloads.awaiting_update']()}</Button>
        <p className="text-sm text-muted-foreground">{m['downloads.pending_version']({ version: requiredVersion })}</p>
      </div>
    )
  }
  if (availability.status !== 'available') {
    return (
      <div className={cn('flex flex-col gap-2', start ? 'items-start' : 'items-center')}>
        <Button disabled className={cn(start && 'w-full')}>{m['downloads.not_available']()}</Button>
        <p className="text-sm text-muted-foreground">
          {availability.status === 'missing' ? m['downloads.missing']() : m['downloads.lookup_failed']()}
        </p>
        {availability.status === 'unavailable' && (
          <a className="text-sm underline underline-offset-4" href="https://github.com/phe-rus/pleadli-releases/releases" target="_blank" rel="noreferrer">
            {m['downloads.view_releases']()}
          </a>
        )}
      </div>
    )
  }

  const locale = getLocale()
  const size = new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(availability.installer.sizeBytes / 1_000_000)
  const date = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeZone: 'UTC' }).format(new Date(availability.publishedAt))
  return (
    <div className={cn('flex flex-col gap-3', start ? 'items-start' : 'items-center')}>
      <Button size="lg" className={cn('rounded-full px-6', start && 'w-full')} nativeButton={false} render={<a href={availability.installer.url} />} aria-label={`${m['product.download_title']({ name })} · Windows`}>
        <HugeiconsIcon icon={Download01Icon} data-icon="inline-start" />
        {m['product.download_windows']()}
      </Button>
      <p className="text-xs text-muted-foreground">{m['downloads.metadata']({ version: availability.version, size, date })}</p>
      <div className={cn(
        'flex flex-wrap gap-x-3 gap-y-2 text-xs',
        'text-muted-foreground',
        !start && 'justify-center',
      )}>
        <a className="underline underline-offset-4" href={availability.releaseUrl} target="_blank" rel="noreferrer">{m['downloads.release_notes']()}</a>
      </div>
    </div>
  )
}
