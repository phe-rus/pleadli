import * as m from '@/paraglide/messages'
import { format } from '@/lib/date'
import { Badge } from '@pleadli/ui/badge'
import { exportReferral, listIncoming, savePackage } from '@/features/exchange/data'
import { sendByPostbox } from '@/features/relay/data'
import { useQuery, useQueryClient } from '@tanstack/react-query'
import { useReferrals } from '@/features/referrals'
import { t } from '@pleadli/ui/goey-toaster'
import { Button } from '@pleadli/ui/button'
import { useState } from 'react'
import { ApiError } from '@/lib/api'
import { useAttention } from './queries'
import type { CaseStanding, Obligation } from './data'

const stageLine = (s: CaseStanding): string => {
  if (s.stage === 'with_dpp') return s.withDpp === 'accepted' ? m['attention.stand.accepted']() : m['attention.stand.awaiting']()
  const lines = {
    investigating: m['attention.stand.investigating'],
    returned: m['attention.stand.returned'],
    not_accepted: m['attention.stand.not_accepted'],
    declined: m['attention.stand.declined'],
    sanctioned: m['attention.stand.sanctioned'],
    closed: m['attention.stand.closed'],
  } as const
  return lines[s.stage as keyof typeof lines]()
}

const obligationLine = (o: Obligation): string => {
  const names = o.names.join(', ')
  const due = o.dueAt ? m['attention.stand.due']({ date: format(o.dueAt, 'd MMM yyyy') }) : ''
  switch (o.kind) {
    case 'directions': return m['attention.stand.directions']({ count: o.count, due })
    case 'not_accepted': return m['attention.stand.ob_not_accepted']()
    case 'declined': return m['attention.stand.ob_declined']()
    case 'witnesses': return m['attention.stand.witnesses']({ count: o.count, names, due })
    case 'exhibits': return m['attention.stand.exhibits']({ names })
  }
}

/** The DPP's own written reasons, read from the notice already stored on this computer. Nothing is invented: no reasons, no block. */
function DppReasons({ sourceId }: { sourceId: string | null }) {
  const { data } = useQuery({ queryKey: ['exchange', 'incoming'], queryFn: listIncoming, enabled: !!sourceId })
  const notice = data?.find((i) => i.id === sourceId)
  let reasons = ''
  try {
    reasons = notice ? String(JSON.parse(notice.payload).reasons ?? '').trim() : ''
  } catch {
    reasons = ''
  }
  if (!reasons) return null
  return (
    <blockquote className="mt-1 border-l-2 pl-3 text-xs">
      <p className="font-medium">{m['attention.stand.their_reasons']()}</p>
      <p className="whitespace-pre-line text-muted-foreground">{reasons}</p>
    </blockquote>
  )
}

/** The number of the charge sheet the DPP issued, read from the decision notice already stored here. No sheet in the notice, no line. */
function IssuedChargeSheet({ reference }: { reference: string }) {
  const { data } = useQuery({ queryKey: ['exchange', 'incoming'], queryFn: listIncoming })
  let numbers: string[] = []
  try {
    // A notice names the case by its police reference; it is not linked by id.
    const notices = (data ?? []).filter((i) => i.kind === 'decision_notice').sort((a, b) => b.receivedAt - a.receivedAt).map((i) => JSON.parse(i.payload))
    const docs = notices.find((p) => p.policeReference === reference && (p.documents ?? []).some((d: { kind?: string }) => d.kind === 'charge_sheet'))?.documents ?? []
    numbers = docs.filter((d: { kind?: string; reference?: string | null }) => d.kind === 'charge_sheet' && d.reference).map((d: { reference: string }) => d.reference)
  } catch {
    numbers = []
  }
  if (numbers.length === 0) return null
  return <p className="text-xs font-medium">{m['attention.stand.charge_sheet_no']({ numbers: numbers.join(', ') })}</p>
}

/** How the file leaves the station: as a sealed file saved to carry by hand, or sent through the postbox. */
function SendFile({ caseId }: { caseId: string }) {
  const { data: referrals } = useReferrals('')
  const qc = useQueryClient()
  const [busy, setBusy] = useState(false)
  const referral = (referrals ?? []).filter((r) => r.caseId === caseId && r.destinationType === 'dpp').sort((a, b) => b.referredAt - a.referredAt)[0]
  if (!referral) return null
  const go = async (route: 'file' | 'postbox') => {
    setBusy(true)
    try {
      if (route === 'file') await savePackage(await exportReferral(referral.id, 'file'))
      else {
        // Sealing is not sending: only the postbox call queues the package for the relay.
        await sendByPostbox(referral.id)
        await Promise.all([qc.invalidateQueries({ queryKey: ['exchange'] }), qc.invalidateQueries({ queryKey: ['postbox'] })])
        t.success(m['attention.stand.sent_postbox']())
      }
    } catch (error) {
      t.error(m['attention.stand.send_failed'](), { description: error instanceof ApiError ? error.message : m['common.try_again']() })
    } finally {
      setBusy(false)
    }
  }
  return (
    <div className="flex flex-wrap gap-2 pt-1">
      <Button size="sm" variant="secondary" disabled={busy} onClick={() => go('file')}>{m['attention.stand.save_file']()}</Button>
      <Button size="sm" variant="secondary" disabled={busy} onClick={() => go('postbox')}>{m['attention.stand.send_postbox']()}</Button>
    </div>
  )
}

/** Where a case stands with the DPP and what the station still has to do on it. Read from the one attention answer;
 * nothing here decides what a status means. Says nothing for a case that is simply under investigation with nothing owed. */
export function CaseStandingCard({ caseId }: { caseId: string }) {
  const { data } = useAttention()
  const s = data?.cases.find((c) => c.caseId === caseId)
  if (!s) return null
  if (s.stage === 'investigating' && s.obligations.length === 0) return null
  return (
    <section className="flex flex-col gap-2 rounded-lg border bg-muted/30 p-4" aria-label={m['attention.stand.title']()}>
      <div className="flex flex-wrap items-center gap-2">
        <h2 className="text-sm font-medium">{stageLine(s)}</h2>
        {s.obligations.length > 0 && <Badge variant="secondary">{m['attention.stand.to_do']({ count: s.obligations.length })}</Badge>}
      </div>
      {s.referredAt && (
        <p className="text-xs text-muted-foreground">
          {m['attention.stand.sent']({ office: s.referredTo ?? m['attention.stand.the_office'](), date: format(s.referredAt, 'd MMM yyyy') })}
          {s.referredBy ? ` · ${s.referredBy}` : ''}
        </p>
      )}
      {s.stage === 'with_dpp' && s.withDpp !== 'accepted' && <SendFile caseId={caseId} />}
      {s.stage === 'sanctioned' && <p className="text-xs">{m['attention.stand.next_sanctioned']()}</p>}
      {s.stage === 'sanctioned' && <IssuedChargeSheet reference={s.reference} />}
      {s.obligations.length > 0 && (
        <ul className="flex flex-col gap-1">
          {s.obligations.map((o, i) => (
            <li key={`${o.kind}-${i}`} className={o.urgent ? 'text-xs font-medium text-destructive' : 'text-xs'}>
              {obligationLine(o)}
              {o.kind === 'declined' && <DppReasons sourceId={o.sourceId} />}
            </li>
          ))}
        </ul>
      )}
    </section>
  )
}
