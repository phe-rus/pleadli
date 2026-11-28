import { Createpanel } from '@/components/create-panel'
import { usePermissions } from '@/features/session'
import { format } from '@/lib/date'
import { m } from '@/paraglide/messages'
import { Badge } from '@pleadli/ui/badge'
import { Button } from '@pleadli/ui/button'
import { Card, CardContent } from '@pleadli/ui/card'
import { useState } from 'react'
import { useRemandProceedings } from './queries'
import { RemandDatesForm } from './remand-form'
import { bailNeedsAction, bailStateText, remandBasisLabel, type BailMatter, type RemandProceeding } from './schema'

const day = (ms: number | null) => (ms == null ? '·' : format(ms, 'd MMM yyyy'))

function Line({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex justify-between gap-3 text-sm">
      <span className="text-muted-foreground">{label}</span>
      <span className="text-right">{value}</span>
    </div>
  )
}

/** Mandatory bail on a prisoner's file: one card per proceeding, every date the
 * count rests on, and what is missing. It informs and records; it never
 * discharges anyone, and bail is for the court (Bail Directions 2022, paras 9 to 11). */
export function BailMatters({ prisonerId, matters }: { prisonerId: string; matters: readonly BailMatter[] }) {
  const { can } = usePermissions()
  const { data: proceedings = [] } = useRemandProceedings(prisonerId)
  const [editing, setEditing] = useState<RemandProceeding | 'new' | null>(null)
  const mayEdit = can('custody.edit')
  const byId = new Map(proceedings.map((p) => [p.id, p]))

  return (
    <section className="flex flex-col gap-3" aria-label={m.bail_section()}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h2 className="text-base font-medium">{m.bail_section()}</h2>
          <p className="text-xs text-muted-foreground">{m.bail_section_hint()}</p>
        </div>
        {mayEdit && (
          <Button size="sm" variant="outline" onClick={() => setEditing('new')}>
            {m.bail_add_proceeding()}
          </Button>
        )}
      </div>
      {matters.length === 0 && <p className="text-sm text-muted-foreground">{m.bail_none()}</p>}
      {matters.map((x) => (
        <Card key={x.proceedingId} className="p-0">
          <CardContent className="flex flex-col gap-2 py-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <span className="font-medium">{x.offence?.trim() || m.bail_proceeding()}</span>
              <Badge variant={bailNeedsAction(x) ? 'destructive' : x.state === 'unverified' || x.needsVerification ? 'secondary' : 'outline'}>{bailStateText(x)}</Badge>
            </div>
            <Line label={m.bail_threshold()} value={x.thresholdOn ? `${day(x.thresholdOn)} · ${x.reference} · ${x.thresholdDays} ${m.bail_days()}` : `${x.reference} · ${x.thresholdDays} ${m.bail_days()}`} />
            <Line label={m.bail_first_remand()} value={x.firstRemandOn ? `${day(x.firstRemandOn)} · ${remandBasisLabel(x.basis)}` : m.bail_state_unverified()} />
            <Line label={x.stopKind === 'committed' ? m.bail_committed() : m.bail_trial()} value={day(x.stopKind === 'committed' ? x.committedOn : x.trialCommencedOn)} />
            {x.bailOrderedOn && <Line label={m.bail_order()} value={day(x.bailOrderedOn)} />}
            {x.verificationReasons.map((reason) => (
              <p key={reason} className="text-xs text-muted-foreground">
                {reason}
              </p>
            ))}
            {bailNeedsAction(x) && <p className="text-xs text-muted-foreground">{m.bail_court_decides()}</p>}
            {mayEdit && byId.get(x.proceedingId) && (
              <div>
                <Button size="sm" variant="ghost" onClick={() => setEditing(byId.get(x.proceedingId)!)}>
                  {m.bail_edit_dates()}
                </Button>
              </div>
            )}
          </CardContent>
        </Card>
      ))}
      <Createpanel open={editing != null} onOpenChange={(open) => !open && setEditing(null)} headings={{ title: m.bail_form_title(), description: m.bail_form_description() }}>
        {editing && <RemandDatesForm prisonerId={prisonerId} proceeding={editing === 'new' ? undefined : editing} onSuccess={() => setEditing(null)} />}
      </Createpanel>
    </section>
  )
}
