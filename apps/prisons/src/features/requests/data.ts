import * as z from 'zod'
import { api, ApiError } from '@/lib/api'
import {
  createRequestSchema,
  requestSchema,
  resolveRequestSchema,
  type CreateRequestInput,
  type ResolveRequestInput,
} from './schema'

export async function createRequest(input: CreateRequestInput) {
  const body = createRequestSchema.parse(input)
  return requestSchema.parse(await api('POST', '/api/prisons/requests', { body }))
}

export async function resolveRequest(id: string, input: ResolveRequestInput) {
  const parsed = resolveRequestSchema.parse(input)
  const body = { ...parsed, outcomeNote: parsed.outcomeNote || null }
  return requestSchema.parse(await api('PUT', `/api/prisons/requests/${encodeURIComponent(id)}/resolve`, { body }))
}

export async function listRequests() {
  return z.array(requestSchema).parse(await api('GET', '/api/prisons/requests'))
}

export async function listRequestsForPrisoner(prisonerId: string) {
  // Complaints and petitions are readable only by staff who hold the request permission. For anyone else the prisoner's
  // file simply carries none, instead of failing to open.
  try {
    const rows = await api('GET', `/api/prisons/prisoners/${encodeURIComponent(prisonerId)}/requests`)
    return z.array(requestSchema).parse(rows)
  } catch (error) {
    if (error instanceof ApiError && error.status === 403) return []
    throw error
  }
}
