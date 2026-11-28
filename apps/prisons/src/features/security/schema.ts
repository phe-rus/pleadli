import * as z from 'zod'
import { m } from '@/paraglide/messages'

export const unitSchema = z.object({
  id: z.string(),
  name: z.string(),
  kind: z.string(),
  holds: z.string(),
  capacity: z.number().nullable(),
  active: z.boolean(),
  registered: z.number(),
  away: z.number(),
})
export type Unit = z.infer<typeof unitSchema>

export const countLineSchema = z.object({
  id: z.string(),
  unitId: z.string().nullable(),
  unitName: z.string(),
  registered: z.number(),
  away: z.number(),
  counted: z.number(),
})

export const headcountSchema = z.object({
  id: z.string(),
  takenAt: z.number(),
  takenBy: z.string(),
  kind: z.string(),
  note: z.string().nullable(),
  reviewedBy: z.string().nullable(),
  reviewedAt: z.number().nullable(),
  reviewNote: z.string().nullable(),
  lines: z.array(countLineSchema),
  difference: z.number(),
})
export type Headcount = z.infer<typeof headcountSchema>

export const expectedLineSchema = z.object({ unitId: z.string().nullable(), unitName: z.string(), registered: z.number(), away: z.number() })
export type ExpectedLine = z.infer<typeof expectedLineSchema>

export const occurrenceSchema = z.object({
  id: z.string(),
  occurredAt: z.number(),
  kind: z.string(),
  summary: z.string(),
  detail: z.string().nullable(),
  prisonerId: z.string().nullable(),
  reportedBy: z.string(),
  reviewedBy: z.string().nullable(),
  reviewedAt: z.number().nullable(),
  reviewNote: z.string().nullable(),
})
export type Occurrence = z.infer<typeof occurrenceSchema>

export const handoverSchema = z.object({
  id: z.string(),
  handedOverAt: z.number(),
  shiftLabel: z.string().nullable(),
  fromOfficer: z.string(),
  notes: z.string(),
  acknowledgedBy: z.string().nullable(),
  acknowledgedAt: z.number().nullable(),
})
export type Handover = z.infer<typeof handoverSchema>

export const unitKinds = ['ward', 'cell', 'block', 'hospital', 'other'] as const
export const unitHolds = ['any', 'unconvicted', 'convicted', 'civil', 'female', 'hospital'] as const
export const occurrenceKinds = ['escape', 'attempted_escape', 'injury', 'death', 'assault', 'prohibited_article', 'fire', 'disturbance', 'illness', 'other'] as const
export const countKinds = ['unlock', 'lock_up', 'other'] as const

const kindLabels: Record<string, () => string> = {
  ward: () => m.security_unit_ward(),
  cell: () => m.security_unit_cell(),
  block: () => m.security_unit_block(),
  hospital: () => m.security_unit_hospital(),
  other: () => m.security_other(),
  any: () => m.security_holds_any(),
  unconvicted: () => m.security_holds_unconvicted(),
  convicted: () => m.security_holds_convicted(),
  civil: () => m.security_holds_civil(),
  female: () => m.security_holds_female(),
  escape: () => m.security_occ_escape(),
  attempted_escape: () => m.security_occ_attempted_escape(),
  injury: () => m.security_occ_injury(),
  death: () => m.security_occ_death(),
  assault: () => m.security_occ_assault(),
  prohibited_article: () => m.security_occ_prohibited_article(),
  fire: () => m.security_occ_fire(),
  disturbance: () => m.security_occ_disturbance(),
  illness: () => m.security_occ_illness(),
  unlock: () => m.security_count_unlock(),
  lock_up: () => m.security_count_lock_up(),
}
export const securityLabel = (key: string) => kindLabels[key]?.() ?? key
