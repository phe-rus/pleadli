import { api } from '@/lib/api'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import * as z from 'zod'

export const gateCourtSchema = z.object({
  id: z.string(),
  prisonerId: z.string(),
  firstName: z.string(),
  lastName: z.string(),
  courtReference: z.string().nullable(),
  productionDate: z.number(),
  purpose: z.string().nullable(),
  productionMethod: z.string(),
  state: z.string(),
  departedAt: z.number().nullable(),
  departedBy: z.string().nullable(),
})
export type GateCourt = z.infer<typeof gateCourtSchema>

export const dischargeRowSchema = z.object({
  id: z.string(),
  prisonerId: z.string(),
  firstName: z.string(),
  lastName: z.string(),
  releaseType: z.string(),
  orderedBy: z.string().nullable(),
  basis: z.string().nullable(),
  authorisedBy: z.string(),
  authorisedAt: z.number(),
  state: z.string(),
  exceptionReason: z.string().nullable(),
})
export type DischargeRow = z.infer<typeof dischargeRowSchema>

export const useGateCourt = () => useQuery({ queryKey: ['gate', 'court'], queryFn: async () => z.array(gateCourtSchema).parse(await api('GET', '/api/prisons/gate/court')) })
export const useGateDischarges = () => useQuery({ queryKey: ['gate', 'discharges'], queryFn: async () => z.array(dischargeRowSchema).parse(await api('GET', '/api/prisons/discharge-orders')) })

/** Every act at the gate changes who is where, so all the places that show that are refreshed. */
export function useGateAction<T>(path: (v: T) => string, body: (v: T) => object = () => ({})) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (v: T) => api('POST', path(v), { body: body(v) }),
    onSuccess: async () => {
      for (const key of ['gate', 'security', 'prisoners', 'today', 'releases', 'court-productions', 'custody', 'legal', 'remand']) await qc.invalidateQueries({ queryKey: [key] })
    },
  })
}
