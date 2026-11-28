import * as m from '@/paraglide/messages'
import { PanelButton } from '@/components/add-panel'
import { Createpanel } from '@/components/create-panel'
import { ExhibitForm } from '@/features/evidence'
import { MedicalForm } from '@/features/medical'
import { ChargeSheetForm } from '@/features/legal-forms'
import { CustodyRecordForm } from '@/features/custody'
import { custodyLimits } from '@/features/custody/schema'
import { ReferralForm } from '@/features/referrals'
import { StatementForm } from '@/features/statements'
import { CopyButton } from '@/components/copy-button'
import { RecordExportActions } from '@/components/record-export-actions'
import { AttachmentsField, entityTypes } from '@/features/attachments'
import { CaseBinder } from '@/features/paper/case-binder'
import { CaseStandingCard } from '@/features/attention'
import {
  caseRoleLabel,
  caseStatusLabel,
  caseWorkspaceOptions,
  casePersonName,
  CaseForm,
  CaseHandlerLine,
  AddCasePerson,
  type CasePerson,
  useCaseWorkspace,
  useExportCaseDocument,
} from '@/features/cases'
import { bondPersonName, bondStatusLabel } from '@/features/bonds/schema'
import { custodyCompliance, custodyPersonName, custodyStatusLabel } from '@/features/custody/schema'
import { referralDestinationTypeLabel } from '@/features/referrals/schema'
import { statementPersonName } from '@/features/statements/schema'
import { ArrowLeft01Icon, Edit02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Badge } from '@pleadli/ui/badge'
import { Button } from '@pleadli/ui/button'
import { t } from '@pleadli/ui/goey-toaster'
import { cn } from '@pleadli/ui/lib/utils'
import { createFileRoute, Link, notFound, useNavigate } from '@tanstack/react-router'
import { format } from '@/lib/date'
import { ApiError } from '@/lib/api'
import { buttonVariants } from '@pleadli/ui/button'
import { RecordTabsView } from '@pleadli/shell'
import { useState } from 'react'

export const Route = createFileRoute('/_public/investigations/$caseId')({
  loader: async ({ context, params }) => {
    const workspace = await context.queryClient.query({ ...caseWorkspaceOptions(params.caseId), staleTime: 'static' })
    if (!workspace) throw notFound()
  },
  // A restricted case this officer may not open is a refusal with a reason, not a page that failed.
  errorComponent: ({ error }) => {
    if (error instanceof ApiError && error.status === 403) {
      return (
        <article className="page">
          <div className="mx-auto flex max-w-md flex-col items-center gap-3 py-16 text-center">
            <h1>{m["cases.restricted_title"]()}</h1>
            <p className="text-muted-foreground">{m["cases.restricted_hidden"]()}</p>
            <Link to="/investigations" className={buttonVariants({ variant: 'secondary' })}>{m["cases.back_to_cases"]()}</Link>
          </div>
        </article>
      )
    }
    throw error
  },
  component: RouteComponent,
})

function Section({ title, count, children, hideEmpty }: { title: string; count: number; children: React.ReactNode; hideEmpty?: boolean }) {
  if (hideEmpty && count === 0) return null
  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-sm font-medium text-muted-foreground">
        {title} <span className="tabular-nums">({count})</span>
      </h2>
      {count === 0 ? (
        <p className="text-xs text-muted-foreground">{m["common.none_recorded"]()}</p>
      ) : (
        <div className="flex flex-col gap-1">{children}</div>
      )}
    </section>
  )
}

function Row({
  to,
  search,
  title,
  subtitle,
  meta,
}: {
  to: string
  search?: Record<string, string>
  title: React.ReactNode
  subtitle?: React.ReactNode
  meta?: React.ReactNode
}) {
  return (
    <Link
      to={to}
      search={search}
      className={cn(
        'flex items-center justify-between gap-3 rounded-md px-1.5 py-1.5',
        'transition-colors hover:bg-muted/60',
      )}
    >
      <div className="min-w-0">
        <p className="truncate text-xs font-medium">{title}</p>
        {subtitle && <p className="truncate text-xs text-muted-foreground">{subtitle}</p>}
      </div>
      {meta && <div className="shrink-0">{meta}</div>}
    </Link>
  )
}

type TimelineEvent = { at: number; label: string }

/** The papers a case gathers, each started from inside the case so it is
 * already attached to it. Booking someone in stays a link: custody is a
 * place of its own (Cells), not a paper of the case. */
