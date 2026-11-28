import * as z from 'zod'
import * as m from '@/paraglide/messages'

export const matterKinds = ['complaint', 'advice'] as const
export type MatterKind = (typeof matterKinds)[number]

export const matterSchema = z.object({
  id: z.string(),
  kind: z.enum(matterKinds),
  year: z.number(),
  serial: z.number(),
  reference: z.string(),
  receivedAt: z.number(),
  channel: z.string().nullable(),
  fromRole: z.string().nullable(),
  fromName: z.string().nullable(),
  fromAge: z.number().nullable(),
  fromSex: z.string().nullable(),
  fromContact: z.string().nullable(),
  confidential: z.boolean(),
  identityWithheld: z.boolean(),
  policeStation: z.string().nullable(),
  policeReference: z.string().nullable(),
  accusedName: z.string().nullable(),
  category: z.string().nullable(),
  subject: z.string(),
  details: z.string().nullable(),
  fileId: z.string().nullable(),
  fileTitle: z.string().nullable(),
  assignedTo: z.string().nullable(),
  assigneeName: z.string().nullable(),
  dueAt: z.number().nullable(),
  status: z.enum(['open', 'closed']),
  outcome: z.string().nullable(),
  outcomeNote: z.string().nullable(),
  referredTo: z.string().nullable(),
  feedbackAt: z.number().nullable(),
  closedAt: z.number().nullable(),
  recordedByName: z.string().nullable(),
  createdAt: z.number(),
  updatedAt: z.number(),
  mine: z.boolean(),
  mayHandle: z.boolean(),
})
export type Matter = z.infer<typeof matterSchema>

export const actionSchema = z.object({
  id: z.string(),
  matterId: z.string(),
  at: z.number(),
  kind: z.string(),
  text: z.string().nullable(),
  documentId: z.string().nullable(),
  actor: z.string().nullable(),
})
export type MatterAction = z.infer<typeof actionSchema>

export const detailSchema = matterSchema.extend({ actions: z.array(actionSchema) })
export type MatterDetail = z.infer<typeof detailSchema>

export const summarySchema = z.object({
  complaintsOpen: z.number(),
  complaintsMine: z.number(),
  complaintsUnassigned: z.number(),
  adviceOpen: z.number(),
  adviceMine: z.number(),
  adviceUnassigned: z.number(),
  overdueMine: z.number(),
})
export type MatterSummary = z.infer<typeof summarySchema>

/** How a complaint ends, and how a request for advice ends. Display words only; the server holds the rules. */
export const complaintOutcomes = ['resolved', 'information_given', 'referred_up', 'referred_out', 'file_opened', 'not_investigated', 'withdrawn'] as const
export const adviceOutcomes = ['advice_given', 'declined', 'referred_out', 'file_opened', 'withdrawn'] as const
export const outcomesFor = (kind: MatterKind) => (kind === 'complaint' ? complaintOutcomes : adviceOutcomes)
export const outcomeLabel = (outcome: string) => (m as unknown as Record<string, () => string>)[`matter.outcome.${outcome}`]?.() ?? outcome

/** What may be put on a matter's record by hand. */
export const actionKinds = ['note', 'received', 'sent', 'referred', 'review_requested', 'feedback'] as const
export const actionLabel = (kind: string) => (m as unknown as Record<string, () => string>)[`matter.action.${kind}`]?.() ?? kind

export const complaintCategories = ['decision', 'delay', 'conduct', 'information', 'other'] as const
export const adviceCategories = ['investigation', 'charging', 'evidence', 'other'] as const
export const categoriesFor = (kind: MatterKind) => (kind === 'complaint' ? complaintCategories : adviceCategories)
export const categoryLabel = (category: string) => (m as unknown as Record<string, () => string>)[`matter.category.${category}`]?.() ?? category

export const complaintFrom = ['victim', 'suspect', 'public'] as const
export const adviceFrom = ['police', 'prosecutor', 'other_body'] as const
export const fromLabel = (role: string) => (m as unknown as Record<string, () => string>)[`matter.from.${role}`]?.() ?? role

export const channels = ['letter', 'oral', 'phone', 'email', 'referred'] as const
export const channelLabel = (channel: string) => (m as unknown as Record<string, () => string>)[`matter.channel.${channel}`]?.() ?? channel
