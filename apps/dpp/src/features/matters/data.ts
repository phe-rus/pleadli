import { api, seg } from '@/lib/api'
import * as z from 'zod'
import { detailSchema, matterSchema, summarySchema, type MatterKind } from './schema'

export const listMatters = async (kind: MatterKind) => z.array(matterSchema).parse(await api('GET', '/api/matters', { query: { kind } }))
export const getMatter = async (id: string) => detailSchema.parse(await api('GET', `/api/matters/${seg(id)}`))
export const matterSummary = async () => summarySchema.parse(await api('GET', '/api/matters/summary'))

export type NewMatter = {
  kind: MatterKind
  receivedAt?: number
  channel?: string | null
  fromRole?: string | null
  fromName?: string | null
  fromAge?: number | null
  fromSex?: string | null
  fromContact?: string | null
  confidential?: boolean
  policeStation?: string | null
  policeReference?: string | null
  accusedName?: string | null
  category?: string | null
  subject: string
  details?: string | null
  fileId?: string | null
  dueAt?: number | null
}
export const createMatter = async (input: NewMatter) => detailSchema.parse(await api('POST', '/api/matters', { body: input }))
export const updateMatter = async ({ id, ...input }: { id: string } & Record<string, unknown>) => detailSchema.parse(await api('PUT', `/api/matters/${seg(id)}`, { body: input }))
export const assignMatter = async ({ id, staffId }: { id: string; staffId: string | null }) => detailSchema.parse(await api('POST', `/api/matters/${seg(id)}/assign`, { body: { staffId } }))
export const addMatterAction = async ({ id, ...input }: { id: string; kind: string; text?: string; at?: number }) => detailSchema.parse(await api('POST', `/api/matters/${seg(id)}/actions`, { body: input }))
export const closeMatter = async ({ id, ...input }: { id: string; outcome: string; note?: string; referredTo?: string; feedbackAt?: number; fileId?: string }) => detailSchema.parse(await api('POST', `/api/matters/${seg(id)}/close`, { body: input }))
export const reopenMatter = async ({ id, note }: { id: string; note?: string }) => detailSchema.parse(await api('POST', `/api/matters/${seg(id)}/reopen`, { body: { note } }))
export const linkMatterFile = async ({ id, fileId }: { id: string; fileId: string | null }) => detailSchema.parse(await api('PUT', `/api/matters/${seg(id)}/file`, { body: { fileId } }))
