import { queryOptions, useMutation, useQuery, useQueryClient, useSuspenseQuery } from '@tanstack/react-query'
import {
  getLocalNetworkInfo,
  getLocalPairingQr,
  getRemoteAccessStatus,
  setRemoteAccessEnabled,
} from './data'

export const remoteAccessStatusOptions = () =>
  queryOptions({
    queryKey: ['remoteAccessStatus'] as const,
    queryFn: () => getRemoteAccessStatus(),
  })

export function useRemoteAccessStatus() {
  return useSuspenseQuery(remoteAccessStatusOptions())
}

export function useSetRemoteAccessEnabled() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (enabled: boolean) => setRemoteAccessEnabled(enabled),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['remoteAccessStatus'] })
    },
  })
}

export const localNetworkInfoOptions = () =>
  queryOptions({
    queryKey: ['localNetworkInfo'] as const,
    queryFn: () => getLocalNetworkInfo(),
  })

export function useLocalNetworkInfo() {
  return useSuspenseQuery(localNetworkInfoOptions())
}

export function useLocalPairingQr(enabled: boolean) {
  return useQuery({
    queryKey: ['localPairingQr'] as const,
    queryFn: () => getLocalPairingQr(),
    enabled,
  })
}

