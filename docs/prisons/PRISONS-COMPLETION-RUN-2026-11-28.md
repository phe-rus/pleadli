# Pleadli Prisons: completion run (2026-11-28)

Continues commit 7d99760 (see `PRISONS-STRUCTURE-2026-11-28.md`). Nothing here is committed, pushed, deployed or run in CI.
All people and records are fictional, in an isolated data folder (`XDG_DATA_HOME`, `PLEADLI_NO_SEED=1`).
Evidence: `test-artifacts/2026-11-28/run2/` (screenshots, plus the exported Word and PDF of a prisoner's record).

## 1. What was done in the real desktop window (tauri-driver + WebKitWebDriver)

| Area | Done in the window | Evidence |
|---|---|---|
| Sign-in, sign-out, switching officers | Records, Gate, Custodial, Health, Rehabilitation, Welfare, OIC; no blank content after PIN (fixed in `features/session/reset.ts`) | s1, r1 |
| Reception, nine-step form, as Records | Three admissions typed through the form: a remand under a verified warrant (cash UGX 45,000 and two items, a spouse contact, health information, ward chosen); a remand with a clerical error on the warrant accepted under s.58(4) "error to be corrected" (the instrument shows "Awaiting rectification"); a convicted prisoner with a warrant of conviction | r2 to r15 |
| Sentences | A second sentence added through the sheet, consecutive, with its own warrant; "Sentences taken together" shows two sentences and the combined release date | r16, r17 |
| Court production | Booked for a time already passed: it stays **Scheduled** (previously it became "produced"). Records authorised the departure; the Gate officer recorded departure; the person is "Out at court", still in custody; Records recorded the outcome (remanded, next date, which creates a new scheduled appearance); the Gate recorded return | r19 to r25 |
| Transfer out (Gate officer) | Order reference and authority, checklist, dispatch with escort and transport, sealed dossier saved; the prisoner is "in transit", custody not restarted | t1 to t4 |
| Discharge (two acts) | Records recorded authority and cleared the gates (property handed back item by item), authorised; custody unchanged; the Gate officer carried it out; status "released" | d1 to d7 |
| Documents | Prisoner's record preview, Word export, PDF export; PDF rendered to an image and read | p1, p2, pdf-record-p1 |
| Security | Custodial officer took a count with a deliberate +1; "Differs from the register by +1" stays visible | s2, s3 |
| Health | Doctor recorded a hospital referral with a note | h1 to h3 |
| Rehabilitation | Rehabilitation officer recorded a programme participation; it shows under Rehabilitation | r1, r2 |
| Welfare | Welfare officer registered a visit | w1 |

## 2. What was only an engineering test (no window run)

- Legacy court productions flagged "unverified" by migration 0310 and the verify/reconcile endpoint; today's and overdue productions; confirmed history untouched (tests in `api/tests.rs`).
- Migration 0290 remand backfill at database level.
- Appeals, replacement of a sentence, aggregate remission (s.84(1)), life sentence figure (s.86(3)), the Sunday rule (s.83(3)), consecutive and concurrent arithmetic (`sentences.rs` unit tests).
- Receiving side of a transfer (confirmation of receipt, no bail restart) and the dossier carrying several sentences. Only one facility was running, so the receiving facility was not exercised in a window.
- Discharge with several open authorities (the "other detention authority" gate), the OIC exception path.
- Count review by a supervisor, occurrence book and handover (exercised in the earlier run, see the structure document, not repeated here).
- Confidentiality: health notes withheld from custodial and welfare officers and refused for the technical administrator were checked through the node API and by reading each query that touches health events (search, today feed, reports, release summary). Exports of other documents were not opened.
- Permission matrix for all eight accounts: unit tests in `authz.rs` and the API tests; in the window only the screens listed above.
- Legacy "unverified" court appearances: the Sentences tab for them was built but not seen in the window (the fresh facility has no legacy rows).

## 3. Defects found by running it, and fixed

1. Blank content after PIN sign-in (gates stuck on loading after the cache was cleared).
2. Booking a court date at or before now marked the person as produced.
3. Reception draft was lost when leaving the page; now held in memory only until recorded or the session ends.
4. Reception sent "Back to Movements" and a stale label; now Prisoners.
5. Instrument "verified by" was filled even when the instrument was not verified.
6. Outcome form offered "heard" for a person who never left; it now follows the recorded departure.
7. The Runs column showed a value for the first sentence.
8. The release record did not name who authorised it; it now does (test added).
9. The authority step said "Released at", which reads as the gate event; now "Release authorised for".
10. Paper record for a released person still said "Where: Remand ward A", showed the bail threshold and next court date, and omitted the discharge; now "Last held at", a Discharge section, and no live dates.
11. Generated paper had no statement that it is not an official form; it now says so.
12. Rehabilitation and Welfare saw buttons they cannot use (health event, complaint, court date, transfer, discharge); hidden by permission (the node still refuses them).
13. Words "Movements" left in several messages after the Gate rename.

## 4. Engineering validation

- `cargo test --lib`: 193 passed, 0 failed.
- `cargo clippy --lib --tests`: no warnings in files changed here (four dead sentence helpers removed or gated to tests, one single-arm match, one no-op expression). 14 warnings remain in untouched files (returns, inbox, court_orders, backup, tls, and similar).
- `cargo fmt`: the crate is not rustfmt-clean at baseline (75 files). Only the files changed in this pass were formatted (they were clean at HEAD); nothing else was reformatted.
- `tsc --noEmit`: clean. `bun run build` (i18n, vite build, tsc): succeeded.
- Not run: CI, push, deploy, other apps.

## 5. Known limits and open items

- French has about 630 of 3,760 keys and Swahili about 3,550. This pass translated the 113 keys it added or changed in both. The rest of French falls back to English.
- Only one facility ran, so the receiving half of a transfer was not seen in a window. The sealed dossier was written to the real `~/Downloads` (the app's save location), not the isolated folder.
- Native print dialogs cannot be driven by the harness. PDF was produced with "Save as PDF" and checked as an image; printing itself was not tried.
- Word export was saved and its size checked, not opened in Word.
- Occurrence kinds, count review and handover remain provisional product decisions (no Prisons Regulations text was found); no disciplinary mechanism exists.
- The programme categories offered are vocational training, industries and farming only.
