import { api } from '@/lib/api'
import { useQuery } from '@tanstack/react-query'
import * as z from 'zod'

const healthRow = z.object({
  id: z.string(),
  prisonerId: z.string(),
  firstName: z.string(),
  lastName: z.string(),
  eventType: z.string(),
  facilityName: z.string().nullable(),
  occurredAt: z.number(),
  authorizedBy: z.string().nullable(),
  notes: z.string().nullable(),
})
export type HealthRow = z.infer<typeof healthRow>

const programmeRow = z.object({
  id: z.string(),
  prisonerId: z.string(),
  firstName: z.string(),
  lastName: z.string(),
  statusLegal: z.string(),
  category: z.string(),
  programmeName: z.string(),
  status: z.string(),
  startedAt: z.number(),
  completedAt: z.number().nullable(),
  certificateReference: z.string().nullable(),
})
export type ProgrammeRow = z.infer<typeof programmeRow>

export const useHealthRows = (enabled: boolean) => useQuery({ queryKey: ['services', 'health'], enabled, queryFn: async () => z.array(healthRow).parse(await api('GET', '/api/prisons/health-events')) })
export const useProgrammeRows = () => useQuery({ queryKey: ['services', 'programmes'], queryFn: async () => z.array(programmeRow).parse(await api('GET', '/api/prisons/programme-participations')) })
