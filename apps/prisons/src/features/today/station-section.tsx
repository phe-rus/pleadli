import type { TodayView } from '@/features/obligations'
import { format } from '@/lib/date'
import { m } from '@/paraglide/messages'
import { Link } from '@tanstack/react-router'
import type { ReactNode } from 'react'

type Line = { id: string; to: string; label: ReactNode; tone?: 'warn' | 'ok' }

/** The Officer in Charge's view of the establishment: facts from the records, each a link to the place that deals with it. */
export function StationSection({ today }: { today: TodayView }) {
  const s = today.station
  const lines: Line[] = []
  if (s.lastCountAt === null) lines.push({ id: 'count', to: '/security', label: m.station_no_count(), tone: 'warn' })
  else if (s.lastCountDifference !== 0) lines.push({ id: 'count', to: '/security', label: m.station_count_differs({ n: String(s.lastCountDifference), when: format(s.lastCountAt, 'p') }), tone: 'warn' })
  else lines.push({ id: 'count', to: '/security', label: m.station_count_matches({ when: format(s.lastCountAt, 'PPp') }), tone: 'ok' })
  if (s.lastCountAt !== null && !s.lastCountReviewed && s.lastCountDifference !== 0) lines.push({ id: 'review', to: '/security', label: m.station_count_unreviewed(), tone: 'warn' })
  if (s.courtAttention > 0) lines.push({ id: 'court-attention', to: '/movements', label: m.station_court_attention({ count: s.courtAttention }), tone: 'warn' })
  if ((s.courtUnverified ?? 0) > 0) lines.push({ id: 'court-unverified', to: '/legal', label: m.station_court_unverified({ count: s.courtUnverified ?? 0 }) })
  if (s.outAtCourt > 0) lines.push({ id: 'court', to: '/movements', label: m.station_out_at_court({ count: s.outAtCourt }) })
  if (s.dischargesWaiting > 0) lines.push({ id: 'discharges', to: '/movements', label: m.station_discharges_waiting({ count: s.dischargesWaiting }) })
  if (s.unplaced > 0) lines.push({ id: 'unplaced', to: '/security', label: m.station_unplaced({ count: s.unplaced }), tone: 'warn' })
  if (s.overCapacityUnits > 0) lines.push({ id: 'over', to: '/security', label: m.station_over_capacity({ count: s.overCapacityUnits }), tone: 'warn' })
  if (s.occurrencesUnreviewed > 0) lines.push({ id: 'occurrences', to: '/security', label: m.station_occurrences({ count: s.occurrencesUnreviewed }) })
  if (s.handoversWaiting > 0) lines.push({ id: 'handovers', to: '/security', label: m.station_handovers({ count: s.handoversWaiting }) })
  return (
    <section className="page-section" aria-labelledby="station-heading">
      <div className="section-head">
        <h2 id="station-heading">{m.station_heading()}</h2>
        <Link to="/security">{m.station_open_security()}</Link>
      </div>
      <ul className="border-y border-border/60">
        {lines.map((l) => (
          <li key={l.id} className="border-b border-border/60 last:border-b-0">
            <Link to={l.to} className={`flex items-center justify-between gap-3 py-2.5 text-sm no-underline ${l.tone === 'warn' ? 'text-destructive' : ''}`}>
              <span>{l.label}</span>
            </Link>
          </li>
        ))}
      </ul>
    </section>
  )
}
