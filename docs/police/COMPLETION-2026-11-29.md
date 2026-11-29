# Police final institutional review and completion, 2026-11-29

Builds on `INSTITUTIONAL-REVIEW-2026-11-28.md` (provisional) and the run in `test-artifacts/2026-11-28`. Evidence from this run is in `test-artifacts/2026-11-29` (screens, case file PDF/Word). Data: an isolated fictional station (Kyabazinga Police Station), officers on PIN 000000, in the real Tauri window.

## 1. Structure: does the navigation fit the work?

Sidebar (Overview, Front desk, Cases, People, Custody, Exhibits, Documents, Station) was kept. No sidebar item was added.

- **Front desk, diary, incidents**: front desk. **Cases**: investigators. **Custody**: custodial officer (cells, bonds). **Exhibits**: exhibits officer. **Station**: officers, roster, armoury, property, statistics, DPP exchange.
- **Operations** does not get its own workspace. Roster, handovers, armoury and property are already tabs of Station, and what the Officer in Charge needs is a view over the same records, not a new place.
- **Traffic officers**: no distinct records exist (traffic accident reporting, notices, fixed penalties). Not researched from a primary source, so not invented. Backlog, not "out of the product".
- Terminology used (Station Diary, CRB, Lock-up, OC Station, PF forms) is the Uganda vocabulary verified in the 2026-11-28 review. Kenya (Occurrence Book) and DRC (procès-verbal) remain separate and unbuilt, see section 12.

## 2. Station supervision and command (new)

- **Station > Supervision** tab (only for the officer the station records as commanding it). Shows cases nobody holds (oldest first), each officer's cases with stage, people held on the case, what the case still waits for, and when anything was last recorded; who is on duty; officers holding nothing; the last shift handover; people in the cells on a case nobody holds. "Give to / Hand over" uses the existing case-handler route.
- It adds **no threshold and no approval**: a case with no recent activity shows its last-recorded time and is not flagged against a number of days the station did not set. Built from `attention` (one answer for every screen), `case_handlers`, the roster and the audit trail (`domain/supervision.rs`).
- Already existing and exercised: station diary and Overview (custody limits, referrals waiting), assignment (case handler), roster and shift handover, armoury, impounded property, statistics.
- **Command is separate from administration.** New `officers.in_charge` flag, recorded by the administrator on the officer page, carried over from officers whose post already reads OC Station / Officer in Charge (migration 0052). Before, `role = admin` could read every restricted case and reassign any case. Now only the officer commanding the station can; an administrator can administer (people, sign-in, backups, rules) but cannot supervise, reassign others' cases or read restricted cases unless they are also appointed or listed. Window: Moses Ssekandi (administrator) sees the case, "Handled by David Okello", and has no Hand over; the supervision call returns 403 for him.
- **Consequence to know about:** an installation with no officer marked in charge has nobody who can reassign cases or read restricted ones. The administrator appoints on the officer page. A one-person station appoints that person.

## 3. Investigations and case continuity

Reviewed, not re-run (exercised 2026-11-28: theft from SD entry, assault with optional witness statement, referral). Distinctions already in the product and kept: a diary entry becomes an incident or case only when an officer makes one; a case needs no arrest, charge, statement, exhibit or medical record; the app prompts which statements are still needed but blocks nothing. Nothing mandatory was added. This run: burglary CRB 1/2026 opened at the front desk by one officer, taken by Peter Mugisha, then handed to David Okello by the OC, in the window; exhibit, charge sheet and referral to the Resident State Attorney recorded for it (through the API, as fixture).

## 4. Physical and paperless work

In the window: the complainant's letter (a scanned PDF) is filed on the case under Papers > Files and shows in the case. It stays on the station's record with the case; Documents lists it under All files. Case paperwork (case file, charge, exhibit, custody, referral) exported to PDF and Word from the case page (`papers/`). The referral is recorded as a handover to the RSA; a paper is produced, and sending through the exchange is optional.
**Limit:** the Add file button opens the system file dialog, which the driver cannot click. The file was filed by the same attachment route through the API and then seen in the window. Library is still not a place; Documents > Folders is the file manager.

## 5. Documents and case folders

Reviewed against d02f623 and after. Findings: the Markdown mirrors (`record.md`, per-record `.md`) are already hidden from Documents/Folders (`library_fs::hidden`, `app_markdown`); no change needed. Issued wording is immutable by code: a changed wording makes a new code and the earlier remains (`paper::stamp`), the same principle as DPP, so no new document architecture. Print/PDF/Word are events (`paper_events`), not edits. Documents shows prepared vs issued.
**Gap closed:** a Police charge sheet could be saved with no accused, offence, section or particulars (only the form checked). The backend now refuses it with the same four essentials DPP requires and nothing more (`charge_sheets::check_essentials`). Everything else stays optional.
**Case file paper:** empty rows ("·") are no longer printed, and custody shows arrival and admission when known.
**Not verified:** Word layout in Word, printing, recovery of a deleted folder (exercised 2026-11-27).

## 6. Police paperwork

