import { MattersPage } from '@/features/matters'
import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/_public/complaints/')({
  validateSearch: (search: Record<string, unknown>): { open?: string } => (typeof search.open === 'string' ? { open: search.open } : {}),
  component: RouteComponent,
})

function RouteComponent() {
  const { open } = Route.useSearch()
  return <MattersPage kind="complaint" open={open} />
}
