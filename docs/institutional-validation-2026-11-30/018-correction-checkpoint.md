# 0.1.8 correction checkpoint — 1 December 2026

Partial correction; publication remains blocked by unresolved or unverified lint results.

Inspected failed Actions run 46413449384. Baseline unchanged and no lint allowances added. Corrected DPP row type complexity, registry helper argument count, a single-element loop, cloned-reference test input, default-field test initialisation and placement of production code after tests. Corrected two Prisons redundant field initialisers. Police lint regressions and DPP/Prisons deprecation regressions remain unresolved.

Actual Tauri WebDriver interaction, using preserved profiles: Police signed in as Peter Ssemanda, opened DEMO-UG-B/2010 (labelled reconstruction of Uganda v Twijukye [2011] UGHC 123), inspected its referral and missing papers, clicked Word and produced /tmp/pleadli-016/police/downloads/DEMO-UG-B-2010.docx. Word rendering was not checked. DPP signed in as Amy Nabirye, opened DEMO/UG-A/2005 (labelled reconstruction of Mumbere v Uganda [2018] UGSC 4), and viewed the six-paper workspace, minute sheet, review, return decision and existing issued directions ODPP-2026-0005. No new DPP document or delivery was completed. Prisons acceptance was not completed. No direct institutional API calls were used for these observations. No new primary sources were obtained.

Passed: seven existing Clippy ratchet tests; git diff --check; rustfmt checks for the seven changed Rust files. All three Tauri versions remain 0.1.8. Local Clippy required dependency compilation and did not finish within the time budget; no successful Rust compilation or institutional end-to-end acceptance is claimed. Complete paper/electronic operation, signatures, revisions, external-edit handling, receipt and discharge remain unqualified. No :all marker is used because known release lint failures remain.

## Police lint follow-up

Police was handled separately after the initial checkpoint. Its completed diagnostic check reproduced the three `needless_borrows_for_generic_args` warnings and two `dead_code` warnings. The connection ID was already an `&str`; three SQL bindings now pass it directly. The legacy implicit-office export helper is compiled only for the existing tests that use it; the unused relay wrapper was removed. Live referral routes retain the explicit office selection and existing authorisation checks.

`OPENSSL_NO_VENDOR=1 CARGO_BUILD_JOBS=2 cargo clippy --offline --manifest-path apps/police/src-tauri/Cargo.toml --all-targets --message-format=json` completed successfully after the changes. The existing ratchet reported `police counts: {}` and passed with the baseline unchanged. `git diff --check` also passed. The local diagnostic build used system OpenSSL. No runtime tests or additional desktop acceptance were performed in this follow-up. Police's Tauri version remains 0.1.8. DPP and Prisons still require their separate lint verification; publication remains blocked.

## DPP lint follow-up

After committing the Police correction separately, DPP was checked alone. Shared records encryption now converts checked 12-byte arrays into nonces instead of calling deprecated `Nonce::from_slice`. The algorithm, associated data, nonce bytes and sealed-file layout remain unchanged. A redundant double-negation/comparison in DPP's confidential-matter update guard was simplified without changing its truth value.

`OPENSSL_NO_VENDOR=1 CARGO_BUILD_JOBS=2 cargo clippy --offline --manifest-path apps/dpp/src-tauri/Cargo.toml --all-targets --message-format=json` completed successfully after both corrections. The unchanged ratchet passed; its two remaining deprecation warnings come from the existing interchange envelope conversions and are within the established baseline. The earlier DPP structural corrections also passed this check. `git diff --check` passed and all three Tauri versions remain 0.1.8. No runtime tests or further desktop acceptance were performed in this follow-up. Prisons lint verification is next; no release marker has been used.
