import * as z from 'zod'
import { api } from '@/lib/api'
import { createReleaseSchema, dischargeAssessmentSchema, releaseSchema, type CreateReleaseInput } from './schema'

export async function createRelease(input: CreateReleaseInput) {
  const parsed = createReleaseSchema.parse(input)
  const body = {
    ...parsed,
    orderedBy: parsed.orderedBy || null,
    basis: parsed.basis || null,
    notes: parsed.notes || null,
    exception: parsed.exception
      ? { reason: parsed.exception.reason, authoriser: parsed.exception.authoriser }
      : null,
  }
  return releaseSchema.parse(await api('POST', '/api/prisons/releases', { body }))
}

export async function listReleasesForPrisoner(prisonerId: string) {
  const rows = await api('GET', `/api/prisons/prisoners/${encodeURIComponent(prisonerId)}/releases`)
  return z.array(releaseSchema).parse(rows)
}

export async function getDischargeCheck(prisonerId: string) {
  return dischargeAssessmentSchema.parse(await api('GET', `/api/prisons/prisoners/${encodeURIComponent(prisonerId)}/discharge-check`))
}

export const dischargeOrderSchema = z.object({ id: z.string(), prisonerId: z.string(), state: z.string(), releaseType: z.string(), authorisedBy: z.string(), authorisedAt: z.number() })

/** The first of the two acts: the authority is verified and the discharge authorised. The person leaves at the Gate. */
export async function authoriseDischarge(input: CreateReleaseInput) {
  const parsed = createReleaseSchema.parse(input)
  const body = {
    ...parsed,
    orderedBy: parsed.orderedBy || null,
    basis: parsed.basis || null,
    notes: parsed.notes || null,
    exception: parsed.exception ? { reason: parsed.exception.reason, authoriser: parsed.exception.authoriser } : null,
  }
  return dischargeOrderSchema.parse(await api('POST', '/api/prisons/discharge-orders', { body }))
}

export type AuthorityEventInput = {
  authorityKind: string
  authorityId: string
  event: 'ended' | 'clarification_requested'
  basis?: string | null
  eventOn?: number | null
  reference?: string | null
  documentForm?: string | null
  note?: string | null
}

/** Record what happened to a detention authority (it ended, was recorded in error, or needs legal clarification). */
export async function recordAuthorityEvent(input: AuthorityEventInput) {
  await api('POST', '/api/prisons/authorities/event', { body: input })
}
