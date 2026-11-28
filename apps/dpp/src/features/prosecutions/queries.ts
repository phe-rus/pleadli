import { queryOptions, useQuery } from '@tanstack/react-query'
import { listProsecutions } from './data'

/** Hearings are recorded elsewhere (on the file, in the diary): this list follows them. */
export const prosecutionsOptions = () => queryOptions({ queryKey: ['hearings', 'prosecutions'] as const, queryFn: listProsecutions })
export const useProsecutions = () => useQuery(prosecutionsOptions())
