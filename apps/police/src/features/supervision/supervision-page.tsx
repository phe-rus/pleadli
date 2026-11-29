import { EmptyNote } from '@/components/planned'
import { setCaseHandler } from '@/features/cases'
import { useMe } from '@/features/session'
import { StationTabs, useStationTitle } from '@/features/station-desk'
import { format, formatDistanceToNowStrict } from '@/lib/date'
import { errorText } from '@/lib/error-text'
import * as m from '@/paraglide/messages'
import { CheckmarkCircle02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Button } from '@pleadli/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@pleadli/ui/dropdown-menu'
import { t } from '@pleadli/ui/goey-toaster'
import { Group, GroupRow } from '@pleadli/ui/grouped'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import { supervisionOptions, type HeldCase, type Supervision } from './data'

const stageLabel = (stage: string) => (m as unknown as Record<string, () => string>)[`supervision.stage.${stage}`]?.() ?? stage

function obligationText(c: HeldCase) {
  const n = c.obligations.length
  if (n === 0) return null
  return n === 1 ? m["supervision.one_outstanding"]() : m["supervision.n_outstanding"]({ count: n })
}

/** One case as the officer in charge reads it: its reference, where it stands, who is held on it, what it waits for and when it last moved. */
function caseDetail(c: HeldCase) {
  return [
    stageLabel(c.stage),
    c.inCells > 0 ? m["supervision.held_on_it"]({ count: c.inCells }) : null,
    obligationText(c),
    c.lastActivityAt ? m["supervision.last_moved"]({ when: formatDistanceToNowStrict(c.lastActivityAt, { addSuffix: true }) }) : m["supervision.nothing_recorded"](),
  ]
    .filter(Boolean)
    .join(' · ')
}

function HandOver({ caseId, label, choices, exclude }: { caseId: string; label: string; choices: Supervision['officers']; exclude?: string }) {
  const queryClient = useQueryClient()
  const assign = useMutation({
    mutationFn: (officerId: string) => setCaseHandler(caseId, officerId),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ['supervision'] })
      void queryClient.invalidateQueries({ queryKey: ['cases'] })
      void queryClient.invalidateQueries({ queryKey: ['attention'] })
    },
    onError: (e: Error) => t.error(m["supervision.assign_failed"](), { description: errorText(e) ?? m["common.try_again"]() }),
  })
  return (
    <DropdownMenu>
      <DropdownMenuTrigger render={<Button size="xs" variant="secondary" disabled={assign.isPending}>{label}</Button>} />
      <DropdownMenuContent align="end" className="w-60">
        {choices
          .filter((o) => o.officerId !== exclude)
          .map((o) => (
            <DropdownMenuItem key={o.officerId} onClick={() => assign.mutate(o.officerId)}>
              {[o.rank, o.name].filter(Boolean).join(' ')}
              {o.cases.length > 0 ? ` · ${o.cases.length}` : ''}
            </DropdownMenuItem>
          ))}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

function CaseRow({ c, officers, exclude, label }: { c: HeldCase; officers: Supervision['officers']; exclude?: string; label: string }) {
  const urgent = c.obligations.some((o) => o.urgent)
  return (
    <GroupRow
      label={
        <Link to="/investigations/$caseId" params={{ caseId: c.caseId }} className="text-foreground no-underline hover:underline">
          {c.reference}
        </Link>
      }
      detail={<span className={urgent ? 'text-destructive' : undefined}>{caseDetail(c)}</span>}
      value={<HandOver caseId={c.caseId} label={label} choices={officers} exclude={exclude} />}
    />
  )
}

/** What the officer commanding the station sees: cases nobody holds, who holds what, who is on duty and the last
 * handover. It reads the station's own records and adds no approval step. */
export function SupervisionPage() {
  const title = useStationTitle(m["station.supervision"]())
  const { data: me } = useMe()
  const { data, isLoading } = useQuery({ ...supervisionOptions(), enabled: !!me?.inCharge })
  const working = (data?.officers ?? []).filter((o) => o.cases.length > 0 || o.onDuty)
  const idle = (data?.officers ?? []).filter((o) => o.cases.length === 0 && !o.onDuty)

  return (
    <article className="page">
      <header className="page-header">
        <div>
          <h1>{title}</h1>
        </div>
      </header>
      <StationTabs active="supervision" />

      {!me?.inCharge ? (
        <EmptyNote>{m["supervision.not_in_charge"]()}</EmptyNote>
      ) : isLoading || !data ? null : (
        <>
          {data.unassigned.length === 0 && working.length === 0 && (
            <EmptyNote icon={<HugeiconsIcon icon={CheckmarkCircle02Icon} />}>{m["supervision.nothing_open"]()}</EmptyNote>
          )}

          {data.unassigned.length > 0 && (
            <Group title={m["supervision.unassigned"]({ count: data.unassigned.length })}>
              {data.unassigned.map((c) => (
                <CaseRow key={c.caseId} c={c} officers={data.officers} label={m["supervision.give_to"]()} />
              ))}
            </Group>
          )}

          {data.heldWithoutHandler > 0 && <p className="px-1 text-sm text-destructive">{m["supervision.held_without_handler"]({ count: data.heldWithoutHandler })}</p>}

          {working.map((o) => (
            <Group
              key={o.officerId}
              title={
                <span>
                  {[o.rank, o.name].filter(Boolean).join(' ')}
                  {o.onDuty ? ` · ${m["supervision.on_duty"]()}` : ''}
                  {o.inCharge ? ` · ${m["supervision.in_charge"]()}` : ''}
                </span>
              }
            >
              {o.cases.length === 0 ? (
                <GroupRow label={m["supervision.no_cases"]()} />
              ) : (
                o.cases.map((c) => <CaseRow key={c.caseId} c={c} officers={data.officers} exclude={o.officerId} label={m["supervision.hand_over"]()} />)
              )}
            </Group>
          ))}

          {idle.length > 0 && <p className="px-1 text-sm text-muted-foreground">{m["supervision.holding_nothing"]({ names: idle.map((o) => o.name).join(', ') })}</p>}

          {data.lastHandover && (
            <Group title={m["supervision.last_handover"]()}>
              <GroupRow
                label={m["supervision.handover_line"]({ from: data.lastHandover.outgoing ?? '-', to: data.lastHandover.incoming })}
                detail={[format(data.lastHandover.handedOverAt, 'PPp'), data.lastHandover.unit, data.lastHandover.notes].filter(Boolean).join(' · ')}
              />
            </Group>
          )}
        </>
      )}
    </article>
  )
}
