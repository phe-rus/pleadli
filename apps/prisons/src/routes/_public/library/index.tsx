import { createFileRoute, redirect } from '@tanstack/react-router'

/** The Library is no longer a place of its own: its folders and files are in Documents. Old links still land there. */
export const Route = createFileRoute('/_public/library/')({
  beforeLoad: () => {
    throw redirect({ to: '/documents', replace: true })
  },
})
