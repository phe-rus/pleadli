# Pleadli Police, DPP and Prisons 0.1.7

Prepared correction; publication pending owner approval.

The production bundle could include two versions of TanStack Router: the desktop application resolved 1.170.42 while the shared shell resolved 1.170.46. Police's bundled renderer failed to open with a missing router context although the development renderer worked. All three delivery applications now deduplicate the router and router core when bundling. Production-renderer desktop verification is recorded in the client handover.

Police also corrects restricted-case access explanations to match the existing enforced rule, and removes a false “No matching people” message displayed alongside matching person results. Permission rules and institutional correspondence protocols are unchanged.

The already published 0.1.6 installers must not be replaced. Use the existing Windows CI for this newer version after approval. Native Windows installation and upgrade remain unverified.

Police case edits that change only the people involved now enable Save changes. Previously, the separate people-list dirty state was tracked for navigation but ignored by the submit button, leaving role changes unsaved.
