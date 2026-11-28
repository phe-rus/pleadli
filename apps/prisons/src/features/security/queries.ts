import { api } from '@/lib/api'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import * as z from 'zod'
import { expectedLineSchema, handoverSchema, headcountSchema, occurrenceSchema, unitSchema } from './schema'

const KEY = ['security'] as const

export const useUnits = () => useQuery({ queryKey: [...KEY, 'units'], queryFn: async () => z.array(unitSchema).parse(await api('GET', '/api/prisons/accommodation')) })
export const useCounts = () => useQuery({ queryKey: [...KEY, 'counts'], queryFn: async () => z.array(headcountSchema).parse(await api('GET', '/api/prisons/counts')) })
export const useOccurrences = () => useQuery({ queryKey: [...KEY, 'occurrences'], queryFn: async () => z.array(occurrenceSchema).parse(await api('GET', '/api/prisons/occurrences')) })
export const useHandovers = () => useQuery({ queryKey: [...KEY, 'handovers'], queryFn: async () => z.array(handoverSchema).parse(await api('GET', '/api/prisons/handovers')) })
export const useExpected = (enabled: boolean) =>
  useQuery({ queryKey: [...KEY, 'expected'], enabled, queryFn: async () => z.array(expectedLineSchema).parse(await api('GET', '/api/prisons/counts/expected')) })

/** One mutation shape for every write on this page: post, then refresh everything it can have changed. */
export function useSecurityAction<T = unknown>(path: string | ((v: T) => string), method: 'POST' = 'POST') {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (variables: T) => api(method, typeof path === 'function' ? path(variables) : path, { body: variables as object }),
    onSuccess: async () => {
      await qc.invalidateQueries({ queryKey: KEY })
      await qc.invalidateQueries({ queryKey: ['prisoners'] })
      await qc.invalidateQueries({ queryKey: ['today'] })
    },
  })
}
