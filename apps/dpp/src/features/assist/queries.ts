import { queryOptions, useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { assistContext } from './context'
import { arrangeScans, getAssistSettings, getLatestBrief, getMyKey, removeMyKey, requestBrief, saveAssistSettings, setMyKey, type AssistSettingsChange } from './data'

export const assistSettingsOptions = () => queryOptions({ queryKey: ['assist', 'settings'] as const, queryFn: getAssistSettings })
export const useAssistSettings = () => useQuery(assistSettingsOptions())

export const myKeyOptions = () => queryOptions({ queryKey: ['assist', 'my-key'] as const, queryFn: getMyKey })
export const useMyKey = () => useQuery(myKeyOptions())
export function useSaveMyKey() {
  const queryClient = useQueryClient()
  return useMutation({ mutationFn: (key: string | null) => (key === null ? removeMyKey() : setMyKey(key)), onSuccess: (k) => queryClient.setQueryData(['assist', 'my-key'], k) })
}

export const briefOptions = (fileId: string) => queryOptions({ queryKey: ['assist', 'brief', fileId] as const, queryFn: () => getLatestBrief(fileId) })
export const useBrief = (fileId: string) => useQuery(briefOptions(fileId))

export function useSaveAssistSettings() {
  const queryClient = useQueryClient()
  return useMutation({ mutationFn: (change: AssistSettingsChange) => saveAssistSettings(change), onSuccess: (s) => queryClient.setQueryData(['assist', 'settings'], s) })
}

export function useRequestBrief(fileId: string) {
  const queryClient = useQueryClient()
  return useMutation({ mutationFn: () => requestBrief(fileId, assistContext(fileId)), onSuccess: (b) => queryClient.setQueryData(['assist', 'brief', fileId], b) })
}

export function useArrangeScans(fileId: string) {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (attachmentIds: string[]) => arrangeScans(fileId, attachmentIds, assistContext(fileId)),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['file-items', fileId] }),
  })
}
