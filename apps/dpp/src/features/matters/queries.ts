import { useMutation, useQuery, useQueryClient, queryOptions } from '@tanstack/react-query'
import { addMatterAction, assignMatter, closeMatter, createMatter, getMatter, linkMatterFile, listMatters, matterSummary, reopenMatter, updateMatter } from './data'
import type { MatterKind } from './schema'

export const mattersOptions = (kind: MatterKind) => queryOptions({ queryKey: ['matters', 'list', kind] as const, queryFn: () => listMatters(kind) })
export const useMatters = (kind: MatterKind) => useQuery(mattersOptions(kind))
export const matterOptions = (id: string) => queryOptions({ queryKey: ['matters', 'detail', id] as const, queryFn: () => getMatter(id) })
export const useMatter = (id: string | null) => useQuery({ ...matterOptions(id ?? ''), enabled: !!id })
export const matterSummaryOptions = () => queryOptions({ queryKey: ['matters', 'summary'] as const, queryFn: matterSummary, retry: false })
export const useMatterSummary = () => useQuery(matterSummaryOptions())

/** Every change to a matter puts the new detail in place and refreshes what lists it, the overview counts and the diary. */
function useChange<I>(fn: (input: I) => Promise<import('./schema').MatterDetail>) {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: fn,
    onSuccess: (detail) => {
      queryClient.setQueryData(['matters', 'detail', detail.id], detail)
      void queryClient.invalidateQueries({ queryKey: ['matters'] })
      void queryClient.invalidateQueries({ queryKey: ['documents'] })
      void queryClient.invalidateQueries({ queryKey: ['calendar'] })
      void queryClient.invalidateQueries({ queryKey: ['office'] })
    },
  })
}
export const useCreateMatter = () => useChange(createMatter)
export const useUpdateMatter = () => useChange(updateMatter)
export const useAssignMatter = () => useChange(assignMatter)
export const useMatterAction = () => useChange(addMatterAction)
export const useCloseMatter = () => useChange(closeMatter)
export const useReopenMatter = () => useChange(reopenMatter)
export const useLinkMatterFile = () => useChange(linkMatterFile)
