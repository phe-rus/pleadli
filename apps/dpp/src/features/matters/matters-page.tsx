import { PanelButton } from '@/components/add-panel'
import { EmptyNote } from '@/components/planned'
import { Tag } from '@/components/status-tag'
import { useCapabilities } from '@/features/capabilities'
import { formatDate } from '@/lib/dates'
import * as m from '@/paraglide/messages'
import { Mail01Icon, Message01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { cn } from '@pleadli/ui/lib/utils'
import { Group, GroupRow } from '@pleadli/ui/grouped'
import { useNavigate } from '@tanstack/react-router'
import { useMemo, useState } from 'react'
import { MatterForm } from './matter-form'
import { MatterSheet } from './matter-sheet'
import { useMatters } from './queries'
import { channelLabel, fromLabel, outcomeLabel, type Matter, type MatterKind } from './schema'

const copy = (kind: MatterKind) =>
  kind === 'complaint'
    ? { title: m["matter.complaints.title"](), about: m["matter.complaints.about"](), record: m["matter.complaints.record"](), recordAbout: m["matter.complaints.record_about"](), empty: m["matter.complaints.empty"](), icon: Mail01Icon }
    : { title: m["matter.advice.title"](), about: m["matter.advice.about"](), record: m["matter.advice.record"](), recordAbout: m["matter.advice.record_about"](), empty: m["matter.advice.empty"](), icon: Message01Icon }

const pastDue = (x: Matter) => x.status === 'open' && x.dueAt != null && x.dueAt < Date.now()

/** One of the office's two registers of its own work: complaints, or requests for legal advice. Each is a register the office
 * keeps, with what was asked, who has it, what was written and how it ended. It is not a view of the criminal files. */
export function MattersPage({ kind, open }: { kind: MatterKind; open?: string }) {
  const navigate = useNavigate()
  const caps = useCapabilities()
  const { data: all = [], isError, error } = useMatters(kind)
  const [scope, setScope] = useState<'mine' | 'open' | 'closed' | null>(null)
  const c = copy(kind)

  const mine = all.filter((x) => x.mine)
  const opened = all.filter((x) => x.status === 'open')
  const closed = all.filter((x) => x.status === 'closed')
  // What a person first sees is their own work, or the whole open register when they have none of their own.
  const current = scope ?? (mine.length > 0 ? 'mine' : 'open')
  const rows = useMemo(() => (current === 'mine' ? mine : current === 'open' ? opened : closed), [current, mine, opened, closed])
  const unassigned = opened.filter((x) => !x.assignedTo).length

  const choose = (id: string | null) => void navigate({ to: kind === 'complaint' ? '/complaints' : '/advisory', search: id ? { open: id } : {}, replace: true })

  return (
    <article className="page">
      <header className="page-header">
        <div>
          <h1>{c.title}</h1>
          <p>{c.about}</p>
        </div>
        <div className="page-actions">
          <div role="radiogroup" aria-label={c.title} className="flex rounded-[10px] bg-secondary p-[3px]">
            {([['mine', m["matter.scope.mine"]({ count: mine.length })], ['open', m["matter.scope.open"]({ count: opened.length })], ['closed', m["matter.scope.closed"]({ count: closed.length })]] as const).map(([id, label]) => (
              <button key={id} type="button" role="radio" aria-checked={current === id} onClick={() => setScope(id)} className={cn('cursor-pointer rounded-lg px-3.5 py-1.5 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring/50', current === id ? 'bg-background font-semibold shadow-xs' : 'text-muted-foreground')}>
                {label}
              </button>
            ))}
          </div>
          {(caps.registerFiles || caps.reviewFiles) && (
            <PanelButton label={c.record} title={c.record} description={c.recordAbout} variant="default">
              {({ close, setDirty }) => <MatterForm kind={kind} onDirtyChange={setDirty} onDone={(id) => { close(); choose(id) }} />}
            </PanelButton>
          )}
        </div>
      </header>

      {isError ? (
        <EmptyNote icon={<HugeiconsIcon icon={c.icon} />}>{error instanceof Error ? error.message : m["matter.cannot_read"]()}</EmptyNote>
      ) : rows.length === 0 ? (
        <EmptyNote icon={<HugeiconsIcon icon={c.icon} />}>{current === 'closed' ? m["matter.none_closed"]() : c.empty}</EmptyNote>
      ) : (
        <Group footer={unassigned > 0 && caps.allocateFiles ? m["matter.unassigned_note"]({ count: unassigned }) : undefined}>
          {rows.map((x) => (
            <GroupRow
              key={x.id}
              label={
                <span className="flex items-center gap-2">
                  <span className="tabular-nums text-muted-foreground">{x.reference}</span>
                  <span className="truncate font-medium">{x.subject}</span>
                </span>
              }
              detail={[
                x.identityWithheld ? m["matter.identity_kept"]() : x.fromName,
                x.fromRole ? fromLabel(x.fromRole) : null,
                x.channel ? channelLabel(x.channel) : null,
                m["matter.received_on"]({ date: formatDate(x.receivedAt) }),
              ].filter(Boolean).join(' · ')}
              value={
                <>
                  {x.status === 'closed' ? (
                    <Tag tone="done">{x.outcome ? outcomeLabel(x.outcome) : m["matter.closed"]()}</Tag>
                  ) : !x.assignedTo ? (
                    <Tag tone="open">{m["matter.not_given_out"]()}</Tag>
                  ) : (
                    <span>{x.mine ? m["matter.with_you"]() : m["matter.with_name"]({ name: x.assigneeName ?? '' })}</span>
                  )}
                  {pastDue(x) && <Tag tone="urgent">{m["matter.past_due"]({ date: formatDate(x.dueAt!) })}</Tag>}
                  {x.status === 'open' && x.dueAt != null && !pastDue(x) && <span>{m["matter.due_on"]({ date: formatDate(x.dueAt) })}</span>}
                </>
              }
              chevron
              onClick={() => choose(x.id)}
            />
          ))}
        </Group>
      )}

      <MatterSheet id={open ?? null} onClose={() => choose(null)} />
    </article>
  )
}
