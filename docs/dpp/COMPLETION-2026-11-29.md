# DPP completion run, 2026-11-29

Continues `OFFICE-OPERATIONS-2026-11-29.md` from commit 2e75d5c. Commit 256e071 holds the first part; the rest is in the commit that follows it.

## 1. Prosecution paperwork

- **Defect**: a charge sheet could be issued with no accused, no statement of offence, no provision, no particulars. The draft was built before the accused was added and nothing checked it at issue.
- **Fix** (`domain/document_readiness.rs`, `documents::issue`): issue is refused when a charge sheet or indictment lacks the accused, a count, the statement of offence, the provision or the particulars; directions to Police lack an instruction; decline reasons lack reasons. The check looks at the structure (a count with no particulars is a gap), not whether some text exists. Everything else, such as the court case number or the court's name, stays optional and is shown as a count of blanks, not a block. No new requirement was invented.
- **Drafts** show what is missing and why Issue is disabled. "Rebuild from the file" refreshes a stale draft; a confirmation says it replaces words typed on the page, so nothing is overwritten silently, and the result is a draft to review before issue.
- **Issued papers are never changed.** A paper issued before this check (for example ODPP-2026-0002) keeps its hash and code. When opened it now shows, read-only, what it was issued without, and how to correct it.
- **Correction path (existing architecture, no new subsystem)**: record an `amend_charge` decision that corrects the earlier one (`corrects_decision_id`); it prepares a new charge sheet with its own number, code and issuer, and both stay on the file. A local reissue is a superseding office paper. It does not amend a court record: if the sheet was filed, the court's own amendment procedure governs.
- **Read-only look at existing data**: the office database is encrypted and was not opened. The isolated test office holds ODPP-2026-0001 to 0003, all test records; 0002 shows the new notice. A real office should open its Documents list and look for the notice on issued charge sheets.
- **Window evidence**: complete charge sheet with accused, offence, provision, particulars (screens 20s-30s, `papers/`), PDF and Word inspected earlier in the run.

## 2. Further inquiries and resubmission

Done earlier in the run on one file with history kept (returned, directions met/not met, resubmitted); see `OFFICE-OPERATIONS` addendum and screens 30s. Bundle PDF newline defect fixed.

## 3. Plea bargaining (Judicature (Plea Bargain) Rules, 2016)

Migration 0046 `plea_negotiations`; `domain/proceedings.rs`. Stages: talking, terms proposed, agreement signed, with the court, accepted/rejected, or withdrawn. A proposal is not a plea and does not change the file. The agreement cannot be recorded as signed unless an advocate or a justice of the peace explained it to the accused (Rule 10); the app refuses, window-verified. Signed terms are fixed; one live negotiation per file; the file becomes `plea_bargained` only from a signed agreement. The decision `plea_bargain_accepted` is refused without one. Paper: Plea Bargain Agreement (office copy), marked DRAFT until signed; the court's form is the one on the record. Window: screens 39-49.

## 4. Appeals and revisions

`appeal_details` and `court_outcomes`. An appeal or revision is its own file linked to the trial; its details name the decision appealed (chosen from the court decisions recorded on the trial), who brings it, the court it goes to, grounds, notice date and result. The New file sheet now lets the office say a file is an application, appeal or revision. The 14-day notice note carries a caveat: cited from a 2024 High Court decision, to be confirmed in the Act. Window: screens 58-66.

## 5. Discontinuance and nolle prosequi

See `DISCONTINUANCE-2026-11-29.md`.

## 6. Complaints, legal advisory, office

Independent of files (migration 0045 documented in OFFICE-OPERATIONS). Window: a complaint recorded as C/2026/001, not on any file's history. Handover bundles are built from file records only, so matters cannot leak into them (covered by tests).

## 7. UX review

Checked in the window, no redesign, right-anchored sheets kept. Findings acted on: the unclear "Police reply overdue" label, raw JSON in evidence history, bundle PDF newline marks, plea tab shown on appeal files. Left alone: the court-record tab strip wraps to two rows on a trial file with seven tabs (shared strip in `packages/shell`, behaviour is deliberate for narrow windows; changing it touches every app).

## 8. Validation

`cargo test --lib` 129 passed; `bunx tsc --noEmit` clean; `cargo fmt` applied (it also reformatted `tasks.rs`, untouched in logic); `bun run build` passes; clippy shows only older warnings elsewhere and none in the new modules after the final fix; en/fr/sw key sets identical. fr and sw were written without a native speaker and are unreviewed.

## Not verified

- Word rendering in Word, printing and email were not exercised; docx XML was read and the verification code is in the footer.
- Statutory citations beyond Art. 120 and TIA s. 134 (CPCA s. 28 notice period, Magistrates Courts Act points) are marked in the app as to be confirmed.
- No push, deploy or remote CI.
