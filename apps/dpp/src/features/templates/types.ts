import type { Block } from '@/features/documents/schema'
import type { CustodyEvent } from '@/features/custody/data'
import type { ProsecutionFile } from '@/features/prosecution-files/schema'
import type { Country, DecisionKind, Locale, prosecutionNames } from '@pleadli/setup'

/** Everything a template may read, gathered from the file on screen. */
export type TemplateContext = {
  country: Country | undefined
  names: ReturnType<typeof prosecutionNames>
  office: { name: string; region: string | null }
  file: ProsecutionFile
  accused: string[]
  complainants: string[]
  witnesses: string[]
  charges: { offence: string; section: string | null; /** The offence as the office's legal guide words a charge, when the charge matches an entry. */ statement: string | null; particulars: string | null; accused: string | null }[]
  decision: { id: string; kind: string; label: string; reasons: string | null; decidedAt: number } | null
  directions: { kind: string; instruction: string; dueAt: number | null }[]
  custody: CustodyEvent[]
  exhibits: string[]
  /** The statements on the file, in the order a prosecution calls them: witnesses by date, the investigating officer last. */
  statements: { name: string; role: string; madeOn: number; text: string }[]
  /** Exhibits Police listed, with the mark they carry (e.g. P. Exh. 1). */
  evidence: { mark: string | null; kind: string; description: string }[]
  /** The plea negotiation now open on the file, else the latest one. */
  plea: { status: string; initiatedBy: string; advocateName: string | null; termsCharges: string | null; termsSentence: string | null; termsCooperation: string | null; agreedFacts: string | null; aggravating: string | null; mitigating: string | null; explainedBy: string | null; agreedAt: number | null } | null
  signer: { name: string; rank: string | null }
  today: number
}

/**
 * A document template of one country: which decisions it follows (none: it
 * stands on the file alone, like a detention request), the language it is
 * written in (the country's official one, whatever the screen's language),
 * and how its blocks are built from the file. The prosecutor edits the
 * result on the page before issuing it.
 */
export type Template = {
  id: string
  title: string
  about: string
  lang: Locale
  forDecisions: readonly DecisionKind[]
  build: (ctx: TemplateContext) => Block[]
}
