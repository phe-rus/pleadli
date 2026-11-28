# Pleadli Prisons: structure, responsibilities and run report (2026-11-28)

Status: built, run in the real desktop window against an isolated fictional facility. Nothing pushed, deployed or run in CI.
Screenshots: `docs/prisons/test-artifacts/2026-11-28/` (named in order, 00 to 19).

## 1. Navigation and what each place is for

| Group | Place | Route | Purpose |
|---|---|---|---|
| Station | Station | `/` | The Officer in Charge's view, from records: court today, what cannot wait, **Station watch** (last count and its difference, out at court, discharges waiting, unplaced prisoners, wards over capacity, unreviewed occurrences, handovers not taken over), custody, recent, documents. |
| | Correspondence | `/inbox`, `/postbox` | Notices and the postbox to other institutions, two tabs of one place. |
| Custodial services | Reception | `/procedures/reception` | Admission under an instrument (s.58). Shown only to those who may admit. |
| | Prisoners | `/prisoners` | The register. Status folders (held, remand, mandatory bail threshold reached, convicted, civil, papers pending, left) are tabs inside the page, not sidebar rows. |
| | Sentences | `/legal` | Court diary, remand thresholds, sentences, documents pending, s.118 list. |
| | Gate | `/movements` | Discharges waiting to be carried out, court trips out and back, transfers. |
| Prison services | Security | `/security` | Counts against the register, accommodation, occurrence book, shift handover. |
| | Health | `/health` | Hospital stays and medical events. Clinical notes only for health staff. |
| | Welfare | `/visits`, `/requests` | Visits, and requests and complaints (the latter only for those who may read them). |
| | Rehabilitation | `/rehabilitation` | Programme participation across everyone held. |
| Administration | Documents | `/documents` | The former Library (records folders and files). `/library` redirects here. |
| | Registers | `/reports` | Returns and registers derived from the records. |
| | Personnel | `/officers` | Accounts and roles. |

Settings stays in the footer. Head Office keeps its own navigation unchanged.
No place is an empty placeholder: every place above reads real records.

## 2. Roles and permissions (node and screen)

Defined once in `src-tauri/src/domain/authz.rs`; the screens only hide what the node would refuse.

| Role | Can | Cannot |
|---|---|---|
| Officer in Charge | everything facility-side, including authorising a discharge, reviewing counts and occurrences, clinical notes, complaints | |
| Records | admit, edit custody, court orders, property, **authorise** a discharge | let a person out; read clinical notes or complaints |
| Custodial officer (`officer`) | routine custody, gate, counts, occurrences, handovers | authorise a discharge; read clinical notes or complaints; review counts |
| Gate | court trips out and back, **carry out** an authorised discharge, visitors | authorise a discharge; admit |
| Health | clinical notes and referrals | security, discharge |
| Welfare | visits, requests and complaints | clinical notes |
| Rehabilitation | programmes | |
| Facility administrator | accounts, workstations | admit, transfer, discharge, read any record, gate, clinical notes, complaints |

Enforced and tested: `authz.rs` unit tests, `a_technical_administrator_cannot_admit_transfer_or_discharge`, API tests for the two-act discharge and the gate.
Search no longer matches clinical notes or complaints for officers who may not read them.
A prisoner's health list for a non-clinical officer carries the event and where the person is, with the notes removed.

## 3. What was corrected, consolidated, removed, implemented

Corrected
- **Mandatory bail.** One authority (`domain/remand.rs`, Uganda pack). Counts from the first judicial remand in custody per offence, never from admission. 60 days (23(6)(b)) stops at trial commencement, 180 days (23(6)(c)) at committal. Threshold reached after the stop is shown as accrued before the stop. Several proceedings per person. Unknown date reads "requires verification" and is never replaced by the admission date. Nothing discharges automatically: the wording is "Threshold reached: awaiting court action". 15 unit tests.
- Discharge was one act. It is now two: authority verified and discharge authorised (Records or Officer in Charge), then the person physically leaves at the Gate. Authorising does not change custody.
- A person out at court stays in custody. Temporary absence is not release (tested).
- The dev Facility/Head Office switch is no longer in the toolbar. It is in Settings only and asks before it flips.
- Several old words: "Bail limit", "past the limit" replaced.
- Complaints and clinical notes were readable with the general read permission; they now have their own.

Consolidated
- Library into Documents. Inbox and Postbox into Correspondence. Visits and Requests into Welfare. Prisoner folders into the Prisoners page.

