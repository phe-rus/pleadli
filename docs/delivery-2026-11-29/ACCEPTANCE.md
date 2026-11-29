# 0.1.6 takeover acceptance record

Started from clean HEAD `af603d5` on 29 November 2026, 29 local commits ahead of origin. Earlier institutional completion phases were retained. The 28 November delivery checklist is historical and is superseded by the Police, DPP and Prisons completion reports dated 29 November.

## Confirmed source and release state

* The public Police, DPP and Prisons updater feeds each reported 0.1.5 when fetched during this run. Copies are held in the temporary acceptance directory. Candidate 0.1.6 passes the existing release preflight and newer version check for all three.
* Only those three applications are now in the Windows release matrix. Existing updater keys, application identifiers, tunnel sidecars and production service URLs are preserved.
* No push, remote CI dispatch, release publication or website deployment has been authorised or performed in this takeover.
* No Windows 0.1.6 installer, checksum or signed updater artifact exists yet. `CANDIDATES.json` leaves those fields null. Linux and macOS installers are not claimed.

## Reused desktop evidence

| App | Evidence retained | Current scope |
| --- | --- | --- |
| Police | `docs/police/COMPLETION-2026-11-29.md`, 28 and 29 November artifacts | Named officers, supervision, command versus administration, custody events, property, attachments, issued papers and PDF review |
| DPP | `docs/dpp/OFFICE-OPERATIONS-2026-11-29.md`, `COMPLETION-2026-11-29.md`, both 29 November artifact sets | Registry, allocation, perusal, inquiries and resubmission history, decisions, paperwork, court work, complaints, advisory, plea negotiations, appeals, revisions and discontinuance |
| Prisons | `PRISONS-COMPLETION-RUN-2026-11-28.md` and `PRISONS-COMPLETION-RUN-2026-11-29.md`, associated artifacts | Multi-role reception, court departure and return, counts, clinical restrictions, welfare, rehabilitation, two facilities for transfer, authority events and physical discharge |

The DPP inquiries/resubmission evidence above is within its institutional workflow. It is not a new integrated Police to DPP desktop exchange run. A fictional judicial instrument, not a prosecution decision, is needed for any Prisons scenario.

## Communication findings and correction

The institution/mailbox mismatch was already fixed. Current mailbox tests verify that whoami returns the office address, uncollected addresses are refused with `no_mailbox`, another office cannot collect or acknowledge mail, and same-institution membership does not bypass message permissions.

A current parity test failed: the relay omitted `hearing_minute` from DPP to Police and `service_report` from Police to DPP, although both were in the signed-package permission table and application adapters. Restoring those two established routes made all 13 targeted communication/download tests pass. The full website suite subsequently passed 27 tests and 1,171 assertions.

Historical relay evidence covers encrypted referral attachments, acknowledgements, interruption, retry, duplicates, corruption, wrong recipients and revocation (see `docs/platform/HANDOVER-PLAN-2026-11-22.md`). It does not replace a new integrated acceptance run after the later application changes.

**Unresolved product requirements:** office discovery, request and acceptance without technical invitation/fingerprint steps are not complete. There is no direct Police to Prisons or DPP to Prisons path in the authenticated package protocol or relay. Adding one safely requires a defined correspondence type, appropriate institutional attribution and permissions; disguising a DPP message as a court instrument would be wrong.

**Multiple office computers:** not implemented. Each installation has its own encrypted database, master key and installation identity. There is no office computer enrolment, shared officer authentication, concurrent write coordination or document replication. The sealed records folder supports recovery, not a concurrent store. A safe implementation requires a separately qualified office node or replication design. No shared SQLite file or cloud record database was introduced. Existing Police mobile/tunnel infrastructure was preserved.

## Police first launch and speech

Claude’s interrupted run was recovered from the supplied scratch directory. Its first setup completed but showed the computer’s retained expired trial. That genuine trial record was not changed.

A new isolated test station was set up through the desktop, using the existing debug-only `PLEADLI_TRIAL_FRESH` mechanism. It showed a 30-day trial. Restart and PIN sign-in preserved the institution and CRB 016/2026, a fictional motorcycle theft with uncertain identification and inconsistent reported times. No arrest or charge was invented for it.

