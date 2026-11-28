import { releaseDueText } from '@/features/custody/release-text'
import { bailNeedsAction, bailStateText } from '@/features/remand/schema'
import { Createpanel } from '@/components/create-panel'
import { CourtOutcomeForm, productionMethodLabel, productionStage } from '@/features/court-productions'
import { instrumentKindLabel, instrumentStatusLabels } from '@/features/custody/schema'
import { DataTable, type DataTableColumnDef } from '@pleadli/forms-tables'
import { Badge } from '@pleadli/ui/badge'
import { Button, buttonVariants } from '@pleadli/ui/button'
import { Link, useNavigate } from '@tanstack/react-router'
import { format } from '@/lib/date'
import { useMemo, useState } from 'react'
import type { DiaryEntry, PendingInstrumentRow, SentenceRow, ThresholdRow, UnsentencedRow } from './schema'
import { m } from '@/paraglide/messages'

const DAY_MS = 86_400_000

/** Every row here is a person: clicking it opens their file. */
function useOpenPrisoner() {
  const navigate = useNavigate()
  return (row: { prisonerId: string }) => void navigate({ to: '/prisoners/$prisonerId', params: { prisonerId: row.prisonerId } })
}

const dateOrDash = (ms: number | null) => (ms == null ? '·' : format(ms, 'd MMM yyyy'))

export function DiaryTable({ diary }: { diary: readonly DiaryEntry[] }) {
  const openPrisoner = useOpenPrisoner()
  const [outcomeFor, setOutcomeFor] = useState<DiaryEntry | null>(null)
  const [dirty, setDirty] = useState(false)
  const now = Date.now()

  const columns: DataTableColumnDef<DiaryEntry>[] = useMemo(
    () => [
      { accessorKey: 'prisonerName', header: m.legal_name() },
      { accessorKey: 'courtReference', header: m.legal_court(), cell: ({ row }) => row.original.courtReference ?? '·' },
      { accessorKey: 'productionDate', header: m.legal_date_and_time(), cell: ({ row }) => format(row.original.productionDate, 'EEE d MMM yyyy p') },
      { accessorKey: 'purpose', header: m.legal_purpose(), cell: ({ row }) => row.original.purpose ?? '·' },
      { accessorKey: 'productionMethod', header: m.legal_method(), cell: ({ row }) => productionMethodLabel(row.original.productionMethod) },
      {
        id: 'when',
        header: m.legal_when(),
        cell: ({ row }) => {
          const stage = productionStage(row.original, now)
          if (stage === 'attention') return <Badge variant="destructive">{row.original.productionDate < now - DAY_MS ? m.court_stage_overdue() : m.court_stage_due_today()}</Badge>
          if (stage === 'out') return <Badge variant="secondary">{m.court_stage_out()}</Badge>
          if (stage === 'awaiting_outcome') return <Badge variant="destructive">{m.court_stage_awaiting_outcome()}</Badge>
          const days = Math.floor((row.original.productionDate - now) / DAY_MS)
          return <Badge variant="outline">{days <= 0 ? m.legal_today() : days === 1 ? m.legal_in_one_day() : m.legal_in_days({ days })}</Badge>
        },
      },
      {
        id: 'action',
        header: '',
        cell: ({ row }) => {
          const e = row.original
          const stage = productionStage(e, now)
          return (
            <div className="flex justify-end gap-1.5" onClick={(ev) => ev.stopPropagation()}>
              {stage !== 'booked' && (
                <Button size="xs" variant="secondary" onClick={() => setOutcomeFor(e)}>
                  {m.legal_record_outcome()}
                </Button>
              )}
            </div>
          )
        },
      },
    ],
    [now],
  )

  return (
    <>
      <DataTable
        onRowOpen={openPrisoner}
        aria-label={m.legal_court_diary()}
        data={diary as DiaryEntry[]}
        columns={columns}
        getRowId={(row) => row.id}
        emptyMessage={m.legal_no_court_productions_are_scheduled_book()}
        searchPlaceholder={m.legal_search_the_diary()}
      />
      <Createpanel
        open={outcomeFor != null}
        onOpenChange={(open) => !open && setOutcomeFor(null)}
        isDirty={dirty}
        headings={{ title: m.legal_record_the_court_outcome(), description: m.legal_what_the_court_decided_at_this() }}
      >
        {outcomeFor && <CourtOutcomeForm productionId={outcomeFor.id} canBeHeard={outcomeFor.productionMethod === 'virtual' || !!outcomeFor.departedAt} onSuccess={() => setOutcomeFor(null)} onDirtyChange={setDirty} />}
      </Createpanel>
    </>
  )
}

