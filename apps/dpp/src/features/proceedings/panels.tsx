import { PanelButton } from '@/components/add-panel'
import { EmptyNote } from '@/components/planned'
import { Tag } from '@/components/status-tag'
import { formatDate } from '@/lib/dates'
import { listFileLinks } from '@/features/prosecution-files/data'
import { useQuery } from '@tanstack/react-query'
import * as m from '@/paraglide/messages'
import { Button } from '@pleadli/ui/button'
import { t } from '@pleadli/ui/goey-toaster'
import { useAdvancePlea, useAppeal, useOutcomes, usePleas, type PleaNegotiation } from './data'
import { AppealForm, OutcomeForm, outcomeLabel, PleaStepForm, PleaTermsForm, resultLabel, StartPleaForm, type Step } from './forms'

export const pleaStatusLabel = (s: string) =>
  (
    ({
      negotiating: m["proc.s_negotiating"],
      terms_proposed: m["proc.s_terms_proposed"],
      agreed: m["proc.s_agreed"],
      with_court: m["proc.s_with_court"],
      accepted: m["proc.s_accepted"],
      rejected: m["proc.s_rejected"],
      withdrawn: m["proc.s_withdrawn"],
    }) as Record<string, () => string>
  )[s]?.() ?? s

const byWord = (v: string) => (({ prosecution: m["proc.by_prosecution"], accused: m["proc.by_accused"], advocate: m["proc.by_advocate"] }) as Record<string, () => string>)[v]?.() ?? v

function Fact({ label, value }: { label: string; value: string | null | undefined }) {
  if (!value) return null
  return (
    <div className="flex flex-col gap-0.5 text-sm">
      <span className="text-xs text-muted-foreground">{label}</span>
      <span className="whitespace-pre-line">{value}</span>
    </div>
  )
}