The existing multilingual base Whisper model was linked into the temporary test install. A locally synthesised English witness recording was fed to the actual recording panel as a synthetic microphone. Offline transcription matched the wording, with seven thirty rendered as 7.30. Physical microphone capture and French/Swahili accuracy are not established by that result.

The run reproduced a product defect: applying the words changed form data but left the visible rich text editor empty. The focused correction remounts only that editor on explicit transcript application, preserving ordinary editing. Audio handoff now happens in an effect rather than during rendering. The rebuilt 0.1.6 debug window displayed the applied transcript correctly.

A WebKit native contenteditable clear command stalled the automation after that display assertion. It is a harness limitation; it is not evidence of a successful correction-and-save journey. Final save, attachment preservation and access checks are tracked separately below as the resumed run completes.

Whisper’s default C++ diagnostic stream also printed recognised tokens. `install_logging_hooks()` now disables that output without enabling a logging backend; engine failures still propagate through `SpeechError`. No production licensing was weakened.

## DPP Assist

Safe presence checks found provider-key entries in the existing ignored `apps/dpp/src-tauri/.env.local`, contrary to the earlier assumption that none existed. No credential value was printed, copied into this evidence, committed or included in screenshots. An entry’s presence alone does not prove that it is valid, funded or permitted for inference.

A failing regression demonstrated that technical administrators could reach an Assist file-summary endpoint. The correction uses the existing `ReviewFiles` capability for requests, retained briefs, arranging scans, logs, chat, proposals and proposal answers. The regression checks both administrator and clerk refusal, plus prosecutor access. The complete Rust suite passed **130 tests** after the fix, including the existing recovery, migration, confidentiality, interchange and decision tests.

The common DPP Assist instruction now explicitly treats uploaded material as untrusted evidence, distinguishes allegations and uncertainty, and prohibits autonomous guilt, prosecution, detention or release decisions. Prompt wording alone is not proof of provider behaviour. Live inference, external-provider failure, interrupted connectivity, unsupported citations and adversarial uploaded-document behaviour remain unverified unless separately recorded below. No paid inference was requested merely because a key was present.

Prisons has no general generative AI subsystem in its application dependencies or interface. Custody calculations remain deterministic and are described accordingly.

## Website and handover

The website’s configured locales were checked: en, fr and sw. Product capability text was corrected in each, including stale Police vault/account/document claims, the distinction between speech and general AI, and the multi-computer and Prisons connectivity limits. The Postbox documentation now describes implemented exchange separately from unfinished office connection work. Downloads remain bound to actual published releases and do not advertise a nonexistent installer.

Nine genuine Tauri captures from the established November acceptance sets were selected and resized proportionally to 1280 by 840. `SCREENSHOTS.json` records sources, hashes and transforms. Product hero previews and galleries use these captures for the three delivery applications. They are labelled as fictional development records, not installer acceptance evidence. Native-speaker translation review remains open.

The client folder contains a concise office guide and unaltered fictional sample PDFs from the existing visually reviewed desktop exports. These are separate matters and are not represented as one case moving through three institutions. Native print dialogs and Word rendering are not verified.

## Validation completed so far

* DPP Rust: 130 passed, including the new permission regression; current debug binary built.
* Police: current debug binary built with speech logging correction; TypeScript and i18n compile passed after statement editor fix.
* Website: TypeScript passed; 27 tests passed; communication/download targeted tests 13 passed.
* Release tools: 5 tests passed; all three live-feed preflight/version comparisons passed.
* Previous unchanged Police 53 and Prisons 195 Rust results remain traceable in `RELEASE-STATE.md`; broader final validation will be appended when completed.

## Required completion gates

1. Complete the resumed Police statement save and recording checks.
2. Exercise the current DPP unavailable/provider configuration in the actual desktop and verify the permission correction there.
3. Complete current integrated referral, registry, inquiry and resubmission acceptance; do not infer it from unit tests.
4. Address or explicitly obtain acceptance of the unfinished ordinary office connection process, absent direct Prisons correspondence and multi-computer limitation.
5. Finish relevant frontend builds, warning/format checks and website visual review.
6. Obtain the consolidated release approval, then produce actual Windows packages through existing CI, validate assets and update feeds, and complete installation/upgrade acceptance on appropriate Windows equipment.
7. Finish the artifact manifest and client handover after the real installers exist. The release is not complete while these gates are open.

