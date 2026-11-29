# Candidate 0.1.6 final checks

All three Rust checks and current debug binaries completed. Police, DPP, Prisons and www production builds passed. All four TypeScript checks passed. Website: 27 tests, 1176 assertions. Release and shell tools: 22 tests, 59 assertions. The frontend builds report existing bundle-size/dynamic-import warnings. No installer acceptance is inferred from these results.

The actual desktop/API communication results are in client/communication-evidence.json and client/prisons-communication-evidence.json. Fresh Tauri captures are in client/. The screen-to-website transform manifest is SCREENSHOTS.json, covering 13 images. HANDOVER.json lists checksums for the client artifacts. Databases and development service fixtures were retained locally, outside the client package.

The local source candidate is ready for publication review. The existing Windows job requires a push and publishes installers and updater feeds automatically. No push, dispatch, publication or deployment has occurred. Actual installer URLs and hashes remain absent until that approved job produces them.
