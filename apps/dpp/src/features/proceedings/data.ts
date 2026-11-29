import { api, seg } from '@/lib/api'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import * as z from 'zod'

const n = z.number().nullable()
const s = z.string().nullable()

export const pleaStatuses = ['negotiating', 'terms_proposed', 'agreed', 'with_court', 'accepted', 'rejected', 'withdrawn'] as const
export const pleaSchema = z.object({
  id: z.string(),
  prosecutionFileId: z.string(),
  initiatedBy: z.string(),
  startedAt: z.number(),
  status: z.string(),
  termsCharges: s,
  termsSentence: s,
  termsCooperation: s,
  agreedFacts: s,
  aggravating: s,
  mitigating: s,
  advocateName: s,
  explainedBy: s,
  explainedAt: n,
  disclosedAt: n,
  victimConsultedAt: n,
  victimViews: s,
  agreedAt: n,
  courtInformedAt: n,
  judicialOfficer: s,
  courtDecidedAt: n,
  courtReasons: s,
  withdrawnBy: s,
  withdrawnAt: n,
  createdBy: s,
  createdAt: z.number(),
  updatedAt: z.number(),
})
export type PleaNegotiation = z.infer<typeof pleaSchema>
export type PleaInput = Partial<Record<'termsCharges' | 'termsSentence' | 'termsCooperation' | 'agreedFacts' | 'aggravating' | 'mitigating' | 'advocateName' | 'victimViews' | 'explainedBy', string | null>> &
  Partial<Record<'explainedAt' | 'disclosedAt' | 'victimConsultedAt', number | null>>
export type Advance = { to: string; at?: number; judicialOfficer?: string; reasons?: string; withdrawnBy?: string }

export const outcomeKinds = ['conviction', 'acquittal', 'sentence', 'dismissed', 'discharged', 'order'] as const
export const outcomeSchema = z.object({ id: z.string(), prosecutionFileId: z.string(), kind: z.string(), decidedOn: z.number(), court: z.string(), caseNumber: s, detail: s, recordedBy: s, createdAt: z.number() })
export type CourtOutcome = z.infer<typeof outcomeSchema>

export const appealSchema = z.object({
  prosecutionFileId: z.string(),
  appellant: z.string(),
  against: z.string(),
  outcomeId: s,
  decisionDate: n,
  courtBelow: s,
  caseBelow: s,
  appealCourt: s,
  appealCaseNumber: s,
  noticeFiledAt: n,
  grounds: s,
  result: s,
  resultAt: n,
  resultNote: s,
  updatedAt: z.number(),
})
export type AppealDetails = z.infer<typeof appealSchema>
export type AppealInput = Omit<AppealDetails, 'prosecutionFileId' | 'updatedAt'>

const pleaKey = (fileId: string) => ['plea', fileId] as const
const outcomeKey = (fileId: string) => ['court-outcomes', fileId] as const
const appealKey = (fileId: string) => ['appeal', fileId] as const

export const usePleas = (fileId: string) => useQuery({ queryKey: pleaKey(fileId), queryFn: async () => z.array(pleaSchema).parse(await api('GET', '/api/plea-negotiations', { query: { fileId } })) })
export const useOutcomes = (fileId: string) => useQuery({ queryKey: outcomeKey(fileId), queryFn: async () => z.array(outcomeSchema).parse(await api('GET', '/api/court-outcomes', { query: { fileId } })) })
export const useAppeal = (fileId: string, enabled: boolean) => useQuery({ queryKey: appealKey(fileId), enabled, queryFn: async () => appealSchema.nullable().parse(await api('GET', `/api/prosecution-files/${seg(fileId)}/appeal`)) })

/** What changes when a negotiation or an outcome does: the file's status and its history. */
function useRefresh(fileId: string) {
  const qc = useQueryClient()
  return () => Promise.all(['plea', 'court-outcomes', 'appeal', 'prosecution-files', 'prosecutionFiles', 'chronology', 'attention', 'workload'].map((k) => qc.invalidateQueries({ queryKey: [k] }))).then(() => qc.invalidateQueries({ queryKey: pleaKey(fileId) }))
}

export const useStartPlea = (fileId: string) => {
  const done = useRefresh(fileId)
  return useMutation({ mutationFn: (input: { initiatedBy: string; startedAt?: number }) => api('POST', '/api/plea-negotiations', { body: { prosecutionFileId: fileId, ...input } }), onSuccess: done })
}
export const useUpdatePlea = (fileId: string) => {
  const done = useRefresh(fileId)
  return useMutation({ mutationFn: ({ id, input }: { id: string; input: PleaInput }) => api('PUT', `/api/plea-negotiations/${seg(id)}`, { body: input }), onSuccess: done })
}
export const useAdvancePlea = (fileId: string) => {
  const done = useRefresh(fileId)
  return useMutation({ mutationFn: ({ id, input }: { id: string; input: Advance }) => api('POST', `/api/plea-negotiations/${seg(id)}/advance`, { body: input }), onSuccess: done })
}
export const useRecordOutcome = (fileId: string) => {
  const done = useRefresh(fileId)
  return useMutation({ mutationFn: (input: { kind: string; decidedOn: number; court: string; caseNumber?: string | null; detail?: string | null }) => api('POST', '/api/court-outcomes', { body: { prosecutionFileId: fileId, ...input } }), onSuccess: done })
}
export const useSaveAppeal = (fileId: string) => {
  const done = useRefresh(fileId)
  return useMutation({ mutationFn: (input: Partial<AppealInput> & { appellant: string; against: string }) => api('PUT', `/api/prosecution-files/${seg(fileId)}/appeal`, { body: input }), onSuccess: done })
}
