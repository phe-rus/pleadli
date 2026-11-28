import { ChoiceSelect } from '@/components/choice-select'
import { Tag } from '@/components/status-tag'
import { grantsOptions, useCapabilities } from '@/features/capabilities'
import { useDocuments } from '@/features/documents/queries'
import { documentKindLabel } from '@/features/documents/schema'
import { staffOptions } from '@/features/installation/queries'
import { useSecurityStatus } from '@/features/security'
import { filesOptions } from '@/features/prosecution-files/queries'
import { fileReference } from '@/features/prosecution-files/schema'
import { NewOfficePaperButton } from '@/features/templates/office-new'
import { ApiError } from '@/lib/api'
import { formatDate } from '@/lib/dates'
import * as m from '@/paraglide/messages'
import { Button } from '@pleadli/ui/button'
import { ContentSheet, ContentSheetTitle } from '@pleadli/ui/content-sheet'
import { t } from '@pleadli/ui/goey-toaster'
import { Input } from '@pleadli/ui/input'
import { Textarea } from '@pleadli/ui/textarea'
import { useQuery } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import { Suspense, useState, type ReactNode } from 'react'
import { useAssignMatter, useCloseMatter, useLinkMatterFile, useMatter, useMatterAction, useReopenMatter } from './queries'
import { actionKinds, actionLabel, categoryLabel, channelLabel, fromLabel, outcomeLabel, outcomesFor, type MatterDetail } from './schema'

const selectClass = 'h-9 rounded-lg border border-input bg-transparent px-2 text-sm'
const say = (e: unknown) => (e instanceof ApiError || e instanceof Error ? e.message : m["common.try_again"]())
const noon = (day: string) => (day ? new Date(`${day}T12:00:00`).getTime() : undefined)
const todayIso = () => new Date().toLocaleDateString('en-CA')

function Facts({ rows }: { rows: [string, ReactNode][] }) {
  const shown = rows.filter(([, v]) => v !== null && v !== undefined && v !== '')
  return (
    <dl className="grid grid-cols-[10rem_1fr] gap-x-4 gap-y-1.5 text-[0.9375rem]">
      {shown.map(([k, v]) => (
        <div key={k} className="contents">
          <dt className="text-muted-foreground">{k}</dt>
          <dd className="min-w-0 break-words">{v}</dd>
        </div>
      ))}
    </dl>
  )
}

function Section({ title, children, action }: { title: string; children: ReactNode; action?: ReactNode }) {
  return (
    <section className="flex flex-col gap-2.5">
      <div className="flex items-center justify-between gap-3">
        <h2 className="text-sm font-semibold">{title}</h2>
        {action}
      </div>
      {children}
    </section>
  )
}

function GiveOut({ matter }: { matter: MatterDetail }) {
  const caps = useCapabilities()
  const { data: staff = [] } = useQuery(staffOptions())
  const { data: grants = [] } = useQuery(grantsOptions())
  const assign = useAssignMatter()
  const [who, setWho] = useState('')
  const holders = staff.filter((s) => s.active && (s.isDpp || grants.some((g) => g.role === s.role && g.capability === 'review_files' && g.granted)))
  if (!(caps.allocateFiles || caps.reassignFiles)) return null
  return (
    <form
      className="flex flex-wrap items-center gap-2"
      onSubmit={(e) => {
        e.preventDefault()
        if (who) assign.mutate({ id: matter.id, staffId: who }, { onSuccess: () => setWho(''), onError: (err) => t.error(m["matter.assign_failed"](), { description: say(err) }) })
      }}
    >
      <ChoiceSelect className={`${selectClass} w-56`} value={who} onChange={(e) => setWho(e.target.value)} aria-label={m["matter.give_to"]()}>
        <option value="" />
        {holders.map((s) => <option key={s.id} value={s.id}>{s.name}</option>)}
      </ChoiceSelect>
      <Button size="sm" variant="secondary" type="submit" disabled={!who || assign.isPending}>{matter.assignedTo ? m["matter.move"]() : m["matter.give_out"]()}</Button>
    </form>
  )
}

