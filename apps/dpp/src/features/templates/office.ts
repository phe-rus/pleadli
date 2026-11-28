import type { Block } from '@/features/documents/schema'
import { zoneFor } from '@pleadli/ui/lib/institution-zone'
import type { Country, Locale, prosecutionNames } from '@pleadli/setup'

/**
 * Papers the office writes that are not made on a criminal file: the answer to a
 * complaint, advice to Police, a legal opinion, an ordinary letter or memorandum.
 * They use the same document system as every other paper (the same page, the same
 * issue, print, PDF and Word); only what they are written from differs. Wording is
 * a starting draft for the officer to edit. None of them is a gazetted form: the
 * Victims' Rights and Empowerment Guidelines (7.5 to 7.8) say what a complaint's
 * handling must record and tell the complainant, not how the letter is worded.
 */
export type OfficeContext = {
  country: Country | undefined
  names: ReturnType<typeof prosecutionNames>
  office: { name: string; region: string | null }
  signer: { name: string; rank: string | null }
  today: number
  matter: null | {
    reference: string
    kind: 'complaint' | 'advice'
    subject: string
    /** Blank when the person is not known or is kept confidential from the writer. */
    fromName: string | null
    fromRole: string | null
    policeStation: string | null
    policeReference: string | null
    accusedName: string | null
    receivedAt: number
    outcomeNote: string | null
    referredTo: string | null
  }
}

export type OfficeTemplate = {
  id: string
  title: Record<'en' | 'fr', string>
  about: Record<'en' | 'fr', string>
  /** Where it is offered: for a complaint, for a request for advice, or for the office on its own. */
  for: readonly ('complaint' | 'advice' | 'office')[]
  build: (ctx: OfficeContext, lang: 'en' | 'fr') => Block[]
}

