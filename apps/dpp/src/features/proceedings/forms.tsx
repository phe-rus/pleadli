import { ChoiceSelect } from '@/components/choice-select'
import { ApiError } from '@/lib/api'
import * as m from '@/paraglide/messages'
import { Button } from '@pleadli/ui/button'
import { t } from '@pleadli/ui/goey-toaster'
import { Input } from '@pleadli/ui/input'
import { Textarea } from '@pleadli/ui/textarea'
import { useState, type ReactNode } from 'react'
import { useAdvancePlea, useRecordOutcome, useSaveAppeal, useStartPlea, useUpdatePlea, outcomeKinds, type AppealDetails, type CourtOutcome, type PleaNegotiation } from './data'

export const dayToMs = (day: string) => (day ? new Date(`${day}T12:00:00`).getTime() : undefined)
export const msToDay = (ms: number | null | undefined) => (ms ? new Date(ms - new Date(ms).getTimezoneOffset() * 60_000).toISOString().slice(0, 10) : '')
const today = () => msToDay(Date.now())
const say = (e: unknown) => (e instanceof ApiError ? e.message : m["common.try_again"]())

export function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <label className="flex flex-col gap-1 text-sm">
      <span className="font-medium">{label}</span>
      {children}
    </label>
  )
}

const stamp = (d: string) => (d ? new Date(`${d}T12:00:00`).getTime() : null)

/** Opens a negotiation: who began it, and when. Nothing else is known yet. */
export function StartPleaForm({ fileId, close }: { fileId: string; close: () => void }) {
  const start = useStartPlea(fileId)
  const [by, setBy] = useState('prosecution')
  const [day, setDay] = useState(today())
  return (
    <form
      className="flex flex-col gap-4 px-4"
      onSubmit={(e) => {
        e.preventDefault()
        start.mutate({ initiatedBy: by, startedAt: dayToMs(day) }, { onSuccess: close, onError: (er) => t.error(m["proc.failed"](), { description: say(er) }) })
      }}
    >
      <Row label={m["proc.begun_by"]()}>
        <ChoiceSelect value={by} onChange={(e) => setBy(e.target.value)}>
          <option value="prosecution">{m["proc.by_prosecution"]()}</option>
          <option value="accused">{m["proc.by_accused"]()}</option>
          <option value="advocate">{m["proc.by_advocate"]()}</option>
        </ChoiceSelect>
      </Row>
      <Row label={m["proc.begun_on"]()}>
        <Input type="date" value={day} max={today()} onChange={(e) => setDay(e.target.value)} />
      </Row>
      <Button type="submit" disabled={start.isPending}>{m["proc.start"]()}</Button>
    </form>
  )
}

