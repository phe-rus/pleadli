import { api } from '@/lib/api'
import { queryOptions } from '@tanstack/react-query'
import * as z from 'zod'

const obligationSchema = z.object({
  kind: z.string(),
  count: z.number(),
  names: z.array(z.string()),
  dueAt: z.number().nullable(),
  urgent: z.boolean(),
})

const heldCaseSchema = z.object({
  caseId: z.string(),
  reference: z.string(),
  stage: z.string(),
  assignedAt: z.number().nullable(),
  lastActivityAt: z.number().nullable(),
  inCells: z.number(),
  obligations: z.array(obligationSchema),
})

const officerLoadSchema = z.object({
  officerId: z.string(),
  name: z.string(),
  rank: z.string().nullable(),
  post: z.string().nullable(),
  inCharge: z.boolean(),
  onDuty: z.boolean(),
  cases: z.array(heldCaseSchema),
})

export const supervisionSchema = z.object({
  now: z.number(),
  unassigned: z.array(heldCaseSchema),
  officers: z.array(officerLoadSchema),
  heldWithoutHandler: z.number(),
  lastHandover: z
    .object({ outgoing: z.string().nullable(), incoming: z.string(), unit: z.string().nullable(), notes: z.string().nullable(), handedOverAt: z.number() })
    .nullable(),
})

export type Supervision = z.infer<typeof supervisionSchema>
export type HeldCase = z.infer<typeof heldCaseSchema>

export const supervisionOptions = () =>
  queryOptions({
    queryKey: ['supervision'] as const,
    queryFn: async () => supervisionSchema.parse(await api('/supervision')),
    retry: false,
  })
