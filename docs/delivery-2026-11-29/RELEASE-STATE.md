> Historical checkpoint below. The completed 0.1.6 release and deployment are recorded in FINAL-CHECKS.md, CANDIDATES.json and ACCEPTANCE.md.

# Release state for Police, DPP and Prisons, 2026-11-29

Engineering record, not the client handover. Only things checked in this session are marked verified.

## Verified today (local, nothing pushed, CI not run)

| App | Version | Rust tests | fmt | Clippy | tsc | Production frontend build |
|---|---|---|---|---|---|---|
| Police | 0.1.5 | 53 pass | clean | 0 warnings | clean | built |
| DPP | 0.1.5 | 129 pass | clean | 25 style warnings | clean | not run today |
| Prisons | 0.1.5 | 195 pass | clean (formatted today, own commit) | 15 style warnings | clean | not run today |
| www | n/a | n/a | n/a | n/a | clean (`bun run check`) | not run today |

Local commits: `b467303` (Police fmt only), `e287713` (Police command, custody, property), `ffae45c` (Prisons fmt only).
Clippy warnings in DPP and Prisons are style lints (`sort_by_key`, `is_multiple_of`, doc indentation). None affects behaviour. Not a release blocker.

## Police close-out, fixed today
- Migration 0052 carried officers into command by post-title prefix (`officer in charge%`), which would make "Officer in Charge CID" a station commander. It now matches only posts that name the station itself, word for word. A bare "OC" or "Officer in Charge" is left for the administrator to appoint.
- An administrator could appoint themselves to command a station with other officers. Now refused (a one-person station may appoint its only officer). Unit tested. Appointment is a PUT, so it is already on the audit trail with the actor.
- Acting command: more than one officer may hold the appointment at once, and the appointment can be removed. No new role or approval was added.
- Custody times (editing never moves the arrest, absences never stop the limit) were already tested; the same tests pass.
- Note: migration 0052 was edited in place because it was never committed or released. Any local dev database that already applied the old 0052 will report a checksum mismatch and needs a fresh data folder. No released installation is affected.

## Release blockers found (these stop today's release)

**Missing essential functionality**
1. **Several computers in one office is not built.** One SQLCipher database, one vault key and one install id per installation. A second computer cannot join the same office. This needs a replicated or leader-based store, per-computer authorisation and replicated officer accounts. It cannot be built and verified safely today. Delivery must state: one computer per office, with the phone access server as the only second device. This is the precise limitation to report to the client.
2. **Integrated desktop acceptance of Police to DPP to Prisons has not been run.** Earlier runs covered Police to DPP exchange and revocation (2026-11-21, -22, -24) and each app on its own (2026-11-28, -29). No run today took one case through all three with different officers, in the window, end to end. Prisons admission is lawful only on a court instrument, so the Prisons leg uses its own fictional paper warrant, not DPP correspondence.

**Environmental limits (document, do not block)**
- Native file dialogs, printing and Word rendering cannot be automated here.
- This is a Linux machine. Windows installers are built only by GitHub Actions. No installer exists locally, so no platform may be called supported until CI produces and someone installs it.

**Release mechanics (need authorisation, see decision below)**
- Version 0.1.5 must be raised above the published updater feed before a release build. Whether 0.1.5 is already published was not checked (needs network and the releases repository).
- Release path is push, then a commit containing `:release`, then the existing `release` job to `phe-rus/pleadli-releases`. The workflow refuses equal versions.
- Windows publisher signing uses a self-issued certificate. Unmanaged computers will show SmartScreen. Disclose to the client.

## Optional, can wait for an update
Clippy style warnings in DPP and Prisons; Word layout check in Word; Kenya and DRC primary sources (unavailable, never invented); Traffic records; French and Swahili review by native speakers.

## Not done today
Fresh website screenshots from the final windows; the www product page rewrite (current images in `www/public/images/windows` are from 2026-11-18); client handover package; the integrated run. None of these should be described to the client as done.

## The one release decision needed
Authorise, in one step: (a) push `main` to the private repository, (b) a version bump above the current feed and a `:release` commit so CI builds Windows installers for Police, DPP and Prisons, (c) deployment of www only after the new screenshots and pages are reviewed. Nothing has been pushed or triggered.
