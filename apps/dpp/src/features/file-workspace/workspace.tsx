import { GiveOutButton } from '@/features/registry'
import { useQuery } from '@tanstack/react-query'
import { formatDate } from '@/lib/dates'
import { referenceLabel } from '@/lib/jurisdiction'
import { Tag } from '@/components/status-tag'
import { FileStatusTag } from '@/components/status-tag'
import { PanelButton } from '@/components/add-panel'
import { AttachmentsField, entityTypes } from '@/features/attachments'
import { useChargesForFile } from '@/features/charges'
import {
  EditProsecutionFileForm,
  LinkedFiles,
  listFileLinks,
  LinkPersonForm,
  personFullNameForRole,
  useFilePeople,
  useProsecutionFile,
  useUnlinkPersonFromFile,
} from '@/features/prosecution-files'
import { useConnectionsQuiet } from '@/features/interchange'
import { Delete02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { RichTextPreview } from '@pleadli/rich-text'
import { Button } from '@pleadli/ui/button'
import { cn } from '@pleadli/ui/lib/utils'
import { Link, useNavigate } from '@tanstack/react-router'
import { RecordHeader, RecordTabsView } from '@pleadli/shell'
import { ChronologyPanel } from './decision-panels'
import { useChronology } from '@/features/workload'
import { useFileItems } from '@/features/file-index/queries'
import { hearingKindLabel, useHearings } from '@/features/court'
import { FileTasks } from '@/features/board'
import { CaseTab } from '@/features/pipeline'
import { FileBinder } from '@/features/paper/file-binder'
import { filePersonRoles } from '@/features/prosecution-files/schema'
import * as m from '@/paraglide/messages'

/** Three tabs: the case (its stage and what to accept next), the file itself
 * (every document), and what happened. Older links still land: each old tab
 * name maps to the tab that now holds it. */
export const fileTabs = [
  { id: 'overview', get label() { return m["file_tab.case"]() } },
  { id: 'papers', get label() { return m["file_tab.index"]() } },
  { id: 'people', get label() { return m["file_tab.people"]() } },
  { id: 'history', get label() { return m["file_tab.activity"]() } },
  { id: 'related', get label() { return m["file_tab.related"]() } },
] as const

const legacyTabs = {
  case: 'overview',
  activity: 'history',
  index: 'papers',
  file: 'papers',
  material: 'papers',
  chronology: 'history',
  documents: 'history',
  review: 'overview',
  decisions: 'overview',
  court: 'overview',
} as const

export type FileTabId = (typeof fileTabs)[number]['id'] | keyof typeof legacyTabs

export function isFileTab(value: unknown): value is FileTabId {
  return fileTabs.some((tab) => tab.id === value) || (typeof value === 'string' && value in legacyTabs)
}

const canonicalTab = (tab: FileTabId): (typeof fileTabs)[number]['id'] => (tab in legacyTabs ? legacyTabs[tab as keyof typeof legacyTabs] : (tab as 'overview'))

function Fact({ label, value }: { label: string; value: string | null | undefined }) {
  return (
    <div className="flex min-w-0 flex-col">
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className={cn('ms-0 truncate', !value && 'text-muted-foreground')}>{value || m["common.not_recorded"]()}</dd>
    </div>
  )
}

/** The file workspace: who and what the file is, where it stands and what to
 * do next, and then the file's own material one focused tab at a time. The
 * header never scrolls away with the tabs' contents, so the state and the next
 * step are always in view. */
export function FileWorkspace({ fileId, tab }: { fileId: string; tab: FileTabId }) {
  const navigate = useNavigate()
  const { data: file } = useProsecutionFile(fileId)
  const { data: charges } = useChargesForFile(fileId)
  const { data: connections } = useConnectionsQuiet()
  const { data: people } = useFilePeople(fileId)
  const { data: hearings = [] } = useHearings(fileId)
  const { data: items = [] } = useFileItems(fileId)
  const { data: events } = useChronology(fileId)
  const { data: related = [] } = useQuery({ queryKey: ['prosecution-files', 'links', fileId], queryFn: () => listFileLinks(fileId) })

  if (!file) {
    return (
      <article className="page page-narrow">
        <header className="page-header">
          <div>
            <h1>{m["file_ws.not_found"]()}</h1>
            <p>{m["file_ws.not_found_body"]()}</p>
          </div>
        </header>
        <Link to="/files" search={{ view: 'all' }} className="w-fit">{m["file_ws.back"]()}</Link>
      </article>
    )
  }

  const accused = people.filter((p) => p.role === 'accused').map(personFullNameForRole)
  const nextHearing = hearings.find((h) => h.startsAt >= Date.now() - 12 * 3_600_000)
  const station = file.policeConnectionId ? connections?.find((c) => c.id === file.policeConnectionId)?.stationName : null
  const refs = [
    { label: referenceLabel('prosecution', m["file_ws.odpp_no"]), value: file.odppRegistrationNumber },
    { label: referenceLabel('police', m["file_ws.police_ref"]), value: file.policeReference },
    { label: referenceLabel('court', m["file_ws.court_no"]), value: file.courtCaseNumber },
  ]

  return (
    <div className="flex min-h-0 flex-1 items-start">
    <article className="page min-w-0">
      <RecordHeader
        className="mb-6"
        crumb={<><Link to="/files" search={{ view: 'all' }} className="hover:underline">{m["file_ws.crumb_files"]()}</Link><span aria-hidden> / </span><span>{refs[0].value ?? refs[1].value ?? file.title}</span></>}
        title={file.title}
        tag={<FileStatusTag status={file.currentStatus} stage={file.stage} />}
        copyLabel={m["file_ws.d_copy"]()}
        copiedLabel={m["file_ws.d_copied"]()}
        facts={[
          [
            ...refs.filter((r) => r.value).map((r) => ({ label: r.label, value: r.value, copy: r.value })),
            { label: m["file_ws.d_station"](), value: [file.policeStation, station && station !== file.policeStation ? m["file_ws.via_connection"]({ station }) : null].filter(Boolean).join(' · ') || m["common.not_recorded"]() },
          ],
          [
            { label: m["file_ws.d_accused"](), value: accused.join(', ') || m["cover.no_accused"]() },
            { label: m["file_ws.d_charge"](), value: charges.length ? `${charges[0].offence}${charges.length > 1 ? ` +${charges.length - 1}` : ''}` : m["cover.no_charge"]() },
            { label: m["file_ws.d_hearing"](), value: nextHearing ? m["cover.next_on"]({ date: formatDate(nextHearing.startsAt), kind: hearingKindLabel(nextHearing.kind) }) : m["cover.no_date"]() },
          ],
        ]}
        actions={
          <>
            <GiveOutButton fileId={fileId} held={Boolean(file.assignedTo)} />
            <PanelButton label={m["file_ws.info"]()} title={m["file_ws.info_title"]()} description={m["file_ws.info_description"]()} variant="secondary" icon={false}>
              {() => <div className="flex-1 overflow-y-auto p-4"><FilePanel fileId={fileId} narrow /></div>}
            </PanelButton>
            <PanelButton label={m["file_ws.edit"]()} title={m["file_ws.edit_title"]()} description={m["file_ws.edit_description"]()} variant="ghost" icon={false}>
              {({ close, setDirty }) => <EditProsecutionFileForm file={file} onSuccess={close} onDirtyChange={setDirty} />}
            </PanelButton>
          </>
        }
      />

      <RecordTabsView
        extra={[{ id: 'related', label: m["file_tab.related"](), count: related.length, content: <div className="p-4"><LinkedFiles fileId={fileId} /></div> }]}
        labels={{
          overview: { label: m["file_tab.case"](), empty: '', action: '' },
          papers: { label: m["file_tab.index"](), empty: '', action: '', count: items.length },
          people: { label: m["file_tab.people"](), empty: '', action: '', count: people.length },
          history: { label: m["file_tab.activity"](), empty: '', action: '', count: events.length },
        }}
        value={canonicalTab(tab)}
        onValueChange={(id) => void navigate({ to: '/files/$fileId', params: { fileId }, search: { tab: id as FileTabId }, replace: true })}
        content={{
          overview: <CaseTab file={file} />,
          papers: <FileBinder fileId={fileId} />,
          people: <FilePanel fileId={fileId} />,
          history: (
            <div className="flex flex-col gap-8">
              <ChronologyPanel fileId={fileId} />
            </div>
          ),
        }}
      />
    </article>
    </div>
  )
}

/** The file itself: its references, the people on it, its tasks, its notes
 * and its own attachments. */
function FilePanel({ fileId, narrow }: { fileId: string; narrow?: boolean }) {
  const { data: file } = useProsecutionFile(fileId)
  const { data: people } = useFilePeople(fileId)
  const unlink = useUnlinkPersonFromFile()
  if (!file) return null

  return (
    <div className="flex flex-col gap-6">
      <section className="page-section">
        <h2>{m["file_ws.references"]()}</h2>
        <dl className={narrow ? "grid grid-cols-1 gap-x-6 gap-y-3 sm:grid-cols-2" : "grid grid-cols-1 gap-x-6 gap-y-3 sm:grid-cols-2 lg:grid-cols-4"}>
          <Fact label={referenceLabel('prosecution', m["file_ws.odpp_no"])} value={file.odppRegistrationNumber} />
          <Fact label={referenceLabel('police', m["file_ws.police_ref"])} value={file.policeReference} />
          <Fact label={m["file_ws.police_station"]()} value={file.policeStation} />
          <Fact label={referenceLabel('court', m["file_ws.court_no"])} value={file.courtCaseNumber} />
        </dl>
      </section>

      <section className="page-section">
        <div className="section-head">
          <h2>{m["nav.item.people"]()}</h2>
          <PanelButton label={m["file_ws.link_person"]()} title={m["file_ws.link_person"]()} description={m["file_ws.link_person_description"]()}>
            {({ close }) => <LinkPersonForm prosecutionFileId={fileId} onSuccess={close} />}
          </PanelButton>
        </div>
        {people.length === 0 ? (
          <p className="rounded-lg border border-dashed border-border p-4 text-muted-foreground">{m["file_ws.no_people"]()}</p>
        ) : (
          <div role="list" className="flex flex-col divide-y divide-border/60 border-y border-border/60">
            {people.map((link) => (
              <div key={link.id} role="listitem" className="flex items-center justify-between gap-3 py-2">
                <div className="flex min-w-0 items-center gap-2">
                  <Tag tone="neutral">{filePersonRoles.find((r) => r.value === link.role)?.label ?? link.role}</Tag>
                  <span className="truncate">{personFullNameForRole(link)}</span>
                </div>
                <Button size="icon-sm" variant="ghost" onClick={() => unlink.mutate(link.id)} aria-label={m["file_ws.remove_person"]({ name: personFullNameForRole(link) })}>
                  <HugeiconsIcon icon={Delete02Icon} />
                </Button>
              </div>
            ))}
          </div>
        )}
      </section>

      <section className="page-section">
        <h2>{m["file_ws.tasks"]()}</h2>
        <FileTasks fileId={fileId} />
      </section>

      {file.notes && (
        <section className="page-section">
          <h2>{m["common.notes"]()}</h2>
          <RichTextPreview value={file.notes} />
        </section>
      )}

      <section className="page-section">
        <h2>{m["file_ws.attachments"]()}</h2>
        <AttachmentsField entityType={entityTypes.prosecutionFile} entityId={file.id} />
      </section>
    </div>
  )
}
