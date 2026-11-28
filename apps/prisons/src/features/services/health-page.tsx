import { InPageTabs } from '@/components/place-tabs'
import { healthEventTypeLabel, useHospitalised } from '@/features/health-events'
import { usePermissions } from '@/features/session'
import { format } from '@/lib/date'
import { m } from '@/paraglide/messages'
import { Badge } from '@pleadli/ui/badge'
import { Link } from '@tanstack/react-router'
import { useState } from 'react'
import { useHealthRows } from './queries'

/**
 * Health: the prison's medical work across everyone held. Clinical notes are confidential and open only to staff who
 * hold the health permission; what any officer needs (that someone is away at hospital and when they return) is on
 * the Gate and Station. The Mandela Rules' principle that health care is a State responsibility, equivalent to the
 * community's, is the standard here; no clinical procedure is invented.
 */
export function HealthPage() {
  const { can } = usePermissions()
  const rows = useHealthRows(can('health.read'))
  const { data: away } = useHospitalised()
  const [tab, setTab] = useState<'hospital' | 'events'>('hospital')
  return (
    <article className="page">
      <header className="page-header">
        <div>
          <h1>{m.services_health_title()}</h1>
          <p className="md:max-w-xl">{m.services_health_intro()}</p>
        </div>
      </header>
      <InPageTabs
        label={m.services_health_title()}
        active={tab}
        onChange={setTab}
        tabs={[
          { id: 'hospital', label: m.services_health_hospital(), count: away.length },
          { id: 'events', label: m.services_health_events(), count: rows.data?.length },
        ]}
      />
      {tab === 'hospital' &&
        (away.length === 0 ? (
          <p className="py-6 text-sm text-muted-foreground">{m.services_health_nobody_away()}</p>
        ) : (
          <ul>
            {away.map((a) => (
              <li key={a.prisonerId} className="flex items-center justify-between gap-3 border-b py-3 text-sm">
                <div className="flex flex-col">
                  <Link to="/prisoners/$prisonerId" params={{ prisonerId: a.prisonerId }} className="font-medium hover:underline">
                    {a.firstName} {a.lastName}
                  </Link>
                  <span className="text-muted-foreground">
                    {healthEventTypeLabel(a.eventType)} · {a.facilityName ?? ''} · {format(a.occurredAt, 'PP')}
                  </span>
                </div>
                <Badge variant="outline">{m.services_health_awaiting_return()}</Badge>
              </li>
            ))}
          </ul>
        ))}
      {tab === 'events' &&
        ((rows.data ?? []).length === 0 ? (
          <p className="py-6 text-sm text-muted-foreground">{m.services_health_none()}</p>
        ) : (
          <ul>
            {(rows.data ?? []).map((r) => (
              <li key={r.id} className="flex flex-col gap-1 border-b py-3 text-sm">
                <div className="flex items-center justify-between gap-3">
                  <Link to="/prisoners/$prisonerId" params={{ prisonerId: r.prisonerId }} className="font-medium hover:underline">
                    {r.firstName} {r.lastName}
                  </Link>
                  <span className="text-muted-foreground">{format(r.occurredAt, 'PPp')}</span>
                </div>
                <span>
                  {healthEventTypeLabel(r.eventType)}
                  {r.facilityName ? ` · ${r.facilityName}` : ''}
                </span>
                {r.notes && <span className="whitespace-pre-wrap text-muted-foreground">{r.notes}</span>}
              </li>
            ))}
          </ul>
        ))}
      <p className="text-xs text-muted-foreground">{m.services_health_record_from_file()}</p>
    </article>
  )
}
