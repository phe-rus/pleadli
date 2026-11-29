import * as m from '@/paraglide/messages'
import { api } from '@/lib/api'
import { errorText } from '@/lib/error-text'
import { format } from '@/lib/date'
import { Button } from '@pleadli/ui/button'
import { Input } from '@pleadli/ui/input'
import { t } from '@pleadli/ui/goey-toaster'
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@pleadli/ui/select'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import * as z from 'zod'
import type { CustodyRecord } from './schema'

const absenceSchema = z.object({
  id: z.string(),
  custodyId: z.string(),
  leftAt: z.number(),
  returnedAt: z.number().nullable(),
  reason: z.string(),
  place: z.string().nullable(),
  escortedBy: z.string().nullable(),
  note: z.string().nullable(),
})
export type Absence = z.infer<typeof absenceSchema>

const correctionSchema = z.object({
  id: z.number(),
  custodyId: z.string(),
  field: z.string(),
  oldValue: z.number().nullable(),
  newValue: z.number().nullable(),
  byName: z.string().nullable(),
  at: z.number(),
})

/** Where a person in custody can be taken from the cells and brought back. They are still in custody meanwhile. */
export const absenceReasons = ['court', 'hospital', 'identification', 'scene', 'interview', 'other'] as const
const reasonLabel = (reason: string) => (m as unknown as Record<string, () => string>)[`custody.absence.reason.${reason}`]?.() ?? reason
const fieldLabel = (field: string) => (m as unknown as Record<string, () => string>)[`custody.correction.field.${field}`]?.() ?? field

const absencesKey = (id: string) => ['custody', 'absences', id] as const
const correctionsKey = (id: string) => ['custody', 'corrections', id] as const

function toLocal(ms: number) {
  const d = new Date(ms)
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`
}

function LeaveForm({ custodyId, onDone }: { custodyId: string; onDone: () => void }) {
  const queryClient = useQueryClient()
  const [reason, setReason] = useState<string>('court')
  const [leftAt, setLeftAt] = useState(toLocal(Date.now()))
  const [place, setPlace] = useState('')
  const [escort, setEscort] = useState('')
  const save = useMutation({
    mutationFn: () =>
      api(`/custody/${encodeURIComponent(custodyId)}/absences`, {
        method: 'POST',
        body: JSON.stringify({ leftAt: new Date(leftAt).getTime(), returnedAt: null, reason, place: place || null, escortedBy: escort || null, note: null }),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: absencesKey(custodyId) })
      onDone()
    },
    onError: (e: Error) => t.error(m["custody.absence.failed"](), { description: errorText(e) ?? m["common.try_again"]() }),
  })
  const items = absenceReasons.map((r) => ({ value: r, label: reasonLabel(r) }))
  return (
    <div className="flex flex-col gap-2 rounded-lg border p-3 print:hidden">
      <div className="grid grid-cols-2 gap-2">
        <Select items={items} value={reason} onValueChange={(v) => setReason(v ?? reason)}>
          <SelectTrigger className="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectGroup>
              {items.map((i) => (
                <SelectItem key={i.value} value={i.value}>
                  {i.label}
                </SelectItem>
              ))}
            </SelectGroup>
          </SelectContent>
        </Select>
        <Input type="datetime-local" value={leftAt} onChange={(e) => setLeftAt(e.target.value)} aria-label={m["custody.absence.left"]()} />
      </div>
      <div className="grid grid-cols-2 gap-2">
        <Input value={place} onChange={(e) => setPlace(e.target.value)} placeholder={m["custody.absence.place"]()} />
        <Input value={escort} onChange={(e) => setEscort(e.target.value)} placeholder={m["custody.absence.escort"]()} />
      </div>
      <div className="flex gap-2">
        <Button size="sm" disabled={save.isPending || !leftAt} onClick={() => save.mutate()}>
          {m["custody.absence.record"]()}
        </Button>
        <Button size="sm" variant="ghost" onClick={onDone}>
          {m["common.cancel"]()}
        </Button>
      </div>
    </div>
  )
}

/** Trips out of the cells, and the times on the record that were changed after they were first written. */
export function CustodyMovements({ record }: { record: CustodyRecord }) {
  const queryClient = useQueryClient()
  const [adding, setAdding] = useState(false)
  const { data: absences = [] } = useQuery({ queryKey: absencesKey(record.id), queryFn: async () => z.array(absenceSchema).parse(await api(`/custody/${encodeURIComponent(record.id)}/absences`)) })
  const { data: corrections = [] } = useQuery({ queryKey: correctionsKey(record.id), queryFn: async () => z.array(correctionSchema).parse(await api(`/custody/${encodeURIComponent(record.id)}/corrections`)) })
  const back = useMutation({
    mutationFn: (id: string) => api(`/custody/absences/${encodeURIComponent(id)}/return`, { method: 'PUT', body: JSON.stringify({ returnedAt: Date.now() }) }),
    onSuccess: () => void queryClient.invalidateQueries({ queryKey: absencesKey(record.id) }),
    onError: (e: Error) => t.error(m["custody.absence.failed"](), { description: errorText(e) ?? m["common.try_again"]() }),
  })
  const inCells = record.status === 'in_custody'
  const outNow = absences.some((a) => a.returnedAt == null)
  if (!inCells && absences.length === 0 && corrections.length === 0) return null
  return (
    <section className="mb-5 flex flex-col gap-2">
      <h3 className="text-sm font-semibold">{m["custody.absence.title"]()}</h3>
      {absences.length === 0 && <p className="text-sm text-muted-foreground">{m["custody.absence.none"]()}</p>}
      <ul className="flex list-none flex-col gap-1 p-0 text-sm">
        {absences.map((a) => (
          <li key={a.id} className="flex flex-wrap items-center gap-x-2">
            <strong>{reasonLabel(a.reason)}</strong>
            <span>{[a.place, a.escortedBy ? m["custody.absence.escorted"]({ name: a.escortedBy }) : null].filter(Boolean).join(' · ')}</span>
            <span className="text-muted-foreground">
              {format(a.leftAt, 'PPp')} {a.returnedAt ? `→ ${format(a.returnedAt, 'PPp')}` : `→ ${m["custody.absence.still_out"]()}`}
            </span>
            {a.returnedAt == null && inCells && (
              <Button size="xs" variant="secondary" className="print:hidden" disabled={back.isPending} onClick={() => back.mutate(a.id)}>
                {m["custody.absence.back"]()}
              </Button>
            )}
          </li>
        ))}
      </ul>
      {inCells && !outNow && !adding && (
        <div className="print:hidden">
          <Button size="sm" variant="secondary" onClick={() => setAdding(true)}>
            {m["custody.absence.take_out"]()}
          </Button>
        </div>
      )}
      {adding && <LeaveForm custodyId={record.id} onDone={() => setAdding(false)} />}
      {inCells && <p className="text-xs text-muted-foreground">{m["custody.absence.limit_note"]()}</p>}
      {corrections.length > 0 && (
        <div className="mt-2 flex flex-col gap-1">
          <h3 className="text-sm font-semibold">{m["custody.correction.title"]()}</h3>
          <ul className="flex list-none flex-col gap-0.5 p-0 text-sm text-muted-foreground">
            {corrections.map((c) => (
              <li key={c.id}>
                {m["custody.correction.line"]({
                  field: fieldLabel(c.field),
                  from: c.oldValue ? format(c.oldValue, 'PPp') : '-',
                  to: c.newValue ? format(c.newValue, 'PPp') : '-',
                  who: c.byName ?? '-',
                  when: format(c.at, 'PPp'),
                })}
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  )
}
