import { InPageTabs } from '@/components/place-tabs'
import { Createpanel } from '@/components/create-panel'
import { prisonerFullName, usePrisoners } from '@/features/prisoners'
import { usePermissions } from '@/features/session'
import { ApiError } from '@/lib/api'
import { format } from '@/lib/date'
import { m } from '@/paraglide/messages'
import { Badge } from '@pleadli/ui/badge'
import { Button } from '@pleadli/ui/button'
import { Field, FieldLabel } from '@pleadli/ui/field'
import { t } from '@pleadli/ui/goey-toaster'
import { Input } from '@pleadli/ui/input'
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@pleadli/ui/select'
import { Textarea } from '@pleadli/ui/textarea'
import { useState, type ReactNode } from 'react'
import { useCounts, useExpected, useHandovers, useOccurrences, useSecurityAction, useUnits } from './queries'
import { countKinds, occurrenceKinds, securityLabel, unitHolds, unitKinds, type Handover, type Headcount, type Occurrence } from './schema'

type Tab = 'counts' | 'accommodation' | 'occurrences' | 'handovers'

const fail = (title: string) => (error: unknown) => t.error(title, { description: error instanceof ApiError ? error.message : m.security_try_again() })
const localNow = () => {
  const d = new Date()
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`
}

/**
 * Security: the work of keeping the establishment secure and the register true to who is inside. Counts are made
 * against the register, accommodation keeps unconvicted and convicted prisoners (and women) apart, the occurrence book
 * records what happened, and a handover passes the shift on. The kinds of occurrence and the review steps are product
 * decisions marked provisional: the Prisons Regulations text for counting and occurrences was not found, so no
 * procedure is invented and no sanction is recorded here.
 */
export function SecurityPage() {
  const [tab, setTab] = useState<Tab>('counts')
  const counts = useCounts()
  const occurrences = useOccurrences()
  const handovers = useHandovers()
  const units = useUnits()
  const openOccurrences = (occurrences.data ?? []).filter((o) => !o.reviewedAt).length
  const waiting = (handovers.data ?? []).filter((h) => !h.acknowledgedAt).length
  const unreconciled = (counts.data ?? []).filter((c) => !c.reviewedAt && c.difference !== 0).length

  return (
    <article className="page">
      <header className="page-header">
        <div>
          <h1>{m.security_title()}</h1>
          <p className="md:max-w-xl">{m.security_intro()}</p>
        </div>
      </header>
      <InPageTabs
        label={m.security_title()}
        active={tab}
        onChange={setTab}
        tabs={[
          { id: 'counts', label: m.security_tab_counts(), count: unreconciled || undefined },
          { id: 'accommodation', label: m.security_tab_accommodation(), count: units.data?.length },
          { id: 'occurrences', label: m.security_tab_occurrences(), count: openOccurrences || undefined },
          { id: 'handovers', label: m.security_tab_handovers(), count: waiting || undefined },
        ]}
      />
      {tab === 'counts' && <CountsTab counts={counts.data ?? []} />}
      {tab === 'accommodation' && <AccommodationTab />}
      {tab === 'occurrences' && <OccurrencesTab rows={occurrences.data ?? []} />}
      {tab === 'handovers' && <HandoversTab rows={handovers.data ?? []} />}
      <p className="text-xs text-muted-foreground">{m.security_provisional()}</p>
    </article>
  )
}

function Row({ children, onClick }: { children: ReactNode; onClick?: () => void }) {
  return (
    <li className={`flex flex-wrap items-center justify-between gap-3 border-b py-3 text-sm ${onClick ? 'cursor-pointer hover:bg-muted/40' : ''}`} onClick={onClick}>
      {children}
    </li>
  )
}

function differenceBadge(difference: number) {
  if (difference === 0) return <Badge variant="secondary">{m.security_count_matches()}</Badge>
  return <Badge variant="destructive">{m.security_count_differs({ n: difference > 0 ? `+${difference}` : String(difference) })}</Badge>
}

// ---- counts ----------------------------------------------------------------

function CountsTab({ counts }: { counts: Headcount[] }) {
  const { can } = usePermissions()
  const [open, setOpen] = useState(false)
  const [reviewing, setReviewing] = useState<Headcount | null>(null)
  return (
    <section className="flex flex-col gap-2">
      <div className="flex items-center justify-between">
        <h3>{m.security_counts_heading()}</h3>
        {can('security.manage') && (
          <Createpanel open={open} onOpenChange={setOpen} isDirty={false} trigger={<Button size="sm">{m.security_take_count()}</Button>} headings={{ title: m.security_take_count(), description: m.security_take_count_help() }}>
            <TakeCount onDone={() => setOpen(false)} />
          </Createpanel>
        )}
      </div>
      <Createpanel open={reviewing !== null} onOpenChange={(o) => !o && setReviewing(null)} isDirty={false} headings={{ title: m.security_review_count(), description: m.security_review_count_help() }}>
        {reviewing && <ReviewForm path={`/api/prisons/counts/${reviewing.id}/review`} requireNote={reviewing.difference !== 0} onDone={() => setReviewing(null)} />}
      </Createpanel>
      {counts.length === 0 ? (
        <p className="py-6 text-sm text-muted-foreground">{m.security_no_counts()}</p>
      ) : (
        <ul>
          {counts.map((c) => (
            <Row key={c.id}>
              <div className="flex flex-col">
                <span className="font-medium">
                  {securityLabel(c.kind)} · {format(c.takenAt, 'PPp')}
                </span>
                <span className="text-muted-foreground">
                  {m.security_taken_by({ name: c.takenBy })} · {c.lines.map((l) => `${l.unitName} ${l.counted}/${l.registered - l.away}`).join(', ')}
                </span>
                {c.reviewedAt && <span className="text-muted-foreground">{m.security_reviewed_by({ name: c.reviewedBy ?? '', note: c.reviewNote ?? '' })}</span>}
              </div>
              <div className="flex items-center gap-2">
                {differenceBadge(c.difference)}
                {!c.reviewedAt && can('security.review') && (
                  <Button size="sm" variant="outline" onClick={() => setReviewing(c)}>
                    {m.security_review()}
                  </Button>
                )}
              </div>
            </Row>
          ))}
        </ul>
      )}
    </section>
  )
}

/** The officer enters what they counted without being shown what the register expects, so the count is independent. */
function TakeCount({ onDone }: { onDone: () => void }) {
  const [kind, setKind] = useState<string>('unlock')
  const [values, setValues] = useState<Record<string, string>>({})
  const [note, setNote] = useState('')
  // Only the names of the places come from the register; the numbers stay hidden until the count is recorded.
  const expected = useExpected(true)
  const record = useSecurityAction<{ kind: string; entries: { unitId: string | null; counted: number }[]; note: string | null }>('/api/prisons/counts')
  const rows = (expected.data ?? []).map((e) => ({ id: e.unitId, name: e.unitId === null ? m.security_not_placed() : e.unitName }))
  return (
    <div className="panel-body">
      <Field>
        <FieldLabel>{m.security_count_kind()}</FieldLabel>
        <Select items={countKinds.map((k) => ({ value: k, label: securityLabel(k) }))} value={kind} onValueChange={(v) => v && setKind(v)}>
          <SelectTrigger><SelectValue /></SelectTrigger>
          <SelectContent><SelectGroup>{countKinds.map((k) => <SelectItem key={k} value={k}>{securityLabel(k)}</SelectItem>)}</SelectGroup></SelectContent>
        </Select>
      </Field>
      {rows.length === 0 && <p className="text-sm text-muted-foreground">{m.security_add_units_first()}</p>}
      {rows.map((r) => (
        <Field key={r.id ?? 'none'}>
          <FieldLabel>{m.security_counted_in({ unit: r.name })}</FieldLabel>
          <Input type="number" min={0} inputMode="numeric" value={values[r.id ?? 'none'] ?? ''} onChange={(e) => setValues({ ...values, [r.id ?? 'none']: e.target.value })} />
        </Field>
      ))}
      <Field>
        <FieldLabel>{m.security_note_optional()}</FieldLabel>
        <Textarea value={note} onChange={(e) => setNote(e.target.value)} />
      </Field>
      <Button
        disabled={record.isPending || rows.every((r) => (values[r.id ?? 'none'] ?? '') === '')}
        onClick={() =>
          record.mutate(
            { kind, note: note || null, entries: rows.filter((r) => (values[r.id ?? 'none'] ?? '') !== '').map((r) => ({ unitId: r.id, counted: Number(values[r.id ?? 'none']) })) },
            { onSuccess: () => { t.success(m.security_count_recorded()); onDone() }, onError: fail(m.security_could_not_record()) },
          )
        }
      >
        {m.security_record_count()}
      </Button>
    </div>
  )
}

function ReviewForm({ path, requireNote, onDone }: { path: string; requireNote: boolean; onDone: () => void }) {
  const [note, setNote] = useState('')
  const review = useSecurityAction<{ note: string | null }>(path)
  return (
    <div className="panel-body">
      <Field>
        <FieldLabel htmlFor="security-review-note">{requireNote ? m.security_what_was_done() : m.security_note_optional()}</FieldLabel>
        <Textarea id="security-review-note" value={note} onChange={(e) => setNote(e.target.value)} />
      </Field>
      <Button disabled={review.isPending || (requireNote && !note.trim())} onClick={() => review.mutate({ note: note || null }, { onSuccess: onDone, onError: fail(m.security_could_not_record()) })}>
        {m.security_sign_off()}
      </Button>
    </div>
  )
}

// ---- accommodation ---------------------------------------------------------

function AccommodationTab() {
  const { can } = usePermissions()
  const units = useUnits()
  const [open, setOpen] = useState(false)
  const [placing, setPlacing] = useState(false)
  return (
    <section className="flex flex-col gap-2">
      <div className="flex items-center justify-between">
        <h3>{m.security_accommodation_heading()}</h3>
        {can('security.manage') && (
          <div className="flex gap-2">
            <Createpanel open={placing} onOpenChange={setPlacing} isDirty={false} trigger={<Button size="sm" variant="outline">{m.security_place_prisoner()}</Button>} headings={{ title: m.security_place_prisoner(), description: m.security_place_help() }}>
              <PlaceForm onDone={() => setPlacing(false)} />
            </Createpanel>
            <Createpanel open={open} onOpenChange={setOpen} isDirty={false} trigger={<Button size="sm">{m.security_add_unit()}</Button>} headings={{ title: m.security_add_unit(), description: m.security_add_unit_help() }}>
              <UnitForm onDone={() => setOpen(false)} />
            </Createpanel>
          </div>
        )}
      </div>
      {(units.data ?? []).length === 0 ? (
        <p className="py-6 text-sm text-muted-foreground">{m.security_no_units()}</p>
      ) : (
        <ul>
          {(units.data ?? []).map((u) => (
            <Row key={u.id}>
              <div className="flex flex-col">
                <span className="font-medium">{u.name}</span>
                <span className="text-muted-foreground">
                  {securityLabel(u.kind)}
                  {securityLabel(u.holds) !== securityLabel(u.kind) ? ` · ${securityLabel(u.holds)}` : ""}
                </span>
              </div>
              <div className="flex items-center gap-2 tabular-nums">
                <span>{m.security_unit_present({ n: u.registered - u.away })}</span>
                {u.away > 0 && <Badge variant="outline">{m.security_unit_away({ n: u.away })}</Badge>}
                {u.capacity !== null && <Badge variant={u.registered > u.capacity ? 'destructive' : 'secondary'}>{m.security_unit_capacity({ n: u.registered, cap: u.capacity })}</Badge>}
              </div>
            </Row>
          ))}
        </ul>
      )}
    </section>
  )
}

function UnitForm({ onDone }: { onDone: () => void }) {
  const [name, setName] = useState('')
  const [kind, setKind] = useState<string>('ward')
  const [holds, setHolds] = useState<string>('any')
  const [capacity, setCapacity] = useState('')
  const create = useSecurityAction<{ name: string; kind: string; holds: string; capacity: number | null }>('/api/prisons/accommodation')
  return (
    <div className="panel-body">
      <Field>
        <FieldLabel>{m.security_unit_name()}</FieldLabel>
        <Input value={name} onChange={(e) => setName(e.target.value)} />
      </Field>
      <Field>
        <FieldLabel>{m.security_unit_kind()}</FieldLabel>
        <Select items={unitKinds.map((k) => ({ value: k, label: securityLabel(k) }))} value={kind} onValueChange={(v) => v && setKind(v)}>
          <SelectTrigger><SelectValue /></SelectTrigger>
          <SelectContent><SelectGroup>{unitKinds.map((k) => <SelectItem key={k} value={k}>{securityLabel(k)}</SelectItem>)}</SelectGroup></SelectContent>
        </Select>
      </Field>
      <Field>
        <FieldLabel>{m.security_unit_holds()}</FieldLabel>
        <Select items={unitHolds.map((k) => ({ value: k, label: securityLabel(k) }))} value={holds} onValueChange={(v) => v && setHolds(v)}>
          <SelectTrigger><SelectValue /></SelectTrigger>
          <SelectContent><SelectGroup>{unitHolds.map((k) => <SelectItem key={k} value={k}>{securityLabel(k)}</SelectItem>)}</SelectGroup></SelectContent>
        </Select>
      </Field>
      <Field>
        <FieldLabel>{m.security_unit_capacity_label()}</FieldLabel>
        <Input type="number" min={0} value={capacity} onChange={(e) => setCapacity(e.target.value)} />
      </Field>
      <Button disabled={create.isPending || !name.trim()} onClick={() => create.mutate({ name, kind, holds, capacity: capacity === '' ? null : Number(capacity) }, { onSuccess: onDone, onError: fail(m.security_could_not_record()) })}>
        {m.security_add_unit()}
      </Button>
    </div>
  )
}

function PlaceForm({ onDone }: { onDone: () => void }) {
  const { data: prisoners } = usePrisoners('')
  const units = useUnits()
  const [prisonerId, setPrisonerId] = useState('')
  const [unitId, setUnitId] = useState('')
  const place = useSecurityAction<{ prisonerId: string; unitId: string; reason: string | null }>('/api/prisons/accommodation/place')
  const held = prisoners.filter((p) => p.currentStatus === 'in_custody')
  return (
    <div className="panel-body">
      <Field>
        <FieldLabel>{m.security_prisoner()}</FieldLabel>
        <Select items={held.map((p) => ({ value: p.id, label: prisonerFullName(p) }))} value={prisonerId} onValueChange={(v) => v && setPrisonerId(v)}>
          <SelectTrigger><SelectValue placeholder={m.security_choose()} /></SelectTrigger>
          <SelectContent><SelectGroup>{held.map((p) => <SelectItem key={p.id} value={p.id}>{prisonerFullName(p)}</SelectItem>)}</SelectGroup></SelectContent>
        </Select>
      </Field>
      <Field>
        <FieldLabel>{m.security_unit_name()}</FieldLabel>
        <Select items={(units.data ?? []).map((u) => ({ value: u.id, label: u.name }))} value={unitId} onValueChange={(v) => v && setUnitId(v)}>
          <SelectTrigger><SelectValue placeholder={m.security_choose()} /></SelectTrigger>
          <SelectContent><SelectGroup>{(units.data ?? []).map((u) => <SelectItem key={u.id} value={u.id}>{u.name}</SelectItem>)}</SelectGroup></SelectContent>
        </Select>
      </Field>
      <Button disabled={place.isPending || !prisonerId || !unitId} onClick={() => place.mutate({ prisonerId, unitId, reason: null }, { onSuccess: () => { t.success(m.security_placed()); onDone() }, onError: fail(m.security_could_not_place()) })}>
        {m.security_place_prisoner()}
      </Button>
    </div>
  )
}

// ---- occurrences -----------------------------------------------------------

function OccurrencesTab({ rows }: { rows: Occurrence[] }) {
  const { can } = usePermissions()
  const [open, setOpen] = useState(false)
  const [reviewing, setReviewing] = useState<Occurrence | null>(null)
  return (
    <section className="flex flex-col gap-2">
      <div className="flex items-center justify-between">
        <h3>{m.security_occurrences_heading()}</h3>
        {can('security.manage') && (
          <Createpanel open={open} onOpenChange={setOpen} isDirty={false} trigger={<Button size="sm">{m.security_record_occurrence()}</Button>} headings={{ title: m.security_record_occurrence(), description: m.security_occurrence_help() }}>
            <OccurrenceForm onDone={() => setOpen(false)} />
          </Createpanel>
        )}
      </div>
      <Createpanel open={reviewing !== null} onOpenChange={(o) => !o && setReviewing(null)} isDirty={false} headings={{ title: m.security_review_occurrence(), description: reviewing?.summary ?? '' }}>
        {reviewing && <ReviewForm path={`/api/prisons/occurrences/${reviewing.id}/review`} requireNote={false} onDone={() => setReviewing(null)} />}
      </Createpanel>
      {rows.length === 0 ? (
        <p className="py-6 text-sm text-muted-foreground">{m.security_no_occurrences()}</p>
      ) : (
        <ul>
          {rows.map((o) => (
            <Row key={o.id}>
              <div className="flex flex-col">
                <span className="font-medium">
                  {securityLabel(o.kind)} · {format(o.occurredAt, 'PPp')}
                </span>
                <span>{o.summary}</span>
                <span className="text-muted-foreground">
                  {m.security_reported_by({ name: o.reportedBy })}
                  {o.reviewedAt ? ` · ${m.security_reviewed_by({ name: o.reviewedBy ?? '', note: o.reviewNote ?? '' })}` : ''}
                </span>
              </div>
              {!o.reviewedAt && can('security.review') && (
                <Button size="sm" variant="outline" onClick={() => setReviewing(o)}>
                  {m.security_review()}
                </Button>
              )}
            </Row>
          ))}
        </ul>
      )}
    </section>
  )
}

function OccurrenceForm({ onDone }: { onDone: () => void }) {
  const [kind, setKind] = useState<string>('other')
  const [summary, setSummary] = useState('')
  const [detail, setDetail] = useState('')
  const [when, setWhen] = useState(localNow())
  const record = useSecurityAction<{ occurredAt: number; kind: string; summary: string; detail: string | null; prisonerId: string | null }>('/api/prisons/occurrences')
  return (
    <div className="panel-body">
      <Field>
        <FieldLabel>{m.security_what_happened()}</FieldLabel>
        <Select items={occurrenceKinds.map((k) => ({ value: k, label: securityLabel(k) }))} value={kind} onValueChange={(v) => v && setKind(v)}>
          <SelectTrigger><SelectValue /></SelectTrigger>
          <SelectContent><SelectGroup>{occurrenceKinds.map((k) => <SelectItem key={k} value={k}>{securityLabel(k)}</SelectItem>)}</SelectGroup></SelectContent>
        </Select>
      </Field>
      <Field>
        <FieldLabel>{m.security_when()}</FieldLabel>
        <Input type="datetime-local" value={when} onChange={(e) => setWhen(e.target.value)} />
      </Field>
      <Field>
        <FieldLabel>{m.security_summary()}</FieldLabel>
        <Input value={summary} onChange={(e) => setSummary(e.target.value)} />
      </Field>
      <Field>
        <FieldLabel>{m.security_detail_optional()}</FieldLabel>
        <Textarea value={detail} onChange={(e) => setDetail(e.target.value)} />
      </Field>
      <Button
        disabled={record.isPending || !summary.trim()}
        onClick={() => record.mutate({ occurredAt: new Date(when).getTime(), kind, summary, detail: detail || null, prisonerId: null }, { onSuccess: () => { t.success(m.security_occurrence_recorded()); onDone() }, onError: fail(m.security_could_not_record()) })}
      >
        {m.security_record_occurrence()}
      </Button>
    </div>
  )
}

// ---- handovers -------------------------------------------------------------

function HandoversTab({ rows }: { rows: Handover[] }) {
  const { can } = usePermissions()
  const [open, setOpen] = useState(false)
  const take = useSecurityAction<{ id: string }>((v) => `/api/prisons/handovers/${v.id}/acknowledge`)
  return (
    <section className="flex flex-col gap-2">
      <div className="flex items-center justify-between">
        <h3>{m.security_handovers_heading()}</h3>
        {can('security.manage') && (
          <Createpanel open={open} onOpenChange={setOpen} isDirty={false} trigger={<Button size="sm">{m.security_write_handover()}</Button>} headings={{ title: m.security_write_handover(), description: m.security_handover_help() }}>
            <HandoverForm onDone={() => setOpen(false)} />
          </Createpanel>
        )}
      </div>
      {rows.length === 0 ? (
        <p className="py-6 text-sm text-muted-foreground">{m.security_no_handovers()}</p>
      ) : (
        <ul>
          {rows.map((h) => (
            <Row key={h.id}>
              <div className="flex max-w-xl flex-col">
                <span className="font-medium">
                  {h.shiftLabel ? `${h.shiftLabel} · ` : ''}
                  {format(h.handedOverAt, 'PPp')}
                </span>
                <span className="whitespace-pre-wrap">{h.notes}</span>
                <span className="text-muted-foreground">
                  {m.security_from_officer({ name: h.fromOfficer })}
                  {h.acknowledgedAt ? ` · ${m.security_taken_over_by({ name: h.acknowledgedBy ?? '' })}` : ''}
                </span>
              </div>
              {!h.acknowledgedAt && can('security.manage') && (
                <Button size="sm" variant="outline" disabled={take.isPending} onClick={() => take.mutate({ id: h.id }, { onError: fail(m.security_could_not_record()) })}>
                  {m.security_take_over()}
                </Button>
              )}
            </Row>
          ))}
        </ul>
      )}
    </section>
  )
}

function HandoverForm({ onDone }: { onDone: () => void }) {
  const [label, setLabel] = useState('')
  const [notes, setNotes] = useState('')
  const record = useSecurityAction<{ shiftLabel: string | null; notes: string }>('/api/prisons/handovers')
  return (
    <div className="panel-body">
      <Field>
        <FieldLabel>{m.security_shift_optional()}</FieldLabel>
        <Input value={label} onChange={(e) => setLabel(e.target.value)} />
      </Field>
      <Field>
        <FieldLabel>{m.security_handover_notes()}</FieldLabel>
        <Textarea value={notes} onChange={(e) => setNotes(e.target.value)} />
      </Field>
      <Button disabled={record.isPending || !notes.trim()} onClick={() => record.mutate({ shiftLabel: label || null, notes }, { onSuccess: () => { t.success(m.security_handover_recorded()); onDone() }, onError: fail(m.security_could_not_record()) })}>
        {m.security_write_handover()}
      </Button>
    </div>
  )
}
