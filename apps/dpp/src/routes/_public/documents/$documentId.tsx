import { DocumentReader, documentOptions, documentsOptions } from '@/features/documents'
import { decisionsForFileOptions } from '@/features/decisions'
import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/_public/documents/$documentId')({
  loader: async ({ context, params }) => {
    const { queryClient } = context
    const doc = await queryClient.query({ ...documentOptions(params.documentId), staleTime: 'static' })
    await Promise.all([
      queryClient.query({ ...documentsOptions(), staleTime: 'static' }),
      doc.prosecutionFileId ? queryClient.query({ ...decisionsForFileOptions(doc.prosecutionFileId), staleTime: 'static' }) : Promise.resolve(),
    ])
  },
  component: RouteComponent,
})

function RouteComponent() {
  const { documentId } = Route.useParams()
  return <DocumentReader id={documentId} />
}
