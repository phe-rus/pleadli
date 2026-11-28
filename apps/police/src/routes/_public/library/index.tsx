import { PoliceLibrary } from '@/features/library/file-library'
import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/_public/library/')({ component: RouteComponent })

/** The station's own folder in Documents, as a file manager. The path bar names the page. */
function RouteComponent() {
  return (
    <article className="page">
      <PoliceLibrary />
    </article>
  )
}
