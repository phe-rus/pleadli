# Discontinuance, nolle prosequi and the acts around them (DPP, 2026-11-29)

What the office may do to end or not pursue a prosecution, who may do it, and what the app records. Sources are the Constitution of Uganda and the Trial on Indictments Act (TIA). The Constitution text was read from a saved copy of the Constitution during the 2026-11-29 session; this note paraphrases it, so quote the instrument itself in any filing.

## The acts, kept apart

| Act | Authority | Who | Effect | App status / paper |
|---|---|---|---|---|
| Discontinuance | Constitution Art. 120(3)(d) | The Director only (Art. 120(4)(b)) | Ends the proceedings before judgment. Where another person or authority began the case, the court's consent is needed. | `discontinued`. Paper: Notice of Discontinuance |
| Nolle prosequi | TIA s. 134 | The Director only | After committal to the High Court, any stage before verdict. The accused is discharged at once, held persons are released, recognisances discharged. **Not an acquittal; no bar to later proceedings on the same facts.** The registrar notifies the prison keeper and the committing court (s. 134(2)). | `nolle_prosequi`. Paper: Nolle Prosequi |
| Declining to charge | Charging review | State Attorney or Director | No prosecution begun. File closed; may be reopened on new evidence. | `declined`. Paper: reasons for declining |
| Withdrawal of a charge | Court procedure | Prosecutor, with the court | Recorded as a filing and an outcome; not a discontinuance. | outcome `withdrawn` |
| Acquittal | The court | The court | A court decision, recorded as a court outcome. The office never decides it. | outcome `acquittal` (Court decisions tab) |
| Plea agreement accepted | Judicature (Plea Bargain) Rules, 2016 | Court accepts | Not a discontinuance. File status `plea_bargained` only once a signed agreement exists. | status + plea panel |

## What the app enforces

- `discontinue` and `nolle_prosequi` are refused for anyone but the Director (`decisions.rs`, `DPP_ONLY`; test in `api/tests.rs`).
- The two are now separate statuses and separate outcomes on conclusion (`discontinued`, `nolle_prosequi`, `convicted_on_plea`). Before this run both became `discontinued`.
- Both papers cite the authority, carry the Director's name as signer, are numbered and sealed like any other issued paper, and state the court-consent caveat (discontinuance) and the no-bar effect (nolle prosequi).
- Issuing a paper in the office does not discontinue or enter anything in court. The paper is the office's notice; the court record changes only by the court's own procedure.

## Window evidence (2026-11-29)

Director signs in, records "Discontinue proceedings" on the Okello file with reasons, status becomes Discontinued, "New document" offers the Notice of Discontinuance first, issued as ODPP-2026-0004. Screens 50-57 and `papers/ODPP-2026-0004.docx` in `test-artifacts/2026-11-29-completion/`.

## Not verified

- Court-consent procedure in practice (which form, which registry) is not in the sources read; the app states the rule and leaves the step to the officer.
- The exact court name and case number on the notice stay as blanks unless known; they are shown as an informational count, never a block.
