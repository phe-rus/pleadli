import * as m from '@/paraglide/messages'
import { listOutgoing, type Incoming, type Outgoing } from '@/features/exchange/data'
import { checkRelay, getRelay, type RelayStatus } from '@/features/relay/data'
import { PostboxView, ReceivingAddress, type PostboxLabels, type PostboxMessage } from '@pleadli/shell'
import { Button, buttonVariants } from '@pleadli/ui/button'
import { createFileRoute, Link } from '@tanstack/react-router'
import { useEffect, useMemo, useState } from 'react'
import { usePostboxReading } from '@/features/postbox/reading'

export const Route = createFileRoute('/_public/postbox/')({ component: RouteComponent })

/** This app's own words for the shared postbox. */
const useLabels = (): PostboxLabels => ({
  title: m['postbox.title'](),
  intro: m['postbox.intro'](),
  inbox: { label: m['postbox.inbox'](), empty: m['postbox.empty_inbox']() },
  outbox: { label: m['postbox.outbox'](), empty: m['postbox.empty_outbox']() },
  sent: { label: m['postbox.sent'](), empty: m['postbox.empty_sent']() },
  status: m['postbox.status'](),
  search: m['postbox.search'](),
  select: m['postbox.select'](),
  from: m['postbox.from'](),
  to: m['postbox.to'](),
})

const field = (body: Record<string, string | undefined>, ...keys: string[]) => keys.map((k) => body[k]).filter(Boolean).join(' · ')

function parse(payload: string): Record<string, string | undefined> {
  try {
    return JSON.parse(payload)
  } catch {
    return {}
  }
}

function answerLabel(body: Record<string, string | undefined>) {
  const code = body.outcome ?? body.decisionType
  const key = body.outcome ? `exchange.outcome.${code}` : `exchange.decision_type.${code}`
  return key in m ? (m as unknown as Record<string, () => string>)[key]() : code
}

function ReceivedContent({ incoming }: { incoming: Incoming }) {
  const body = parse(incoming.payload)
  let directions: { instruction: string; personName?: string }[] = []
  try { directions = JSON.parse(incoming.payload).directions ?? [] } catch { /* Retained older correspondence may have no body. */ }
  const label = answerLabel(body)
  return <div className="flex flex-col gap-3">
    <p>{field(body, 'policeReference', 'dppReference')}</p>
    {label && <p className="font-medium">{label}</p>}
    <p className="whitespace-pre-wrap">{field(body, 'reason', 'reasons')}</p>
    {directions.map((direction, index) => <p key={index} className="whitespace-pre-wrap">{[direction.personName, direction.instruction].filter(Boolean).join(': ')}</p>)}
  </div>
}

function RouteComponent() {
  const reading = usePostboxReading()
  const labels = useLabels()
  const incoming = reading.incoming
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [outgoing, setOutgoing] = useState<Outgoing[]>([])
  const [relay, setRelay] = useState<RelayStatus | null>(null)
  useEffect(() => {
    // Before the station has an exchange identity these answer with nothing.
    listOutgoing().then(setOutgoing).catch((e) => setError(String(e)))
    getRelay().then(setRelay).catch((e) => setError(String(e)))
  }, [])

  const stage = (id: string) => relay?.sent.find((x) => x.id === id)
  const run = async (work: () => Promise<unknown>) => {
    if (busy) return
    setBusy(true)
    setError(null)
    try {
      await work()
      await Promise.all([getRelay().then(setRelay), listOutgoing().then(setOutgoing), reading.refresh()])
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }
  const issue = error ?? relay?.last.error ?? (reading.error ? String(reading.error) : null)
  const messages = useMemo<PostboxMessage[]>(
    () => [
      ...incoming.map((i) => {
        const body = parse(i.payload)
        const subject = i.kind === 'receipt' ? m['exchange.receipt']() : m['exchange.decision']()
        return { id: i.id, box: 'inbox' as const, unread: !reading.readIds.has(i.id), party: i.officeName, from: i.officeName, to: relay?.name ?? undefined, at: i.receivedAt, subject: `${subject}: ${body.policeReference ?? ''}`.trim(), preview: [answerLabel(body), field(body, 'dppReference', 'reason', 'reasons')].filter(Boolean).join(' · '), body: <ReceivedContent incoming={i} />, actions: i.caseId ? <Link to="/investigations/$caseId" params={{ caseId: i.caseId }} className={buttonVariants({ variant: 'secondary', size: 'sm' })}>{m['referrals_page.open_case']()}</Link> : undefined }
      }),
      ...outgoing.map((o) => ({
        id: o.id,
        box: (o.route === 'postbox' && (!o.exportedAt || ['queued', 'attention'].includes(stage(o.id)?.stage ?? '')) ? 'outbox' : 'sent') as 'outbox' | 'sent',
        party: o.officeName,
        from: relay?.name ?? undefined,
        to: o.officeName,
        at: o.exportedAt ?? o.preparedAt,
        subject: m['postbox.referral_subject']({ reference: o.policeReference ?? '' }),
        preview: o.route === 'postbox' ? m['postbox.by_postbox']() : m['postbox.by_file'](),
        body: <p>{m['postbox.referral_body']({ office: o.officeName })}</p>,
        state: o.route === 'postbox' ? (stage(o.id) ? m[`relay.stage_${stage(o.id)!.stage}`]() : m['postbox.by_postbox']()) : m['postbox.by_file'](),
      })),
    ],
    [incoming, outgoing, relay, reading.readIds],
  )

  const otherMessages: PostboxMessage[] = (relay?.received ?? []).filter((r) => !incoming.some((i) => i.id === r.id) && (r.invitation || r.status === 'refused')).map((r) => ({ id: r.id, box: 'inbox', unread: !reading.readIds.has(r.id), party: r.from, at: r.arrivedAt, subject: r.invitation ? m['relay.invitation_from']({ office: r.invitation.officeName }) : m['relay.turned_away']({ kind: r.kind, from: r.from }), preview: r.reason ?? '', body: <div className="flex flex-col gap-2"><p>{r.reason ?? m['exchange.plain.invited_by']({ office: r.invitation?.officeName ?? r.from })}</p><Link to="/exchange" className={buttonVariants({ variant: 'secondary', size: 'sm' }) + ' w-fit'}>{m['exchange.title']()}</Link></div> }))
  return <PostboxView header={<ReceivingAddress labels={{ title: m['relay.address_title'](), hint: m['relay.address_hint'](), copy: m['relay.address_copy'](), copied: m['relay.address_copied'](), unknown: m['relay.address_unknown']() }} address={relay?.ready ? relay.address : null} name={relay?.name} />} labels={{ ...labels, status: issue ?? (relay === null ? m['relay.checking']() : relay.ready ? m['relay.connected']({ address: relay.address ?? '' }) : (relay.whyNot ?? labels.status)) }} messages={[...messages, ...otherMessages]} onRead={reading.markRead} actions={<><Button size="sm" variant="secondary" disabled={busy} onClick={() => void run(checkRelay)}>{m['relay.check_now']()}</Button><Link to="/exchange" className={buttonVariants({ variant: 'secondary', size: 'sm' })}>{m['exchange.title']()}</Link></>} />
}
