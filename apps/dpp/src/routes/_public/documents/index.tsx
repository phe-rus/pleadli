import * as m from '@/paraglide/messages'
import { VerifyDocument } from '@/features/documents/seals'
import { DocumentLibrary, documentsOptions } from '@/features/documents'
import { decisionsOptions } from '@/features/decisions'
import { OfficeRecords } from '@/features/documents/office-records'
import { Segmented } from '@pleadli/ui/segmented'
import { createFileRoute, useNavigate } from '@tanstack/react-router'
import { NewOfficePaperButton } from '@/features/templates/office-new'
import { Button } from '@pleadli/ui/button'
import { Dialog, DialogContent, DialogTrigger } from '@pleadli/ui/dialog'

export const Route = createFileRoute('/_public/documents/')({
  validateSearch: (search: Record<string, unknown>): { view?: 'records' } => (search.view === 'records' ? { view: 'records' } : {}),
  loader: async ({ context }) => {
    await Promise.all([
      context.queryClient.query({ ...documentsOptions(), staleTime: 'static' }),
      context.queryClient.query({ ...decisionsOptions(), staleTime: 'static' }),
    ])
  },
  component: RouteComponent,
})

/** The official documents DPP produces from its own record. Each is prepared
 * from a decision as a draft, read, then issued, after which it is frozen. Each
 * prints, saves as PDF through the print dialog, and downloads as DOCX or
 * Markdown. */
function RouteComponent() {
  const { view } = Route.useSearch()
  const navigate = useNavigate()
  return (
    <article className="page">
      <header className="page-header">
        <div>
          <h1>{m["nav.item.documents"]()}</h1>
          <p>{m["page.documents.about"]()}</p>
        </div>
        <div className="page-actions">
          <Segmented
            label={m["nav.item.documents"]()}
            value={view ?? 'papers'}
            onChange={(next) => void navigate({ to: '/documents', search: next === 'records' ? { view: 'records' } : {}, replace: true })}
            items={[
              { value: 'papers', label: m["doc.papers_view"]() },
              { value: 'records', label: m["doc.office_records"]() },
            ]}
          />
          <NewOfficePaperButton />
          {/* Checking a paper someone hands you is occasional: a sheet, not a form on the page. */}
          <Dialog>
            <DialogTrigger render={<Button size="sm" variant="secondary">{m["doc.verify_button"]()}</Button>} />
            <DialogContent className="sm:max-w-lg">
              <VerifyDocument />
            </DialogContent>
          </Dialog>
        </div>
      </header>

      {view === 'records' ? <OfficeRecords /> : <DocumentLibrary />}
    </article>
  )
}
