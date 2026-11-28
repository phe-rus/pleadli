# Delivery run, 2026-11-28

Everything below was done in the real Tauri windows (tauri-driver), isolated data folders, PIN 000000.

## Demonstrated
**Shared:** the paper sheet is anchored to the window's right edge at 80% width and capped so it never crosses the sidebar (measured: right = window edge, width 0.80, left 280 > sidebar 256).

**Police:** Station filters, Documents states (issued, saved as PDF/Word, sent to print are separate facts), PDF wrapping and page numbers, filing saved papers in the case folder, Library operations (search, open, rename, move, delete, restore, new folder), custody and bond integrity (three tests), officer switching, who is handling a case (take, hand over, listed in Cases), sidebar now Investigations, Custody, Exhibits, Documents (Library is its Folders view), Clippy at zero warnings, 47 tests.

**DPP:** onboarding of an office with an administrator, a State Attorney and a Registry clerk; a clerk registers a physically received file and gives it out from the file; the prosecutor's Overview lists it, Peruse (statement added) and Decide steps; sidebar now Overview, Incoming, Case files, Prosecutions, Complaints, Court diary, Documents, Office (office records are a view of Documents); 115 tests.

**Prisons:** onboarding of a facility, reception of a remand prisoner by the records officer under a warrant (verification gate, prisoner number, bail limit, open obligation for the missing court date).

## Not done or not verified
- DPP: no decision recorded, no prosecution paperwork prepared or exported this run; Legal advisory has no supporting data so there is no place for it yet; Prosecutions and Complaints are views of the existing file list.
- Prisons: only reception was exercised. Court production, movements, release, visits, registers, officer supervision and documents were not run. The debug build's role switch (Facility / Head Office) is easy to hit by accident.
- Police: Operations (duty, handover) stays inside Station; Word layout not rendered (no renderer); the native print dialog cannot be observed; case-file PDF page numbers are not drawn by the renderer.
- The local phone server working does not show remote field connectivity.
- No cross-application exchange was run. Nothing is pushed; CI has not run.
