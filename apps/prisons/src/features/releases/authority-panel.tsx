import { AreaField, SelectField, TextField } from '@/components/form-fields'
import { format } from '@/lib/date'
import { fromDateInput } from '@/lib/datetime'
import { m } from '@/paraglide/messages'
import { Badge } from '@pleadli/ui/badge'
import { Button } from '@pleadli/ui/button'
import { t } from '@pleadli/ui/goey-toaster'
import { useState } from 'react'
import { useRecordAuthorityEvent } from './queries'
import type { AuthorityView } from './schema'

const endBasis = () => [
  { value: 'court_order', label: m.authority_basis_court_order() },
  { value: 'sentence_completed', label: m.authority_basis_sentence_completed() },
  { value: 'amended_instrument', label: m.authority_basis_amended_instrument() },
  { value: 'recorded_in_error', label: m.authority_basis_recorded_in_error() },
  { value: 'other_lawful_termination', label: m.authority_basis_other() },
]

const forms = () => [
  { value: 'paper', label: m.authority_form_paper() },
  { value: 'electronic', label: m.authority_form_electronic() },
  { value: 'other', label: m.authority_form_other() },
]

/**
 * The detention authorities still recorded as active for a person, each with what is on record for it. An authority
 * stops being active only when its end (or its correction) is recorded here with the real date and the supporting
 * document, on paper or electronic. It cannot be dismissed with a typed reason, and uncertainty is sent for legal
 * clarification while the authority stays active.
 */
export function AuthorityPanel({ authorities }: { authorities: AuthorityView[] }) {
  return (
    <div className="flex flex-col gap-2">
      <h3 className="text-sm font-medium">{m.authority_heading()}</h3>
      <p className="text-xs text-muted-foreground">{m.authority_intro()}</p>
      <ul className="flex flex-col divide-y divide-border/60 rounded-md border border-border/60">
        {authorities.map((a) => (
          <AuthorityRow key={`${a.kind}:${a.id}`} authority={a} />
        ))}
      </ul>
    </div>
  )
}

function AuthorityRow({ authority: a }: { authority: AuthorityView }) {
  const record = useRecordAuthorityEvent()
  const [mode, setMode] = useState<'ended' | 'clarify' | null>(null)
  const [basis, setBasis] = useState('')
  const [on, setOn] = useState('')
  const [reference, setReference] = useState('')
  const [form, setForm] = useState('paper')
  const [note, setNote] = useState('')

  const save = async () => {
    try {
      await record.mutateAsync(
        mode === 'ended'
          ? { authorityKind: a.kind, authorityId: a.id, event: 'ended', basis, eventOn: fromDateInput(on), reference, documentForm: form, note }
          : { authorityKind: a.kind, authorityId: a.id, event: 'clarification_requested', note },
      )
      t.success(mode === 'ended' ? m.authority_end_recorded() : m.authority_clarification_recorded())
      setMode(null)
    } catch (error) {
      t.error(m.authority_could_not_record(), { description: error instanceof Error ? error.message : m.authority_try_again() })
    }
  }

  return (
    <li className="flex flex-col gap-2 px-3 py-2 text-sm">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-col">
          <span className="font-medium">{a.title}</span>
          <span className="text-xs text-muted-foreground">
            {[a.reference, a.issuingAuthority, a.status, a.since ? format(a.since, 'd MMM yyyy') : null].filter(Boolean).join(' · ') || m.authority_nothing_on_file()}
          </span>
          {a.clarification && <span className="text-xs text-amber-600">{m.authority_awaiting_clarification({ note: a.clarification })}</span>}
        </div>
        <div className="flex items-center gap-2">
          <Badge variant="destructive">{m.authority_active()}</Badge>
          <Button size="sm" variant="secondary" onClick={() => setMode(mode === 'ended' ? null : 'ended')}>{m.authority_record_end()}</Button>
          <Button size="sm" variant="outline" onClick={() => setMode(mode === 'clarify' ? null : 'clarify')}>{m.authority_ask_clarification()}</Button>
        </div>
      </div>
      {mode && (
        <div className="flex flex-col gap-3 rounded-md border border-border/60 p-3">
          {mode === 'ended' ? (
            <>
              <SelectField label={m.authority_how_ended()} value={basis} onChange={setBasis} options={endBasis()} placeholder={m.custody_choose()} />
              <TextField label={m.authority_date_ended()} type="date" value={on} onChange={setOn} description={m.authority_date_hint()} />
              <TextField label={m.authority_document_reference()} value={reference} onChange={setReference} />
              <SelectField label={m.authority_document_form()} value={form} onChange={setForm} options={forms()} placeholder={m.custody_choose()} />
              <AreaField label={m.authority_note()} value={note} onChange={setNote} />
            </>
          ) : (
            <AreaField label={m.authority_what_is_unclear()} value={note} onChange={setNote} description={m.authority_clarification_hint()} />
          )}
          <div>
            <Button size="sm" disabled={record.isPending} onClick={save}>{m.authority_save()}</Button>
          </div>
        </div>
      )}
    </li>
  )
}
