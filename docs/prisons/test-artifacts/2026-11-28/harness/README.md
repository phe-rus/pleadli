Harness used for the 2026-11-28 run (bun + bash, no other languages). Paths inside the scripts point at the session scratchpad; adjust `SCR`/`ART` first.
1. `XDG_DATA_HOME=<empty dir> PLEADLI_NO_SEED=1 tauri-driver &` (isolated data, never the real folder), start `bun run dev` in apps/prisons.
2. `bun wd.ts new` opens the real window. `bun seed.ts` sets up the fictional facility, accounts (PIN 000000) and wards through the node's loopback API.
3. `bun admit.ts`, `bun prep.ts`, `bun svc.ts` create the fictional prisoners, a court trip, a discharge order, a health event and a programme.
4. `as.sh <badge>` signs another officer in through the real sign-in screen (it reloads after the PIN, see limitation 1). `go.sh <path>` navigates inside the window. `bun wd.ts shot <name>` saves a screenshot.
All people are fictional.
