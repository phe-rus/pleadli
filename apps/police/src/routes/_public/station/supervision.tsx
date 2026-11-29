import { SupervisionPage } from '@/features/supervision'
import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/_public/station/supervision')({
  component: SupervisionPage,
})
