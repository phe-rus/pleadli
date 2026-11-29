> **Installation hold:** Subsequent production-renderer testing found a startup blocker in 0.1.6. Correction 0.1.7 is prepared in commit 6e9e47f and awaits publication approval. Do not treat these published 0.1.6 assets as client-ready.

# Pleadli 0.1.6

Published 29 November 2026 for Pleadli Police, DPP and Prisons on Windows x64. MSI and NSIS artifacts, their checksums and updater feeds have been verified. Native Windows installation and upgrade acceptance remain pending.

This candidate covers Pleadli Police, Pleadli DPP and Pleadli Prisons for institutional work on an office computer. It keeps operational records local and separates each officer’s professional responsibilities from technical administration.

## Highlights

* Police brings together front desk reports, investigations, statements, exhibits, custody, station supervision and property movements. Command appointments are distinct from administrator accounts.
* DPP supports registry receipt, allocation, perusal, further inquiries and subsequent submissions on the same prosecution file. Complaints and legal advisory matters have their own registers.
* Prisons supports reception under a judicial instrument, remand and sentence records, court production, counts, transfer and lawful discharge. An authority ends through a recorded event; physical discharge remains a separate act at the Gate.
* Issued paperwork retains its identity and wording. Corrections create a new paper rather than silently rewriting the previous issue.

## Improvements

* Police spoken statements use an optional local Whisper model. You review and correct the transcription before saving the statement with its recording.
* DPP Assist remains optional and requires an office provider and acknowledgement of where data goes. Prosecution work continues when Assist is unavailable. No general AI assistant is included in Police or Prisons.
* English, French and Swahili are available in all three desktop apps. French and Swahili still need review by native speakers.
* Website descriptions now distinguish implemented capabilities from delivery limitations and include genuine desktop captures with fictional records.

## Fixes

* Restored relay permission entries for hearing minutes sent to Police and service reports returned to DPP. The applications already supported these packages, but the relay rejected them.
* Assist requests, saved briefs, logs and proposals now enforce DPP’s review permission. Administering an installation alone does not grant that permission.
* Police now refreshes the visible statement editor when you apply transcribed words. The transcription engine’s diagnostic output no longer writes witness wording to its default log.
* Police’s restricted case explanation now reflects command authority and the case access list.

* Postbox now keeps each officer’s read state separately and shows DPP reasons and inquiry instructions in Police.
* Local acceptance completed Police referral, DPP inquiry and linked resubmission, plus Prisons court-order receipt and clarification reporting through sealed files.

## Upgrade notes

Keep a verified encrypted backup and your institution’s recovery phrase before upgrading. Use the published installer or the application’s signed update offer. Keep the existing institutional data folder. An upgrade should not be treated as a fresh office setup.

Windows x64 is the configured client target. Signing uses a self issued Pleadli publisher certificate; unmanaged Windows computers may display a trust warning. The signed updater and Windows publisher trust serve different purposes.

## Known limitations

* Several computers cannot yet share one office’s live records. Do not place the database on a shared network drive or use copies of the records folder as concurrent databases.
* Office connection setup still includes an administrator and an invitation confirmation. Automatic discovery and confirmation without a technical pairing step are not complete.
* There is no direct Postbox path between Prisons and Police or DPP. Prisons needs a judicial instrument, regardless of correspondence from either institution.
* Live AI inference, physical microphone accuracy, native printing and Microsoft Word rendering are not verified by this release note.
* The actual Windows packages have been produced. Installation, upgrade and first launch on the receiving Windows equipment remain unverified.
