import { useMe } from '@/features/session'
import { listIncoming } from '@/features/exchange/data'
import { api } from '@/lib/api'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'

export function usePostboxReading() {
  const { data: me } = useMe()
  const qc = useQueryClient()
  const key = ['postbox', 'read', me?.officerId] as const
  const read = useQuery({ queryKey: key, queryFn: (): Promise<string[]> => api('/relay/read'), enabled: !!me?.officerId })
  const incoming = useQuery({ queryKey: ['postbox', 'incoming', me?.officerId], queryFn: listIncoming, enabled: !!me?.officerId, refetchInterval: 30_000 })
  const mark = useMutation({ mutationFn: (id: string) => api(`/relay/inbox/${encodeURIComponent(id)}/read`, { method: 'POST', body: '{}' }), onSuccess: (_, id) => qc.setQueryData<string[]>(key, (old = []) => [...new Set([...old, id])]) })
  const readIds = new Set(read.data ?? [])
  return { incoming: incoming.data ?? [], refresh: () => qc.invalidateQueries({ queryKey: ['postbox'] }), readIds, unread: (incoming.data ?? []).filter((m) => !readIds.has(m.id)).length, markRead: mark.mutate, error: mark.error ?? incoming.error ?? read.error }
}
