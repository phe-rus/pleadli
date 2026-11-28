import { createContext, useContext, useEffect, type ReactNode } from 'react'
import { PAPER_CSS } from './styles'

/** What the page said when it left the application, recorded by the app's backend. */
export type PaperStamp = { code: string; qr: string | null; printedAt: number }

export type StampInput = {
  entityType: string
  entityId: string
  reference: string | null
  title: string
  body: string
  /** How the paper is leaving: the print window, a PDF file, a Word file, or opened in a word processor. Only `print` means it went to a printer. */
  via?: PaperVia
}

export type PaperVia = 'print' | 'pdf' | 'word' | 'opened'

export type OfficeApps = { os: 'windows' | 'macos' | 'linux'; word: boolean; excel: boolean; libreOffice: boolean }

export type PaperLabels = {
  preview: string
  edit: string
  /** Writing on the paper with a pen, a finger or the mouse. */
  write: string
  clearWriting: string
  writeHint: string
  print: string
  word: string
  pdf: string
  printHint: string
  verifyLine: string
  changedSincePrinted: string
  /** What happened to an issued paper: sent to print, saved as a file, and so on. */
  via: Record<PaperVia, string>
  lastPrinted: (when: string) => string
  saving: string
  failed: string
  tabs: { details: string; history: string; related: string; citations: string }
  latest: string
  copy: string
  copied: string
  noHistory: string
  readVersion: string
  printedBy: (who: string, when: string) => string
  noRelated: string
  cites: string
  citedBy: string
  noCitations: string
  openInWord: string
  openInLibreOffice: string
  openElsewhere: string
  /** The one menu that holds Open in Word, Save as Word and Save as PDF. */
  saveCopy?: string
  printHintWindows: string
}

export const englishLabels: PaperLabels = {
  preview: 'Preview',
  edit: 'Edit',
  write: 'Write',
  clearWriting: 'Clear writing',
  writeHint: 'Write on the paper with a pen, a finger or the mouse. It is kept with this office\'s copy and printed with it.',
  print: 'Print or save as PDF',
  word: 'Save as Word',
  pdf: 'Save as PDF',
  printHint: 'Choose "Save as PDF" in the print window to keep a PDF.',
  verifyLine: 'Check this paper with its code',
  changedSincePrinted: 'Changed since it was last issued',
  via: { print: 'Sent to print', pdf: 'Saved as PDF', word: 'Saved as Word', opened: 'Opened in a word processor' },
  lastPrinted: (when) => `Last issued ${when}`,
  saving: 'Preparing the paper',
  failed: 'The paper could not be prepared',
  tabs: { details: 'Document detail', history: 'History', related: 'Related documents', citations: 'Citations' },
  latest: 'This is the latest version of this paper.',
  copy: 'Copy',
  copied: 'Copied',
  noHistory: 'This paper has not been issued yet. Each time it is printed or saved as a file, that version is kept here with its code.',
  readVersion: 'Read this version',
  printedBy: (who, when) => `Issued by ${who}, ${when}`,
  noRelated: 'No other papers on this file belong with this one.',
  cites: 'This paper cites',
  citedBy: 'Cited by',
  noCitations: 'No law or other paper is named in this paper.',
  openInWord: 'Open in Word',
  openInLibreOffice: 'Open in LibreOffice',
  openElsewhere: 'Open in another program',
  saveCopy: 'Save a copy',
  printHintWindows: 'To keep a PDF, choose "Microsoft Print to PDF" as the printer.',
}

export type PaperApp = {
  /** Records the wording and returns the code and QR to print. */
  stamp: (input: StampInput) => Promise<PaperStamp>
  /** Every version of this record that left the application, newest first. */
  history?: (entityType: string, entityId: string) => Promise<(PaperStamp & { body: string; title: string; printedBy: string | null; events?: { via: PaperVia; at: number; by: string | null }[] })[]>
  /** The last time this record left the application, with the wording it had. */
  lastPrint?: (entityType: string, entityId: string) => Promise<(PaperStamp & { body: string }) | null>
  /** Files a copy of a saved Word or PDF paper with the record it belongs to (the case folder), where the app keeps one. */
  file?: (entityType: string, entityId: string, name: string, bytes: Uint8Array) => Promise<void>
  /** Saves a file where the person chooses. False if they cancelled. */
  saveFile: (name: string, bytes: Uint8Array, mime: string, extension: string) => Promise<boolean>
  /** The office programs on this computer, where the app can tell. */
  office?: () => Promise<OfficeApps>
  /** Opens a file in the program the system uses for it. */
  openFile?: (name: string, bytes: Uint8Array) => Promise<void>
  /** Handwriting kept with a paper. Given, papers offer Write. */
  ink?: { load: (entityType: string, entityId: string) => Promise<string | null>; save: (entityType: string, entityId: string, ink: string | null) => Promise<void> }
  labels?: Partial<PaperLabels>
  formatDate?: (ms: number) => string
}

const PaperContext = createContext<(PaperApp & { labels: PaperLabels }) | null>(null)

/** One per application, near the root: the app's backend and words for the paper. */
export function PaperProvider({ app, children }: { app: PaperApp; children: ReactNode }) {
  useEffect(() => {
    if (document.getElementById('pleadli-paper-css')) return
    const style = document.createElement('style')
    style.id = 'pleadli-paper-css'
    style.textContent = PAPER_CSS
    document.head.appendChild(style)
  }, [])
  return <PaperContext.Provider value={{ ...app, labels: { ...englishLabels, ...app.labels } }}>{children}</PaperContext.Provider>
}

export function usePaperApp() {
  const app = useContext(PaperContext)
  if (!app) throw new Error('PaperProvider is missing')
  return app
}
