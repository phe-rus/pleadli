> **STATUS: PROVISIONAL. Not authoritative.** Corrected 2026-11-28 after owner review.
> - Verified so far (primary text read): Uganda APCOF assessment of the UPF (Standing Orders Vol. I ch. 8 ss. 42-44 require a Station Diary Book and a Lock-up Register at every station and post; Constitution art. 23 48-hour rule; Police Act s. 24; Standing Orders Vol. II ch. 14 on arrest). The report says registers are general practice but not a statutory requirement, and gives no data on compliance.
> - Not verified: Kenya Standing Orders (page returned empty), DRC ordonnance 78-289 (TLS failure), Uganda Standing Orders text itself, PF form catalogue, case file practice, handover and supervision practice. Everything in sections 2-4 and 9 on those is [R] or [U] and must not drive product decisions until read from source or from officers.
> - Section 6 (per-paper Markdown files, formats table) is WITHDRAWN. Markdown is an internal persistence idea, not police paperwork. The paper_files generator was removed from node-core. Real paperwork must come from the existing Documents capabilities (packages/paper sheets, Word and PDF output, PF forms), not from database columns rendered as headings.
> - Library is only a file manager over what exists in the records folder (library_fs.rs). It invents no structure.

# Police: institutional and comparative review, and the records decision (2026-11-28)

Written before any further storage or interface change, as the owner required. Governs `docs/platform/ORCHESTRA-PRINCIPLES.md`. DPP and Prisons are in section 9 and build on the Police decisions.

**Evidence labels.** [P] primary text read in this or an earlier session. [S] secondary source. [R] recalled from general knowledge, not checked this session. [U] not yet researched (a backlog item, never "out of the product"). No serving officer has reviewed anything here. The Kenya Standing Orders PDF could not be fetched (TLS certificate error on the host) and was not read.

## 1. What a station actually does (scope)

A police station is not a case system. Its day is: receive people and reports at the counter; record every occurrence in the Station Diary; take complaints that are criminal into the Criminal Record Book (CRB, numbered per station per year, "JINJA CRB 314/2019") [S, `research/file-structure-and-numbering.md`]; keep a Lock-up (cell) Register and never hold beyond 48 hours (Constitution Art. 23(4), Police Act s.25) [P]; take statements (Police Forms 2A/2B continuation sheets carry the case file number) [S]; log exhibits and their movements; arrest, charge (PF 53), release on bond (PF 18) [S]; refer the file to the Resident State Attorney, who sanctions, returns with directions, or closes; serve witnesses and report back after each court adjournment; hand over between shifts; keep stores, armoury and impounded property; run the duty roster; return statistics up the chain.

**Inside Pleadli Police:** the front desk (diary, incidents), cases and their papers, people and vehicles, cells and bonds, exhibits, referrals and the DPP exchange, duty and handover, armoury and impounded property, statistics. **Outside:** national operations rooms and radio dispatch, live location, national ID and biometric systems (boundaries only), CID/Special Branch intelligence, the national crime return as a replacement for the force's own system.

## 2. Jurisdictions are different systems, not translations

| | Uganda | Kenya | DRC |
|---|---|---|---|
| Daily record | Station Diary; CRB for criminal matters; Lock-up Register [S] | Occurrence Book (OB) is the master log; the standing orders require arrests and exhibit recoveries to be entered and exhibits handed to the OCS; inspectors check the OB, Cell Register and Detainee Property Register [S, IPOA forms, news] | Procès-verbal drawn by the officier de police judiciaire (OPJ); a register of persons in garde à vue is expected, **not verified** [U] |
| Limit | 48 h; 7 days where arrested in another police area [P] | 24 h to court under the 2010 Constitution [R] | 48 h garde à vue (Constitution 2006; OPJ law art. 73 cited by theses) [S] |
| Who directs the investigation | Police investigate; DPP sanctions [S] | Police investigate; ODPP decides to charge [R] | OPJ acts under the Parquet (magistrat); the prosecutor directs [R, U] |
| Language and paper | English; PF forms | English and Kiswahili; forms differ | French; PV, not "statement sheets" |
| Case number | CRB n/year with station name | OB number and case file number [U] | RMP/RP numbers through the Parquet [U] |

