import {
  Calendar03Icon, DashboardBrowsingIcon, FileImportIcon, Folder01Icon,
  LegalDocument01Icon, NetworkIcon, Task01Icon, UserGroupIcon, Add01Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Group, GroupRow, RowIcon } from '@pleadli/ui/grouped'
import { Stat } from '@pleadli/ui/stat'
import { ListPage } from './list-page'
import { AppShell, type ShellSection } from './app-shell'

export const dppAccent = {
  '--primary': 'oklch(0.852 0.199 91.936)',
  '--primary-foreground': 'oklch(0.421 0.095 57.708)',
  '--ring': 'oklch(0.737 0.021 106.9)',
  '--sidebar-primary': 'oklch(0.681 0.162 75.834)',
  '--sidebar-primary-foreground': 'oklch(0.987 0.026 102.212)',
}

const sections: ShellSection[] = [
  { rows: [
    { icon: DashboardBrowsingIcon, label: 'Overview' },
    { icon: FileImportIcon, label: 'Incoming' },
    { icon: Folder01Icon, label: 'Case files', count: 1 },
    { icon: LegalDocument01Icon, label: 'Prosecutions' },
    { icon: Calendar03Icon, label: 'Court diary' },
    { icon: LegalDocument01Icon, label: 'Legal advisory' },
    { icon: Task01Icon, label: 'Complaints' },
    { icon: LegalDocument01Icon, label: 'Documents' },
    { icon: UserGroupIcon, label: 'Office' },
    { icon: NetworkIcon, label: 'Postbox', count: 2 },
  ] },
]

/** Pleadli DPP, Today, drawn from the app's own overview page and shell. Sample records only. */
function DppTodayPage() {
  return (
      <article className="page">
        <header className="page-header">
          <div>
            <p className="text-[0.8125rem] font-medium text-muted-foreground">Sunday, November 29, 2026</p>
            <h1>Overview</h1>
          </div>
          <div className="page-actions">
            <span className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-primary px-3.5 text-sm font-[550] text-primary-foreground shadow-xs">
              <HugeiconsIcon icon={Add01Icon} className="size-4" /> New file
            </span>
          </div>
        </header>

        <Group title="Further inquiries · 1">
          <GroupRow
            icon={<RowIcon><HugeiconsIcon icon={Folder01Icon} /></RowIcon>}
            label="CRB 016/2026 · Motorcycle ownership and identification"
            detail="DEMO/016/2026 · Directions issued to Kawempe Police Station."
            chevron
          />
        </Group>

        <section className="flex flex-col gap-1.5">
          <div className="flex items-end justify-between px-1">
            <h2 data-slot="group-title">At a glance</h2>
            <span className="text-[0.8125rem] text-primary-ink">Workload</span>
          </div>
          <div className="grid grid-cols-4 gap-3">
            <Stat label="Awaiting a decision" value={0} />
            <Stat label="New files" value={0} />
            <Stat label="With Police" value={1} />
            <Stat label="Drafts to issue" value={0} />
          </div>
        </section>

        <Group title="Recent activity">
          <GroupRow label="Further inquiry directions issued" detail="CRB 016/2026 · Motorcycle ownership and identification" value={<span className="text-xs">29 November</span>} />
        </Group>
      </article>
  )
}

export function DppToday() {
  return (
    <AppShell
      product="Pleadli · ODPP" office="Kampala Central" crest="/images/brand/dpp-crest.png"
      sections={sections}
      user={{ initials: 'AN', name: 'Amy Nabirye', sub: 'State Attorney' }}
      screens={[
  { row: "Overview", tab: { icon: DashboardBrowsingIcon, label: "Overview" }, content: <DppTodayPage /> },
  { row: "Incoming", tab: { icon: FileImportIcon, label: "Incoming" }, content: <ListPage title="Incoming" action="Receive a file" groups={[{ title: "Received referrals", items: [
    { title: "CRB 016/2026 · Motorcycle ownership and identification", detail: "From Kawempe Police Station · DEMO/016/2026 · Received 29 November 2026." },
  ] }]} /> },
  { row: "Case files", tab: { icon: Folder01Icon, label: "Case files" }, content: <ListPage title="Case files" action="New file" groups={[{ title: "Open", items: [
    { title: "CRB 016/2026 · Motorcycle ownership and identification", detail: "DEMO/016/2026 · Ownership and identification remain unestablished.", right: "With Police" },
  ] }]} /> },
]}
    />
  )
}