/** The terms and what surrounds them. Any of it may be left empty until it is known. */
export function PleaTermsForm({ fileId, n, close }: { fileId: string; n: PleaNegotiation; close: () => void }) {
  const update = useUpdatePlea(fileId)
  const locked = n.status === 'agreed' || n.status === 'with_court'
  const [f, setF] = useState({
    termsCharges: n.termsCharges ?? '', termsSentence: n.termsSentence ?? '', termsCooperation: n.termsCooperation ?? '', agreedFacts: n.agreedFacts ?? '',
    aggravating: n.aggravating ?? '', mitigating: n.mitigating ?? '', advocateName: n.advocateName ?? '', victimViews: n.victimViews ?? '',
    disclosedAt: msToDay(n.disclosedAt), victimConsultedAt: msToDay(n.victimConsultedAt),
  })
  const set = (k: keyof typeof f) => (e: { target: { value: string } }) => setF({ ...f, [k]: e.target.value })
  const text = (k: keyof typeof f, label: string, hint?: string, disabled = locked) => (
    <Row label={label}>
      <Textarea rows={2} value={f[k]} disabled={disabled} onChange={set(k)} />
      {hint && <span className="text-xs text-muted-foreground">{hint}</span>}
    </Row>
  )
  return (
    <form
      className="flex flex-col gap-4 px-4 pb-4"
      onSubmit={(e) => {
        e.preventDefault()
        const input = locked
          ? { advocateName: f.advocateName, victimViews: f.victimViews, disclosedAt: stamp(f.disclosedAt), victimConsultedAt: stamp(f.victimConsultedAt) }
          : { ...f, disclosedAt: stamp(f.disclosedAt), victimConsultedAt: stamp(f.victimConsultedAt) }
        update.mutate({ id: n.id, input }, { onSuccess: close, onError: (er) => t.error(m["proc.failed"](), { description: say(er) }) })
      }}
    >
      {locked && <p className="text-sm text-muted-foreground">{m["proc.terms_fixed"]()}</p>}
      {text('termsCharges', m["proc.terms_charges"](), m["proc.terms_charges_hint"]())}
      {text('termsSentence', m["proc.terms_sentence"](), m["proc.terms_sentence_hint"]())}
      {text('termsCooperation', m["proc.terms_cooperation"]())}
      {text('agreedFacts', m["proc.agreed_facts"]())}
      {text('aggravating', m["proc.aggravating"]())}
      {text('mitigating', m["proc.mitigating"]())}
      <Row label={m["proc.advocate"]()}>
        <Input value={f.advocateName} onChange={set('advocateName')} />
      </Row>
      <Row label={m["proc.disclosed_on"]()}>
        <Input type="date" value={f.disclosedAt} max={today()} onChange={set('disclosedAt')} />
      </Row>
      <Row label={m["proc.victim_consulted_on"]()}>
        <Input type="date" value={f.victimConsultedAt} max={today()} onChange={set('victimConsultedAt')} />
      </Row>
      <Row label={m["proc.victim_views"]()}>
        <Textarea rows={2} value={f.victimViews} onChange={set('victimViews')} />
      </Row>
      <Button type="submit" disabled={update.isPending}>{m["proc.save"]()}</Button>
    </form>
  )
}

export type Step = 'agreed' | 'with_court' | 'accepted' | 'rejected' | 'withdrawn'

/** The next stage of a negotiation, with only what that stage stands on. */
export function PleaStepForm({ fileId, n, step, close }: { fileId: string; n: PleaNegotiation; step: Step; close: () => void }) {
  const advance = useAdvancePlea(fileId)
  const update = useUpdatePlea(fileId)
  const [day, setDay] = useState(today())
  const [explainedBy, setExplainedBy] = useState(n.explainedBy ?? '')
  const [officer, setOfficer] = useState(n.judicialOfficer ?? '')
  const [reasons, setReasons] = useState('')
  const [who, setWho] = useState('')
  const submit = async () => {
    try {
      if (step === 'agreed') await update.mutateAsync({ id: n.id, input: { explainedBy, explainedAt: stamp(day) } })
      await advance.mutateAsync({ id: n.id, input: { to: step, at: dayToMs(day), judicialOfficer: officer || undefined, reasons: reasons || undefined, withdrawnBy: who || undefined } })
      close()
    } catch (er) {
      t.error(m["proc.failed"](), { description: say(er) })
    }
  }
  return (
    <form className="flex flex-col gap-4 px-4" onSubmit={(e) => { e.preventDefault(); void submit() }}>
      <Row label={m["proc.on_date"]()}>
        <Input type="date" value={day} max={today()} onChange={(e) => setDay(e.target.value)} />
      </Row>
      {step === 'agreed' && (
        <Row label={m["proc.explained_by"]()}>
          <ChoiceSelect value={explainedBy} onChange={(e) => setExplainedBy(e.target.value)}>
            <option value="">{m["proc.choose"]()}</option>
            <option value="advocate">{m["proc.by_advocate_explained"]()}</option>
            <option value="justice_of_peace">{m["proc.by_jp"]()}</option>
          </ChoiceSelect>
          <span className="text-xs text-muted-foreground">{m["proc.explained_hint"]()}</span>
        </Row>
      )}
      {(step === 'with_court' || step === 'accepted' || step === 'rejected') && (
        <Row label={m["proc.judicial_officer"]()}>
          <Input value={officer} onChange={(e) => setOfficer(e.target.value)} />
        </Row>
      )}
      {(step === 'accepted' || step === 'rejected') && (
        <Row label={m["proc.court_reasons"]()}>
          <Textarea rows={3} value={reasons} onChange={(e) => setReasons(e.target.value)} />
        </Row>
      )}
      {step === 'withdrawn' && (
        <Row label={m["proc.withdrawn_by"]()}>
          <ChoiceSelect value={who} onChange={(e) => setWho(e.target.value)}>
            <option value="">{m["proc.choose"]()}</option>
            <option value="prosecution">{m["proc.by_prosecution_w"]()}</option>
            <option value="accused">{m["proc.by_accused_w"]()}</option>
          </ChoiceSelect>
        </Row>
      )}
      <Button type="submit" disabled={advance.isPending}>{m["proc.confirm"]()}</Button>
    </form>
  )
}