function TakeIt({ matter }: { matter: MatterDetail }) {
  const caps = useCapabilities()
  const assign = useAssignMatter()
  const { data: status } = useSecurityStatus()
  const me = status?.actor?.id
  if (matter.assignedTo || !me || !caps.selfAssign || !caps.reviewFiles) return null
  return (
    <Button size="sm" variant="outline" disabled={assign.isPending} onClick={() => assign.mutate({ id: matter.id, staffId: me }, { onError: (err) => t.error(m["matter.assign_failed"](), { description: say(err) }) })}>
      {m["matter.take"]()}
    </Button>
  )
}

function Papers({ matter }: { matter: MatterDetail }) {
  const { data: docs = [] } = useDocuments(undefined, matter.id)
  return (
    <Section title={m["matter.papers"]()} action={matter.mayHandle ? <NewOfficePaperButton matter={matter} label={m["matter.new_paper"]()} /> : undefined}>
      {docs.length === 0 ? (
        <p className="text-sm text-muted-foreground">{m["matter.papers_none"]()}</p>
      ) : (
        <ul className="flex flex-col divide-y divide-border/60 rounded-xl ring-1 ring-border/70">
          {docs.map((d) => (
            <li key={d.id}>
              <Link to="/documents/$documentId" params={{ documentId: d.id }} className="flex items-center gap-3 px-3.5 py-2.5 text-foreground no-underline hover:bg-secondary/50">
                <span className="min-w-0 flex-1">
                  <span className="block truncate font-medium">{d.title}</span>
                  <span className="block truncate text-[0.8125rem] text-muted-foreground">{[documentKindLabel(d.kind), d.reference ?? m["doc.not_issued"]()].join(' · ')}</span>
                </span>
                <Tag tone={d.status === 'issued' ? 'done' : 'open'}>{d.status === 'issued' ? m["doc.issued"]() : m["doc.draft"]()}</Tag>
              </Link>
            </li>
          ))}
        </ul>
      )}
    </Section>
  )
}

function Record({ matter }: { matter: MatterDetail }) {
  const act = useMatterAction()
  const [kind, setKind] = useState<string>('note')
  const [text, setText] = useState('')
  const [on, setOn] = useState(todayIso())
  return (
    <Section title={m["matter.record"]()}>
      <ol className="flex flex-col gap-2">
        {matter.actions.map((a) => (
          <li key={a.id} className="flex gap-3 text-[0.9375rem]">
            <span className="w-24 shrink-0 text-[0.8125rem] text-muted-foreground tabular-nums">{formatDate(a.at)}</span>
            <span className="min-w-0 flex-1">
              <span className="font-medium">{actionLabel(a.kind)}</span>
              {a.text ? <span className="text-muted-foreground">{`. ${a.text}`}</span> : null}
              {a.documentId ? (
                <Link to="/documents/$documentId" params={{ documentId: a.documentId }} className="ms-2 text-primary">{m["matter.open_paper"]()}</Link>
              ) : null}
              {a.actor ? <span className="block text-xs text-muted-foreground">{a.actor}</span> : null}
            </span>
          </li>
        ))}
      </ol>
      {matter.mayHandle && matter.status === 'open' && (
        <form
          className="flex flex-col gap-2 rounded-xl bg-secondary/50 p-3"
          onSubmit={(e) => {
            e.preventDefault()
            if (!text.trim()) return
            act.mutate({ id: matter.id, kind, text, at: noon(on) }, { onSuccess: () => setText(''), onError: (err) => t.error(m["matter.action_failed"](), { description: say(err) }) })
          }}
        >
          <div className="flex flex-wrap gap-2">
            <ChoiceSelect className={`${selectClass} w-56`} value={kind} onChange={(e) => setKind(e.target.value)} aria-label={m["matter.what_happened"]()}>
              {actionKinds.map((k) => <option key={k} value={k}>{actionLabel(k)}</option>)}
            </ChoiceSelect>
            <Input type="date" value={on} onChange={(e) => setOn(e.target.value)} className="w-40" aria-label={m["matter.f.date"]()} />
          </div>
          <Textarea rows={2} value={text} onChange={(e) => setText(e.target.value)} placeholder={m["matter.record_placeholder"]()} />
          <div className="flex justify-end">
            <Button size="sm" type="submit" disabled={!text.trim() || act.isPending}>{m["matter.put_on_record"]()}</Button>
          </div>
        </form>
      )}
    </Section>
  )
}

