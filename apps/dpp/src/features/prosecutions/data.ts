import { api } from '@/lib/api'
import * as z from 'zod'

export const proceedingSchema = z.object({
  fileId: z.string(),
  title: z.string(),
  reference: z.string().nullable(),
  courtCaseNumber: z.string().nullable(),
  kind: z.string(),
  accused: z.string().nullable(),
  offence: z.string().nullable(),
  holderId: z.string().nullable(),
  holderName: z.string().nullable(),
  court: z.string().nullable(),
  nextAt: z.number().nullable(),
  nextKind: z.string().nullable(),
  lastAt: z.number().nullable(),
  lastKind: z.string().nullable(),
  lastOutcome: z.string().nullable(),
  toRecord: z.number(),
  adjournments: z.number(),
  prosecutionAdjournments: z.number(),
  unserved: z.number(),
  openLinked: z.number(),
})
export type Proceeding = z.infer<typeof proceedingSchema>

export const listProsecutions = async () => z.array(proceedingSchema).parse(await api('GET', '/api/prosecutions'))