/** The court's own decision, written down as the court gave it. */
export function OutcomeForm({ fileId, lastCourt, close }: { fileId: string; lastCourt?: string; close: () => void }) {
  const record = useRecordOutcome(fileId)
  const [kind, setKind] = useState<string>('acquittal')
  const [day, setDay] = useState(today())
  const [court, setCourt] = useState(lastCourt ?? '')
  const [number, setNumber] = useState('')
  const [detail, setDetail] = useState('')
  return (
    <form
      className="flex flex-col gap-4 px-4"
      onSubmit={(e) => {
        e.preventDefault()
        record.mutate({ kind, decidedOn: dayToMs(day) ?? Date.now(), court, caseNumber: number, detail }, { onSuccess: close, onError: (er) => t.error(m["proc.failed"](), { description: say(er) }) })
      }}
    >
      <Row label={m["proc.outcome_kind"]()}>
        <ChoiceSelect value={kind} onChange={(e) => setKind(e.target.value)}>
          {outcomeKinds.map((k) => (
            <option key={k} value={k}>{outcomeLabel(k)}</option>
          ))}
        </ChoiceSelect>
      </Row>
      <Row label={m["proc.decided_on"]()}>
        <Input type="date" value={day} max={today()} onChange={(e) => setDay(e.target.value)} />
      </Row>
      <Row label={m["proc.court"]()}>
        <Input value={court} onChange={(e) => setCourt(e.target.value)} />
      </Row>
      <Row label={m["proc.case_number"]()}>
        <Input value={number} onChange={(e) => setNumber(e.target.value)} />
      </Row>
      <Row label={m["proc.outcome_detail"]()}>
        <Textarea rows={3} value={detail} onChange={(e) => setDetail(e.target.value)} />
      </Row>
      <Button type="submit" disabled={record.isPending || !court.trim()}>{m["proc.record"]()}</Button>
    </form>
  )
}

export const outcomeLabel = (k: string) =>
  (({ conviction: m["proc.o_conviction"], acquittal: m["proc.o_acquittal"], sentence: m["proc.o_sentence"], dismissed: m["proc.o_dismissed"], discharged: m["proc.o_discharged"], order: m["proc.o_order"] }) as Record<string, () => string>)[k]?.() ?? k

