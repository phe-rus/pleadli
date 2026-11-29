import { chargesForFileOptions } from '@/features/charges'
import { custodyOptions } from '@/features/custody/queries'
import { decisionsForFileOptions, decisionTypeLabel } from '@/features/decisions'
import { directionsForFileOptions } from '@/features/directions'
import { fileItemsOptions } from '@/features/file-index/queries'
import { evidenceCategoryLabel, evidenceForFileOptions } from '@/features/evidence'
import { statementsForFileOptions } from '@/features/statements/queries'
import { statementRoleLabel } from '@/features/statements/schema'
import { safeParseRichTextDoc } from '@pleadli/rich-text'
import { brandOptions, installationOptions } from '@/features/installation'
import { listGuide } from '@/features/guide/data'
import { filePeopleOptions, type personFullNameForRole, prosecutionFileOptions } from '@/features/prosecution-files'
import { securityStatusOptions } from '@/features/security'
import { pleaSchema } from '@/features/proceedings/data'
import { api } from '@/lib/api'
import * as z from 'zod'
import { activeJurisdiction } from '@/lib/jurisdiction'
import { prosecutionNames } from '@pleadli/setup'
import type { QueryClient } from '@tanstack/react-query'
import type { TemplateContext } from './types'

/** Reads everything a template needs for one file, from the same queries the
 * screens use (fetched if not yet held). */
export async function templateContext(queryClient: QueryClient, fileId: string, decisionId?: string | null): Promise<TemplateContext> {
  const [file, people, charges, decisions, directions, custody, items, install, status, statements, evidence] = await Promise.all([
    queryClient.fetchQuery(prosecutionFileOptions(fileId)),
    queryClient.fetchQuery(filePeopleOptions(fileId)),
    queryClient.fetchQuery(chargesForFileOptions(fileId)),
    queryClient.fetchQuery(decisionsForFileOptions(fileId)),
    queryClient.fetchQuery(directionsForFileOptions(fileId)),
    queryClient.fetchQuery(custodyOptions(fileId)),
    queryClient.fetchQuery(fileItemsOptions(fileId)),
    queryClient.fetchQuery(installationOptions()),
    queryClient.fetchQuery(securityStatusOptions()),
    queryClient.fetchQuery(statementsForFileOptions(fileId)),
    queryClient.fetchQuery(evidenceForFileOptions(fileId)),
  ])
  await queryClient.fetchQuery(brandOptions())
  const pleas = await queryClient.fetchQuery({ queryKey: ['plea', fileId] as const, queryFn: async () => z.array(pleaSchema).parse(await api('GET', '/api/plea-negotiations', { query: { fileId } })) })
  const plea = [...pleas].reverse().find((p) => !['accepted', 'rejected', 'withdrawn'].includes(p.status)) ?? pleas[pleas.length - 1] ?? null
  if (!file) throw new Error('File not found')
  const country = activeJurisdiction()
  const guide = !country ? [] : await queryClient.fetchQuery({ queryKey: ['guide', country?.code] as const, queryFn: () => listGuide(country!.code) }).catch(() => [])
  // A charge that carries the guide's section numbers is worded as the guide words it: "Theft contrary to sections 254 and 261 of the Penal Code Act".
  const statementFor = (offence: string, section: string | null) => {
    const entry = guide.find((g) => g.state === 'in_use' && g.chargeWording && g.sectionRefs && (section ?? '').trim() === g.sectionRefs.trim() && (offence.toLowerCase().includes(g.title.toLowerCase()) || g.title.toLowerCase().includes(offence.toLowerCase())))
    return entry?.chargeWording?.trim().replace(/\.$/, '') ?? null
  }
  // On a court paper a person is written surname first, without a comma: KIBUUKA JOSEPH.
  const paperName = (p: Parameters<typeof personFullNameForRole>[0]) => [p.personLastName, p.personFirstName, p.personOtherNames].filter(Boolean).join(' ')
  const byRole = (role: string) => people.filter((p) => p.role === role).map(paperName)
  const decision = (decisionId ? decisions.find((d) => d.id === decisionId) : [...decisions].sort((a, b) => b.decidedAt - a.decidedAt)[0]) ?? null
  const accusedName = (id: string | null) => (id ? people.find((p) => p.personId === id) : undefined)
  return {
    country,
    names: prosecutionNames(country),
    office: { name: install?.officeName ?? '', region: install?.region ?? null },
    file,
    accused: byRole('accused'),
    complainants: byRole('complainant'),
    witnesses: byRole('witness'),
    charges: charges.map((c) => ({ offence: c.offence, section: c.statutorySection, statement: statementFor(c.offence, c.statutorySection), particulars: plain(c.particulars) || null, accused: accusedName(c.accusedPersonId) ? paperName(accusedName(c.accusedPersonId)!) : null })),
    decision: decision ? { id: decision.id, kind: decision.decisionType, label: decisionTypeLabel(decision.decisionType), reasons: decision.reasons ? plain(decision.reasons) || null : null, decidedAt: decision.decidedAt } : null,
    directions: directions.filter((d) => !decision || d.decisionId === decision.id).map((d) => ({ kind: d.kind, instruction: d.instruction, dueAt: d.dueAt })),
    custody,
    exhibits: items.filter((i) => i.kind === 'exhibit').map((i) => i.title),
    statements: [...statements]
      .sort((a, b) => Number(a.statementRole === 'investigating_officer') - Number(b.statementRole === 'investigating_officer') || a.givenAt - b.givenAt)
      .map((st) => ({ name: [st.personLastName, st.personFirstName, st.personOtherNames].filter(Boolean).join(' '), role: statementRoleLabel(st.statementRole), madeOn: st.givenAt, text: plain(st.content) })),
    evidence: evidence.map((e) => ({ mark: e.identificationMark, kind: evidenceCategoryLabel(e.category), description: plain(e.description) })),
    plea,
    signer: { name: status?.actor?.name ?? '', rank: status?.actor?.rank ?? null },
    today: Date.now(),
  }
}

/** The words of a rich-text field, paragraph by paragraph, as plain text for a document. */
function plain(value: string | null): string {
  if (!value) return ''
  const doc = safeParseRichTextDoc(value) as { content?: { content?: { text?: string }[] }[] }
  return (doc.content ?? [])
    .map((block) => (block.content ?? []).map((node) => node.text ?? '').join(''))
    .filter((line) => line.trim())
    .join('\n\n')
}
