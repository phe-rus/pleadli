import { DocumentReader, documentOptions, documentsOptions } from '@/features/documents'
import { decisionsForFileOptions } from '@/features/decisions'
import { EmptyNote } from '@/components/planned'
import { ApiError } from '@/lib/api'
import * as m from '@/paraglide/messages'
import { Button } from '@pleadli/ui/button'
import { createFileRoute, Link } from '@tanstack/react-router'

export const Route = createFileRoute('/_public/documents/$documentId')({
  loader: async ({ context, params }) => {
    const { queryClient } = context
    const doc = await queryClient.query({ ...documentOptions(params.documentId), staleTime: 'static' })
    await Promise.all([
      queryClient.query({ ...documentsOptions(), staleTime: 'static' }),
      doc.prosecutionFileId ? queryClient.query({ ...decisionsForFileOptions(doc.prosecutionFileId), staleTime: 'static' }) : Promise.resolve(),
    ])
  },
  // A paper about a record this person is not given is refused by the server with its reason; say it plainly.
  errorComponent: ({ error, reset }) =>
    error instanceof ApiError && error.status === 403 ? (
      <article className="page">
        <EmptyNote>{error.message}</EmptyNote>
        <Button variant="secondary" size="sm" className="w-fit" render={<Link to="/documents" />}>{m["doc.back_to_documents"]()}</Button>
      </article>
    ) : (
      <article className="page">
        <EmptyNote>{m["shell.error.body"]()}</EmptyNote>
        <Button size="sm" className="w-fit" onClick={reset}>{m["shell.error.retry"]()}</Button>
      </article>
    ),
  component: RouteComponent,
})

function RouteComponent() {
  const { documentId } = Route.useParams()
  return <DocumentReader id={documentId} />
}