PF forms are not reproduced as "prescribed" forms. Sources found this run: PF 53 charge sheet layout seen only as a scanned example of one case (illustrative only); the police bond (PF 18) was redesigned (three carbonated copies, "bond is free" watermark) and Police Act s. 39 forbids fees on bonds, from press reports; PF 24A medical form: only a header page found. None is an authoritative template, so the generated papers stay labelled as the station's own papers.

## 7. Custody

Checked in code and window:
- **Editing never moves an event time.** The edit form carries times to the minute, so every save used to move the arrest by up to 59 seconds, and the arrest starts the 48-hour limit. Same-minute times now keep the stored value; a real change keeps the old value, who changed it and when (`custody_time_corrections`, append-only). Window: arrest `…040123` stayed exact after an edit. Unit tested.
- New separate times: **arrived at the station** and **admitted to the cells**, both optional. The limit still runs from the arrest, not from entry in software or arrival.
- **Temporary absence** (court, hospital, identification parade, scene, interview, other): recorded with left/back times, escort, place. It does not release anyone and does not stop the limit. Seen in the window.
- Statuses added: **transferred to another station** and **handed to another authority**. Releasing is still a status change with the time recorded, never inferred from a paper being prepared. "Released on bond" still only through granting a bond.
- No restriction was added that could lengthen custody.
- Not changed: the 7-day cross-jurisdiction transfer rule, and the inferred post-transfer 48 h, remain as in the earlier review.

## 8. Exhibits and property

Exhibits stay one table, shown from the case and from Exhibits (no duplicate). The station store was only arms and impounded items with no history. Now Station > Property holds impounded property, **property of a person in custody**, **found property** and **lost-property reports**, each with its own handling (impounded: released or disposed; custody property: returned; found: returned or disposed; lost: open, recovered, closed). Every change of status or holder is an append-only movement with who recorded it (`station_asset_movements`), for the armoury too. Seen in the window (found item shows its movement and who recorded it); the release movement was checked through the API and not opened in the window.
Not built: a link from the custody record to the person's property list (the person is linked on the item), and weapons booked as evidence into the armoury (kept as exhibits).

## 9. Officers and authority

Window sessions: Peter (constable, front desk), David (CID investigator), Grace (OC Station), Moses (administrator). Attribution per officer shown on cases, movements, handover. Each officer's open tabs are stored under that officer's id and the query cache is cleared at sign-out (code in `workspace-shell.tsx`, `session-gate.tsx`); the window showed Grace's own tabs after the sign-ins. A dedicated leak test (open a sheet as one officer, sign in as another) was not run.
Administrators remain unable to sign locally without a PIN; a technical administrator holds no custody or case authority beyond what any officer has.

## 10. Technical language

Reworded for officers: "sealed" (library, files, signature, statements, postbox referral), "pairing QR" (now "QR code"), "sealed file" (DPP exchange intro and hint), "fingerprint" in the paper-verification text. Kept, in administrator context only: licence key and recovery phrase/key (Settings > licence and backups), the fingerprint behind a "Details" disclosure on the DPP exchange page, listener/address on the command link. Backend identifiers and storage paths do not appear in officer pages (checked by message search). No security mechanism was removed. Postbox and the exchange were not rebuilt.

## 11. Several computers in one station (limitations for the communication phase)

Today: one SQLCipher database per installation, one vault key, one records folder, one `install.id`. A second computer cannot join the same office. The record folder is not a shared database and must not be copied around. Required later, not started: a station identity that several computers share; per-computer authorisation; a replicated or leader-based store with record versions and conflict handling, never a shared SQLite file or a second independent database; officer accounts and `in_charge` appointments as replicated data; the audit chain across computers; case handler, custody, property movements and time corrections as append-only events (they already are), so they merge cleanly. The phone access server (local) is the only multi-device feature and is read through the same installation.

## 12. Jurisdictions

- Uganda: unchanged; Constitution art. 23(4), Police Act s. 25 for the 48 h; Standing Orders text not read.
- Kenya: Standing Orders PDFs exist on `interior.go.ke` and `nationalpolice.go.ke`. This machine got no file (one host failed TLS, the other returned a 1.2 KB stub, not a PDF). A certificate-skipping download was declined on purpose. Secondary sources only (ICJ Kenya, Nairobi Law Monthly, Kenyans.co.ke, IPOA inspection forms): arrested persons go in the Occurrence Book with name, address, offence and OB number; 24 h to court under art. 49(1)(f). Not built, not asserted as procedure.
- DRC: no primary text reached. Nothing built.

## 13. Window acceptance, honestly

Done in the window: PIN sign-in as four officers, restart persistence (station and officers survived an app restart), custody edit with stages and absence, supervision and reassignment by the OC, administrator without command, property records with movement, case with received letter filed, case file PDF and Word export, case file PDF rendered and read.
Done through the API (fixture): the station and officers, people, the case, custody record, exhibit, charge sheet, referral, property records, the filed letter.
Not exercised: statements and medical forms (2026-11-28), bond (2026-11-28), print dialog, Word rendering, a second computer.

## 14. Design

No new places, tabs only (Supervision, Property replaces Impounded in name). Right-anchored sheets untouched. fr and sw added for every new message, unreviewed by native speakers.

## 15. Validation

See the final section of the run report (tests, tsc, fmt, clippy, build).