function AddPapers({ caseId, withArrest, people = [] }: { caseId: string; withArrest?: boolean; people?: CasePerson[] }) {
  // Prefill only what is unambiguous: one suspect to charge, one injured complainant to examine.
  const only = (roles: string[]) => {
    const found = people.filter((p) => roles.includes(p.role))
    return found.length === 1 ? found[0].personId : undefined
  }
  return (
    <div className="flex flex-wrap gap-2">
      <PanelButton label={m["investigation.next_statement"]()} title={m["statements_page.new"]()} description={m["statements_page.add_desc"]()}>
        {({ close, setDirty }) => <StatementForm caseId={caseId} onSuccess={close} onDirtyChange={setDirty} />}
      </PanelButton>
      <PanelButton label={m["investigation.next_exhibit"]()} title={m["exhibits_page.new"]()} description={m["evidence_page.add_desc"]()}>
        {({ close, setDirty }) => <ExhibitForm caseId={caseId} onSuccess={close} onDirtyChange={setDirty} />}
      </PanelButton>
      <PanelButton label={m["investigation.next_medical"]()} title={m["medical.record"]()} description={m["medical.add_desc"]()}>
        {({ close, setDirty }) => <MedicalForm caseId={caseId} personId={only(['complainant', 'victim'])} onSuccess={close} onDirtyChange={setDirty} />}
      </PanelButton>
      <PanelButton label={m["legal_page.new"]()} title={m["legal_page.new"]()} description={m["legal_page.add_desc"]()}>
        {({ close, setDirty }) => <ChargeSheetForm caseId={caseId} accusedPersonId={only(['suspect', 'accused'])} onSuccess={close} onDirtyChange={setDirty} />}
      </PanelButton>
      <PanelButton label={m["investigation.next_refer"]()} title={m["referrals.submit"]()} description={m["referrals_page.add_desc"]()}>
        {({ close, setDirty }) => <ReferralForm caseId={caseId} onSuccess={close} onDirtyChange={setDirty} />}
      </PanelButton>
      {withArrest && (
        <PanelButton label={m["investigation.next_arrest"]()} title={m["investigation.next_arrest"]()} description={m["custody_page.new_desc"](custodyLimits())}>
          {({ close, setDirty }) => <CustodyRecordForm caseId={caseId} onSuccess={close} onDirtyChange={setDirty} />}
        </PanelButton>
      )}
    </div>
  )
}

/** Where the case stands, from what is already recorded: the papers gathered so far,
 * who in the case has not yet given a statement, and the papers an officer can add next. */
function Glance({
  caseId,
  people,
  statements,
  held,
  counts,
  withArrest,
}: {
  caseId: string
  people: CasePerson[]
  statements: { personId: string }[]
  /** People of this case with a custody record already. */
  held: Set<string>
  counts: [string, number][]
  withArrest: boolean
}) {
  const given = new Set(statements.map((s) => s.personId))
  const toBook = people.filter((p) => (p.role === 'suspect' || p.role === 'accused') && !held.has(p.personId))
  // Only the complainant's account is the work the case waits on. A witness or a suspect may be asked for one, but nothing
  // here says they owe it, so those are offered as optional rather than listed as outstanding.
  const needed = people.filter((p) => (p.role === 'complainant' || p.role === 'victim') && !given.has(p.personId))
  const optional = people.filter((p) => p.role !== 'complainant' && p.role !== 'victim' && !given.has(p.personId))
  const statementButton = (p: CasePerson) => (
    <PanelButton
      key={p.id}
      label={m["investigation.glance_take_from"]({ name: `${p.personFirstName} ${p.personLastName}`.trim(), role: caseRoleLabel(p.role).toLowerCase() })}
      title={m["statements_page.new"]()}
      description={m["statements_page.add_desc"]()}
    >
      {({ close, setDirty }) => <StatementForm caseId={caseId} personId={p.personId} onSuccess={close} onDirtyChange={setDirty} />}
    </PanelButton>
  )
  return (
    <section className="flex flex-col gap-4 rounded-lg border bg-muted/30 p-4 md:col-span-2" aria-label={m["investigation.glance_title"]()}>
      <h2 className="text-sm font-medium">{m["investigation.glance_title"]()}</h2>
      <dl className="flex flex-wrap gap-x-8 gap-y-2">
        {counts.map(([label, n]) => (
          <div key={label} className="flex items-baseline gap-2">
            <dd className={cn('text-lg font-medium tabular-nums', n === 0 && 'text-muted-foreground')}>{n}</dd>
            <dt className="text-xs text-muted-foreground">{label}</dt>
          </div>
        ))}
      </dl>
      {needed.length > 0 && (
        <div className="flex flex-col gap-2">
          <p className="text-xs font-medium text-warning-foreground">{m["investigation.glance_needed"]()}</p>
          <div className="flex flex-wrap gap-2">{needed.map(statementButton)}</div>
        </div>
      )}
      {optional.length > 0 && (
        <div className="flex flex-col gap-2">
          <p className="text-xs text-muted-foreground">{m["investigation.glance_optional"]()}</p>
          <div className="flex flex-wrap gap-2">{optional.map(statementButton)}</div>
        </div>
      )}
      {toBook.length > 0 && (
        <div className="flex flex-col gap-2">
          <p className="text-xs text-muted-foreground">{m["investigation.glance_not_booked"]()}</p>
          <div className="flex flex-wrap gap-2">
            {toBook.map((p) => (
              <PanelButton
                key={p.id}
                label={m["investigation.glance_book_in"]({ name: `${p.personFirstName} ${p.personLastName}`.trim() })}
                title={m["investigation.next_arrest"]()}
                description={m["custody_page.new_desc"](custodyLimits())}
              >
                {({ close, setDirty }) => <CustodyRecordForm caseId={caseId} personId={p.personId} onSuccess={close} onDirtyChange={setDirty} />}
              </PanelButton>
            ))}
          </div>
        </div>
      )}
      <div className="flex flex-col gap-2">
        <p className="text-xs text-muted-foreground">{m["investigation.glance_add"]()}</p>
        <AddPapers caseId={caseId} withArrest={withArrest} people={people} />
      </div>
    </section>
  )
}

