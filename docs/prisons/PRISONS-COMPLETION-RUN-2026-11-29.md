# Prisons completion run, 2026-11-29

Fictional data only. Screenshots are in `docs/prisons/test-artifacts/2026-11-29/`.

## Corrections made

- **Court reference is optional.** A production without one is valid; the Gate says a missing reference is not missing authority and that recording a departure does not confirm authority. The reference can be added or corrected afterwards, without cancelling the production. No authorisation step remains.
- **Property** is s.62(3): a duty to return on release, not a condition of it. It no longer blocks a discharge and becomes a follow-up item on the Obligations list.
- **Several detention authorities.** Releasing under one authority does not end custody under another. The discharge screen lists the authorities still recorded as active (title, reference, issuing authority, status, since). They end only when `Record that it ended` is saved against each: how (later court order, sentence completed, amended instrument, recorded in error, other lawful termination), the actual date, the document's reference or a description, paper or electronic, with the officer and an audit entry. The proceeding or sentence is kept. `Ask for legal clarification` keeps the authority active and shows the question. There is no typed-reason waiver and no Officer in Charge password override for this check; rank does not extinguish an instrument. The check is recalculated from the records after each entry. If every authority has ended, discharge proceeds with no extra restriction. Migration `0330_authority_events.sql`; route `POST /api/prisons/authorities/event` (`DISCHARGE_AUTHORISE`).
- **Sentences silent on concurrent or consecutive.** Recorded as `unstated`. Both sentences are kept, the release date is shown as a range, and the file says it needs review. Nothing is guessed. Jurisdiction notes: Uganda Trial on Indictments Act s.2(2) and Kenya CPC s.14 both leave this to the court.
- **Transfer arrival** now lists every sentence in the dossier with offence, court reference and how it runs (the unstated one marked), not only the first.
- **Consistency fixes found in the run:** the prisoner header said "sentence not recorded" for a person with sentences needing review, and the Sentences table left Release due blank. Both now show the range.
- French and Swahili are complete (3799 keys in each of en, fr, sw).

## Tests

195 pass. New: `an_active_detention_authority_ends_only_by_recording_what_ended_it` covers two active authorities, a typed reason with OIC credentials refused, ending one, ending both, an incorrectly recorded authority (electronic document), uncertainty kept active, a missing administrative paper that only warns, rejection of undated or unsupported entries, preservation of the record, officer and audit.

## Run in the real window

Facility A (fictional, isolated data), then Facility B (a second isolated fictional prison).

1. Discharge of a person with two remand proceedings: both listed and blocking; ending one as recorded in error cleared the gate; the discharge was authorised (`discharge-two-authorities-1`, `discharge-end-form`, `discharge-one-left`, `discharge-authorised`).
2. Gate: production without a reference showed the plain note; reference added afterwards and the note went; discharge carried out (`gate-no-reference`, `gate-reference-added`).
3. Incoming transfer at Facility B: arrival review of the dossier (identity, order, sentences, instruments), identity step, property tick (belt left unticked so the receipt reports it), placement and confirmation. The original admission date was kept, the status became in custody, and the Transfer in entry names the receiving officer and sender. Sentences table and prisoner file agree on the range (`receive-*`, `sentences-b`, `prisoner-b`).

## Not verified, and why

- The dossier file chooser is a native dialog the driver cannot operate. The sealed dossier was imported through the receiving prison's own API; every step after that ran in the window.
- Remand-date carry-over on arrival was not seen in the window for B (the transferee was convicted). It is covered by the two-node transfer test in `api/tests.rs`.
- Native printing and Word rendering cannot be verified here.
- Date fields in the form were set by script because the driver does not type into WebKit date inputs.
- The authority row shows the latest remand instrument for every remand proceeding because instruments are not linked to individual proceedings. Linking them is a follow-up.
- Formatting: the crate is not rustfmt-clean as a whole; no mass reformat was done.
