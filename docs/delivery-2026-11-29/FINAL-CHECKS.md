> **Client installation hold:** 0.1.6 was published, but subsequent production-renderer testing found a startup blocker caused by duplicate router contexts. Do not treat 0.1.6 as client-ready. Correction 0.1.7 is prepared in commit 6e9e47f; publication needs separate owner approval. See DESKTOP-WORK.md for actual case work and verification.

# Delivered 0.1.6

All three Rust checks and current debug binaries completed locally. Police, DPP, Prisons and www production builds passed. Website: 27 tests, 1176 assertions. Release/shell tools: 22 tests, 59 assertions. CI type and shell checks passed in run 46248366971; its Rust stage was cancelled, not reported as passed.

Windows packages were produced by https://github.com/phe-rus/pleadli/actions/runs/46249278959. Every public installer checksum and the exact public updater feed was verified. CANDIDATES.json holds the actual release metadata. Website deployment and live verification: {"verified":true,"versionId":"7420189a-1f85-427b-ab24-3c751fa28a59","domain":"https://pleadli.com","checkedAt":"2026-11-29T19:11:16.096Z","products":"All three current desktop images present","downloads":"All three versioned 0.1.6 installer links present"}.

The actual desktop Police/DPP and Prisons exchanges, their existing case identities, screenshots and paperwork are in client/. The client artifact hashes are in HANDOVER.json. Native Windows installation and upgrade, physical printing and Microsoft Word rendering remain unverified.
