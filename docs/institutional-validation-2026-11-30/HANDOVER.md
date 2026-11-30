# Institutional desktop acceptance handover

Stopped at the owner's instruction on 30 November 2026. This is partial institutional acceptance, not a declaration that the three applications are qualified. No deployment, release monitoring or CI work was performed. Existing website and release changes were left outside this task.

## Completed desktop actions

| Matter | Actual work saved | Boundary |
| --- | --- | --- |
| UG-A, based on *Mumbere v Uganda* [2018] UGSC 4 | Police diary reconstruction and case `DEMO-UG-A/2005`. DPP clerk registered a separate paper-route reconstruction as `DEMO/UG-A/2005` and allocated it to Amy. Amy recorded manual perusal, six unresolved evidential findings, a return decision and a specific documentary inquiry direction. Issued `ODPP-2026-0005` through the desktop and exported Word. Prisons recorded a reception refusal for demonstration Subject A because no authenticated operative custody instrument was supplied. | No admission, charge, prosecution, sentence change or release was effected. The DPP bundle was entered manually, not transferred from Police. The inquiry letter was not delivered to Police. |
| UG-B, based on *Uganda v Twijukye* [2011] UGHC 123 | Police case `DEMO-UG-B/2010`, handed from Sarah to investigator Peter; referral recorded to Kampala Central. DPP complaint `C/2026/002` recorded with a demonstration acknowledgement note about identification and theft-evidence concerns. | Referral was not electronically sent or received by DPP. No DPP prosecution file or completed charging review for UG-B. Complaint remains unallocated; acknowledgement was not dispatched. |
| Existing Prisons demonstration records | Welfare cancelled Ruth's stale visit request, explicitly without asserting physical attendance. OIC recorded a desk review of the retained +1 count discrepancy, explicitly leaving the discrepancy unresolved. Gate reviewed Robert's transfer awaiting a receiving-prison receipt. Health and rehabilitation records were viewed under their respective accounts. | These retained records remain fictional, separate from the two judgment-based reconstructions. No physical count, care, programme completion, transfer receipt or discharge was invented or performed. |

Identities in reconstructed narratives use aliases. Historical facts, historical judicial outcomes and newly reconstructed officer work are labelled separately. Original police statements, medical and ballistic reports, warrants and other original file material were not available. No findings or judicial decisions were fabricated.

## Paperwork and communication

- Actual desktop export: [DEMONSTRATION-UG-A-inquiry-directions.docx](papers/DEMONSTRATION-UG-A-inquiry-directions.docx). Issued document reference: `ODPP-2026-0005`. Word rendering and physical printing were not verified.
- The DPP file cover/index, perusal observation, inquiry decision, legal-advice record `LA/2026/001`, complaint and acknowledgement remain in the populated application.
- `LA/2026/001` contains Amy's advisory note on obtaining court authority and reconciling identity and sentence. It authorises neither detention nor release.
- Paper-route registration, manual assessment, document preparation, issuance and Word export were demonstrated. No physical originals, wet signatures, printing or collection were demonstrated.
- Existing Police/DPP Postbox correspondence was refreshed and read. A registered referral was opened through Incoming; the prosecutor's inability to perform registry acceptance was visible. Reading was not treated as registration.
- No fresh exchange carrying either source-based matter through referral, receipt, inquiry and resubmission was completed. Police's DPP exchange page appeared unconnected while DPP showed an existing connected station. That mismatch remains unresolved.
- Prisons Postbox was available but had no received messages in this run. Court-file exchange and reply were not newly demonstrated.

## Officers actually exercised

| Institution | Accounts and responsibilities |
| --- | --- |
| Police | Inspector of Police Sarah Namuli, technical administrator and initial case handler; Inspector of Police Peter Ssemanda, investigations and receiving handler. Different Police ranks and an OIC session were not exercised. |
| DPP | Cat Namuli, Registry Clerk; Amy Nabirye, State Attorney; Ada Tech, Administrator. No Resident State Attorney or Director session was exercised. |
| Prisons | Nakato Grace, records/reception; Namutebi Sarah, welfare; Mugisha Peter, gate; Okello Moses, OIC; Dr Atim Joyce, health; Kato David, rehabilitation; Byaruhanga Eric, facility administrator. These are recorded responsibilities, not invented service ranks. |

