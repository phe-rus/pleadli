import { localized } from '@/lib/localized'

const screenshots = {
  police: ['police-postbox', 'police-assault', 'police-investigation', 'police-supervision', 'police-documents'],
  dpp: ['dpp-inquiry', 'dpp-prosecutions', 'dpp-paper', 'dpp-complaints', 'dpp-postbox'],
  prisons: ['prisons-court', 'prisons-privacy', 'prisons-sentences', 'prisons-reception', 'prisons-security'],
} as const

const captions = {
  'police-assault': 'Fictional CRB017: complainant and witness roles saved on the existing assault investigation',
  'prisons-privacy': 'Gate sees operational hospital events while confidential clinical notes remain hidden',
  'police-postbox': 'Police receives DPP inquiry instructions on the existing investigation',
  'dpp-postbox': 'A Police referral and its linked resubmission received at DPP',
  'dpp-inquiry': 'An issued letter directing further inquiries on a fictional matter',
  'prisons-court': 'A signed court order received and recorded against an existing prisoner file',
  'police-investigation': 'An investigation, its officer and recorded material',
  'police-supervision': 'Station supervision and officer responsibilities',
  'police-documents': 'Papers filed with the investigation',
  'dpp-prosecutions': 'Prosecution work and recorded court dates',
  'dpp-paper': 'A complete issued prosecution paper',
  'dpp-complaints': 'The separate complaints register',
  'prisons-sentences': 'Recorded sentences and a release range requiring review',
  'prisons-reception': 'Reviewing a transfer dossier before reception',
  'prisons-security': 'Station security and prisoner counts',
}
const fr = {
  'police-assault': 'CRB017 fictif : rôles de plaignante et de témoin enregistrés dans l’enquête existante',
  'prisons-privacy': 'Le poste de garde voit les mouvements hospitaliers, sans les notes cliniques confidentielles',
  'police-postbox': 'La police reçoit les instructions du parquet sur l’enquête existante',
  'dpp-postbox': 'Un dossier de police et son nouvel envoi reçus au parquet',
  'dpp-inquiry': 'Une lettre émise demandant un complément d’enquête dans une affaire fictive',
  'prisons-court': 'Une ordonnance judiciaire signée reçue et enregistrée dans le dossier existant',
  'police-investigation': 'Une enquête, son agent et ses pièces',
  'police-supervision': 'Supervision du poste et responsabilités des agents',
  'police-documents': 'Documents classés dans l’enquête',
  'dpp-prosecutions': 'Poursuites et dates judiciaires enregistrées',
  'dpp-paper': 'Un acte complet émis par le parquet',
  'dpp-complaints': 'Le registre distinct des plaintes',
  'prisons-sentences': 'Peines et période de sortie à examiner',
  'prisons-reception': 'Examen du dossier de transfert avant réception',
  'prisons-security': 'Sécurité de l’établissement et comptages',
}
const sw = {
  'police-assault': 'CRB017 ya mfano: majukumu ya mlalamikaji na shahidi yamehifadhiwa katika uchunguzi uliopo',
  'prisons-privacy': 'Lango linaona matukio ya hospitali huku maelezo ya kitabibu ya siri yakifichwa',
  'police-postbox': 'Polisi inapokea maelekezo ya uchunguzi kutoka kwa DPP katika jalada lililopo',
  'dpp-postbox': 'Rufaa ya polisi na uwasilishaji wake wa ziada zimepokelewa na DPP',
  'dpp-inquiry': 'Barua iliyotolewa kuagiza uchunguzi zaidi wa shauri la mfano',
  'prisons-court': 'Amri ya mahakama iliyosainiwa imepokelewa na kuandikwa katika jalada lililopo',
  'police-investigation': 'Uchunguzi, afisa wake na taarifa zilizorekodiwa',
  'police-supervision': 'Uongozi wa kituo na majukumu ya maafisa',
  'police-documents': 'Nyaraka zilizowekwa katika jalada la uchunguzi',
  'dpp-prosecutions': 'Kazi za mashtaka na tarehe za mahakama',
  'dpp-paper': 'Hati kamili iliyotolewa na mwendesha mashtaka',
  'dpp-complaints': 'Rejista tofauti ya malalamiko',
  'prisons-sentences': 'Hukumu na kipindi cha kuachiliwa kinachohitaji mapitio',
  'prisons-reception': 'Kupitia jalada la uhamisho kabla ya mapokezi',
  'prisons-security': 'Usalama wa kituo na hesabu za wafungwa',
}

export function productScreenshots(slug: string) {
  const keys = screenshots[slug as keyof typeof screenshots] ?? []
  const text = localized(captions, { fr, sw })
  return keys.map((key) => {
    const fullWindow = key === 'police-assault' || key === 'prisons-privacy'
    return {
      src: `/images/${fullWindow ? 'delivery-017' : 'delivery-016'}/${key}.webp`,
      alt: text[key],
      width: fullWindow ? 1600 : 1280,
      height: fullWindow ? 900 : 840,
    }
  })
}
