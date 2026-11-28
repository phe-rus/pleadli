import { ProsecutionsPage } from '@/features/prosecutions'
import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/_public/prosecutions/')({
  component: ProsecutionsPage,
})
