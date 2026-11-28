import { queryOptions, useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { listRemandProceedings, recordRemandProceeding, type RecordProceedingInput } from './data'

export const remandProceedingsOptions = (prisonerId: string) =>
  queryOptions({ queryKey: ['remand-proceedings', prisonerId] as const, queryFn: () => listRemandProceedings(prisonerId) })

export const useRemandProceedings = (prisonerId: string) => useQuery(remandProceedingsOptions(prisonerId))

export function useRecordRemandProceeding() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (input: RecordProceedingInput) => recordRemandProceeding(input),
    onSuccess: (_, input) => {
      // Every workspace reads the same result: refresh them all.
      for (const key of ['remand-proceedings', 'prisoners', 'custody', 'legal', 'today', 'obligations', 'court-productions']) queryClient.invalidateQueries({ queryKey: [key] })
      queryClient.invalidateQueries({ queryKey: ['remand-proceedings', input.prisonerId] })
    },
  })
}
