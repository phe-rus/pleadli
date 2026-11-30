# Reviewable 0.1.7 delivery correction

Source commit: 6e9e47f. All three app versions are 0.1.7. Published 0.1.6 is retained; it has a subsequently discovered production startup blocker.

The patch fixes router context duplication in the three delivery bundles and three Police workflow defects: false empty person results, inaccurate restricted-case access explanations, and Save changes remaining disabled after people-only edits. No new institutional capabilities or infrastructure are added. Production frontend builds/typechecks and actual Tauri desktop verification passed; the detailed case work and limits are in client/DESKTOP-WORK.md.

Approval requested: push this correction without force; dispatch the existing release-only Windows workflow; allow its existing validated publication and updater advancement for Police, DPP and Prisons 0.1.7; verify the actual artifacts and refresh the handover. The website already reads those feeds dynamically. No published installer will be overwritten. Native Windows installation/upgrade remains a receiving-equipment acceptance step.

The earlier owner approval applied to 022dd14 and 0.1.6. This request covers a different source commit and version, following the existing explicit-owner-publication rule in RELEASE-APPROVAL.md.

## Owner approval and execution

The owner replied “proceed” and requested the website download blur for every application not updated to the latest release. Correction and handover commits were pushed without force, through a5835a667868b5ea9bff5b7cf3b34c7884d366d0. The existing release-only workflow was dispatched: https://github.com/phe-rus/pleadli/actions/runs/46302764300. Publication results are recorded separately after the real artifact and updater checks; dispatch is not publication success.