## Resumed delivery completion, 29 November 2026

The owner limited this release to finishing institutional work and delivery. Office discovery, shared office computers, direct Police/DPP to Prisons messaging and new AI work are outside this release; their absence remains disclosed, rather than treated as permission to add features.

Police and DPP completed a fresh integrated run using the local development service, fictional institutional licences and the existing CRB 016/2026 records. Registry clerk Cat Namuli accepted the referral as DEMO/016/2026; State Attorney Amy Nabirye recorded the evidential gaps, returned two inquiry instructions, and issued DEMOODPP-2026-0001. Police received and read those instructions, recorded Mariam Namukasa’s supplementary account, and resubmitted. DPP accepted the resubmission into the same file, b24651a7-29f5-4106-95ea-204a1b6fedd2. One attachment transferred in each acceptance, with zero attachment failures. Ownership verification remains outstanding and was recorded as not met, while clarification was recorded as met. No charge or arrest was invented.

Actual desktop/API assertions established that opening a Postbox message saves that officer’s read state, leaves the unregistered referral in received state, and does not mark it read for another officer. The missing Police message reader was completed so reasons and directions are visible. DPP’s Postbox was connected to the same personal reading state. All three current Rust debug checks and binaries completed. The frontend and release check results are recorded in the final handover manifest.

Prisons reused its existing fictional prison and prisoner records. The retained operating system key opened that database; the initial copied profile could not open while the harness forced file-only keys, and no key or database was replaced. Technical administrator Byaruhanga Eric handled setup; Records officer Nakato Grace received a signed fictional remand order concerning existing prisoner Agnes Nabirye, recorded it against her file, and returned a custody receipt and clarification report. The existing Courts development binary, used only as a local auxiliary sender, verified both replies. This exercised sealed file exchange, not a newly claimed Prisons relay route or an actual court proceeding. No physical movement or discharge was claimed.

The client folder holds fresh genuine desktop captures, the communication package identifiers and direction outcomes, an issued inquiry letter rendered from the desktop’s document sheet as a visually checked PDF, its application-exported Markdown, and retained sample institutional PDFs. Native Windows installation, Word layout and physical printing remain unverified. The website gallery includes the new captures and retains fictional-data labels.

The historic open-gate list above is superseded for this scoped run by these remaining delivery gates: owner approval for push and the existing automatically publishing Windows workflow; actual installer and updater asset validation after CI; Windows installation/upgrade acceptance; and approved www deployment. None has been represented as complete.

## Approved publication completed

The owner approved push, Windows release publication, updater advancement and website deployment on 29 November 2026. Source 022dd14bc00a33680634194b1733d12a181555a2 was pushed without force. The initial broader CI run 46248366971 passed type checks and shell checks, then was cancelled during Rust tests to avoid rebuilding out-of-scope applications. The established release-only workflow https://github.com/phe-rus/pleadli/actions/runs/46249278959 produced the three 0.1.6 Windows releases. No success is claimed for the cancelled Rust or lint jobs.

All three public release asset sets were downloaded, their supplied SHA256 checksums verified, and the existing artifact validator passed. Each public rolling feed matched the validated candidate byte for byte. CANDIDATES.json records actual installer URLs, sizes and hashes. The website deployment is 7420189a-1f85-427b-ab24-3c751fa28a59 and the live pages and downloads were checked. Windows installation, upgrade, physical printing and Word rendering remain unverified.

## Subsequent production-renderer blocker and correction

Do not treat the completed 0.1.6 publication as client acceptance. Testing the production Police frontend in the real desktop exposed duplicate router contexts; the app resolved TanStack Router 1.170.42 and the shared shell 1.170.46. Correction commit 6e9e47f deduplicates the router in all three delivery bundles and prepares version 0.1.7. It also fixes Police's false empty search result, misleading restricted-access advice and inability to save people-only edits. Production-renderer sign-in and retained-record checks passed for all three apps, including persisted party roles and actual native PDF export in Police. Windows package execution remains unverified. Further 0.1.7 publication requires owner approval; published 0.1.6 assets must not be replaced. See client/DESKTOP-WORK.md and production-renderer-verification.json for concrete work and test methods.
