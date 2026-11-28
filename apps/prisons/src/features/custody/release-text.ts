import { format } from '@/lib/date'
import { m } from '@/paraglide/messages'
import type { Clocks } from './schema'

/**
 * The release date as words. When a recorded sentence does not say how it runs against the others the system gives
 * the range both readings produce and says the court's answer is needed; it never picks one.
 */
export function releaseDueText(clocks: Clocks, day: (ms: number) => string = (ms) => format(ms, 'd MMM yyyy')): string {
  if (clocks.reviewRequired) {
    const { releaseEarliestOn: low, releaseLatestOn: high } = clocks
    if (low != null && high != null) return m.sentence_release_range({ from: day(low), to: day(high) })
    return m.sentence_needs_review()
  }
  return clocks.releaseDueOn == null ? m.prisoners_not_computed() : day(clocks.releaseDueOn)
}
