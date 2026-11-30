import {
  CellsIcon, File02Icon, FingerPrintCheckIcon, Folder01Icon, Home01Icon,
  Notebook01Icon, ShieldKeyIcon, Share08Icon, UserGroupIcon, Add01Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Group, GroupRow, RowIcon } from '@pleadli/ui/grouped'
import { Stat } from '@pleadli/ui/stat'
import { ListPage } from './list-page'
import { AppShell, type ShellSection } from './app-shell'

const sections: ShellSection[] = [
  { rows: [
    { icon: Home01Icon, label: 'Overview' },
    { icon: Notebook01Icon, label: 'Front desk' },
    { icon: Folder01Icon, label: 'Cases', count: 2 },
    { icon: UserGroupIcon, label: 'People' },
    { icon: CellsIcon, label: 'Custody' },
    { icon: FingerPrintCheckIcon, label: 'Exhibits' },
    { icon: File02Icon, label: 'Documents' },
    { icon: Share08Icon, label: 'Postbox', count: 2 },
    { icon: ShieldKeyIcon, label: 'Station' },
  ] },
]

/** Pleadli Police, Today: the station's day, drawn from the app's own overview page and
 * shell. Sample records only. */
function PoliceTodayPage() {
  return (
      <article className="page">
        <header className="page-header">
          <div>
            <p className="text-[0.8125rem] font-medium text-muted-foreground">Sunday 29 November 2026</p>
            <h1>Overview</h1>
          </div>
          <div className="page-actions">
            <span className="inline-flex h-9 items-center gap-1.5 rounded-lg bg-primary px-3.5 text-sm font-[550] text-primary-foreground shadow-xs">
              <HugeiconsIcon icon={Add01Icon} className="size-4" /> New diary entry
            </span>
          </div>
        </header>

        <section className="flex flex-col gap-2 rounded-xl bg-destructive/[0.06] p-4 ring-1 ring-destructive/20">
          <h2 className="text-destructive">Further inquiries</h2>
          <ul className="flex list-none flex-col gap-1 p-0">
            <li className="-mx-2 flex flex-col rounded-xl px-2 py-1.5 text-foreground">
              <strong>CRB 016/2026 · Motorcycle theft</strong>
              <span className="text-amber-800">DPP requests verified ownership documents and a supplementary witness statement.</span>
            </li>
          </ul>
        </section>

        <div className="grid grid-cols-4 gap-3">
          <Stat label="In custody" value={0} />
          <Stat label="Diary entries today" value={2} />
          <Stat label="Under investigation" value={2} />
          <Stat label="On duty now" value={4} />
        </div>

        <Group title="Waiting for a reply">
          <GroupRow
            icon={<RowIcon><HugeiconsIcon icon={Share08Icon} /></RowIcon>}
            label="CRB 017/2026 · Assault at Kanyanya taxi stage"
            detail="Referred to Resident State Attorney, Kampala Central. Medical documentation requested."
            chevron
          />
        </Group>

        <Group title="Just happened">
          <GroupRow label="CRB 017/2026 assigned to Inspector Peter Ssemanda" detail="Inspector Sarah Namuli" value={<span className="text-xs">12:24 PM</span>} />
          <GroupRow label="DPP inquiry directions received for CRB 016/2026" detail="Postbox receipt recorded" value={<span className="text-xs">12:20 PM</span>} />
        </Group>
      </article>
  )
}

export function PoliceToday() {
  return (
    <AppShell
      product="Pleadli Police" office="Kawempe Police Station (Demonstration)" crest="/images/brand/police-crest.png"
      sections={sections}
      user={{ initials: 'SN', name: 'Inspector Sarah Namuli', sub: 'Kawempe Police Station · Station supervisor' }}
      screens={[
  { row: "Overview", tab: { icon: Home01Icon, label: "Overview" }, content: <PoliceTodayPage /> },
  { row: "Front desk", tab: { icon: Notebook01Icon, label: "Front desk" }, content: <ListPage eyebrow="Sunday 29 November 2026" title="Front desk" action="New diary entry" groups={[{ title: "Today", items: [
    { title: "CRB 017/2026 assigned to Inspector Peter Ssemanda", detail: "Inspector Sarah Namuli", right: "12:24 PM" },
    { title: "DPP inquiry directions received for CRB 016/2026", detail: "Postbox receipt recorded", right: "12:20 PM" },
    { title: "Motorcycle theft · CRB 016/2026", detail: "Kawempe. Complainant Daniel Kato; witness Mariam Namukasa.", right: "2 hours ago" },
  ] }]} /> },
  { row: "Custody", tab: { icon: CellsIcon, label: "Custody" }, content: <ListPage title="Custody" action="Book in a person" groups={[{ title: "In the cells · 0", items: [
    { title: "Nobody currently held", detail: "An investigation or referral does not itself record an arrest or custody admission." },
  ] }]} /> },
  { row: "Cases", tab: { icon: Folder01Icon, label: "Cases" }, content: <ListPage title="Cases" action="New case" groups={[{ title: "Under investigation · 2", items: [
    { title: "CRB 016/2026 · Motorcycle theft", detail: "Daniel Kato · Ownership and identification inquiries requested by DPP.", right: "Further inquiries" },
    { title: "CRB 017/2026 · Assault", detail: "Grace Nansubuga · Inspector Peter Ssemanda · Medical examination requested.", right: "With the DPP" },
  ] }]} /> },
  { row: "Postbox", tab: { icon: Share08Icon, label: "Postbox" }, content: <ListPage title="Postbox" action="Check now" groups={[{ title: "Inbox · 2", items: [
    { title: "Decision: CRB 016/2026", detail: "Kampala Central · Return for further investigation. Verify motorcycle ownership and obtain a supplementary account from Mariam Namukasa.", right: "12:24 PM" },
    { title: "Receipt: CRB 016/2026", detail: "DEMO/016/2026 · Referral accepted by DPP.", right: "Received" },
  ] }]} /> },
]}
    />
  )
}
