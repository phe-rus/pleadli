# Actual desktop work and delivery status

All people, accounts, licences and institutional matters in this package are fictional development records. These are persisted workflows in the existing Tauri desktop applications. No real person was investigated, detained, medically examined or released.

**Installation hold:** 0.1.6 installers were produced and published, but subsequent production-renderer testing found a startup blocker. Correction 0.1.7 is prepared at source commit `6e9e47f`; its publication is pending owner approval. Do not use the 0.1.6 download links as a client-ready recommendation.

| Existing matter | Work actually performed | Evidence |
| --- | --- | --- |
| Police CRB016/2026 → DPP DEMO/016/2026 | Referral received and registered; Amy returned ownership and witness-clarification directions; Police recorded Mariam's supplementary account and resubmitted; DPP received it into the same file. Clarification met; ownership remains outstanding. | communication-evidence.json; screenshots 02–08; issued inquiry letter PDF and Markdown |
| Police CRB017/2026, Kanyanya alleged assault | Peter took Grace Nansubuga's complainant account and Moses Lule's account. Moses explicitly did not see first contact. Grace linked as Complainant; Moses as Witness. PF3 requested from fictional Mulago facility; examiner, findings and examination date left blank. Paper-route referral recorded, pending. Native Police PDF exported and both pages visually checked. | additional-police-casework.json; screenshots 18–20, 33, 36–39; Fictional-CRB017-Police-investigation-file.pdf |
| DPP DEMO/PAPER/017/2026 | Cat entered the separate paper intake through the desktop form, including the missing clinical report and stool exhibit, then allocated it to Ben. Ben recorded relevance, reliability and availability assessments. No charge, hearing or final decision was invented. File cover rendered from the actual desktop sheet. | additional-dpp-authority.json; screenshots 21–25, 34; Fictional-CRB017-DPP-file-cover.pdf |
| Prisons Agnes Nabirye, 0002/2026 | Existing pending paper warrant retained. Signed electronic remand order ORD/2026/0001 recorded against Agnes; custody receipt and clarification report returned to the existing Courts exchange. Records issued reception record TST/2026/0001. Health recorded a labelled simulated hospital return against the existing referral; custody remained unchanged. | prisons-communication-evidence.json; additional-prisons-authority.json; additional-prisons-health.json; screenshots 09–12, 26–32, 35; reception PDF |

Paper-route intake was entered manually. Physical courier delivery, wet signatures, stamping and physical printing were not performed. Postbox referral and resubmission were actually transferred through the local development service. The Prisons correspondence used existing sealed court packages, not a new Police/DPP-to-Prisons messaging feature.

## Authorities exercised

* Police: Peter restricted his assigned case. Sarah's administrator role did not grant access: the API redacted its summary and the UI refused it. Station commander Grace Nabirye could open it. Evidence: additional-police-authority.json and screenshots 13–16. Administrative powers and case access were not conflated.
* DPP: Registry Cat and IT administrator Ada each received 403 on charging-review attempts; Ada also received 403 on file registration. Assigned prosecutor Ben could review the file. These negative checks used authenticated API requests inside the desktop; intake and allocation used desktop forms.
* Prisons: IT administrator Byaruhanga was refused prisoner.read. Gate Mugisha and Health Dr Atim were refused court.manage and discharge.authorise. Records Nakato could read the received court order. OIC Okello's actual operational permissions were checked. Gate could see hospital operational events but neither its desktop nor API response exposed the clinical notes. No discharge order or gate departure was fabricated.

## Defects found during work

* Production startup: application and shared shell bundled different TanStack Router copies. Police's production renderer failed with a missing router context despite working in development. All three delivery apps now deduplicate router and router core. All three rebuilt production frontends passed sign-in and opening their retained records in their actual Tauri debug hosts. This is not Windows installer execution.
* Police person search showed a matching person and “No matching people” simultaneously. The empty state now follows the returned result list. Both a genuinely empty query and a matching Grace query were checked in the production renderer.
* Police restricted-case messages incorrectly promised administrator access. English, French and Swahili UI explanations and backend refusal advice now match the unchanged authorization rule.
* Police people-only edits could not enable Save changes. The submit button now honors the existing people-list dirty state. Grace's corrected role was checked in the persisted API record and regenerated native PDF.

Correction validation: all three production frontend builds/typechecks passed; Police Rust check passed for the changed refusal strings; frozen offline dependency installation passed; release preflight passed for all three 0.1.7 candidates; release tooling tests passed (5 tests, 10 assertions). Existing native hosts were retained. Windows installation/upgrade, publisher-trust prompts and Microsoft Word rendering remain unverified.

The public 0.1.6 asset sets and updater feeds were downloaded and validated before this later blocker was discovered. INSTALLERS.json records those real assets, not 0.1.7 assets. The website is deployed with real desktop screenshots and institutional capability boundaries; its current links still resolve to the published 0.1.6 release until an approved correction advances the feeds.
