# Consolidated publication approval for prepared 0.1.6

This file records the proposed release action. It is not permission to execute it.

## Local candidate

Only Police, DPP and Prisons are set to 0.1.6. Their application IDs and updater signing keys are unchanged. The public feeds checked during preparation each reported 0.1.5. The existing Windows x64 release workflow has been limited to these three apps. It builds MSI and NSIS packages, validates candidate artifacts, uploads checksums and then publishes and advances updater feeds automatically.

## Action requiring explicit owner approval

After local acceptance and review, approve together:

1. Push the reviewed local commits to the private main branch, with no force push.
2. Trigger the existing CI checks and Windows release workflow for the three candidates. A `:all` token requests tests, lint and release in sequence; a normal commit has no release token.
3. Permit that workflow’s publication and updater advancement only with its existing successful artifact gates. Inspect any failure before retrying; do not replace a published version.
4. Verify the produced public release assets, exact versions, signatures and SHA256SUMS, then populate the candidate manifest with the actual installer links and checksums.
5. Deploy the reviewed www build after actual download availability and release content have been reconciled with the produced artifacts.

There is no local Windows build toolchain or Windows acceptance machine in this environment. Package production needs the established GitHub Windows runner. A successful CI build still does not establish installation, upgrade, publisher trust or first launch on the client’s Windows equipment.

## Scoped acceptance

The resumed local run completed Police referral, DPP inquiry and linked resubmission, plus Prisons sealed court correspondence using existing fictional records. The client guide discloses that shared office computers, ordinary office discovery and direct Police/DPP to Prisons correspondence are outside 0.1.6. No additional feature implementation is proposed.

Approval is still required because the existing workflow publishes installers and advances updater feeds automatically; it cannot be dispatched as a build-only action. See ACCEPTANCE.md and the client folder for the concrete candidate evidence.
