import { SelectField, SwitchField, TextField, AreaField } from '@/components/form-fields'
import { ApiError } from '@/lib/api'
import { fromDateInput, toDateInput } from '@/lib/datetime'
import { m } from '@/paraglide/messages'
import { Button } from '@pleadli/ui/button'
import { DrawerFooter } from '@pleadli/ui/drawer'
import { t } from '@pleadli/ui/goey-toaster'
import { useState } from 'react'
import { useRecordRemandProceeding } from './queries'
import type { RemandProceeding } from './schema'

const orEmpty = (ms: number | null | undefined) => (ms == null ? '' : toDateInput(ms))
const toMs = (value: string) => (value ? fromDateInput(value) : null)

/** Records or corrects the dates the constitutional remand count depends on.
 * One proceeding is one offence. The admission date is never offered as the
 * first remand date: it is a different fact. */
export function RemandDatesForm({ prisonerId, proceeding, onSuccess }: { prisonerId: string; proceeding?: RemandProceeding; onSuccess?: () => void }) {
  const record = useRecordRemandProceeding()
  const [v, setV] = useState({
    offence: proceeding?.offence ?? '',
    highCourtOnly: proceeding?.highCourtOnly ?? false,
    arrestedOn: orEmpty(proceeding?.arrestedOn),
    firstRemandOn: orEmpty(proceeding?.firstRemandOn),
    basis: proceeding?.firstRemandBasis === 'warrant' ? 'warrant' : 'court_record',
    verified: proceeding?.firstRemandVerified ?? false,
    interrupted: proceeding?.custodyInterrupted ?? false,
    trialOn: orEmpty(proceeding?.trialCommencedOn),
    committedOn: orEmpty(proceeding?.committedOn),
    bailOn: orEmpty(proceeding?.bailOrderedOn),
    note: proceeding?.note ?? '',
    reason: '',
  })
  const set = <K extends keyof typeof v>(key: K) => (value: (typeof v)[K]) => setV((prev) => ({ ...prev, [key]: value }))

  const submit = async () => {
    try {
      await record.mutateAsync({
        id: proceeding?.id,
        prisonerId,
        offence: v.offence.trim() || null,
        highCourtOnly: v.highCourtOnly,
        arrestedOn: toMs(v.arrestedOn),
        firstRemandOn: toMs(v.firstRemandOn),
        firstRemandBasis: v.firstRemandOn ? v.basis : null,
        firstRemandVerified: v.verified && !!v.firstRemandOn,
        custodyInterrupted: v.interrupted,
        trialCommencedOn: toMs(v.trialOn),
        committedOn: toMs(v.committedOn),
        bailOrderedOn: toMs(v.bailOn),
        note: v.note.trim() || null,
        reason: v.reason.trim() || null,
      })
      t.success(m.bail_form_saved())
      onSuccess?.()
    } catch (error) {
      t.error(m.bail_form_failed(), { description: error instanceof ApiError ? error.message : undefined })
    }
  }

  return (
    <form
      className="panel-body"
      onSubmit={(event) => {
        event.preventDefault()
        void submit()
      }}
    >
      <p className="text-sm text-muted-foreground">{m.bail_form_intro()}</p>
      <TextField label={m.bail_form_offence()} value={v.offence} onChange={set('offence')} />
      <SwitchField label={m.bail_form_high_court_only()} description={m.bail_form_high_court_only_hint()} checked={v.highCourtOnly} onChange={set('highCourtOnly')} />
      <TextField type="date" label={m.bail_form_arrested()} value={v.arrestedOn} onChange={set('arrestedOn')} />
      <TextField type="date" label={m.bail_form_first_remand()} description={m.bail_form_first_remand_hint()} value={v.firstRemandOn} onChange={set('firstRemandOn')} />
      {v.firstRemandOn && (
        <>
          <SelectField
            label={m.bail_form_basis()}
            value={v.basis}
            onChange={set('basis')}
            placeholder=""
            options={[
              { value: 'court_record', label: m.bail_basis_court_record() },
              { value: 'warrant', label: m.bail_basis_warrant() },
            ]}
          />
          <SwitchField label={m.bail_form_confirmed()} checked={v.verified} onChange={set('verified')} />
        </>
      )}
      <SwitchField label={m.bail_form_interrupted()} description={m.bail_form_interrupted_hint()} checked={v.interrupted} onChange={set('interrupted')} />
      <TextField type="date" label={m.bail_form_trial()} description={m.bail_form_trial_hint()} value={v.trialOn} onChange={set('trialOn')} />
      <TextField type="date" label={m.bail_form_committed()} description={m.bail_form_committed_hint()} value={v.committedOn} onChange={set('committedOn')} />
      <TextField type="date" label={m.bail_form_bail_order()} description={m.bail_form_bail_order_hint()} value={v.bailOn} onChange={set('bailOn')} />
      <AreaField label={m.bail_form_note()} value={v.note} onChange={set('note')} />
      {proceeding && <TextField label={m.bail_form_reason()} value={v.reason} onChange={set('reason')} description={m.bail_form_reason_hint()} />}
      <DrawerFooter>
        <Button type="submit" disabled={record.isPending || (!!proceeding && !v.reason.trim())}>
          {m.bail_form_save()}
        </Button>
      </DrawerFooter>
    </form>
  )
}