const DASH = '....................'
export const officeLang = (country: Country | undefined): 'en' | 'fr' => (country?.code === 'cd' || country?.code === 'bi' ? 'fr' : 'en')
const day = (ms: number, lang: Locale) => new Date(ms).toLocaleDateString(lang === 'fr' ? 'fr-FR' : 'en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: zoneFor(ms) })
const pick = <T,>(lang: 'en' | 'fr', en: T, fr: T) => (lang === 'fr' ? fr : en)

const sign = (ctx: OfficeContext, lang: 'en' | 'fr'): Block => ({
  type: 'signature',
  label: pick(lang, 'Signed', 'Signé'),
  name: `${ctx.signer.name}${ctx.signer.rank ? `, ${ctx.signer.rank}` : ''}`,
  caption: pick(lang, `for the ${ctx.names.head}`, `pour le ${ctx.names.head}`),
})

const ref = (ctx: OfficeContext, lang: 'en' | 'fr'): Block => ({
  type: 'fields',
  rows: [
    ...(ctx.matter ? [{ label: pick(lang, 'Our reference', 'Notre référence'), value: ctx.matter.reference }] : []),
    { label: pick(lang, 'Date', 'Date'), value: day(ctx.today, lang) },
  ],
})

const addressee = (ctx: OfficeContext, lang: 'en' | 'fr'): Block => ({
  type: 'fields',
  rows: [{ label: pick(lang, 'To', 'À'), value: ctx.matter?.fromName ?? DASH }],
})

const subject = (text: string): Block => ({ type: 'heading', text })

export const officeTemplates: OfficeTemplate[] = [
  {
    id: 'complaint_acknowledgement',
    title: { en: 'Acknowledgement of Complaint', fr: 'Accusé de réception de plainte' },
    about: { en: 'Tells the person their complaint is received, registered and who is dealing with it.', fr: 'Informe la personne que sa plainte est reçue, enregistrée, et qui la traite.' },
    for: ['complaint'],
    build: (ctx, lang) => [
      ref(ctx, lang),
      addressee(ctx, lang),
      subject(pick(lang, `RE: ${ctx.matter?.subject ?? DASH}`, `OBJET : ${ctx.matter?.subject ?? DASH}`)),
      { type: 'paragraph', text: pick(lang, `Your complaint of ${ctx.matter ? day(ctx.matter.receivedAt, lang) : DASH} has been received and entered in the complaints register of this office as ${ctx.matter?.reference ?? DASH}.`, `Votre plainte du ${ctx.matter ? day(ctx.matter.receivedAt, lang) : DASH} a été reçue et inscrite au registre des plaintes de ce bureau sous le numéro ${ctx.matter?.reference ?? DASH}.`) },
      { type: 'paragraph', text: pick(lang, 'It will be looked into and you will be told the result. If there is any delay you will be told of it.', 'Elle sera examinée et vous serez informé(e) du résultat. En cas de retard, vous en serez informé(e).') },
      sign(ctx, lang),
    ],
  },
  {
    id: 'complaint_response',
    title: { en: 'Response to Complaint', fr: 'Réponse à une plainte' },
    about: { en: 'Tells the person what was done about their complaint and its result.', fr: "Indique à la personne ce qui a été fait au sujet de sa plainte et le résultat." },
    for: ['complaint'],
    build: (ctx, lang) => [
      ref(ctx, lang),
      addressee(ctx, lang),
      subject(pick(lang, `RE: ${ctx.matter?.subject ?? DASH}`, `OBJET : ${ctx.matter?.subject ?? DASH}`)),
      { type: 'paragraph', text: pick(lang, `We refer to your complaint, registered as ${ctx.matter?.reference ?? DASH}${ctx.matter?.policeReference ? `, about police file ${ctx.matter.policeReference}` : ''}.`, `Nous faisons référence à votre plainte, enregistrée sous ${ctx.matter?.reference ?? DASH}${ctx.matter?.policeReference ? `, au sujet du dossier de police ${ctx.matter.policeReference}` : ''}.`) },
      { type: 'paragraph', text: ctx.matter?.outcomeNote ?? DASH },
      { type: 'paragraph', text: pick(lang, 'If you are not satisfied with this answer you may ask for it to be reviewed by the next office above this one.', "Si cette réponse ne vous satisfait pas, vous pouvez demander son réexamen par le bureau hiérarchiquement supérieur.") },
      sign(ctx, lang),
    ],
  },
  {
    id: 'complaint_refusal',
    title: { en: 'Notice that a Complaint will not be investigated', fr: "Avis de non-instruction d'une plainte" },
    about: { en: 'Written notice, with reasons, that a complaint is trivial, frivolous or vexatious and will not be investigated.', fr: "Avis écrit, motivé, qu'une plainte est futile, frivole ou vexatoire et ne sera pas instruite." },
    for: ['complaint'],
    build: (ctx, lang) => [
      ref(ctx, lang),
      addressee(ctx, lang),
      subject(pick(lang, `RE: ${ctx.matter?.subject ?? DASH}`, `OBJET : ${ctx.matter?.subject ?? DASH}`)),
      { type: 'paragraph', text: pick(lang, `Your complaint registered as ${ctx.matter?.reference ?? DASH} has been carefully considered.`, `Votre plainte enregistrée sous ${ctx.matter?.reference ?? DASH} a été examinée avec soin.`) },
      { type: 'paragraph', text: pick(lang, 'This office has decided not to investigate it, for these reasons:', "Ce bureau a décidé de ne pas l'instruire, pour les motifs suivants :") },
      { type: 'paragraph', text: ctx.matter?.outcomeNote ?? DASH },
      { type: 'paragraph', text: pick(lang, 'You may ask for this decision to be reviewed.', 'Vous pouvez demander le réexamen de cette décision.') },
      sign(ctx, lang),
    ],
  },
  {
    id: 'complaint_referral',
    title: { en: 'Referral of Complaint', fr: 'Transmission de plainte' },
    about: { en: 'Sends a complaint to the next ODPP office or to another body, with the file.', fr: "Transmet une plainte au bureau supérieur du parquet ou à un autre organisme." },
    for: ['complaint', 'advice'],
    build: (ctx, lang) => [
      ref(ctx, lang),
      { type: 'fields', rows: [{ label: pick(lang, 'To', 'À'), value: ctx.matter?.referredTo ?? DASH }] },
      subject(pick(lang, `RE: ${ctx.matter?.subject ?? DASH}`, `OBJET : ${ctx.matter?.subject ?? DASH}`)),
      { type: 'paragraph', text: pick(lang, `This office received the matter ${ctx.matter?.reference ?? DASH}${ctx.matter?.policeStation ? `, concerning ${ctx.matter.policeStation}${ctx.matter.policeReference ? ` ${ctx.matter.policeReference}` : ''}` : ''}, and sends it to you for your attention.`, `Ce bureau a reçu l'affaire ${ctx.matter?.reference ?? DASH}${ctx.matter?.policeStation ? `, relative à ${ctx.matter.policeStation}${ctx.matter.policeReference ? ` ${ctx.matter.policeReference}` : ''}` : ''}, et vous la transmet pour suite à donner.`) },
      { type: 'paragraph', text: DASH },
      sign(ctx, lang),
    ],
  },
  {
    id: 'legal_opinion',
    title: { en: 'Legal Opinion', fr: 'Avis juridique' },
    about: { en: 'The office’s legal opinion on a question put to it. Privileged between the office and the body that asked.', fr: "L'avis juridique du bureau sur une question posée. Confidentiel entre le bureau et l'organisme demandeur." },
    for: ['advice', 'office'],
    build: (ctx, lang) => [
      ref(ctx, lang),
      { type: 'note', text: pick(lang, 'Privileged. Between the office and the body that asked. Not to be given to anyone else.', "Confidentiel. Entre le bureau et l'organisme demandeur. Ne doit être remis à personne d'autre.") },
      { type: 'fields', rows: [
        { label: pick(lang, 'Requested by', 'Demandé par'), value: [ctx.matter?.fromName, ctx.matter?.policeStation].filter(Boolean).join(', ') || DASH },
        { label: pick(lang, 'Their reference', 'Leur référence'), value: ctx.matter?.policeReference ?? DASH },
        ...(ctx.matter?.accusedName ? [{ label: pick(lang, 'Concerning', 'Concernant'), value: ctx.matter.accusedName }] : []),
      ] },
      subject(ctx.matter?.subject ?? DASH),
      { type: 'heading', text: pick(lang, 'The question', 'La question') },
      { type: 'paragraph', text: DASH },
      { type: 'heading', text: pick(lang, 'The facts relied on', 'Les faits retenus') },
      { type: 'paragraph', text: DASH },
      { type: 'heading', text: pick(lang, 'Opinion', 'Avis') },
      { type: 'paragraph', text: DASH },
      { type: 'heading', text: pick(lang, 'What should be done next', 'Suite à donner') },
      { type: 'list', ordered: true, items: [{ title: null, text: DASH }] },
      sign(ctx, lang),
    ],
  },
  {
    id: 'advice_to_police',
    title: { en: 'Advice to Police on an Investigation', fr: "Conseils à la police sur une enquête" },
    about: { en: 'Guidance to investigators on evidence, charge or next steps, before or during an investigation.', fr: "Orientations aux enquêteurs sur les preuves, la qualification ou les prochaines étapes." },
    for: ['advice', 'office'],
    build: (ctx, lang) => [
      ref(ctx, lang),
      { type: 'fields', rows: [{ label: pick(lang, 'To', 'À'), value: ctx.matter?.policeStation ? `${pick(lang, 'The Officer in Charge, CID', "L'officier responsable, PJ")}, ${ctx.matter.policeStation}` : DASH }] },
      subject(pick(lang, `RE: ${ctx.matter?.subject ?? DASH}${ctx.matter?.policeReference ? ` (${ctx.matter.policeReference})` : ''}`, `OBJET : ${ctx.matter?.subject ?? DASH}${ctx.matter?.policeReference ? ` (${ctx.matter.policeReference})` : ''}`)),
      { type: 'paragraph', text: pick(lang, 'You asked for this office’s advice. Having considered what you sent, the advice is as follows:', "Vous avez demandé l'avis de ce bureau. Après examen de ce que vous avez transmis, l'avis est le suivant :") },
      { type: 'list', ordered: true, items: [{ title: null, text: DASH }] },
      sign(ctx, lang),
    ],
  },
  {
    id: 'letter',
    title: { en: 'Letter', fr: 'Lettre' },
    about: { en: 'An ordinary letter from the office.', fr: 'Une lettre ordinaire du bureau.' },
    for: ['complaint', 'advice', 'office'],
    build: (ctx, lang) => [
      ref(ctx, lang),
      { type: 'fields', rows: [{ label: pick(lang, 'To', 'À'), value: DASH }] },
      subject(pick(lang, `RE: ${ctx.matter?.subject ?? DASH}`, `OBJET : ${ctx.matter?.subject ?? DASH}`)),
      { type: 'paragraph', text: DASH },
      sign(ctx, lang),
    ],
  },
  {
    id: 'memorandum',
    title: { en: 'Office Memorandum', fr: 'Note de service' },
    about: { en: 'A note inside the office or to a higher office: a report, a request, an instruction.', fr: 'Une note interne ou à un bureau supérieur : rapport, demande, instruction.' },
    for: ['office', 'complaint', 'advice'],
    build: (ctx, lang) => [
      ref(ctx, lang),
      { type: 'fields', rows: [{ label: pick(lang, 'To', 'À'), value: DASH }, { label: pick(lang, 'From', 'De'), value: ctx.signer.name }] },
      subject(ctx.matter?.subject ?? DASH),
      { type: 'paragraph', text: DASH },
      sign(ctx, lang),
    ],
  },
]

export const officeTemplatesFor = (where: 'complaint' | 'advice' | 'office') => officeTemplates.filter((t) => t.for.includes(where))

export function buildOfficeContent(template: OfficeTemplate, ctx: OfficeContext) {
  const lang = officeLang(ctx.country)
  const office = ctx.office.name
  const letterhead = ctx.names.letterhead.map((line) => line.replace('{office}', office).replace('{OFFICE}', (ctx.office.region ?? office).toUpperCase()))
  return { office: `${ctx.names.name}${office ? `, ${office}` : ''}`, title: template.title[lang], blocks: template.build(ctx, lang), letterhead, lang }
}
