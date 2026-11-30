import { useSecurityStatus } from '@/features/security'
import { listIncoming } from '@/features/interchange/data'
import { api, seg } from '@/lib/api'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'

export function usePostboxReading() {
  const { data: status } = useSecurityStatus()
  const officer = status?.actor?.id
  const qc = useQueryClient()
  const key = ['postbox', 'read', officer] as const
  const read = useQuery({ queryKey: key, queryFn: async () => await api('GET', '/api/relay/read') as string[], enabled: !!officer })
  const incoming = useQuery({ queryKey: ['postbox', 'incoming', officer], queryFn: listIncoming, enabled: !!officer, refetchInterval: 30_000 })
  const mark = useMutation({ mutationFn: (id: string) => api('POST', `/api/relay/inbox/${seg(id)}/read`, { body: {} }), onSuccess: (_, id) => qc.setQueryData<string[]>(key, (old = []) => [...new Set([...old, id])]) })
  const readIds = new Set(read.data ?? [])
  return { incoming: incoming.data ?? [], refresh: () => qc.invalidateQueries({ queryKey: ['postbox'] }), readIds, unread: (incoming.data ?? []).filter((m) => !readIds.has(m.id)).length, markRead: mark.mutate, error: mark.error ?? incoming.error ?? read.error }
}
