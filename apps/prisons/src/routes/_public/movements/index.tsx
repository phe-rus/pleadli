import { GatePage } from '@/features/gate'
import { transfersOptions } from '@/features/transfers'
import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/_public/movements/')({
  loader: async ({ context }) => {
    await context.queryClient.query({ ...transfersOptions(), staleTime: 'static' })
  },
  component: GatePage,
})