/** What this appeal or revision is about: which decision of which court, who brings it, and how it ended. */
export function AppealForm({ fileId, current, outcomes, close }: { fileId: string; current: AppealDetails | null | undefined; outcomes: (CourtOutcome & { fileTitle?: string })[]; close: () => void }) {
  const save = useSaveAppeal(fileId)
  const [f, setF] = useState({
    appellant: current?.appellant ?? 'state', against: current?.against ?? 'acquittal', outcomeId: current?.outcomeId ?? '', decisionDate: msToDay(current?.decisionDate),
    courtBelow: current?.courtBelow ?? '', caseBelow: current?.caseBelow ?? '', appealCourt: current?.appealCourt ?? '', appealCaseNumber: current?.appealCaseNumber ?? '',
    noticeFiledAt: msToDay(current?.noticeFiledAt), grounds: current?.grounds ?? '', result: current?.result ?? '', resultAt: msToDay(current?.resultAt), resultNote: current?.resultNote ?? '',
  })
  const set = (k: keyof typeof f) => (e: { target: { value: string } }) => setF({ ...f, [k]: e.target.value })
  const pickOutcome = (id: string) => {
    const o = outcomes.find((x) => x.id === id)
    setF({ ...f, outcomeId: id, ...(o ? { decisionDate: msToDay(o.decidedOn), courtBelow: o.court, caseBelow: o.caseNumber ?? f.caseBelow, against: ['conviction', 'acquittal', 'sentence', 'order'].includes(o.kind) ? o.kind : f.against } : {}) })
  }
  return (
    <form
      className="flex flex-col gap-4 px-4 pb-4"
      onSubmit={(e) => {
        e.preventDefault()
        save.mutate(
          { appellant: f.appellant, against: f.against, outcomeId: f.outcomeId || null, decisionDate: stamp(f.decisionDate), courtBelow: f.courtBelow, caseBelow: f.caseBelow, appealCourt: f.appealCourt, appealCaseNumber: f.appealCaseNumber, noticeFiledAt: stamp(f.noticeFiledAt), grounds: f.grounds, result: f.result || null, resultAt: stamp(f.resultAt), resultNote: f.resultNote },
          { onSuccess: close, onError: (er) => t.error(m["proc.failed"](), { description: say(er) }) },
        )
      }}
    >
      <Row label={m["proc.appellant"]()}>
        <ChoiceSelect value={f.appellant} onChange={set('appellant')}>
          <option value="state">{m["proc.a_state"]()}</option>
          <option value="accused">{m["proc.a_accused"]()}</option>
          <option value="other">{m["proc.a_other"]()}</option>
        </ChoiceSelect>
      </Row>
      <Row label={m["proc.against"]()}>
        <ChoiceSelect value={f.against} onChange={set('against')}>
          {['conviction', 'acquittal', 'sentence', 'order', 'other'].map((k) => (
            <option key={k} value={k}>{k === 'other' ? m["proc.o_other"]() : outcomeLabel(k)}</option>
          ))}
        </ChoiceSelect>
      </Row>
      <Row label={m["proc.decision_appealed"]()}>
        <ChoiceSelect value={f.outcomeId} onChange={(e) => pickOutcome(e.target.value)}>
          <option value="">{outcomes.length ? m["proc.choose"]() : m["proc.none_recorded"]()}</option>
          {outcomes.map((o) => (
            <option key={o.id} value={o.id}>{`${outcomeLabel(o.kind)}, ${msToDay(o.decidedOn)}, ${o.court}`}</option>
          ))}
        </ChoiceSelect>
        <span className="text-xs text-muted-foreground">{m["proc.decision_hint"]()}</span>
      </Row>
      <Row label={m["proc.decision_date"]()}><Input type="date" value={f.decisionDate} onChange={set('decisionDate')} /></Row>
      <Row label={m["proc.court_below"]()}><Input value={f.courtBelow} onChange={set('courtBelow')} /></Row>
      <Row label={m["proc.case_below"]()}><Input value={f.caseBelow} onChange={set('caseBelow')} /></Row>
      <Row label={m["proc.appeal_court"]()}><Input value={f.appealCourt} onChange={set('appealCourt')} /></Row>
      <Row label={m["proc.appeal_case_number"]()}><Input value={f.appealCaseNumber} onChange={set('appealCaseNumber')} /></Row>
      <Row label={m["proc.notice_filed"]()}><Input type="date" value={f.noticeFiledAt} onChange={set('noticeFiledAt')} /></Row>
      <Row label={m["proc.grounds"]()}><Textarea rows={4} value={f.grounds} onChange={set('grounds')} /></Row>
      <Row label={m["proc.result"]()}>
        <ChoiceSelect value={f.result} onChange={set('result')}>
          <option value="">{m["proc.pending"]()}</option>
          {['allowed', 'dismissed', 'varied', 'withdrawn', 'abandoned'].map((k) => (
            <option key={k} value={k}>{resultLabel(k)}</option>
          ))}
        </ChoiceSelect>
      </Row>
      {f.result && (
        <>
          <Row label={m["proc.result_on"]()}><Input type="date" value={f.resultAt} onChange={set('resultAt')} /></Row>
          <Row label={m["proc.result_note"]()}><Textarea rows={2} value={f.resultNote} onChange={set('resultNote')} /></Row>
        </>
      )}
      <Button type="submit" disabled={save.isPending}>{m["proc.save"]()}</Button>
    </form>
  )
}

export const resultLabel = (k: string) =>
  (({ allowed: m["proc.r_allowed"], dismissed: m["proc.r_dismissed"], varied: m["proc.r_varied"], withdrawn: m["proc.r_withdrawn"], abandoned: m["proc.r_abandoned"] }) as Record<string, () => string>)[k]?.() ?? k