function PleaCard({ fileId, n }: { fileId: string; n: PleaNegotiation }) {
  const advance = useAdvancePlea(fileId)
  const live = !['accepted', 'rejected', 'withdrawn'].includes(n.status)
  const step = (s: Step, label: string, variant: 'default' | 'secondary' | 'ghost' = 'secondary') => (
    <PanelButton key={s} label={label} title={label} description={m["proc.step_description"]()} variant={variant} icon={false}>
      {({ close }) => <PleaStepForm fileId={fileId} n={n} step={s} close={close} />}
    </PanelButton>
  )
  return (
    <section className="flex flex-col gap-3 rounded-2xl bg-card p-5 ring-1 ring-border/60">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <h3 className="text-base font-semibold">{m["proc.negotiation"]()}</h3>
          <Tag tone={n.status === 'accepted' ? 'done' : live ? 'open' : 'neutral'}>{pleaStatusLabel(n.status)}</Tag>
        </div>
        <span className="text-xs text-muted-foreground">{m["proc.begun_line"]({ who: byWord(n.initiatedBy), date: formatDate(n.startedAt) })}</span>
      </div>
      {live && n.status !== 'with_court' && <p className="text-xs text-muted-foreground">{m["proc.not_a_plea"]()}</p>}
      <div className="grid gap-3 sm:grid-cols-2">
        <Fact label={m["proc.terms_charges"]()} value={n.termsCharges} />
        <Fact label={m["proc.terms_sentence"]()} value={n.termsSentence} />
        <Fact label={m["proc.terms_cooperation"]()} value={n.termsCooperation} />
        <Fact label={m["proc.agreed_facts"]()} value={n.agreedFacts} />
        <Fact label={m["proc.aggravating"]()} value={n.aggravating} />
        <Fact label={m["proc.mitigating"]()} value={n.mitigating} />
        <Fact label={m["proc.advocate"]()} value={n.advocateName} />
        <Fact label={m["proc.disclosed_on"]()} value={n.disclosedAt ? formatDate(n.disclosedAt) : null} />
        <Fact label={m["proc.victim_consulted_on"]()} value={n.victimConsultedAt ? `${formatDate(n.victimConsultedAt)}${n.victimViews ? `. ${n.victimViews}` : ''}` : n.victimViews} />
        <Fact label={m["proc.explained_by"]()} value={n.explainedBy ? `${n.explainedBy === 'advocate' ? m["proc.by_advocate_explained"]() : m["proc.by_jp"]()}${n.explainedAt ? `, ${formatDate(n.explainedAt)}` : ''}` : null} />
        <Fact label={m["proc.agreed_on"]()} value={n.agreedAt ? formatDate(n.agreedAt) : null} />
        <Fact label={m["proc.court_told_on"]()} value={n.courtInformedAt ? `${formatDate(n.courtInformedAt)}${n.judicialOfficer ? `, ${n.judicialOfficer}` : ''}` : null} />
        <Fact label={m["proc.court_decided_on"]()} value={n.courtDecidedAt ? `${pleaStatusLabel(n.status)}, ${formatDate(n.courtDecidedAt)}${n.courtReasons ? `. ${n.courtReasons}` : ''}` : null} />
        <Fact label={m["proc.withdrawn_line"]()} value={n.withdrawnAt ? `${n.withdrawnBy === 'accused' ? m["proc.by_accused_w"]() : m["proc.by_prosecution_w"]()}, ${formatDate(n.withdrawnAt)}` : null} />
      </div>
      {live && (
        <div className="flex flex-wrap gap-2 pt-1">
          <PanelButton label={m["proc.edit_terms"]()} title={m["proc.edit_terms"]()} description={m["proc.terms_description"]()} icon={false}>
            {({ close }) => <PleaTermsForm fileId={fileId} n={n} close={close} />}
          </PanelButton>
          {n.status === 'negotiating' && (
            <Button size="sm" disabled={advance.isPending} onClick={() => advance.mutate({ id: n.id, input: { to: 'terms_proposed' } }, { onError: (e) => t.error(m["proc.failed"](), { description: e instanceof Error ? e.message : '' }) })}>
              {m["proc.propose"]()}
            </Button>
          )}
          {n.status === 'terms_proposed' && step('agreed', m["proc.record_agreed"](), 'default')}
          {n.status === 'agreed' && step('with_court', m["proc.record_with_court"](), 'default')}
          {n.status === 'with_court' && step('accepted', m["proc.record_accepted"](), 'default')}
          {n.status === 'with_court' && step('rejected', m["proc.record_rejected"]())}
          {step('withdrawn', m["proc.withdraw"](), 'ghost')}
        </div>
      )}
    </section>
  )
}

/** Plea negotiations on this file, newest first. A negotiation is not a plea and not the end of the prosecution. */
export function PleaPanel({ fileId }: { fileId: string }) {
  const { data: pleas = [] } = usePleas(fileId)
  const open = pleas.some((p) => !['accepted', 'rejected', 'withdrawn'].includes(p.status))
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="max-w-prose text-sm text-muted-foreground">{m["proc.plea_intro"]()}</p>
        {!open && (
          <PanelButton label={m["proc.start"]()} title={m["proc.start"]()} description={m["proc.start_description"]()}>
            {({ close }) => <StartPleaForm fileId={fileId} close={close} />}
          </PanelButton>
        )}
      </div>
      {pleas.length === 0 ? <EmptyNote>{m["proc.no_plea"]()}</EmptyNote> : [...pleas].reverse().map((p) => <PleaCard key={p.id} fileId={fileId} n={p} />)}
    </div>
  )
}

