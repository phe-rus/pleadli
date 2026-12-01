# 0.1.8 correction checkpoint — 1 December 2026

Initial checkpoint and subsequent corrections are recorded below. The final follow-up supersedes the earlier local lint holds; institutional acceptance remains partial.

Inspected failed Actions run 46413449384. Baseline unchanged and no lint allowances added. Corrected DPP row type complexity, registry helper argument count, a single-element loop, cloned-reference test input, default-field test initialisation and placement of production code after tests. Corrected two Prisons redundant field initialisers. Police lint regressions and DPP/Prisons deprecation regressions remain unresolved.

Actual Tauri WebDriver interaction, using preserved profiles: Police signed in as Peter Ssemanda, opened DEMO-UG-B/2010 (labelled reconstruction of Uganda v Twijukye [2011] UGHC 123), inspected its referral and missing papers, clicked Word and produced /tmp/pleadli-016/police/downloads/DEMO-UG-B-2010.docx. Word rendering was not checked. DPP signed in as Amy Nabirye, opened DEMO/UG-A/2005 (labelled reconstruction of Mumbere v Uganda [2018] UGSC 4), and viewed the six-paper workspace, minute sheet, review, return decision and existing issued directions ODPP-2026-0005. No new DPP document or delivery was completed. Prisons acceptance was not completed. No direct institutional API calls were used for these observations. No new primary sources were obtained.

Passed: seven existing Clippy ratchet tests; git diff --check; rustfmt checks for the seven changed Rust files. All three Tauri versions remain 0.1.8. Local Clippy required dependency compilation and did not finish within the time budget; no successful Rust compilation or institutional end-to-end acceptance is claimed. Complete paper/electronic operation, signatures, revisions, external-edit handling, receipt and discharge remain unqualified. No :all marker is used because known release lint failures remain.

## Police lint follow-up

Police was handled separately after the initial checkpoint. Its completed diagnostic check reproduced the three `needless_borrows_for_generic_args` warnings and two `dead_code` warnings. The connection ID was already an `&str`; three SQL bindings now pass it directly. The legacy implicit-office export helper is compiled only for the existing tests that use it; the unused relay wrapper was removed. Live referral routes retain the explicit office selection and existing authorisation checks.

`OPENSSL_NO_VENDOR=1 CARGO_BUILD_JOBS=2 cargo clippy --offline --manifest-path apps/police/src-tauri/Cargo.toml --all-targets --message-format=json` completed successfully after the changes. The existing ratchet reported `police counts: {}` and passed with the baseline unchanged. `git diff --check` also passed. The local diagnostic build used system OpenSSL. No runtime tests or additional desktop acceptance were performed in this follow-up. Police's Tauri version remains 0.1.8. DPP and Prisons still require their separate lint verification; publication remains blocked.

## DPP lint follow-up

After committing the Police correction separately, DPP was checked alone. Shared records encryption now converts checked 12-byte arrays into nonces instead of calling deprecated `Nonce::from_slice`. The algorithm, associated data, nonce bytes and sealed-file layout remain unchanged. A redundant double-negation/comparison in DPP's confidential-matter update guard was simplified without changing its truth value.

`OPENSSL_NO_VENDOR=1 CARGO_BUILD_JOBS=2 cargo clippy --offline --manifest-path apps/dpp/src-tauri/Cargo.toml --all-targets --message-format=json` completed successfully after both corrections. The unchanged ratchet passed; its two remaining deprecation warnings come from the existing interchange envelope conversions and are within the established baseline. The earlier DPP structural corrections also passed this check. `git diff --check` passed and all three Tauri versions remain 0.1.8. No runtime tests or further desktop acceptance were performed in this follow-up. Prisons lint verification is next; no release marker has been used.

## Prisons and release follow-up

Prisons completed the same offline, all-targets Clippy check successfully. Its unchanged ratchet passed, including the earlier redundant-field corrections and shared nonce correction. All three updater preflights confirmed 0.1.8 is newer than their published 0.1.7 feeds; no 0.1.8 release tags existed at inspection. Twelve release-tooling and ratchet tests passed. Prisons i18n generation and TypeScript check passed.

Actual Tauri desktop interaction as Nakato Grace (Records) reached Reception and Reports. A new editable admission-register draft was composed from the three retained fictional records for November 2026, with a demonstration title and caption; no judicial authority or signature was created. Navigating away before the 1.5-second autosave lost edits. The report editor now saves before route navigation and blocks leaving if saving fails. Changing its title and navigating away after 100 ms preserved the title in the list and on reopening. The save-failure branch remains untested. The shared custody-status label now translates `in_transit` using existing messages. Screenshots are in `/tmp/018-prisons-{admission-draft,report-verified}.png`.

This desktop uses the preserved 29 November debug binary with the current frontend. It does not qualify the current Rust backend, installer, actual admission, transfer receipt or discharge. The new report remains a draft; no issued document or Word/PDF export was produced in this follow-up. The `:all` commit requests the existing sequential test, lint and Windows release pipeline. Triggering it is not evidence of publication or complete institutional acceptance. Versions remain 0.1.8 and the lint baseline is unchanged.

## Issued register follow-up

Through the actual Prisons desktop, Nakato Grace reviewed the saved demonstration title, caption and three fictional rows, confirmed issuance, and produced `CR-2026-0001` (stored report `0fe37aa1-befa-4d79-9e20-0ae38aedf2a3`). The report appeared under Issued with Nakato Grace as producer and disappeared from Drafts. Its rendered view exposes no report-editing controls. This is demonstration prison paperwork, not a judicial custody instrument or an authentic external signature. Printing and Word/PDF export were not completed.

Visual inspection found that the seven-column composed register used portrait width and split short words. Composed reports with more than five visible columns now use landscape paper and a wider on-screen sheet; composed tables use normal word wrapping and horizontal scrolling where needed. The actual issued report was visually checked after the change. Its stored content was not edited. Evidence: `evidence/25-prisons-issued-admission-register.png`. Prisons i18n/TypeScript, whitespace checks and the Impeccable layout detector passed.

Run `46567270998` passed TypeScript, shell checks and all-app Rust tests, then entered lint. Cancellation was requested before publication to replace it with one `:all` run covering the final report-layout correction at version 0.1.8. A bounded 180-second local current-backend build timed out during dependency compilation, so desktop backend acceptance still uses the explicitly identified older binary and remains incomplete. Build log: `/tmp/018-prisons-current-build.log`.

## Current Prisons backend restart

The resumed bounded build completed successfully in 2m 53s from source commit `a8b9d39`, using system OpenSSL and one build job. Log: `/tmp/018-prisons-current-build-resume.log`. The new binary was written on 1 December at 6:28 AM EAT. Before restart, the desktop was closed and its populated profile was backed up to `/tmp/018-prisons-before-current-backend.tar.gz`, excluding disposable caches. No reset or reseeding occurred.

The new native process opened the same profile. Through its actual desktop, Nakato Grace signed in, opened Registers and reopened issued report `CR-2026-0001`. Its demonstration title, caption and all three fictional rows remained readable, including the In transit label. Screenshot: `evidence/26-prisons-current-backend-issued-register.png`. This supersedes the old-binary limit for this narrow login and report-retrieval check only. It does not establish new admission, transfer receipt, discharge, physical printing, PDF/Word export or complete institutional acceptance. The existing release run for `a8b9d39` continues independently; this documentation-only checkpoint does not request another release.