Implemented (new)
- Accommodation units with separation the law requires (unconvicted apart from convicted, s.64(1); women apart, s.60) enforced on placement.
- Counts that compare what an officer counted (entered without seeing the register's figure) with the register, with away-at-court people not expected in the ward. A difference needs a supervisor's note.
- Occurrence book and shift handover with a second officer to review or take over. Kinds are provisional.
- Gate court list, depart and return, with who and when.
- Discharge orders, withdrawal with a reason, and an "other detention authority" gate when a person has more than one open authority.
- Health, Rehabilitation, Welfare, Security workspaces. Station watch.

## 4. Legal grounding, and what is a product decision

Grounded in sources read: Constitution Art. 23(6), 23(8); Prisons Act 2006 s.58, 60, 64, 66, 83 to 85; Constitution (Bail Guidelines) Practice Directions 2022 paras 9 to 11 (from the official Judiciary PDF). The Vasta decision was available only as a secondary summary; it is cited as such in code comments.
Product decisions, shown as provisional in the screens: occurrence kinds, count review, handover, accommodation unit kinds. The Prisons Regulations text for counting prisoners and occurrences was not found, so no procedure, frequency or sanction is modelled. No disciplinary sanction exists anywhere in the application.

## 5. Run report (real Tauri window, isolated data folder, fictional records)

Setup: isolated `XDG_DATA_HOME`, `PLEADLI_NO_SEED=1`, driven with tauri-driver and WebKitWebDriver. The facility, eight accounts (PIN 000000) and four wards were set up through the node's own loopback API. Four prisoners were admitted through the node's reception endpoint, not by filling the nine-step form (the form was opened and screenshotted, 02). This is a limit of the run, not of the form.

| Step | Where done | Evidence |
|---|---|---|
| Sign-in screen with all accounts | window | 00 |
| Station for the Officer in Charge, new sidebar | window | 01 |
| Remand thresholds from remand date, 60/180, unknown date flagged | window | 03 |
| Facility administrator sees only Station, Correspondence, Personnel | window | 04 |
| Custodial officer: placing a convicted prisoner in the remand ward refused (s.64(1)) | window | 05, 06 (toast text read from the page; the toast layer is not in WebDriver screenshots) |
| Gate officer: discharge waiting, court trip list; no Withdraw button | window | 07, 08 |
| Court trip out, then Person leaves for a bail discharge (Prisoners count 4 to 3) | window | 09, 10 |
| Count with a +1 difference, remand ward expecting zero because a prisoner is at court | window | 11, 12 |
| Station shows the difference and "not reviewed"; review needs a note; OIC signs off | window | 13, 14, 15 |
| Health staff see notes; custodial officer's API call is refused and the file carries no note | window and API | 16, 17 |
| Rehabilitation; Welfare tabs differ by role | window | 18, 19 |
| Authorising Brian's discharge (records), seeding the court trip, health event, programme | API | `svc.ts`, `prep.ts` |

Scenarios: A (remand) mostly in the window after admission; B (convicted) admitted and counted, sentence record seen on the Sentences tab, not worked through; **C (transfer) was not run**; D (discharge) authorised by API, carried out at the Gate in the window; E (several officers) run in the window with five roles. Exceptions run: restricted permissions (several), count discrepancy, unknown remand date. Multiple simultaneous detention authorities is built (gate on discharge) and unit-tested at the permission level, not run in the window.

## 6. Engineering validation

See the end of this file (appended when the checks finish).

## 7. Known limitations and open defects

1. After a PIN sign-in the window can show an empty content area until the app is reloaded (reproduced three times; a reload always restores it). A 403 on an estate call is logged during the same flow. I tried clearing every cached query except the system state; it did not change the outcome and was reverted. Not fixed. Needs a proper look at the sign-in gate and `queryClient.clear()` order.
2. A court production dated now or earlier is stored as already produced (existing behaviour). The Gate lists only scheduled productions, so a trip for today must be booked for a time later than the booking.
3. Reception: the form is unchanged. Discrepancy handling, s.58(3)/(4) wording, next of kin and rights-information improvements were not done.
4. Sentence administration: multiple concurrent/consecutive sentences, remand credit as the court states it, s.85 remission loss and the s.83(3) Sunday/holiday handling were not extended or re-verified in this pass.
5. Registers is the existing Reports place under a new name; no new derived registers were built.
6. Documents is the Library with a new name; no new tabs.
7. Health and Rehabilitation are read views; events and programmes are recorded from the prisoner's file as before.
8. The occurrence form cannot link a prisoner; the field exists in the node.
9. Station is the same view for every role; it is not yet tailored per officer.
10. Property ledger and prisoner accounts were not improved.
11. French and Swahili messages were not updated for the new keys.
12. No DB-level tests for the remand migration backfill or dossier carry-over (the pure evaluation has 15 unit tests).
13. Head Office navigation and facility sync were not touched or run.
14. A complaint list for officers without the request permission shows as empty on a prisoner's file rather than as "not permitted".

## 8. Engineering validation (appended after the checks)

- `bun run tsc --noEmit` (apps/prisons): clean.
- `cargo test --lib` (apps/prisons/src-tauri): 183 passed, 0 failed. New: bail evaluation (15), authz role tests (4), two-act discharge, gate and count reconciliation, accommodation separation.
- `cargo clippy --lib --tests`: exit 0. 14 warnings, all in files not written in this pass (returns, inbox, court_orders, backup, tls and similar); none in `station.rs`, `remand.rs`, `releases.rs`, `court_productions.rs`, `authz.rs`, `today.rs` or `api/prisons.rs`.
- `cargo fmt --check`: reports differences in files this pass did not touch (`watchdog.rs`, `transport/lan.rs` and others), so the crate is not rustfmt-clean at baseline. New files were not auto-formatted either; not enforced here.
- Migrations 0290 and 0300 are forward-only. 0290 backfills one proceeding per unconvicted prisoner in custody from the earliest remand warrant on file, marked unverified. 0300 adds tables and nullable columns only.
- Not run: CI, any push or deploy, the web (`www`) build, other apps.