/** What the court itself decided on this prosecution: recorded here, never decided here. */
export function OutcomesPanel({ fileId, lastCourt }: { fileId: string; lastCourt?: string }) {
  const { data: outcomes = [] } = useOutcomes(fileId)
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="max-w-prose text-sm text-muted-foreground">{m["proc.outcomes_intro"]()}</p>
        <PanelButton label={m["proc.record"]()} title={m["proc.record"]()} description={m["proc.record_description"]()}>
          {({ close }) => <OutcomeForm fileId={fileId} lastCourt={lastCourt} close={close} />}
        </PanelButton>
      </div>
      {outcomes.length === 0 ? (
        <EmptyNote>{m["proc.no_outcomes"]()}</EmptyNote>
      ) : (
        <ol className="flex list-none flex-col divide-y divide-border/60 p-0">
          {[...outcomes].reverse().map((o) => (
            <li key={o.id} className="flex flex-col gap-0.5 py-2 text-sm">
              <span><b className="font-semibold">{outcomeLabel(o.kind)}</b>, {formatDate(o.decidedOn)}. {o.court}{o.caseNumber ? `, ${o.caseNumber}` : ''}</span>
              {o.detail && <span className="text-muted-foreground">{o.detail}</span>}
            </li>
          ))}
        </ol>
      )}
    </div>
  )
}

/** For an appeal or a revision file: which decision of which court it is against. */
export function AppealPanel({ fileId, kind }: { fileId: string; kind: 'appeal' | 'revision' }) {
  const { data: details } = useAppeal(fileId, true)
  const { data: linked = [] } = useQuery({ queryKey: ['prosecution-files', 'links', fileId] as const, queryFn: () => listFileLinks(fileId) })
  // The decisions it can be against are those recorded on the trial file this one is linked to.
  const trial = linked.find((l) => l.relation === 'trial') ?? linked.find((l) => l.kind === 'perusal')
  const { data: outcomes = [] } = useOutcomes(trial?.fileId ?? '')
  const row = (label: string, value: string | null | undefined) => <Fact label={label} value={value} />
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="max-w-prose text-sm text-muted-foreground">{kind === 'appeal' ? m["proc.appeal_intro"]() : m["proc.revision_intro"]()}</p>
        <PanelButton label={details ? m["proc.edit_details"]() : m["proc.add_details"]()} title={kind === 'appeal' ? m["proc.appeal_details"]() : m["proc.revision_details"]()} description={m["proc.details_description"]()} icon={!details}>
          {({ close }) => <AppealForm fileId={fileId} current={details} outcomes={outcomes} close={close} />}
        </PanelButton>
      </div>
      {!trial && <EmptyNote>{m["proc.link_trial_first"]()}</EmptyNote>}
      {!details ? (
        <EmptyNote>{m["proc.no_appeal_details"]()}</EmptyNote>
      ) : (
        <section className="flex flex-col gap-3 rounded-2xl bg-card p-5 ring-1 ring-border/60">
          <div className="flex items-center gap-2">
            <h3 className="text-base font-semibold">{m["proc.about"]()}</h3>
            <Tag tone={details.result ? 'done' : 'open'}>{details.result ? resultLabel(details.result) : m["proc.pending"]()}</Tag>
          </div>
          <div className="grid gap-3 sm:grid-cols-2">
            {row(m["proc.appellant"](), details.appellant === 'state' ? m["proc.a_state"]() : details.appellant === 'accused' ? m["proc.a_accused"]() : m["proc.a_other"]())}
            {row(m["proc.against"](), details.against === 'other' ? m["proc.o_other"]() : outcomeLabel(details.against))}
            {row(m["proc.decision_appealed"](), [details.decisionDate ? formatDate(details.decisionDate) : null, details.courtBelow, details.caseBelow].filter(Boolean).join(', '))}
            {row(m["proc.appeal_court"](), [details.appealCourt, details.appealCaseNumber].filter(Boolean).join(', '))}
            {row(m["proc.notice_filed"](), details.noticeFiledAt ? formatDate(details.noticeFiledAt) : null)}
            {row(m["proc.grounds"](), details.grounds)}
            {row(m["proc.result"](), details.result ? `${resultLabel(details.result)}${details.resultAt ? `, ${formatDate(details.resultAt)}` : ''}${details.resultNote ? `. ${details.resultNote}` : ''}` : null)}
          </div>
          {kind === 'appeal' && !details.noticeFiledAt && details.decisionDate && (
            <p className="text-xs text-muted-foreground">{m["proc.notice_hint"]({ date: formatDate(details.decisionDate + 14 * 86_400_000) })}</p>
          )}
        </section>
      )}
    </div>
  )
}