Consequences already in the product: country packs carry the custody limit and bail rules as editable, versioned, labelled data (`RULES.md`). Consequences still missing: Kenya's Occurrence Book as the front-desk record (the Uganda diary and OB are different books), DRC's PV and Parquet direction. These stay [U] until a real source or serving officer confirms; the app must not invent them.

## 3. How the work is organised physically and across people

Paper is the legal original today: bound books (diary, CRB, cell register), a folder per case with a cover and index (Uganda's convention not found [U]; a lettered A-G scheme exists but is **Kenyan**, not to be ported), forms in carbon sets, exhibits in a store room with a register. Continuity depends on the books and the folder, not on the officer. A transfer hands over the books and the files. An officer-in-charge supervises; there is no software "assigned to" concept in the recorded procedure, and PRODUCT.md leaves assignment undecided.

Physical and digital coexist for years: the DPP, courts, prisons and complainants will mostly send and receive paper. A station must be able to file a paper it received, print what it produces, and send digitally only where the other side is also on Orchestra.

## 4. Comparable products and software

**Police records and investigation systems** (Mark43, Niche RMS, Tyler/CentralSquare, Oracle RMS; vendor material not read, review sites only [S]). What they share: one report object that moves through configurable review steps; supervisor review and approval; evidence and attachments linked to the case with audit trail; role-based access; structured search. Strength: supervision and accountability. Weakness for us: they are server-hosted, form-first, and assume continuous connectivity and a central department IT. Their "report" lives inside the vendor database. That is exactly the model Orchestra rejects.

**Ordinary desktop software** [R]. In Finder, File Explorer and Office the *file* is the object: it has a name, sits in a folder the user chose, is opened by double click in the application that understands it, saved in place, printed from that application, shared by attaching the same file, and found by indexed search. Versions are the user's (Save As, File History, Word version history), not a database concept. Nobody needs to know where bytes are stored. Strength: universal literacy, independence of the vendor, permanence. Weakness: no accountability by itself (who changed what), no case semantics, easy to overwrite.

**What Orchestra takes from each:** the file model and Documents folder independence from desktop software; supervision, audit and per-case linking from RMS products; neither's interface copied.

## 5. What the Police app does today (audited)

Inspected: 47 tables / 48 migrations; 17 domain areas; routes; the records folder code; the Library; the interchange.

**Works and stays:** people with photographs and vehicles; station diary as a book; incidents and cases with CRB references; statements (including spoken, transcribed offline) as first-class records; exhibits with movements; custody with a derived 48-hour clock and country rules; bonds; charge sheet (PF 53 layout), referral with enclosures; paper outputs as PDF/Word with force name and crest; hash-chained audit; sealed attachments; duty roster, handover, armoury, impounded property; one attention answer shared by every screen; sidebar reduced from twenty places to six.

**Incorrect or incomplete against the principles:**
1. **The database is the only authoritative home.** The folder is a mirror: one `data.sealed` per case plus `record.md` and sealed attachments. A clerk opening Documents/Pleadli Police sees a summary and locked blobs, not statements.
2. **Library is wrong.** The file manager (folders, list/icon views, bin) was replaced in the last commit by a "records by kind" screen with save-now and recover buttons. It is a recovery dashboard, and the earlier file manager was database rows, not the folder. Neither is the specified file manager over the real folder.
3. **No document states.** Statements, charge sheets, referrals and medical exams have no draft/final/issued status or version history (the sealed `versions/` copy is only a safety net inside the mirror). `paper_prints` stores the printed body with a code, which is the only "issued" notion.
4. **No external-change handling.** `scan` detects modified/unlisted files; nothing lets an authorised officer review and accept, reject or keep both, and the next save may overwrite.
5. **Technical concepts reach the officer:** fingerprints read aloud, invitation and reply files, `.pxpkg`, "sealed file", recovery phrase entry, pairing QR, certificate/node language (mainly DPP and Prisons). Plain flows for DPP exchange were built 2026-11-27; remaining wording is still technical in places.
6. **Single-installation assumption** (section 7).
7. **Several doors to one thing:** case Papers tab, per-kind registers (Statements, Exhibits, Charge sheets), Documents, Library. The first four read the same rows; Library read different ones.

**Unnecessary or to consolidate:** the `library_folders`/`library_trash` tables (the folder replaces them); the old per-kind lists as separate places (already moved off the sidebar); a second Markdown export (`regenerate_all_markdown`) that duplicates what the folder will hold natively.

**Missing:** CRB/SD numbering per station per year (gap A, research), PF 86/2B/18 matched to real samples [U], Kenya OB/Cell Register, DRC PV, assignment and supervision (undecided), Command visibility of who/where (owner decision).

## 6. Records decision: the folder is master (supersedes `RECORDS-DIRECTORY.md` section 7 ordering)

The institution owns its work, including what Orchestra generates. There is no category of paper the application owns. The database indexes and accelerates.

### 6.1 Every meaningful record is its own file
Under `Documents/Pleadli Police/` (the folder tree an officer sees):

```
Cases/CRB 412-2026 Theft of a motorcycle/
  Case.md                         the case record (summary, people, status)
  Statements/Moses Kibuuka, 20 Nov 2026.md
  Exhibits/EX-1 Red Bajaj Boxer.md      + original photographs/files beside it
  Charge sheet/PF 53 Okello, 22 Nov 2026.md   (and .pdf once issued)
  Referral/To RSA Kampala, 24 Nov 2026.md
  Medical/...
  Letters and scans/...           paper received, filed as originals
People/ Custody/ Station diary/ Duty/ ...
```
Folder and file names are for people. Identity is a stable id inside each file, so renaming or moving a file in Finder does not break links.

### 6.2 Authoritative format per kind
| Kind | Authoritative file | Other formats |
|---|---|---|
| Statement, report, minute, letter, case record | Markdown with a small header (id, kind, state, version, links) | PDF generated at issue and kept as the issued original; Word on request |
| Form (charge sheet, bond, referral, medical) | Markdown/structured header + body, same as above | Issued PDF with verification code |
| Register (diary day, cell register, armoury) | One file per entry or per day, Markdown | Printed page generated, not stored twice |
| Evidence and attachments (photographs, audio, scans, received papers) | The original file, untouched, with a recorded hash | Never converted; derivatives (transcript) are separate files linked to it |
| Historical records / imported paper | The scan or PDF as received, plus a short record file | none |

No indiscriminate copies: a PDF exists only when a document is issued or someone asks for a copy.

### 6.3 States and versions
`draft` → `final` → `issued` (given a number and code, content fixed). Drafts are edited in place by authorised officers. Final and issued documents are never edited: an authorised change makes a new version (`amended`, linking the one it replaces) or a subsequent document; earlier versions stay reachable. Original evidence is immutable by hash.

### 6.4 Confidentiality
Restricted cases, custody and medical papers, and evidence are kept locked on disk **per file**, under the records key, with readable file names. The app opens them for authorised officers with no key handling. Ordinary papers are readable files. The recovery phrase stays an administrator concern.

### 6.5 Changes made outside the app
Each file's hash is recorded. On start, on save, and on a periodic check, the app compares. A file changed outside is **not** overwritten and **not** accepted silently: it becomes a pending change on that paper ("Changed outside Pleadli on <date>"). An authorised officer opens it and chooses: keep as the new version (audited, attributed to them), restore the previous version, or keep both. Files added outside are offered for filing into the record, never deleted. Deleted outside: shown as missing with a restore from the last version.

### 6.6 Library and Documents on top
**Library** is the file manager for exactly this tree, with the established components (folder tree, path bar, list and icon views, details, bin). **Documents** lists the papers by state and work status. Both open a paper in the same document workspace (or the external application where allowed) and write the same file. No independent editor is added.

### 6.7 Safe transition (existing records are not put at risk)
1. Write per-paper files alongside the existing mirror (additive, nothing removed) with ids, hashes and states.
2. Add the change-detection and the review dialog; make Library read the real tree.
3. Prove, in a watched run: delete the database, rebuild from the files only; compare counts and hashes.
4. Flip per kind (statements first): the file becomes master and the table becomes an index rebuilt from the files at start; the old `data.sealed` stays one release as a safety copy, then goes.
5. Retire `library_folders`, `library_trash`, the second Markdown export.

## 7. Multiple people and computers (investigation result)

Found in code: one `install.id`, one SQLCipher database, one vault key, a records folder "attached" to that installation; a fresh database facing an existing folder is "Foreign" and offers first-run Restore (replaces, never merges). Officers have PINs and roles; sessions are per computer. The node/workstation pattern (a second computer reading the first) exists for Prisons in `node-core`. Copying the folder between computers is not sharing: two databases would each treat it as theirs.

With a **folder master** the picture improves: the records folder is the shared truth, so a second computer can open the same folder (shared drive or sync) provided writes are safe:
- every file has a version and a hash; a write that finds the file changed since it was read is **not applied** and becomes a conflict shown as two versions (section 6.5 machinery);
- the database on each computer is only an index, rebuilt from the folder, so two computers cannot diverge on "the real data";
- sign-in and officer identity travel with the institution's records (officers file), not with a computer;
- a new or replacement computer joins by an administrator: install, point at the folder, recovery document once.
No cloud is required. Connectivity helps (Postbox, sync of the folder) but nothing depends on it. A station without a shared drive uses one computer with several officers (works today) or the office-computer model in `ORCHESTRA-PRINCIPLES.md` section 3.

## 8. Comparison and actions

| Area | Verified need | Today | Action |
|---|---|---|---|
| Records home | Folder is master, per-paper files | DB master, one sealed blob | **Add** per-paper files, then **flip** (6.7) |
| Library | File manager over the real tree | Recovery browser by kind | **Correct**: restore file manager on the real folder; no recover/save-now buttons (recovery moves to setup and Settings) |
| Documents | Papers with state, one door | Per-kind lists, prints | **Improve**: state chips, same files as Library |
| Document states | draft/final/issued/amended | none | **Add** |
| External changes | detect, review, never silent | scan only | **Add** review flow |
| Technical exposure | none visible | fingerprints, files, phrase | **Remove/automate** (first: wording, codes, extensions) |
| Multi-user | shared folder, conflicts as versions | one install | **Design done**; build after folder-master |
| Kenya OB, DRC PV | needs source | absent | **Research**; keep [U] |
| Keep | custody clock, rules packs, charge sheet, spoken statements, attention, audit, six places | done | **Retain** |
| Remove | `library_folders/trash`, second Markdown export, `.pxpkg` and fingerprint wording to officers | present | **Remove** after replacement |

## 9. DPP and Prisons (same depth, not copied from Police)

**DPP** (see `docs/dpp/BENCHMARK-AND-GAPS-2026-11-26.md`, `SIMPLIFICATION-REVIEW-2026-11-25.md`): the unit of work is the prosecution file with an advice minute, sanction, directions, return, committal, court work and clocks. Its paperwork (legal opinion, directions letter, sanctioned charge sheet, indictment, summary of the case) maps directly to the folder-master document model, with the DPP's issued documents immutable. Specific needs: the allowlist of papers that leave the office (reasons for decline stay inside), Director-only decisions, appeal clocks, juvenile priority. Technical exposure to remove: office fingerprint reading, signing and encryption key wording, invitation/answer ceremony.

**Prisons** (see `docs/prisons/REVIEW-2026-10-08.md`): the unit of work is the person held and the warrant that authorises it (reception, remand and committal warrants, transfers, discharge, property, visits, complaints, court productions). Paperwork is warrants and registers with legal force, issued and kept by the OIC; head office aggregates. Specific needs: warrant as an immutable original with scan, production-to-court lists, the node/head-office hierarchy (already exists), per-facility registers. Technical exposure to remove: pairing codes, certificate fingerprints, passphrased "sealed dossier", node enrolment.

Shared: Library, Postbox, setup/restore, sign-in, document states and change review. Not shared: kinds, vocabulary, workflows, permissions.

## 10. Open items (genuine uncertainties)

- Kenya Standing Orders text, DRC OPJ register rules: [U].
- Whether Uganda stations number the CRB per station per year in all stations [S only].
- Which Police papers must be signed on paper to be valid (assumed: statement signed by maker; charge sheet by the charging officer) [U].
- Assignment of cases to an officer and supervisor review: owner decision.
- Whether the institution wants the folder on a shared network drive: depends on the station; unknown.

## 10. Corrections made later on 2026-11-28 (code, seen in the real Tauri window)

**Library (commit 2ef412f).** A plain file manager over the real folder. Removed: the second folder pane, the Recycle bin row, the review dialog and "changed outside" badges, lock icons, the page title that repeated the path bar, and the renamed top folders. Kept: path bar, gallery (default) or list, search, New folder, Add files, a menu per item, drag onto a folder, and one Recycle button that appears only when something is deleted. It no longer lists what an officer cannot open: the app's own `record.md` and generated `.md` copies, and settings records (rule packs, auth policy, audit log) whose folders hold only machine files. Seen in the window: Library, Cases, the case folder with Exhibits and Statements. A new test pins the rule (app Markdown hidden, a Markdown file a person added shown).

**Finding, still open: the app writes statements and exhibits into the folder as `.md`.** That is database content rendered as Markdown, which the owner rejected as police paperwork. It is now hidden from Library, but the files are still written. The correct end state: the case folder holds issued paperwork in a real format (the shared `packages/paper` already produces `.docx` and `.pdf` from a sheet) plus whatever the officer adds. Gap: those files only go to Downloads. Next step is "file a copy in the case" when a paper is saved or printed: `PaperApp.file(entityType, entityId, name, bytes)` called from `packages/paper/src/view.tsx` after `word()`/`pdf()`, and a Police endpoint that finds the case folder for the entity (needs the entity-to-case lookup per paper type: statements and exhibits carry `case_id`; the other paper types must be checked) and uses `library_fs::add_file`. Then stop writing the `.md` copies. Not done; no officer has said which format a station files (Word or PDF), so both are written, which is not "both for everything": only on an explicit save.

**Navigation (same commit).** The previous commit had put Statements, Exhibits, Charge sheets and Referrals back in the sidebar under "Cases", undoing the six places. Decision, from how work reaches each item:

| Item | Why it exists | How an officer gets there | Where it belongs |
|---|---|---|---|
| Overview | what needs the station now | opens the app | primary |
| Front desk | the diary and incidents; every complaint starts here | counter work | primary |
| Cases | the working file; one case, its status, its papers | from an incident, from Overview | primary, placed straight after Front desk |
| People, Cells | people and the 48-hour clock are looked up across all cases | counter, cell checks | primary |
| Documents | paperwork across cases: prepare, print, send | from the case, or to find a paper | primary |
| Library | the folder on disk, as files | looking for a scan, adding a file | primary, last of the working places |
| Station | officers, roster, stores, statistics, DPP exchange | shift change, supervision | primary, at the foot |
| Statements, Exhibits, Charge sheets, Referrals, Medical | papers a case gathers | the case's Papers tab, Documents search | not sidebar places (routes kept so every link lands) |

Open question, not decided here: exhibits are also physical property in a store, and a station-wide "where is each exhibit now" view is real work. It may be a Station tab next to Impounded property rather than a case paper. No navigation item was added for it.

**Seen:** sidebar in the window is now Overview, Front desk, Cases, People, Cells, Documents, Library, Station, one flat list (the unlabelled Station row no longer sits under a Cases heading).

## 11. Still not done from the owner's brief (honest list)

1. File issued papers into the case (above), then stop the `.md` mirror. Same for DPP and Prisons (`library_fs` is shared; their own sidebars were not reviewed this session).
2. Institutional continuity: one station, several officers and computers. Not reviewed in code this session. The folder is the shared surface only if the station shares a folder (a network share or sync client); the app does not yet resolve two computers writing the same record. That needs a design with the owner before any code.
3. Technical concepts still shown to officers (fingerprints, invitation files, recovery phrase entry, pairing QR). Plain DPP flow was built 2026-11-27; Prisons and Courts wording not audited.
4. Paper-versus-digital: a received paper can be filed through Library (Add files) and sent digitally only if the other office is on Orchestra; not run as a case in the window.
5. Research gaps in section 2 (Kenya Standing Orders, DRC ordonnance, Uganda PF form catalogue) are unchanged: those sources failed to fetch and were not substituted this session.
6. No engineering checks beyond targeted ones: `tsc` for Police, `library_fs` Rust tests (7 pass). Full clippy/tests belong in CI at the end.
