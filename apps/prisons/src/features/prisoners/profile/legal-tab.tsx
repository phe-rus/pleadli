import {
  CourtOutcomeForm,
  CourtProductionForm,
  courtOutcomeLabel,
  productionMethodLabel,
  useCourtProductionsForPrisoner,
} from '@/features/court-productions'
import {
  DecideAppealForm,
  InstrumentForm,
  LodgeAppealForm,
  SentenceForm,
  appealAgainstLabel,
  appealStatusLabel,
  instrumentKindLabel,
  instrumentStatusLabels,
  releaseDueText,
  sentenceTermText,
  usePrisonerFile,
} from '@/features/custody'
import { RichTextPreview } from '@pleadli/rich-text'
import { Badge } from '@pleadli/ui/badge'
import { Button } from '@pleadli/ui/button'
import { Card, CardContent } from '@pleadli/ui/card'
import { format } from '@/lib/date'
import { useState } from 'react'
import { Dash, FormDrawer, ItemDrawer, ProfileSection, ProfileTable } from './blocks'
import { m } from '@/paraglide/messages'

const dateOnly = (ms: number | null) => (ms == null ? m.prisoners_not_computed() : format(ms, 'd MMM yyyy'))

function Row({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-baseline justify-between gap-3 text-sm">
      <span className="text-muted-foreground">{label}</span>
      <span className="font-medium">{value}</span>
    </div>
  )
}