Prisons IT administration could not open prisoner records. DPP administrator Assist requests were refused. No inference of institutional authority was drawn from technical administration or rank.

## Assist and transcription

- DPP's configured `baidu/ernie-5.5-flash-preview:free` produced a proposal from UG-A's summary. It identified missing originals. Its narrative said public interest was not reached, but its structured public-interest field said Failed. Amy rejected it with reasons; the rejection persisted. No AI decision was accepted.
- A separate substantive question returned a provider-busy error. An administrator's question returned a permission refusal. Reliable legal analysis, drafting and complete tasks across multiple steps were not established.
- Prisons' assistant returned “Not sent. No assistant is connected yet.” Its client is a stub, not a working provider integration.
- A 33.085-second synthetic reading of the UG-B ruling was prepared in [text](papers/UG-B-demonstration-reading.txt) and [audio](papers/UG-B-synthetic-reading.wav). It was **not recorded, transcribed, corrected or filed through Police** before stopping. No new transcription acceptance claim is made. Physical microphone capture, French/Swahili accuracy, audio preservation, retrieval and offline transcription remain unverified in this run.

## Source corrections saved, with verification limits

- Home labels changed to Today, including translations. English Today was observed in all three desktops. Police's assigned-cases section was observed before its final compact-status refinement; referral priorities now filter to the handler/referring officer except for station command.
- Police vehicle/property registers gained direct navigation and accurate headings after the existing paths led through unrelated People/Station pages. Sidebar links appeared; final route and active-state checks remain pending.
- Shared record Copy controls resist word splitting; headings/actions and Postbox toolbar can wrap. These final refinements have no completed before/after verification.
- DPP complaint/advice form padding and scrolling were aligned with existing forms. Assist controls now follow the existing review permission, and introductory wording no longer claims prior reading. Final desktop verification remains pending.
- DPP registered Postbox referrals now link to their existing file. Police Postbox previews use existing decision labels rather than raw codes. Final communication verification remains pending.
- Prisons reception source now requires authenticated authority on every acceptance path, including pending-paperwork and rectification paths. Frontend guidance was corrected in en/fr/sw. A regression test also preserves admission with authenticated authority and outstanding supplementary paperwork. **The backend change is not in a newly built desktop binary and the test has not passed.**
- Prisons' unavailable assistant preview is gated out of production UI while keeping the prisoner context panel. This production branch was not built or exercised.
- Prisons Head Office status now identifies which connection it describes. Startup/provisional wording was shortened, retaining procedural uncertainty; a security review field gained an associated label.
- Police/Prisons Cargo package descriptions and authors no longer contain default placeholders. Existing distinct institutional PNG/ICO/ICNS assets and Pleadli application names were inspected and retained. Installer, taskbar and Dock appearance were not verified.

## Changed files and validation

27 tracked source files changed:

- Police: `messages/{en,fr,sw}.json`; `src-tauri/Cargo.toml`; `src/data/navigationItems.ts`; `src/features/overview/overview-page.tsx`; `src/features/station-assets/station-assets-page.tsx`; `src/routes/_public/{postbox,vehicles}/index.tsx`.
- DPP: `messages/{en,fr,sw}.json`; `src/features/assist/dock.tsx`; `src/features/matters/matter-form.tsx`; `src/routes/_public/postbox/index.tsx`.
- Prisons: `messages/{en,fr,sw}.json`; `src-tauri/Cargo.toml`; `src-tauri/src/{domain/custody,api/tests}.rs`; `src/features/reception/reception-procedure.tsx`; `src/features/security/security-page.tsx`; `src/features/workspace/slots.tsx`.
- Shared shell: `src/view/{postbox,record-header,relay-postbox}.tsx`.