function Closing({ matter }: { matter: MatterDetail }) {
  const close = useCloseMatter()
  const reopen = useReopenMatter()
  const [outcome, setOutcome] = useState('')
  const [note, setNote] = useState('')
  const [told, setTold] = useState('')
  const [to, setTo] = useState('')
  if (!matter.mayHandle) return null
  if (matter.status === 'closed') {
    return (
      <Button size="sm" variant="outline" disabled={reopen.isPending} onClick={() => reopen.mutate({ id: matter.id }, { onError: (err) => t.error(m["matter.action_failed"](), { description: say(err) }) })}>
        {m["matter.reopen"]()}
      </Button>
    )
  }
  const refers = outcome === 'referred_up' || outcome === 'referred_out'
  return (
    <Section title={m["matter.close_title"]()}>
      <form
        className="flex flex-col gap-2 rounded-xl bg-secondary/50 p-3"
        onSubmit={(e) => {
          e.preventDefault()
          if (!outcome) return
          close.mutate({ id: matter.id, outcome, note: note || undefined, referredTo: to || undefined, feedbackAt: noon(told) }, { onError: (err) => t.error(m["matter.close_failed"](), { description: say(err) }) })
        }}
      >
        <ChoiceSelect className={`${selectClass} w-full`} value={outcome} onChange={(e) => setOutcome(e.target.value)} aria-label={m["matter.how_ended"]()}>
          <option value="" />
          {outcomesFor(matter.kind).map((o) => <option key={o} value={o}>{outcomeLabel(o)}</option>)}
        </ChoiceSelect>
        {refers && <Input value={to} onChange={(e) => setTo(e.target.value)} placeholder={m["matter.referred_to"]()} />}
        {outcome && (
          <Textarea rows={2} value={note} onChange={(e) => setNote(e.target.value)} placeholder={outcome === 'not_investigated' ? m["matter.reasons_required"]() : m["matter.outcome_note"]()} />
        )}
        {outcome && matter.kind === 'complaint' && (
          <label className="flex items-center gap-2 text-sm">
            <span className="text-muted-foreground">{m["matter.told_on"]()}</span>
            <Input type="date" value={told} onChange={(e) => setTold(e.target.value)} className="w-40" />
          </label>
        )}
        <div className="flex justify-end">
          <Button size="sm" type="submit" disabled={!outcome || close.isPending}>{m["matter.close"]()}</Button>
        </div>
      </form>
    </Section>
  )
}

function LinkedFile({ matter }: { matter: MatterDetail }) {
  const link = useLinkMatterFile()
  const { data: files = [] } = useQuery(filesOptions('all'))
  const [pick, setPick] = useState('')
  if (matter.fileId) {
    return (
      <span className="flex flex-wrap items-center gap-2">
        <Link to="/files/$fileId" params={{ fileId: matter.fileId }} className="text-foreground">{matter.fileTitle}</Link>
        {matter.mayHandle && <button type="button" onClick={() => link.mutate({ id: matter.id, fileId: null })} className="cursor-pointer text-xs text-primary">{m["matter.unlink"]()}</button>}
      </span>
    )
  }
  if (!matter.mayHandle) return <span className="text-muted-foreground">{m["matter.no_file"]()}</span>
  return (
    <span className="flex flex-wrap items-center gap-2">
      <ChoiceSelect className={`${selectClass} w-64`} value={pick} onChange={(e) => setPick(e.target.value)} aria-label={m["matter.link_file"]()}>
        <option value="" />
        {files.map((f) => <option key={f.id} value={f.id}>{fileReference(f)} · {f.title}</option>)}
      </ChoiceSelect>
      <Button size="sm" variant="secondary" disabled={!pick || link.isPending} onClick={() => link.mutate({ id: matter.id, fileId: pick }, { onSuccess: () => setPick(''), onError: (err) => t.error(m["matter.action_failed"](), { description: say(err) }) })}>
        {m["matter.link"]()}
      </Button>
    </span>
  )
}

