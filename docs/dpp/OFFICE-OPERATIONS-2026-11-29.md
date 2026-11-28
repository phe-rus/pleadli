# DPP office operations: complaints, legal advisory, prosecutions, papers without a file (2026-11-29)

Scope: Pleadli DPP only. Prisons (973a676) untouched; Police and Courts not redesigned; no cross-application work.
Artifacts: `docs/dpp/test-artifacts/2026-11-29/` (screens, exported Word paper, harness).

## What is verified, what is a product decision

| Item | Status |
|---|---|
| A complaint register is kept by ODPP stations and complaints are handled, answered and fed back (Victims' Rights and Empowerment Guidelines 7.5 to 7.8) | Verified from the guideline text read this session |
| A person may be told in writing, with reasons, that a complaint will not be investigated | Taken from the same guideline; the only close outcome that needs a typed reason |
| ODPP gives legal advice to Police and other bodies | Verified (advisory function); no prescribed form |
| Complaint categories, channel list, "from" roles, outcome lists | **Pleadli product decisions.** ODPP publishes no list. They are display words the office can change |
| Allocation policy (who gets complaints and advice) | Unconfirmed; the register defaults to "given out by those who allocate", self-take for those who review |
| Plea bargaining authoring | Stays with Courts per earlier research; DPP records `plea_bargain_accepted` and holds hearings and files |
| Appeals and revisions | File kinds, links and hearings, as before |

No approval step was added. The only blocks are: the administrator holds no prosecution powers (existing rule), a confidential matter is hidden from those not holding it, and "will not be investigated" needs reasons.

## Design

- **Matters** (`office_matters`, `office_matter_actions`): one table, two registers (`complaint` C/yyyy/nnn, `advice` LA/yyyy/nnn). Dated, held by one officer, timeline, outcome, optional link to a file, never requires one.
- **Papers without a file** (migration 0045): `documents.prosecution_file_id` is nullable. Anything else a paper relates to is in `document_links`, a table with two real foreign keys (file or matter) and a CHECK that exactly one is set. No free-text entity strings. A paper may relate to several records and is never copied.
- **Access follows the most restrictive record**: a paper about a matter is hidden from anyone who may not see matters (administrators, clerks without review rights) and, for a confidential matter, from everyone but the head of the service, the holder and the recorder. Linking such a paper to a file never opens it. Enforced on get, refresh, issue, edit, discard, export, list, link and unlink.
- **Hand-over bundles, file history, draft counts** exclude papers that carry a matter link. Overview's draft count equals what that person can open from Documents.
- **Hearings**: a hearing whose date has passed with no outcome is a `record_hearing` obligation, shown as "Not yet recorded" in the diary and "to record" on Prosecutions. It is never shown as held.
- **Prosecutions** is read from the file's own hearings and minutes (one record, seen on the file, the diary and here): next and last hearing, adjournments (and how many by the prosecution), unserved witnesses, open applications and appeals.
- **Office** shows how the work is spread (files, needing, late, before court, complaints, advice, hearings to record) to those who give work out and to the head of the service; others are refused.
- **Navigation**: Overview, Incoming, Case files, Prosecutions, Court diary, Legal advisory, Complaints, Documents, Office. The old Court and Complaint tabs on Case files are removed; `view=follow_up` redirects.
- **Papers**: `templates/office.ts` (acknowledgement, response, refusal notice, referral, legal opinion, advice to Police, letter, memorandum), en and fr text. They are working drafts, not gazetted forms. Same editor, issue, PDF and Word as every other paper.

## Migration 0045

Rebuilds `documents` (nullable file). It runs with `-- no-transaction` and `PRAGMA foreign_keys = OFF` around its own `BEGIN/COMMIT`, the pattern Courts 0018 and Police 0026 use. A first version inside sqlx's transaction failed on a populated database (a filing points at a document): the test caught it, a fresh DB would not have.
Test `migration_0045_keeps_every_historical_paper_and_relaxes_only_the_file_requirement` applies 0001 to 0044 as the app does, inserts files, a decision, three papers (issued, draft, with hash and source decision) and a filing, then migrates and asserts identical rows in order, empty `foreign_key_check`, `integrity_check` ok, retained indexes, and the new rules.
A copy of the real local database (3 files, 0 papers) also migrated and opened in the window.

## Validation

Backend: `cargo test --lib` 121 passed (6 new). Frontend: `tsc --noEmit` clean; paraglide compiled (en, fr, sw).

Real Tauri window (isolated data dir, fictional people, PIN 000000; fixtures through the loopback API only for the staff list, a police file at the court stage and two hearings):

| Requirement | Result | Evidence |
|---|---|---|
| 1 Open an existing prosecution paper after migration | **Engineering test only.** The real copy had no papers | migration test |
| 2 Complaint response without a criminal file | Passed: recorded by the clerk, given out, response drafted by Amy, issued as ODPP-2026-0001 | screens 05 to 10 |
| 3 Legal opinion independently | Passed: "Office paper, not part of any file" | screen 12 |
| 3b Legal opinion from an advisory request, request closed "advice given" | Passed | screens 13, 14 |
| 4 Ordinary correspondence | Offered (letter, memorandum) and tested in the API; not drafted in the window | |
| 5, 6 Find and open from Documents; contextual lists | Documents list, matter sheet paper list | screens 07, 08 |
| 7 Export | Word exported and read back for three papers; the file bundle PDF was produced by the Hand over step and read back. The print-dialog PDF route was not captured | `papers/` |
| 8 Overview counts, activity | Sidebar counts for complaints, prosecutions, documents follow the signed-in person; Office spread panel. File activity excludes matter papers (API test) | screens 15, 17 |
| 9 File handover bundle unaffected | Passed in the window: "Save a file" on the Atim Grace file produced a PDF containing the file's charge sheet and no complaint or matter text | `papers/file-bundle-Atim-Grace.pdf` |
| 10 Unauthorised officer through another association | Passed in the window (Ben refused by address, empty list) and API (by id, list, export, link, via a file link) | screen 11 |

Roles seen: clerk records and gives out but cannot handle; prosecutor holds and writes; another prosecutor sees only that a confidential complaint exists; administrator is refused matters (screen 04); head of office sees the spread (screen 17).

## Second run: the file workflow, through the window

Everything below was done by clicking, as a registry clerk, a prosecutor and the head of office, on the same isolated install.

| Scenario | Result | Evidence |
|---|---|---|
| A Registry receives a physical police file | "A paper file arrived": title, station, CRB, what came with it. File cover and index created; given out to Ben by the clerk | screens 18, 19 |
| B Perusal | Peruse step: charge added; legal time-limit panel; people and statements not entered (see limits) | screens 21, 22 |
| C Decision, paperwork, court | Two-Stage Test (six factors, conclusion), sanction recorded with reasons, charge sheet drafted from the decision and issued (ODPP-2026-0002), Word exported, file bundle PDF saved, file moved to follow-up. A hearing dated three days ago shows "A hearing is still to be recorded, due Nov 26, for you"; "Adjourned" with a next date and who caused it clears it, creates the next hearing, and Prosecutions shows 1 adjournment, 1 by the prosecution | screens 23 to 34 |
| D Matter not to proceed | Head of office took the unheld file, applied the test (Evidential Test failed), recorded "Decline to charge" with reasons, drafted and issued the written reasons (ODPP-2026-0003). The reasons typed on the decision appear in the paper without re-entry | screens 36 to 38, `papers/` |
| D2 Discontinuance | "Discontinue" and "Nolle prosequi" are disabled for a prosecutor and marked DPP only. The Director path itself was not run | screen 35 |
| E Complaint and advisory | First run | screens 05 to 14 |
| F Allocation, supervision, administration | Clerk allocates; head of office sees the spread (unheld files, late, to record, per person); administrator is refused the registers and, after a fix, no longer offered them in the sidebar | screens 04, 17, 39 |

## Fixed during the run
- Migration failed on a populated database (above).
- The diary schema rejected matter entries (`source: 'matter'`); fixed.
- Direct open of a refused paper showed a generic error; now says why.
- Default "received" date used UTC (showed the day before); now local.
- Opinions and advice to Police were offered only from an advisory request; now also from Documents.
- The administrator was offered Complaints and Legal advisory in the sidebar; hidden now.

## Limitations (honest)
- **Not run:** the Director's own discontinuance and nolle prosequi, plea bargaining and an appeal or revision file, a returned-for-inquiries cycle with Police, a resubmission, and the paper-to-digital Police interchange. These rely on existing, previously tested paths; this work changed only obligations and listings around them.
- The accused, statements and charge particulars were not entered in the window (the accused is a person record and particulars use a rich editor my driver could not type into), so the charge sheet printed blanks for them. The record-to-paper flow was checked on the decision reasons instead, which did flow through.
- The file bundle is "Save a file"; the Email and Print routes were not run.
- Complaint, advisory, paper, file, decision and court flows were all driven in the window.
- Templates leave `....` blanks for the officer to fill, as the existing country templates do; issuing without editing issues the blanks (the complaint response in the artifacts is such a paper).
- Victim and witness coordination beyond the confidential matter (a separate witness-care workflow) is not built.

- fr and sw strings were written by me and have not been reviewed by a speaker. Office paper text is en and fr only.
- Allocation policy, complaint categories and channel lists are Pleadli defaults awaiting the office's own.
- Not pushed, no CI, no deploy. Clippy was not run.
