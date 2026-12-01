import { ClockChip } from '@/components/file-chips'
import { EmptyNote } from '@/components/planned'
import { Tag } from '@/components/status-tag'
import { useAttention } from '@/features/attention'
import { hearingKindLabel } from '@/features/court/court-record'
import { formatDate } from '@/lib/dates'
import * as m from '@/paraglide/messages'
import { GavelIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { cn } from '@pleadli/ui/lib/utils'
import { Link } from '@tanstack/react-router'
import { useState } from 'react'
import { useProsecutions } from './queries'

const DAY = 86_400_000

/** The files that have been charged and are before a court, read as proceedings: the next date, how the last one ended,
 * how often it has been adjourned and by whom, what is still to be recorded. Every figure is read from the hearings and minutes
 * the file already holds, so a hearing is one record seen here, in the diary and on the file. A hearing that has come and has
 * nothing recorded is shown as to record, never as held. */
export function ProsecutionsPage() {
  const { data: rows = [], isError } = useProsecutions()
  const { forFile } = useAttention()
  const [scope, setScope] = useState<'mine' | 'office' | null>(null)
  const isMine = (id: string) => {
    const n = forFile(id)
    return !!n && (n.heldByMe || n.needsMe)
  }
  const mineCount = rows.filter((r) => isMine(r.fileId)).length
  const mine = (scope ?? (mineCount > 0 ? 'mine' : 'office')) === 'mine'
  const shown = rows.filter((r) => !mine || isMine(r.fileId))
  const toRecord = rows.reduce((n, r) => n + r.toRecord, 0)

  return (
    <article className="page">
      <header className="page-header">
        <div>
          <h1>{m["nav.item.prosecutions"]()}</h1>
          <p>{m["prosecutions.about"]({ count: rows.length })}</p>
        </div>
        <div className="page-actions">
          <Link to="/calendar" className="rounded-lg px-3 py-2 text-sm font-medium hover:bg-secondary">{m["nav.item.calendar"]()}</Link>
          <div role="radiogroup" aria-label={m["files.scope.label"]()} className="flex rounded-[10px] bg-secondary p-[3px]">
            {([['mine', m["files.scope.mine"]({ count: mineCount })], ['office', m["files.scope.office"]({ count: rows.length })]] as const).map(([id, label]) => (
              <button key={id} type="button" role="radio" aria-checked={(id === 'mine') === mine} onClick={() => setScope(id)} className={cn('cursor-pointer rounded-lg px-3.5 py-1.5 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring/50', (id === 'mine') === mine ? 'bg-background font-semibold shadow-xs' : 'text-muted-foreground')}>
                {label}
              </button>
            ))}
          </div>
        </div>
      </header>

      {toRecord > 0 && <p className="rounded-xl bg-secondary/60 px-4 py-3 text-sm">{m["prosecutions.to_record_note"]({ count: toRecord })}</p>}

      {isError || shown.length === 0 ? (
        <EmptyNote icon={<HugeiconsIcon icon={GavelIcon} />}>{m["prosecutions.empty"]()}</EmptyNote>
      ) : (
        <div className="overflow-x-auto">
          <div role="table" aria-label={m["nav.item.prosecutions"]()} className="flex min-w-[50rem] flex-col">
            <div role="row" className="flex gap-3.5 border-b border-border px-3 py-2 text-xs font-semibold tracking-wide text-muted-foreground">
              <div className="flex-[2.4_1_0]">{m["files.col.file"]()}</div>
              <div className="flex-[1.5_1_0]">{m["prosecutions.col.next"]()}</div>
              <div className="flex-[1.8_1_0]">{m["prosecutions.col.last"]()}</div>
              <div className="flex-[1.3_1_0]">{m["prosecutions.col.adjourned"]()}</div>
              <div className="flex-[1.4_1_0] text-right">{m["prosecutions.col.owed"]()}</div>
            </div>
            {shown.map((r) => {
              const next = forFile(r.fileId)
              const soon = r.nextAt != null && r.nextAt - Date.now() <= 2 * DAY
              return (
                <Link key={r.fileId} to="/files/$fileId" params={{ fileId: r.fileId }} search={{ tab: 'case' }} role="row" className="flex items-center gap-3.5 border-b border-border/60 px-3 py-3 text-foreground no-underline outline-none hover:bg-secondary/50 focus-visible:bg-secondary/50 focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring/50">
                  <div className="min-w-0 flex-[2.4_1_0]">
                    <div className="truncate text-[15px] font-semibold" title={r.title}>{r.title}</div>
                    <div className="truncate text-[13px] text-muted-foreground">{[r.court, r.courtCaseNumber ?? r.reference, r.holderName].filter(Boolean).join(' · ')}</div>
                  </div>
                  <div className="min-w-0 flex-[1.5_1_0] text-[13px]">
                    {r.nextAt != null ? (
                      <>
                        <div className="font-medium">{formatDate(r.nextAt, 'weekday')}</div>
                        <div className="text-muted-foreground">{r.nextKind ? hearingKindLabel(r.nextKind) : ''}</div>
                      </>
                    ) : (
                      <span className="text-muted-foreground">{m["prosecutions.no_date"]()}</span>
                    )}
                    {soon && <ClockChip urgent>{m["prosecutions.soon"]()}</ClockChip>}
                  </div>
                  <div className="min-w-0 flex-[1.8_1_0] text-[13px]">
                    {r.lastOutcome ? (
                      <>
                        <div className="truncate">{r.lastOutcome}</div>
                        <div className="text-muted-foreground">{[r.lastKind ? hearingKindLabel(r.lastKind) : null, r.lastAt ? formatDate(r.lastAt) : null].filter(Boolean).join(' · ')}</div>
                      </>
                    ) : (
                      <span className="text-muted-foreground">{m["prosecutions.nothing_yet"]()}</span>
                    )}
                    {r.toRecord > 0 && <Tag tone="open" className="mt-1">{m["prosecutions.to_record"]({ count: r.toRecord })}</Tag>}
                  </div>
                  <div className="min-w-0 flex-[1.3_1_0] text-[13px] text-muted-foreground">
                    {r.adjournments > 0 ? m["prosecutions.adjourned"]({ count: r.adjournments, ours: r.prosecutionAdjournments }) : ''}
                    {r.unserved > 0 && <span className="block">{m["prosecutions.unserved"]({ count: r.unserved })}</span>}
                    {r.openLinked > 0 && <span className="block">{m["prosecutions.linked"]({ count: r.openLinked })}</span>}
                  </div>
                  <div className="min-w-0 flex-[1.4_1_0] text-right text-[13px] text-muted-foreground">{next && next.needsMe ? m["attn.needs_you"]() : next ? '' : ''}</div>
                </Link>
              )
            })}
          </div>
        </div>
      )}
    </article>
  )
}
