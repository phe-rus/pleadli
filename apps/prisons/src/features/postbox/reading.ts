import { usePermissions, useSession } from '@/features/session'
import { getRelay } from '@/features/relay/data'
import { api } from '@/lib/api'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'

export function usePostboxReading() {
  const { data: session } = useSession()
  const { can } = usePermissions()
  const officer = session?.officer.id
  const enabled = !!officer && can('court.manage')
  const qc = useQueryClient()
  const key = ['postbox', 'read', officer] as const
  const read = useQuery({ queryKey: key, queryFn: async () => await api('GET', '/api/prisons/relay/read') as string[], enabled })
  const relay = useQuery({ queryKey: ['postbox', 'incoming', officer], queryFn: getRelay, enabled, refetchInterval: 30_000 })
  const mark = useMutation({ mutationFn: (id: string) => api('POST', `/api/prisons/relay/inbox/${encodeURIComponent(id)}/read`, { body: {} }), onSuccess: (_, id) => qc.setQueryData<string[]>(key, (old = []) => [...new Set([...old, id])]) })
  const readIds = new Set(read.data ?? [])
  return { relay: relay.data ?? null, refresh: () => qc.invalidateQueries({ queryKey: ['postbox'] }), readIds, unread: (relay.data?.received ?? []).filter((m) => !readIds.has(m.id)).length, markRead: mark.mutate, error: mark.error ?? relay.error ?? read.error }
}
