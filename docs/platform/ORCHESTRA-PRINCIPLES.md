# Pleadli Orchestra: what it is and the principles every app follows (2026-11-28)

Pleadli is the justice technology platform. **Orchestra** is the professional desktop working environment through which an institution or professional does its existing work. Police, DPP, Prisons, Courts and Lawyers are Orchestra apps.

Orchestra is **not** a closed database, a developer tool, a generic ERP or a collection of forms. It helps people do work they already do, while the institution keeps ownership, continuity, confidentiality and independence.

This document governs every Orchestra app. A feature that contradicts it is wrong, even if it exists. Per-app product definitions (`docs/police/PRODUCT.md`) sit under it.

## 1. Principles

1. **The institution owns its work.** Records live in the institution's own folder (Documents / Pleadli <App>) as files it can open, copy and keep without Pleadli. The database is how the app finds things quickly; it is never the only home of anything. (`RECORDS-DIRECTORY.md`)
2. **Paperwork is the visible work.** An officer enters information to produce a statement, a charge sheet, a bond, a letter. The paper must be visible and reachable from wherever the work happens. Entering data without seeing the resulting paper is the failure to avoid.
3. **One paper, one thing.** A document is not copied into Documents, Library and the case. They are three doors to the same file. Drafts, originals, finalised, issued, amended and later versions are states and versions of one document, never separate copies.
4. **Library is the file manager.** It shows the institution's real folder: case folders and their files, as Finder or File Explorer would. It has no categories of its own, no backup or recovery dashboard, no personal drive. Anything the institution puts in the folder (even outside the app) appears there.
5. **Documents is the paperwork surface.** Preparing, reading, editing, completing, signing, printing, downloading and sending papers. It reads the same files as Library.
6. **Technical machinery runs by itself.** Keys, fingerprints, signatures, encryption, manifests, indexing and synchronisation are the app's job. The officer sees: sign in, connect to an office, send a file, receive a letter, restore records, "this paper is not verified". Security is never weakened to achieve this; it is moved out of sight, with administrator recovery that needs no cryptography knowledge.
7. **Paper and paperless are both first-class.** Postbox where both sides use Orchestra. Print, export, file, import and record for everyone else. No institution is required to adopt Orchestra because another does, and a paper with no matching digital history is accepted and recorded, not rejected.
8. **Work outlives the worker.** History belongs to the institution, not the officer who made it. Transfers, shifts, new computers and years do not lose it; the next officer resumes, not reconstructs.
9. **Real desktop software.** Menus, keyboard, native open/save/print, windows that behave, no paragraphs explaining the internals. Indicators and context instead of explanations. Legal warnings stay.
10. **Each institution owns its vocabulary and structure.** Share the look and the foundations, never force Police, DPP and Prisons into one operational shape. Share only what is proven common: the Library, the Postbox, setup, recovery, signing in.
11. **No invented law.** Procedure, forms and numbers are taken from verified sources and labelled by confidence. Unknown means not yet researched, never out of the product.

## 2. Tests an app must pass

- Can an officer with basic computer knowledge find a case's statement, open it, print it and send it without being told what a key, a code or a file extension is?
- Open Documents/Pleadli <App> in Finder or Explorer: does it make sense to a clerk, and does everything in it appear in the app?
- Is any paper reachable only from the screen that created it?
- Does any screen ask the officer to read out, compare, copy or type something cryptographic?
- If the computer dies tonight, can the institution have its work back tomorrow with an administrator, the folder and one recovery document?
- Can two officers, or two computers, work without overwriting each other silently?

## 3. Multiple people and computers (decision)

Findings from the code: one installation = one database, one vault key, one records folder attached to it. Officers sign in with PINs on a shared computer (works today). A second computer is a separate installation with a separate database; copying the folder between machines is not safe sharing (the folder is a mirror, the first-run restore replaces rather than merges).

Chosen model, in order of need, none requiring a cloud server:

1. **One computer, many officers** (exists): individual sign-in, roles, every action attributed, history independent of the officer.
2. **Several computers in one office:** one computer is the station's **office computer** (holds the working copy). Other computers join it over the office network or by the Postbox relay, as workstations: they read and write through the office computer (the node/workstation pattern already built for Prisons, `node-core`). No peer-to-peer database merging. If the office computer is off, workstations work on drafts locally and hand them in when it returns (changes are handed in as new versions; a changed-by-two case is shown as two versions to choose from, never merged silently).
3. **Departures and replacement:** an officer's work stays with the station. A new computer joins by an administrator approving it, then restoring from the folder and the institution's recovery document (the recovery phrase, kept on paper by the administrator, never typed by ordinary officers).
4. **Between institutions:** Postbox or paper, as now.

Status of each is in the per-app review documents. Items 2 and 3 are design decisions recorded here; their build state is stated honestly there.

## 4. What this replaces

Earlier notes that treat the Library as a recovery screen or a records-by-kind browser, or that show codes and fingerprints to officers, are superseded by this document.
