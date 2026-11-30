import {
  ArrowDataTransferHorizontalIcon, DashboardBrowsingIcon, Folder01Icon, GavelIcon, HandshakeIcon, Message01Icon, Notification01Icon, UserGroupIcon,
} from '@hugeicons/core-free-icons'
import { AppShell, type ShellSection } from './app-shell'
import { ListPage } from './list-page'

export const prisonsAccent = {
  '--primary': 'oklch(0.43 0.115 18)',
  '--primary-foreground': 'oklch(0.97 0.01 18)',
  '--sidebar-primary': 'oklch(0.43 0.115 18)',
}

const sections: ShellSection[] = [
  { rows: [
    { icon: DashboardBrowsingIcon, label: 'Station' },
    { icon: Message01Icon, label: 'Correspondence', count: 1 },
  ] },
  { label: 'Custodial services', rows: [
    { icon: Notification01Icon, label: 'Reception' },
    { icon: Folder01Icon, label: 'Prisoners', count: 1 },
    { icon: GavelIcon, label: 'Sentences' },
    { icon: ArrowDataTransferHorizontalIcon, label: 'Gate' },
  ] },
  { label: 'Prison services', rows: [
    { icon: GavelIcon, label: 'Security' },
    { icon: HandshakeIcon, label: 'Welfare' },
    { icon: UserGroupIcon, label: 'Rehabilitation' },
  ] },
  { label: 'Administration', rows: [
    { icon: Folder01Icon, label: 'Documents' },
    { icon: Folder01Icon, label: 'Registers' },
    { icon: UserGroupIcon, label: 'Personnel' },
  ] },
]

function PrisonsTodayPage() {
  return (
    <article className="page">
      <header className="page-header">
        <div>
          <p className="text-[0.8125rem] font-medium text-muted-foreground">Sunday 29 November 2026</p>
          <h1>Station</h1>
          <p className="text-xs text-muted-foreground">Uganda · legal basis</p>
        </div>
        <div className="page-actions">
          <span className="inline-flex h-9 items-center rounded-lg bg-primary px-3.5 text-sm font-[550] text-primary-foreground shadow-xs">Receive someone</span>
        </div>
      </header>
      <section className="flex flex-col gap-1.5">
        <div className="flex items-end justify-between px-1"><h2 data-slot="group-title">Court today</h2><span className="text-[0.8125rem] text-primary">Court diary</span></div>
        <div className="rounded-xl border bg-card px-4 py-2.5 text-[0.9375rem]">Nobody goes to court today.</div>
      </section>
      <section className="flex flex-col gap-2">
        <div className="flex items-end justify-between border-b pb-2"><h2>Attention</h2><span className="text-sm text-muted-foreground">1 to act on</span></div>
        <div className="flex items-start justify-between">
          <div className="flex flex-col"><strong>Sentence review</strong><span className="text-sm text-muted-foreground">Kiiza, Robert: one term has no recorded relationship to the other sentences. Review the judicial instrument.</span></div>
          <span className="rounded-md bg-muted px-2 py-0.5 text-xs">Review</span>
        </div>
      </section>
      <section className="flex flex-col gap-3">
        <div className="flex items-end justify-between border-b pb-2"><h2>Custody</h2><span className="text-sm text-muted-foreground">Open population</span></div>
        <div className="grid grid-cols-4 gap-4 text-sm text-muted-foreground">
          {[['1', 'Held now'], ['1', 'Convicted'], ['0', 'Remand'], ['0', 'Civil']].map(([n, l]) => (
            <div key={l}><div className="text-2xl font-semibold text-foreground">{n}</div>{l}</div>
          ))}
        </div>
        <p className="text-sm text-muted-foreground">Approved capacity not set. · Release calculation requires review.</p>
      </section>
    </article>
  )
}

export function PrisonsToday() {
  return (
    <AppShell
      product="Pleadli Prisons" office="Receiving Prison B (fictional)" crest="/images/brand/prisons-crest.svg"
      sections={sections}
      user={{ initials: 'PM', name: 'Peter Mugisha', sub: 'Reception officer · Fictional demonstration' }}
      screens={[
        { row: 'Station', tab: { icon: DashboardBrowsingIcon, label: 'Station' }, content: <PrisonsTodayPage /> },
        { row: 'Prisoners', tab: { icon: Folder01Icon, label: 'Prisoners' }, content: <ListPage title="Prisoners" action="Receive someone" groups={[{ title: "Held now · 1", items: [
          { title: "Kiiza, Robert", detail: "Convicted · Burglary (fictional) · HCT/CR/77/2026 · Transferred under CG/TR/2026/311.", right: "Sentence review" },
        ] }]} /> },
        { row: 'Sentences', tab: { icon: GavelIcon, label: 'Sentences' }, content: <ListPage title="Sentences" action="Review sentence" groups={[{ title: "Sentences · 1", items: [
          { title: "Kiiza, Robert", detail: "3 years (concurrent) + 1 year (unstated). Runs from 29 October 2026.", right: "Review required" },
        ] }]} /> },
      ]}
    />
  )
}
