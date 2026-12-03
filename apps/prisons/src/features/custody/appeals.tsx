import { AreaField, SelectField, TextField } from '@/components/form-fields'
import { ApiError, api } from '@/lib/api'
import { fromDateInput, toDateInput } from '@/lib/datetime'
import { m } from '@/paraglide/messages'
import { Button } from '@pleadli/ui/button'
import { DrawerFooter } from '@pleadli/ui/drawer'
import { t } from '@pleadli/ui/goey-toaster'
import { useMutation, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'

const againstOptions = () => [
  { value: 'conviction', label: m.appeal_against_conviction() },
  { value: 'sentence', label: m.appeal_against_sentence() },
  { value: 'conviction_and_sentence', label: m.appeal_against_both() },
]

export const appealAgainstLabel = (v: string) => againstOptions().find((o) => o.value === v)?.label ?? v
export const appealStatusLabel = (v: string) =>
  ({ open: m.appeal_open(), dismissed: m.appeal_dismissed(), allowed: m.appeal_allowed(), varied: m.appeal_varied(), withdrawn: m.appeal_withdrawn() })[v] ?? v

function useAppealMutation<T>(run: (v: T) => Promise<unknown>, done?: () => void, message: () => string = m.appeal_recorded) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: run,
    onSuccess: async () => {
      t.success(message())
      for (const key of ['custody', 'prisoners', 'today', 'legal']) await qc.invalidateQueries({ queryKey: [key] })
      done?.()
    },
    onError: (e) => t.error(m.appeal_could_not(), { description: e instanceof ApiError ? e.message : undefined }),
  })
}

/** Lodging an appeal records that it exists. It does not change the sentence or release anyone. */
export function LodgeAppealForm({ prisonerId, onSuccess }: { prisonerId: string; onSuccess?: () => void }) {
  const [court, setCourt] = useState('')
  const [reference, setReference] = useState('')
  const [lodged, setLodged] = useState(toDateInput(Date.now()))
  const [against, setAgainst] = useState('conviction_and_sentence')
  const [note, setNote] = useState('')
  const save = useAppealMutation(
    () => api('POST', '/api/prisons/appeals', { body: { prisonerId, court: court || null, reference: reference || null, lodgedOn: fromDateInput(lodged) ?? Date.now(), against, note: note || null } }),
    onSuccess,
  )
  return (
    <form className="panel-body" onSubmit={(e) => { e.preventDefault(); save.mutate(undefined) }}>
      <p className="text-sm text-muted-foreground">{m.appeal_lodge_hint()}</p>
      <TextField label={m.appeal_court()} value={court} onChange={setCourt} />
      <TextField label={m.appeal_reference()} value={reference} onChange={setReference} />
      <TextField label={m.appeal_lodged_on()} type="date" value={lodged} onChange={setLodged} />
      <SelectField label={m.appeal_against()} value={against} onChange={setAgainst} options={againstOptions()} placeholder={m.custody_choose()} />
      <AreaField label={m.appeal_note()} value={note} onChange={setNote} />
      <DrawerFooter>
        <Button type="submit" disabled={save.isPending}>{m.appeal_record()}</Button>
      </DrawerFooter>
    </form>
  )
}

/** What the court decided. The decision changes nothing by itself: the court's order is entered where it belongs (a revised sentence, a release order). */
export function DecideAppealForm({ appealId, lodgedOn, onSuccess }: { appealId: string; lodgedOn: number; onSuccess?: () => void }) {
  const [status, setStatus] = useState('')
  const [decided, setDecided] = useState(toDateInput(Date.now()))
  const [note, setNote] = useState('')
  const decidedMs = fromDateInput(decided)
  // The same rule the server applies: a court cannot decide an appeal before it was lodged.
  const dateError = decidedMs !== null && decidedMs < lodgedOn ? m.appeal_decided_before_lodged() : undefined
  const save = useAppealMutation(
    () => api('POST', `/api/prisons/appeals/${appealId}/decide`, { body: { status, decidedOn: fromDateInput(decided) ?? Date.now(), note: note || null } }),
    onSuccess,
    m.appeal_decision_recorded,
  )
  return (
    <form className="panel-body" onSubmit={(e) => { e.preventDefault(); save.mutate(undefined) }}>
      <SelectField
        label={m.appeal_decision()}
        value={status}
        onChange={setStatus}
        options={[
          { value: 'dismissed', label: m.appeal_dismissed() },
          { value: 'allowed', label: m.appeal_allowed() },
          { value: 'varied', label: m.appeal_varied() },
          { value: 'withdrawn', label: m.appeal_withdrawn() },
        ]}
        placeholder={m.custody_choose()}
      />
      <TextField label={m.appeal_decided_on()} type="date" value={decided} onChange={setDecided} error={dateError} />
      <AreaField label={m.appeal_note()} value={note} onChange={setNote} />
      <DrawerFooter>
        <Button type="submit" disabled={!status || !!dateError || save.isPending}>{m.appeal_record_decision()}</Button>
      </DrawerFooter>
    </form>
  )
}
