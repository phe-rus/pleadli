import { ChoiceSelect } from '@/components/choice-select'
import { ApiError } from '@/lib/api'
import * as m from '@/paraglide/messages'
import { Button } from '@pleadli/ui/button'
import { Checkbox } from '@pleadli/ui/checkbox'
import { DrawerFooter } from '@pleadli/ui/drawer'
import { Input } from '@pleadli/ui/input'
import { Textarea } from '@pleadli/ui/textarea'
import { t } from '@pleadli/ui/goey-toaster'
import { useEffect, useState } from 'react'
import { useCreateMatter } from './queries'
import { adviceFrom, categoriesFor, categoryLabel, channelLabel, channels, complaintFrom, fromLabel, type MatterKind } from './schema'

const noon = (day: string) => (day ? new Date(`${day}T12:00:00`).getTime() : undefined)
const today = () => new Date().toLocaleDateString('en-CA')
const field = 'flex min-w-0 flex-col gap-1'
const label = 'text-xs text-muted-foreground'
const selectClass = 'h-9 rounded-lg border border-input bg-transparent px-2 text-sm'

/** Records a complaint or a request for advice. Only what it is about is needed: a complaint made orally, or by someone who will
 * not give a name, is still recorded, and the rest can be added whenever it becomes known. */
export function MatterForm({ kind, onDirtyChange, onDone }: { kind: MatterKind; onDirtyChange: (dirty: boolean) => void; onDone: (id: string) => void }) {
  const create = useCreateMatter()
  const [v, setV] = useState({
    subject: '', details: '', fromRole: '', fromName: '', fromAge: '', fromSex: '', fromContact: '', channel: '', receivedOn: today(), policeStation: '', policeReference: '', accusedName: '', category: '', dueOn: '', confidential: false,
  })
  const set = (patch: Partial<typeof v>) => setV((x) => ({ ...x, ...patch }))
  const [more, setMore] = useState(false)
  useEffect(() => onDirtyChange(!!(v.subject || v.details || v.fromName)), [v.subject, v.details, v.fromName, onDirtyChange])
  const roles = kind === 'complaint' ? complaintFrom : adviceFrom

  return (
    <form
      className="panel-body @container min-w-0"
      onSubmit={(e) => {
        e.preventDefault()
        if (!v.subject.trim()) return
        create.mutate(
          {
            kind,
            subject: v.subject,
            details: v.details || null,
            fromRole: v.fromRole || null,
            fromName: v.fromName || null,
            fromAge: v.fromAge ? Number(v.fromAge) : null,
            fromSex: v.fromSex || null,
            fromContact: v.fromContact || null,
            channel: v.channel || null,
            receivedAt: noon(v.receivedOn),
            policeStation: v.policeStation || null,
            policeReference: v.policeReference || null,
            accusedName: v.accusedName || null,
            category: v.category || null,
            dueAt: noon(v.dueOn) ?? null,
            confidential: v.confidential,
          },
          { onSuccess: (d) => onDone(d.id), onError: (err) => t.error(m["matter.record_failed"](), { description: err instanceof ApiError ? err.message : m["common.try_again"]() }) },
        )
      }}
    >
      <label className={field}>
        <span className={label}>{kind === 'complaint' ? m["matter.f.subject_complaint"]() : m["matter.f.subject_advice"]()}</span>
        <Input autoFocus value={v.subject} onChange={(e) => set({ subject: e.target.value })} />
      </label>
      <div className="grid min-w-0 gap-3 @lg:grid-cols-2">
        <label className={field}>
          <span className={label}>{m["matter.f.from_role"]()}</span>
          <ChoiceSelect className={selectClass} value={v.fromRole} onChange={(e) => set({ fromRole: e.target.value })}>
            <option value="" />
            {roles.map((r) => <option key={r} value={r}>{fromLabel(r)}</option>)}
          </ChoiceSelect>
        </label>
        <label className={field}>
          <span className={label}>{kind === 'complaint' ? m["matter.f.from_name_complaint"]() : m["matter.f.from_name_advice"]()}</span>
          <Input value={v.fromName} onChange={(e) => set({ fromName: e.target.value })} />
        </label>
        <label className={field}>
          <span className={label}>{m["matter.f.channel"]()}</span>
          <ChoiceSelect className={selectClass} value={v.channel} onChange={(e) => set({ channel: e.target.value })}>
            <option value="" />
            {channels.map((c) => <option key={c} value={c}>{channelLabel(c)}</option>)}
          </ChoiceSelect>
        </label>
        <label className={field}>
          <span className={label}>{m["matter.f.received_on"]()}</span>
          <Input type="date" value={v.receivedOn} onChange={(e) => set({ receivedOn: e.target.value })} />
        </label>
      </div>
      <label className="flex items-start gap-2 text-sm">
        <Checkbox checked={v.confidential} onCheckedChange={(c) => set({ confidential: c === true })} className="mt-0.5" />
        <span>
          {kind === 'complaint' ? m["matter.f.confidential_complaint"]() : m["matter.f.confidential_advice"]()}
          <span className="block text-xs text-muted-foreground">{m["matter.f.confidential_hint"]()}</span>
        </span>
      </label>
      <button type="button" onClick={() => setMore((x) => !x)} aria-expanded={more} className="w-fit cursor-pointer text-sm text-primary">
        {more ? m["matter.f.fewer"]() : m["matter.f.more"]()}
      </button>
      {more && (
        <div className="grid min-w-0 gap-3 @lg:grid-cols-2">
          <label className={field}>
            <span className={label}>{m["matter.f.police_station"]()}</span>
            <Input value={v.policeStation} onChange={(e) => set({ policeStation: e.target.value })} />
          </label>
          <label className={field}>
            <span className={label}>{m["matter.f.police_reference"]()}</span>
            <Input value={v.policeReference} onChange={(e) => set({ policeReference: e.target.value })} />
          </label>
          <label className={field}>
            <span className={label}>{m["matter.f.accused"]()}</span>
            <Input value={v.accusedName} onChange={(e) => set({ accusedName: e.target.value })} />
          </label>
          <label className={field}>
            <span className={label}>{m["matter.f.category"]()}</span>
            <ChoiceSelect className={selectClass} value={v.category} onChange={(e) => set({ category: e.target.value })}>
              <option value="" />
              {categoriesFor(kind).map((c) => <option key={c} value={c}>{categoryLabel(c)}</option>)}
            </ChoiceSelect>
          </label>
          {kind === 'complaint' && (
            <>
              <label className={field}>
                <span className={label}>{m["matter.f.age"]()}</span>
                <Input inputMode="numeric" value={v.fromAge} onChange={(e) => set({ fromAge: e.target.value.replace(/\D/g, '').slice(0, 3) })} />
              </label>
              <label className={field}>
                <span className={label}>{m["matter.f.sex"]()}</span>
                <Input value={v.fromSex} onChange={(e) => set({ fromSex: e.target.value })} />
              </label>
            </>
          )}
          <label className={field}>
            <span className={label}>{m["matter.f.contact"]()}</span>
            <Input value={v.fromContact} onChange={(e) => set({ fromContact: e.target.value })} />
          </label>
          <label className={field}>
            <span className={label}>{m["matter.f.due_on"]()}</span>
            <Input type="date" value={v.dueOn} onChange={(e) => set({ dueOn: e.target.value })} />
          </label>
          <label className={`${field} @lg:col-span-2`}>
            <span className={label}>{m["matter.f.details"]()}</span>
            <Textarea rows={4} value={v.details} onChange={(e) => set({ details: e.target.value })} />
          </label>
        </div>
      )}
      <DrawerFooter className="flex-row justify-end">
        <Button type="submit" disabled={!v.subject.trim() || create.isPending}>
          {m["matter.f.save"]()}
        </Button>
      </DrawerFooter>
    </form>
  )
}
