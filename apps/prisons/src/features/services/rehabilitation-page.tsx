import { InPageTabs } from '@/components/place-tabs'
import { programmeCategoryLabel, programmeStatusLabel } from '@/features/programme-participations'
import { format } from '@/lib/date'
import { m } from '@/paraglide/messages'
import { Badge } from '@pleadli/ui/badge'
import { Link } from '@tanstack/react-router'
import { useState } from 'react'
import { useProgrammeRows } from './queries'

/**
 * Rehabilitation: participation in education, vocational training, work and other programmes across everyone held.
 * Uganda Prisons describes its rehabilitation and reintegration role in general terms; no output, quota or
 * remission credit is calculated here, and participation never feeds a sentence calculation.
 */
export function RehabilitationPage() {
  const { data } = useProgrammeRows()
  const rows = data ?? []
  const [tab, setTab] = useState<'running' | 'finished'>('running')
  const shown = rows.filter((r) => (tab === 'finished' ? r.completedAt !== null : r.completedAt === null))
  return (
    <article className="page">
      <header className="page-header">
        <div>
          <h1>{m.services_rehab_title()}</h1>
          <p className="md:max-w-xl">{m.services_rehab_intro()}</p>
        </div>
      </header>
      <InPageTabs
        label={m.services_rehab_title()}
        active={tab}
        onChange={setTab}
        tabs={[
          { id: 'running', label: m.services_rehab_running(), count: rows.filter((r) => r.completedAt === null).length },
          { id: 'finished', label: m.services_rehab_finished(), count: rows.filter((r) => r.completedAt !== null).length },
        ]}
      />
      {shown.length === 0 ? (
        <p className="py-6 text-sm text-muted-foreground">{m.services_rehab_none()}</p>
      ) : (
        <ul>
          {shown.map((r) => (
            <li key={r.id} className="flex items-center justify-between gap-3 border-b py-3 text-sm">
              <div className="flex flex-col">
                <Link to="/prisoners/$prisonerId" params={{ prisonerId: r.prisonerId }} className="font-medium hover:underline">
                  {r.firstName} {r.lastName}
                </Link>
                <span className="text-muted-foreground">
                  {r.programmeName} · {programmeCategoryLabel(r.category)} · {m.services_rehab_since({ date: format(r.startedAt, 'PP') })}
                </span>
              </div>
              <div className="flex items-center gap-2">
                {r.certificateReference && <Badge variant="outline">{r.certificateReference}</Badge>}
                <Badge variant="secondary">{programmeStatusLabel(r.status)}</Badge>
              </div>
            </li>
          ))}
        </ul>
      )}
      <p className="text-xs text-muted-foreground">{m.services_rehab_record_from_file()}</p>
    </article>
  )
}