export function ThresholdTable({ rows }: { rows: readonly ThresholdRow[] }) {
  const openPrisoner = useOpenPrisoner()
  const columns: DataTableColumnDef<ThresholdRow>[] = useMemo(
    () => [
      { accessorKey: 'prisonerName', header: m.legal_name() },
      { id: 'offence', header: m.bail_proceeding(), cell: ({ row }) => row.original.matter.offence ?? '·' },
      { id: 'firstRemand', header: m.bail_first_remand(), cell: ({ row }) => dateOrDash(row.original.matter.firstRemandOn) },
      { id: 'threshold', header: m.bail_threshold(), cell: ({ row }) => (row.original.matter.thresholdOn ? `${dateOrDash(row.original.matter.thresholdOn)} · ${row.original.matter.reference}` : row.original.matter.reference) },
      {
        id: 'state',
        header: m.bail_status(),
        cell: ({ row }) => (
          <div className="flex flex-col gap-0.5">
            <Badge variant={bailNeedsAction(row.original.matter) ? 'destructive' : 'outline'}>{bailStateText(row.original.matter)}</Badge>
            {row.original.actionTaken && <span className="text-xs text-muted-foreground">{row.original.actionTaken}</span>}
          </div>
        ),
      },
      { accessorKey: 'lastProducedAt', header: m.legal_last_appeared(), cell: ({ row }) => (row.original.lastProducedAt ? dateOrDash(row.original.lastProducedAt) : m.legal_never()) },
      {
        accessorKey: 'nextProductionAt',
        header: m.legal_next_court(),
        cell: ({ row }) => (row.original.nextProductionAt ? dateOrDash(row.original.nextProductionAt) : <Badge variant="destructive">{m.legal_none_booked()}</Badge>),
      },
    ],
    [],
  )
  return (
    <DataTable
        onRowOpen={openPrisoner}
      aria-label={m.legal_remand_thresholds()}
      data={rows as ThresholdRow[]}
      columns={columns}
      getRowId={(row) => row.matter.proceedingId}
      emptyMessage={m.legal_no_one_is_on_remand()}
      searchPlaceholder={m.legal_search_remand()}
    />
  )
}

export function SentenceTable({ rows, unsentenced }: { rows: readonly SentenceRow[]; unsentenced: readonly UnsentencedRow[] }) {
  const openPrisoner = useOpenPrisoner()
  const columns: DataTableColumnDef<SentenceRow>[] = useMemo(
    () => [
      { accessorKey: 'prisonerName', header: m.legal_name() },
      { accessorKey: 'termText', header: m.legal_sentence() },
      { accessorKey: 'startsOn', header: m.legal_runs_from(), cell: ({ row }) => dateOrDash(row.original.startsOn) },
      { accessorKey: 'sentenceEndsOn', header: m.legal_term_ends(), cell: ({ row }) => (row.original.isLife ? m.legal_life() : dateOrDash(row.original.sentenceEndsOn)) },
      { accessorKey: 'releaseDueOn', header: m.legal_release_due(), cell: ({ row }) => (row.original.isLife ? '·' : row.original.reviewRequired ? releaseDueText({ reviewRequired: true, releaseEarliestOn: row.original.releaseEarliestOn, releaseLatestOn: row.original.releaseLatestOn } as never) : dateOrDash(row.original.releaseDueOn)) },
      { accessorKey: 'paroleWindowOpensOn', header: m.legal_parole_window(), cell: ({ row }) => dateOrDash(row.original.paroleWindowOpensOn) },
      { accessorKey: 'reviewable', header: 's.88 review', cell: ({ row }) => (row.original.reviewable ? <Badge variant="outline">{m.legal_applies()}</Badge> : '·') },
    ],
    [],
  )
  return (
    <div className="flex flex-col gap-4">
      {unsentenced.length > 0 && (
        <div className="flex flex-col gap-2 rounded-lg border border-destructive/40 bg-destructive/5 p-3">
          <span className="text-sm font-medium">{m.legal_convicted_with_no_sentence_recorded({ length: unsentenced.length })}</span>
          <div className="flex flex-wrap gap-2">
            {unsentenced.map((u) => (
              <Link
                key={u.prisonerId}
                to="/prisoners/$prisonerId"
                params={{ prisonerId: u.prisonerId }}
                className={buttonVariants({ size: 'xs', variant: 'secondary' })}
              >
                {u.prisonerName}
              </Link>
            ))}
          </div>
        </div>
      )}
      <DataTable
        onRowOpen={openPrisoner}
        aria-label={m.legal_sentences()}
        data={rows as SentenceRow[]}
        columns={columns}
        getRowId={(row) => row.prisonerId}
        emptyMessage={m.legal_no_sentences_are_recorded()}
        searchPlaceholder={m.legal_search_sentences()}
      />
    </div>
  )
}

export function PendingInstrumentTable({ rows }: { rows: readonly PendingInstrumentRow[] }) {
  const openPrisoner = useOpenPrisoner()
  const columns: DataTableColumnDef<PendingInstrumentRow>[] = useMemo(
    () => [
      { accessorKey: 'prisonerName', header: m.legal_name() },
      { accessorKey: 'kind', header: m.legal_document(), cell: ({ row }) => instrumentKindLabel(row.original.kind) },
      { accessorKey: 'status', header: m.legal_state(), cell: ({ row }) => <Badge variant="destructive">{instrumentStatusLabels[row.original.status] ?? row.original.status}</Badge> },
      { accessorKey: 'since', header: m.legal_waiting_since(), cell: ({ row }) => dateOrDash(row.original.since) },
      {
        id: 'age',
        header: m.legal_days_waiting(),
        cell: ({ row }) => Math.max(0, Math.floor((Date.now() - row.original.since) / DAY_MS)),
      },
    ],
    [],
  )
  return (
    <DataTable
        onRowOpen={openPrisoner}
      aria-label={m.legal_instruments_pending()}
      data={rows as PendingInstrumentRow[]}
      columns={columns}
      getRowId={(row) => `${row.prisonerId}-${row.kind}-${row.since}`}
      emptyMessage={m.legal_no_legal_documents_are_awaited()}
      searchPlaceholder={m.legal_search_pending_documents()}
    />
  )
}