function RouteComponent() {
  const { caseId } = Route.useParams()
  const navigate = useNavigate()
  const [editOpen, setEditOpen] = useState(false)
  const [editDirty, setEditDirty] = useState(false)
  const [tab, setTab] = useState('overview')
  const { data: workspace } = useCaseWorkspace(caseId)
  const exportDocument = useExportCaseDocument(caseId, workspace?.case.reference)

  if (!workspace) return null
  const { case: kase, people, statements, custodyRecords, bonds, exhibits, chargeSheets, referrals, medicalExams } = workspace

  const handleExport = async (format: 'pdf' | 'docx') => {
    try {
      const found = await exportDocument.mutateAsync(format)
      if (found) t.success(format === 'pdf' ? m["data_io.pdf_exported"]() : m["data_io.word_exported"]())
    } catch {
      t.error(format === 'pdf' ? m["data_io.pdf_failed"]() : m["data_io.word_failed"](), { description: m["common.try_again"]() })
    }
  }

  const timeline: TimelineEvent[] = [
    { at: kase.createdAt, label: m["investigation.tl_opened"]({ reference: kase.reference }) },
    ...statements.map((s) => ({ at: s.givenAt, label: m["investigation.tl_statement"]({ name: statementPersonName(s) }) })),
    ...custodyRecords.map((r) => ({ at: r.arrestedAt, label: m["investigation.tl_arrested"]({ name: custodyPersonName(r), status: custodyStatusLabel(r.status) }) })),
    ...bonds.map((b) => ({ at: b.grantedAt, label: m["investigation.tl_bond"]({ name: bondPersonName(b) }) })),
    ...exhibits.map((e) => ({ at: e.recoveredAt, label: m["investigation.tl_exhibit"]({ description: e.description }) })),
    ...chargeSheets.map((cs) => ({ at: cs.chargedAt, label: m["investigation.tl_charged"]({ offence: cs.offence }) })),
    ...referrals.map((r) => ({ at: r.referredAt, label: m["investigation.tl_referred"]({ destination: referralDestinationTypeLabel(r.destinationType) }) })),
  ].sort((a, b) => b.at - a.at)

  return (
    <article className="page">
      <Link
        to="/investigations"
        className="inline-flex w-fit items-center gap-1.5 text-xs text-muted-foreground hover:text-foreground"
      >
        <HugeiconsIcon icon={ArrowLeft01Icon} className="size-3.5" />
        {m["investigation.back"]()}
      </Link>

      <section className="flex items-start justify-between gap-4">
        <div className="flex flex-col gap-1">
          <div className="flex items-center gap-2">
            <h1>{kase.reference}</h1>
            <CopyButton value={kase.reference} label={m["investigation.copy_reference"]()} />
            <Badge variant={kase.status === 'open' ? 'default' : 'secondary'}>{caseStatusLabel(kase.status)}</Badge>
          </div>
          <p className="max-w-lg text-sm text-muted-foreground">{kase.summary}</p>
          <CaseHandlerLine caseId={caseId} />
        </div>

        <div className="flex items-center gap-2">
          <RecordExportActions
            onPrint={() => navigate({ to: '/print/investigations/$caseId', params: { caseId } })}
            onExport={handleExport}
            exportPending={exportDocument.isPending}
          />
          <Createpanel
            open={editOpen}
            onOpenChange={setEditOpen}
            isDirty={editDirty}
            trigger={
              <Button size="sm" variant="secondary">
                <HugeiconsIcon icon={Edit02Icon} />
                {m["investigation.edit_case"]()}
              </Button>
            }
            headings={{ title: m["intake_page.edit_title"](), description: m["intake_page.edit_desc"]() }}
          >
            <CaseForm case={kase} onSuccess={() => setEditOpen(false)} onDirtyChange={setEditDirty} />
          </Createpanel>
        </div>
      </section>

      <CaseStandingCard caseId={caseId} />

      <RecordTabsView
        labels={{
          overview: { label: m["investigation.tab_overview"](), empty: '', action: '' },
          papers: { label: m["investigation.tab_papers"](), empty: m["investigation.empty_papers"](), action: '' },
          people: { label: m["investigation.tab_people"](), empty: '', action: '' },
          history: { label: m["investigation.tab_history"](), empty: '', action: '' },
        }}
        value={tab}
        onValueChange={setTab}
        content={{
          overview: (
            <div className="grid grid-cols-1 gap-8 p-4 md:grid-cols-2">
              <Glance
                caseId={caseId}
                people={people}
                statements={statements}
                held={new Set(custodyRecords.map((r) => r.personId))}
                counts={[
                  [m["investigation.glance_statements"](), statements.length],
                  [m["investigation.glance_exhibits"](), exhibits.length],
                  [m["investigation.glance_medical"](), medicalExams.length],
                  [m["investigation.glance_charges"](), chargeSheets.length],
                  [m["investigation.glance_referrals"](), referrals.length],
                ]}
                withArrest={custodyRecords.length === 0}
              />
        <Section title={m["common.custody"]()} count={custodyRecords.length} hideEmpty>
          {custodyRecords.map((record) => {
            const compliance = record.status === 'in_custody' ? custodyCompliance(record) : null
            return (
              <Row
                key={record.id}
                to="/search/custody"
                search={{ open: record.id }}
                title={custodyPersonName(record)}
                subtitle={custodyStatusLabel(record.status)}
                meta={
                  compliance ? (
                    <Badge variant={compliance.isOverdue ? 'destructive' : 'secondary'}>
                      {compliance.isOverdue
                        ? m["common.hours_overdue"]({ hours: Math.abs(compliance.hoursRemaining).toFixed(1) })
                        : m["investigation.hours_left"]({ hours: compliance.hoursRemaining.toFixed(1) })}
                    </Badge>
                  ) : (
                    <span className="text-xs text-muted-foreground">{format(record.arrestedAt, 'd MMM yyyy')}</span>
                  )
                }
              />
            )
          })}
        </Section>

        <Section title={m["investigation.bonds_sureties"]()} count={bonds.length} hideEmpty>
          {bonds.map((bond) => (
            <Row
              key={bond.id}
              to="/search/bonds"
              search={{ open: bond.id }}
              title={bondPersonName(bond)}
              subtitle={bondStatusLabel(bond.status)}
              meta={<span className="text-xs text-muted-foreground">{format(bond.grantedAt, 'd MMM yyyy')}</span>}
            />
          ))}
        </Section>



            </div>
          ),
          people: (
            <div className="flex flex-col gap-4 p-4 md:max-w-xl">
              <AddCasePerson kase={kase} people={people} />
        <Section title={m["cases.people_involved"]()} count={people.length}>
          {people.map((p) => (
            <Link
              key={p.id}
              to="/search/people/$personId"
              params={{ personId: p.personId }}
              className="flex items-center justify-between gap-3 rounded-md px-1.5 py-1.5 transition-colors hover:bg-muted/60"
            >
              <span className="truncate text-xs font-medium">{casePersonName(p)}</span>
              <span className="shrink-0 text-xs text-muted-foreground">{caseRoleLabel(p.role)}</span>
            </Link>
          ))}
        </Section>
            </div>
          ),
          history: (
            <div className="p-4 md:max-w-xl">
        <Section title={m["investigation.timeline"]()} count={timeline.length}>
          {timeline.map((event, index) => (
            <div key={index} className="flex items-center justify-between gap-3 px-1.5 py-1.5">
              <span className="text-xs">{event.label}</span>
              <span className="shrink-0 text-xs text-muted-foreground">{format(event.at, 'd MMM yyyy')}</span>
            </div>
          ))}
        </Section>
            </div>
          ),
          papers: (
            <div className="flex flex-col gap-8 p-4">
      <AddPapers caseId={caseId} people={people} />
      <CaseBinder reference={kase.reference} summary={kase.summary} statements={statements} exhibits={exhibits} chargeSheets={chargeSheets} referrals={referrals} medicalExams={medicalExams} />


      <section className="md:max-w-md">
        <AttachmentsField entityType={entityTypes.case} entityId={kase.id} label={m["common.files"]()} />
      </section>
            </div>
          ),
        }}
      />
    </article>
  )
}
