import * as z from 'zod'
import { api } from '@/lib/api'
import { remandProceedingSchema } from './schema'

export async function listRemandProceedings(prisonerId: string) {
  return z.array(remandProceedingSchema).parse(await api('GET', `/api/prisons/prisoners/${encodeURIComponent(prisonerId)}/remand-proceedings`))
}

export type RecordProceedingInput = {
  id?: string
  prisonerId: string
  offence: string | null
  highCourtOnly: boolean
  arrestedOn: number | null
  firstRemandOn: number | null
  firstRemandBasis: string | null
  firstRemandVerified: boolean
  custodyInterrupted: boolean
  trialCommencedOn: number | null
  committedOn: number | null
  bailOrderedOn: number | null
  note: string | null
  reason: string | null
}

export async function recordRemandProceeding(input: RecordProceedingInput) {
  return remandProceedingSchema.parse(await api('POST', '/api/prisons/remand-proceedings', { body: input }))
}