export function LegalTab({ prisonerId }: { prisonerId: string }) {
  const { data: file } = usePrisonerFile(prisonerId)
  const { data: productions } = useCourtProductionsForPrisoner(prisonerId)
  const [outcomeFor, setOutcomeFor] = useState<string | null>(null)
  const { prisoner, clocks, instruments, sentences, appeals } = file
  const pending = instruments.filter((i) => i.status === 'pending' || i.status === 'rectification_pending')

  return (
    <div className="flex flex-col gap-8">
      <ProfileSection
        title={m.prisoners_legal_authority()}
        count={instruments.length}
        description={m.prisoners_the_warrants_and_orders_this_person()}
        action={
          <FormDrawer label={m.prisoners_record_an_instrument()} title={m.prisoners_record_an_instrument()} description={m.prisoners_a_warrant_order_or_other_document()}>
            {(close, setDirty) => <InstrumentForm prisonerId={prisonerId} pending={pending} onSuccess={close} onDirtyChange={setDirty} />}
          </FormDrawer>
        }
      >
        <ProfileTable
          rows={instruments}
          getKey={(i) => i.id}
          empty={m.prisoners_no_instruments_recorded()}
          columns={[
            {
              header: m.prisoners_instrument(),
              cell: (i) => (
                <span className={i.status === 'superseded' ? 'text-muted-foreground line-through' : 'font-medium'}>
                  {instrumentKindLabel(i.kind)}
                </span>
              ),
            },
            { header: m.prisoners_reference(), cell: (i) => i.reference ?? <Dash /> },
            { header: m.prisoners_issued_by(), cell: (i) => i.issuingAuthority ?? <Dash /> },
            { header: m.prisoners_received(), cell: (i) => (i.receivedAt ? format(i.receivedAt, 'd MMM yyyy') : m.prisoners_not_yet()) },
            { header: m.prisoners_verified_by(), cell: (i) => i.verifiedBy ?? <Dash /> },
            {
              header: m.prisoners_status(),
              cell: (i) => (
                <div className="flex flex-col gap-0.5">
                  <Badge variant={i.status === 'verified' ? 'outline' : i.status === 'superseded' ? 'secondary' : 'destructive'} className="w-fit">
                    {instrumentStatusLabels[i.status] ?? i.status}
                  </Badge>
                  {i.supersedeReason && <span className="text-xs text-muted-foreground">{i.supersedeReason}</span>}
                </div>
              ),
            },
          ]}
        />
      </ProfileSection>

      <ProfileSection
        title={m.prisoners_sentence()}
        count={sentences.length}
        action={
          <>
            {sentences.length > 0 && (
              <FormDrawer label={m.sentence_add_another()} title={m.sentence_add_another()} description={m.sentence_add_another_hint()}>
                {(close, setDirty) => <SentenceForm prisonerId={prisonerId} current={null} adding inForce={sentences} instruments={instruments} onSuccess={close} onDirtyChange={setDirty} />}
              </FormDrawer>
            )}
            {sentences.length === 0 && (
              <FormDrawer label={m.prisoners_record_the_sentence()} add={false} title={m.prisoners_record_the_sentence()} description={m.prisoners_from_the_warrant_of_conviction_or()}>
                {(close, setDirty) => <SentenceForm prisonerId={prisonerId} current={null} instruments={instruments} onSuccess={close} onDirtyChange={setDirty} />}
              </FormDrawer>
            )}
          </>
        }
      >
        {sentences.length > 0 && (
          <ProfileTable
            rows={sentences}
            getKey={(x) => x.id}
            empty=""
            columns={[
              { header: m.prisoners_sentence(), cell: (x) => <span className="font-medium">{sentenceTermText(x)}{x.offence ? `, ${x.offence}` : ''}</span> },
              { header: m.sentence_runs(), cell: (x) => (sentences.length > 1 && sentences[0].id !== x.id ? (x.runs === 'consecutive' ? m.sentence_consecutive() : m.sentence_concurrent()) : <Dash />) },
              { header: m.prisoners_runs_from(), cell: (x) => format(x.startsOn, 'd MMM yyyy') },
              { header: m.sentence_remand_credit(), cell: (x) => (x.remandCreditDays ? m.legal_days({ d: x.remandCreditDays }) : <Dash />) },
              { header: m.prisoners_reference(), cell: (x) => x.courtReference ?? <Dash /> },
              {
                header: '',
                cell: (x) => (
                  <FormDrawer label={m.sentence_revise()} add={false} title={m.prisoners_correct_the_sentence()} description={m.sentence_revise_hint()}>
                    {(close, setDirty) => <SentenceForm key={x.id} prisonerId={prisonerId} current={x} inForce={sentences} instruments={instruments} onSuccess={close} onDirtyChange={setDirty} />}
                  </FormDrawer>
                ),
              },
            ]}
          />
        )}
        <Card className="p-0 md:max-w-lg">
          <CardContent className="flex flex-col gap-1.5 py-3">
            {sentences.length > 0 ? (
              <>
                {sentences.length > 1 && <Row label={m.sentence_taken_together()} value={m.sentence_count({ n: sentences.length })} />}
                {!clocks.isLife && <Row label={m.prisoners_term_ends()} value={dateOnly(clocks.sentenceEndsOn)} />}
                <Row label={m.prisoners_remission_one_third()} value={clocks.remissionDays != null ? m.legal_days({ d: clocks.remissionDays }) : m.prisoners_not_computed()} />
                {clocks.isLife ? <p className="text-xs text-muted-foreground">{m.sentence_life_note()}</p> : <Row label={m.prisoners_release_due()} value={releaseDueText(clocks)} />}
                {clocks.reviewRequired && <p className="text-xs text-muted-foreground">{m.sentence_review_note()}</p>}
                {clocks.dischargeMovedForSunday && <Row label={m.sentence_discharge_on()} value={dateOnly(clocks.dischargeOn ?? null)} />}
                {clocks.dischargeMovedForSunday && <p className="text-xs text-muted-foreground">{m.sentence_sunday_note()}</p>}
                {clocks.paroleWindowOpensOn != null && <Row label={m.prisoners_parole_window_opens()} value={dateOnly(clocks.paroleWindowOpensOn)} />}
                <p className="pt-1 text-xs text-muted-foreground">{m.prisoners_dates_are_computed_check_them_against()}</p>
              </>
            ) : (
              <p className="text-sm text-muted-foreground">
                {prisoner.status === 'convicted' ? m.prisoners_no_sentence_recorded_convicted() : m.prisoners_no_sentence_recorded()}
              </p>
            )}
          </CardContent>
        </Card>
      </ProfileSection>

      {(prisoner.status === 'convicted' || appeals.length > 0) && (
        <ProfileSection
          title={m.appeal_heading()}
          count={appeals.length}
          description={m.appeal_description()}
          action={
            <FormDrawer label={m.appeal_lodge()} title={m.appeal_lodge()} description={m.appeal_lodge_hint()}>
              {(close) => <LodgeAppealForm prisonerId={prisonerId} onSuccess={close} />}
            </FormDrawer>
          }
        >
          <ProfileTable
            rows={appeals}
            getKey={(x) => x.id}
            empty={m.appeal_none()}
            columns={[
              { header: m.appeal_lodged_on(), cell: (x) => format(x.lodgedOn, 'd MMM yyyy') },
              {
                header: m.appeal_court(),
                cell: (x) => (
                  <div>
                    <div>{x.court ?? <Dash />}</div>
                    {x.reference && <div className="text-xs text-muted-foreground">{x.reference}</div>}
                  </div>
                ),
              },
              { header: m.appeal_against(), cell: (x) => appealAgainstLabel(x.against) },
              { header: m.prisoners_status(), cell: (x) => <Badge variant={x.status === 'open' ? 'outline' : 'secondary'}>{appealStatusLabel(x.status)}</Badge> },
              {
                header: '',
                cell: (x) =>
                  x.status === 'open' ? (
                    <FormDrawer label={m.appeal_record_decision()} add={false} title={m.appeal_record_decision()} description={m.appeal_decision_hint()}>
                      {(close) => <DecideAppealForm appealId={x.id} lodgedOn={x.lodgedOn} onSuccess={close} />}
                    </FormDrawer>
                  ) : (
                    <span className="text-xs text-muted-foreground">
                      {x.status === 'varied' || x.status === 'allowed' ? m.appeal_enter_order() : (x.decidedBy ?? '')}
                    </span>
                  ),
              },
            ]}
          />
        </ProfileSection>
      )}

      <ProfileSection
        title={m.prisoners_court_production_and_remand()}
        count={productions.length}
        action={
          <FormDrawer label={m.prisoners_record_production()} title={m.prisoners_record_court_production()} description={m.prisoners_log_a_court_ordered_production_s()}>
            {(close, setDirty) => <CourtProductionForm prisonerId={prisonerId} onSuccess={close} onDirtyChange={setDirty} />}
          </FormDrawer>
        }
      >
        <ProfileTable
          rows={productions}
          getKey={(p) => p.id}
          empty={m.prisoners_no_court_productions_recorded_yet()}
          columns={[
            { header: m.prisoners_date(), cell: (p) => format(p.productionDate, 'd MMM yyyy p') },
            { header: m.prisoners_court_reference(), cell: (p) => p.courtReference ?? <Dash /> },
            { header: m.prisoners_method(), cell: (p) => <Badge variant="secondary">{productionMethodLabel(p.productionMethod)}</Badge> },
            {
              header: m.prisoners_outcome(),
              cell: (p) =>
                p.state === 'scheduled' ? (
                  <div className="flex items-center gap-2">
                    <Badge variant="outline">{m.prisoners_scheduled()}</Badge>
                    <Button size="xs" variant="secondary" onClick={() => setOutcomeFor(p.id)}>
                      {m.prisoners_record_outcome()}
                    </Button>
                  </div>
                ) : p.outcome ? (
                  <Badge>{courtOutcomeLabel(p.outcome)}</Badge>
                ) : (
                  <Dash />
                ),
            },
            { header: m.prisoners_next_date(), cell: (p) => (p.nextDate ? format(p.nextDate, 'd MMM yyyy') : <Dash />) },
            { header: m.prisoners_purpose(), className: 'min-w-40', cell: (p) => (p.purpose ? <RichTextPreview value={p.purpose} className="text-muted-foreground" /> : <Dash />) },
          ]}
        />
      </ProfileSection>

      <ItemDrawer item={outcomeFor} onClose={() => setOutcomeFor(null)} title={m.prisoners_record_the_court_outcome()} description={m.prisoners_what_the_court_decided_at_this()}>
        {(id, close, setDirty) => {
          const p = productions.find((x) => x.id === id)
          return <CourtOutcomeForm productionId={id} canBeHeard={!p || p.productionMethod === 'virtual' || !!p.departedAt} onSuccess={close} onDirtyChange={setDirty} />
        }}
      </ItemDrawer>
    </div>
  )
}