function Body({ matter }: { matter: MatterDetail }) {
  return (
    <div className="flex flex-col gap-7">
      <Section title={m["matter.particulars"]()}>
        {matter.identityWithheld && <p className="rounded-xl bg-secondary/60 p-3 text-sm">{m["matter.identity_withheld_note"]()}</p>}
        <Facts
          rows={[
            [m["matter.f.received_on"](), formatDate(matter.receivedAt)],
            [m["matter.f.channel"](), matter.channel ? channelLabel(matter.channel) : null],
            [m["matter.f.from_role"](), matter.fromRole ? fromLabel(matter.fromRole) : null],
            [m["matter.f.name"](), matter.identityWithheld ? null : matter.fromName],
            [m["matter.f.age"](), matter.fromAge],
            [m["matter.f.sex"](), matter.fromSex],
            [m["matter.f.contact"](), matter.fromContact],
            [m["matter.f.police_station"](), matter.policeStation],
            [m["matter.f.police_reference"](), matter.policeReference],
            [m["matter.f.accused"](), matter.accusedName],
            [m["matter.f.category"](), matter.category ? categoryLabel(matter.category) : null],
            [m["matter.f.due_on"](), matter.dueAt ? formatDate(matter.dueAt) : null],
            [m["matter.f.recorded_by"](), matter.recordedByName],
            [m["matter.f.details"](), matter.details],
            [m["matter.f.file"](), <LinkedFile key="f" matter={matter} />],
          ]}
        />
      </Section>

      <Section title={m["matter.held_by"]()} action={<TakeIt matter={matter} />}>
        <p className="text-[0.9375rem]">{matter.assignedTo ? (matter.mine ? m["matter.with_you"]() : m["matter.with_name"]({ name: matter.assigneeName ?? '' })) : m["matter.not_given_out"]()}</p>
        {matter.status === 'open' && <GiveOut matter={matter} />}
      </Section>

      <Papers matter={matter} />
      <Record matter={matter} />

      {matter.status === 'closed' && (
        <Section title={m["matter.outcome_title"]()}>
          <Facts rows={[[m["matter.how_ended"](), matter.outcome ? outcomeLabel(matter.outcome) : null], [m["matter.f.details"](), matter.outcomeNote], [m["matter.referred_to"](), matter.referredTo], ...(matter.kind === 'complaint' ? [[m["matter.told_on"](), matter.feedbackAt ? formatDate(matter.feedbackAt) : m["matter.not_told"]()] as [string, ReactNode]] : []), [m["matter.closed_on"](), matter.closedAt ? formatDate(matter.closedAt) : null]]} />
        </Section>
      )}
      {matter.kind === 'complaint' && matter.outcome === 'not_investigated' && !matter.actions.some((a) => a.kind === 'sent') && (
        <p className="rounded-xl bg-secondary/60 p-3 text-sm">{m["matter.refusal_in_writing"]()}</p>
      )}
      <Closing matter={matter} />
    </div>
  )
}

/** A complaint or a request for advice, opened over the register in the shared sheet. */
export function MatterSheet({ id, onClose }: { id: string | null; onClose: () => void }) {
  const { data: matter, isError, error } = useMatter(id)
  return (
    <ContentSheet open={!!id} onOpenChange={(open) => !open && onClose()}>
      <div className="flex min-h-0 flex-1 flex-col">
        <header className="flex flex-col gap-1 border-b border-border px-8 py-5 pe-16">
          <ContentSheetTitle className="text-xl font-semibold">{matter ? matter.subject : m["matter.loading"]()}</ContentSheetTitle>
          {matter && (
            <p className="flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
              <span className="tabular-nums">{matter.reference}</span>
              <Tag tone={matter.status === 'closed' ? 'done' : 'open'}>{matter.status === 'closed' ? m["matter.closed"]() : m["matter.open"]()}</Tag>
              {matter.confidential && <Tag tone="neutral">{m["matter.confidential"]()}</Tag>}
            </p>
          )}
        </header>
        <div className="min-h-0 flex-1 overflow-y-auto px-8 py-6">
          {isError ? <p>{say(error)}</p> : matter ? <Suspense fallback={null}><Body matter={matter} /></Suspense> : null}
        </div>
      </div>
    </ContentSheet>
  )
}
