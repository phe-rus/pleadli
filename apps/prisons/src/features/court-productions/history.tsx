import { Createpanel } from '@/components/create-panel'
import { ApiError, api } from '@/lib/api'
import { format } from '@/lib/date'
import { m } from '@/paraglide/messages'
import { Button } from '@pleadli/ui/button'
import { Field, FieldLabel } from '@pleadli/ui/field'
import { Input } from '@pleadli/ui/input'
import { t } from '@pleadli/ui/goey-toaster'
import { Textarea } from '@pleadli/ui/textarea'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import * as z from 'zod'

const rowSchema = z.object({
  id: z.string(),
  prisonerId: z.string(),
  firstName: z.string(),
  lastName: z.string(),
  courtReference: z.string().nullable(),
  productionDate: z.number(),
  purpose: z.string().nullable(),
  productionMethod: z.string(),
  recordedBy: z.string().nullable(),
})

const basisOptions = [
  { value: 'court_register', get label() { return m.history_basis_court_register() } },
  { value: 'court_order', get label() { return m.history_basis_court_order() } },
  { value: 'prison_register', get label() { return m.history_basis_prison_register() } },
  { value: 'other', get label() { return m.history_basis_other() } },
] as const

export const unverifiedHistoryKey = ['court-productions', 'unverified'] as const

export function useUnverifiedHistory(enabled: boolean) {
  return useQuery({ queryKey: unverifiedHistoryKey, enabled, queryFn: async () => z.array(rowSchema).parse(await api('GET', '/api/prisons/court-productions/unverified')) })
}

/** Older records that say a person was produced with nothing behind them. They stay in the register with their dates; an authorised officer checks each against the court's paperwork, one at a time. */
export function UnverifiedHistory({ rows }: { rows: z.infer<typeof rowSchema>[] }) {
  const qc = useQueryClient()
  const [open, setOpen] = useState<z.infer<typeof rowSchema> | null>(null)
  const [finding, setFinding] = useState<'confirmed' | 'did_not_appear'>('confirmed')
  const [basis, setBasis] = useState<string>('court_register')
  const [reference, setReference] = useState('')
  const [note, setNote] = useState('')
  const verify = useMutation({
    mutationFn: () => api('POST', `/api/prisons/court-productions/${open!.id}/verify`, { body: { finding, basis, reference: reference || null, note: note || null } }),
    onSuccess: async () => {
      t.success(m.history_saved())
      setOpen(null)
      setReference('')
      setNote('')
      for (const key of ['court-productions', 'today', 'legal']) await qc.invalidateQueries({ queryKey: [key] })
    },
    onError: (e) => t.error(m.history_could_not(), { description: e instanceof ApiError ? e.message : undefined }),
  })
  if (rows.length === 0) return null
  return (
    <section className="flex flex-col gap-1 pt-6">
      <h3>{m.history_heading({ count: rows.length })}</h3>
      <p className="text-sm text-muted-foreground md:max-w-2xl">{m.history_explain()}</p>
      <ul>
        {rows.map((r) => (
          <li key={r.id} className="flex flex-wrap items-center justify-between gap-3 border-b py-3 text-sm">
            <div className="flex flex-col">
              <span className="font-medium">{r.firstName} {r.lastName}</span>
              <span className="text-muted-foreground">{format(r.productionDate, 'PP')} {r.courtReference ?? ''}</span>
            </div>
            <Button size="sm" variant="outline" onClick={() => setOpen(r)}>{m.history_check()}</Button>
          </li>
        ))}
      </ul>
      <Createpanel open={open != null} onOpenChange={(o) => !o && setOpen(null)} isDirty={false} headings={{ title: m.history_check(), description: open ? `${open.firstName} ${open.lastName}, ${format(open.productionDate, 'PP')}` : '' }}>
        <div className="panel-body">
          <Field>
            <FieldLabel>{m.history_finding()}</FieldLabel>
            <div className="flex flex-col gap-1.5 text-sm">
              <label className="flex items-center gap-2"><input type="radio" checked={finding === 'confirmed'} onChange={() => setFinding('confirmed')} />{m.history_finding_appeared()}</label>
              <label className="flex items-center gap-2"><input type="radio" checked={finding === 'did_not_appear'} onChange={() => setFinding('did_not_appear')} />{m.history_finding_not_appeared()}</label>
            </div>
          </Field>
          <Field>
            <FieldLabel>{m.history_basis()}</FieldLabel>
            <select className="h-9 rounded-md border bg-background px-2 text-sm" value={basis} onChange={(e) => setBasis(e.target.value)}>
              {basisOptions.map((b) => <option key={b.value} value={b.value}>{b.label}</option>)}
            </select>
          </Field>
          <Field>
            <FieldLabel>{m.history_reference()}</FieldLabel>
            <Input value={reference} onChange={(e) => setReference(e.target.value)} />
          </Field>
          <Field>
            <FieldLabel>{m.history_note()}</FieldLabel>
            <Textarea value={note} onChange={(e) => setNote(e.target.value)} />
          </Field>
          <p className="text-xs text-muted-foreground">{m.history_no_outcome_needed()}</p>
          <Button disabled={verify.isPending || (!reference.trim() && !note.trim())} onClick={() => verify.mutate()}>{m.history_save()}</Button>
        </div>
      </Createpanel>
    </section>
  )
}
