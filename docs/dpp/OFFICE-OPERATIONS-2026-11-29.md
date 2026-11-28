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
| 7 Export | Word exported and read back (letterhead, reference, signature block). **PDF through the print dialog was not captured** | `papers/ODPP-2026-0001.docx` |
| 8 Overview counts, activity | Sidebar counts for complaints, prosecutions, documents follow the signed-in person; Office spread panel. File activity excludes matter papers (API test) | screens 15, 17 |
| 9 File handover bundle unaffected | **API/SQL level only**: handover queries are primary-file only and exclude matter-linked papers. Not run in the window | code, tests |
| 10 Unauthorised officer through another association | Passed in the window (Ben refused by address, empty list) and API (by id, list, export, link, via a file link) | screen 11 |

Roles seen: clerk records and gives out but cannot handle; prosecutor holds and writes; another prosecutor sees only that a confidential complaint exists; administrator is refused matters (screen 04); head of office sees the spread (screen 17).

## Fixed during the run
- Migration failed on a populated database (above).
- The diary schema rejected matter entries (`source: 'matter'`); fixed.
- Direct open of a refused paper showed a generic error; now says why.
- Default "received" date used UTC (showed the day before); now local.
- Opinions and advice to Police were offered only from an advisory request; now also from Documents.

## Limitations (honest)
- **Scenarios A, B, C, D and F were not run end to end in the window this session.** Receiving a physical police file, perusal and decisions (sanction, return for inquiries, decline, review, discontinuance), plea bargaining and appeals rely on the existing, previously tested file workflow; this session changed their obligations (record hearing) and listings only. Their window runs, hearing outcome recording through the UI, and the sheet record-a-hearing flow remain to do.
- Complaint, advisory and paper flows were driven in the window; supervision and diary were read, not changed, through it.
- Templates leave `....` blanks for the officer to fill, as the existing country templates do; issuing without editing issues the blanks (the complaint response in the artifacts is such a paper).
- Victim and witness coordination beyond the confidential matter (a separate witness-care workflow) is not built.
- The administrator still sees the Complaints and Legal advisory entries in the sidebar and is refused on opening; the entries should be hidden for that role.
- fr and sw strings were written by me and have not been reviewed by a speaker. Office paper text is en and fr only.
- Allocation policy, complaint categories and channel lists are Pleadli defaults awaiting the office's own.
- Not pushed, no CI, no deploy. Clippy was not run.