The directory also contains desktop screenshots, paperwork, copied automation helpers, stop-state records and a source-change patch. Existing website/release dirty files are separately listed in `evidence/git-status-at-stop.txt` and were not part of this work.

`cargo test --lib reception_` was stopped during dependency compilation at the owner's instruction. No test result was produced. Log: `evidence/prisons-reception-check-INTERRUPTED.log`. No final TypeScript check, completed Rust check, rebuilt binary, production renderer check or complete regression pass was performed. Do not reuse historic passing results as validation of these changes.

Prisons was viewed at 960 × 640 with devicePixelRatio 2. No complete multilingual, scaling or responsive sweep was performed. Memory pressure from concurrent development servers was observed and inactive servers were stopped. No controlled startup, CPU, memory-growth, navigation, search, scrolling or animation benchmark was completed. Production performance is unqualified.

## Preserved state and exact resume point

- Populated profiles remain at `/tmp/pleadli-016/{police,dpp,prisons}`. No reset or replacement was performed.
- Private durable archive: `/home/laniina/.local/share/pleadli-institutional-validation/2026-11-30/populated-environments.tar.gz`. It contains the three profiles and record folders, excluding disposable caches. It is deliberately outside Git. Prisons may still require the retained operating-system keyring; the archive is not a certified portable recovery export. External model symlinks remain symlinks.
- The active Police desktop was closed for the archive. Its last account was Peter Ssemanda, at Today after the vehicle-register review. The saved session's source-based UG-B case and recorded referral remain. Stop screenshot/text: `evidence/24-desktop-at-stop.png` and `evidence/desktop-at-stop.txt`.
- Reuse `/tmp/pleadli-016/switch.ts`, `/tmp/pleadli-016/run-driver.sh` and `/tmp/pleadli-016/h/wd.ts`; copies are under `harness/`. They target existing debug binaries and these local profiles. Do not reseed, use production credentials or interpret their trial flags as production behavior.
- The next unfinished officer action was opening `DEMO-UG-B/2010` to continue its labelled recording/statement work. The prepared reading has not entered the application. The connection mismatch must be resolved before claiming electronic delivery. New backend code requires local verification and a build before it can be claimed as enforced in the desktop.
- Remaining custody, sentence, court-production, property, rehabilitation, transfer and discharge acceptance against documented circumstances is incomplete. Missing operative instruments and unverified procedures must stay explicit. Kenya/DRC operational qualification and French/Swahili functional review were not undertaken.

## Sources consulted

- [Mumbere v Uganda, Supreme Court judgment, 9 April 2018](https://sheriahub.com/cases/ug/caselaw/mumbere-v-uganda-2018-ugsc-4-09-april-2018). Majority substituted manslaughter and sentence; dissent was kept distinct.
- [Uganda v Twijukye, High Court ruling, 23 August 2011](https://sheriahub.com/cases/ug/caselaw/uganda-v-twijukye-criminal-session-97-of-2011-2011-ughc-123-23-august-2011.pdf). Identification and theft shortcomings, no-case acquittal.
- [Uganda Judiciary, Prisons Act 2006](https://judiciary.go.ug/files/downloads/Act%20No.17%20of%202006%20Prisons%20Act.pdf), particularly section 58. Absence of authenticated authority was distinguished from an error on an instrument.
- [ODPP Decision to Charge Guidelines](https://dpp.go.ug/wp-content/uploads/2024/03/THE-DECISION-TO-CHARGE-GUIDELINES.pdf) and [Justice Centres Uganda criminal procedure guidance](https://justicecentres.go.ug/the-criminal-procedure/). Full local guideline download was unsuccessful; no claim of exhaustive legal validation.

The two `sources/*download-response.html` files are failed download responses, **not judgment PDFs or substantive source evidence**. The judicial text was read through the web tool. Physical original files were never obtained.
