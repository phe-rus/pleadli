import * as m from '@/paraglide/messages'
import { OfficeRecords } from '@/features/documents/office-records'
import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/_public/library/')({ component: RouteComponent })

/** The old address of the office's records, now a view inside Documents. */
function RouteComponent() {
  return (
    <article className="page">
      <header className="page-header">
        <div>
          <h1>{m['records.title']()}</h1>
        </div>
      </header>
      <OfficeRecords />
    </article>
  )
}
