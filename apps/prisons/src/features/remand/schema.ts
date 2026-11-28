import * as z from 'zod'
import { m } from '@/paraglide/messages'
import { format } from '@/lib/date'

/** What the node says about one remand proceeding (domain/remand.rs). The
 * screens never count days themselves: every workspace reads this. */
export const bailMatterSchema = z.object({
  proceedingId: z.string(),
  offence: z.string().nullable(),
  highCourtOnly: z.boolean(),
  thresholdDays: z.number(),
  reference: z.string(),
  firstRemandOn: z.number().nullable(),
  basis: z.string().nullable(),
  verified: z.boolean(),
  needsVerification: z.boolean(),
  verificationReasons: z.array(z.string()),
  thresholdOn: z.number().nullable(),
  daysOnRemand: z.number().nullable(),
  daysRemaining: z.number().nullable(),
  state: z.string(),
  stopKind: z.string(),
  stopOn: z.number().nullable(),
  trialCommencedOn: z.number().nullable(),
  committedOn: z.number().nullable(),
  bailOrderedOn: z.number().nullable(),
})
export type BailMatter = z.infer<typeof bailMatterSchema>

export const remandProceedingSchema = z.object({
  id: z.string(),
  prisonerId: z.string(),
  offence: z.string().nullable(),
  highCourtOnly: z.boolean(),
  arrestedOn: z.number().nullable(),
  firstRemandOn: z.number().nullable(),
  firstRemandBasis: z.string().nullable(),
  firstRemandVerified: z.boolean(),
  custodyInterrupted: z.boolean(),
  trialCommencedOn: z.number().nullable(),
  committedOn: z.number().nullable(),
  bailOrderedOn: z.number().nullable(),
  closedOn: z.number().nullable(),
  closedReason: z.string().nullable(),
  note: z.string().nullable(),
})
export type RemandProceeding = z.infer<typeof remandProceedingSchema>

const day = (ms: number | null) => (ms == null ? '·' : format(ms, 'd MMM yyyy'))

/** The words for a state: terminology fixed by the Constitution and the 2022
 * Bail Directions. Never "bail limit", and never a statement that the prison
 * grants or withholds bail. */
export function bailStateText(x: BailMatter): string {
  switch (x.state) {
    case 'unverified':
      return m.bail_state_unverified()
    case 'running':
      return m.bail_state_running({ days: x.daysOnRemand ?? 0, threshold: x.thresholdDays })
    case 'reached':
      return m.bail_state_reached()
    case 'accrued_before_stop':
      return x.stopKind === 'committed' ? m.bail_state_accrued_committed() : m.bail_state_accrued_trial()
    case 'not_applicable':
      return x.stopKind === 'committed' ? m.bail_state_stopped_committed() : m.bail_state_stopped_trial()
    case 'bail_ordered':
      return m.bail_state_ordered({ date: day(x.bailOrderedOn) })
    default:
      return x.state
  }
}

/** Needs someone to act: shown in red and listed in Sentences and Station. */
export const bailNeedsAction = (x: BailMatter) => x.state === 'reached' || x.state === 'accrued_before_stop'

const rank: Record<string, number> = { accrued_before_stop: 0, reached: 1, unverified: 2, running: 3, bail_ordered: 4, not_applicable: 5 }

/** The one matter to lead with when a person has several. The person's custody is
 * never reduced to it: every matter is still listed on the file. */
export function leadBailMatter(matters: readonly BailMatter[]): BailMatter | null {
  return [...matters].sort((a, b) => (rank[a.state] ?? 9) - (rank[b.state] ?? 9) || (a.thresholdOn ?? Infinity) - (b.thresholdOn ?? Infinity))[0] ?? null
}

export const remandBasisLabel = (basis: string | null) =>
  basis === 'court_record'
    ? m.bail_basis_court_record()
    : basis === 'warrant'
      ? m.bail_basis_warrant()
      : basis === 'earliest_warrant_on_file'
        ? m.bail_basis_earliest_warrant()
        : basis === 'transfer_dossier'
          ? m.bail_basis_transfer()
          : m.bail_basis_none()
