---
description: Prepare a Lekhok preview or stable release under the mandatory workflow
---

Before doing anything else, read `docs/POLICY.md`. If it is missing or unreadable, halt and report the defect; do not proceed against an unknown policy. Then load the `lekhok-dev-workflow` skill by ID and follow it exactly.

Release request: $ARGUMENTS

Mandatory checks:

- Stable releases require Windows Authenticode and Android keystore signing; never publish a stable build unsigned.
- Three launch workflows must be Verified: Notepad, Gmail/Chrome, Word.
- Version files must match the tag (`node scripts/verify-version.mjs <tag>`).
- Release notes, privacy policy, support route, and changelog must be current.
- Build, sign, publish, and verify assets serially. Do not parallelize the release sequence.
- Verify `SHA256SUMS.txt`, a clean-profile install, uninstall, and rollback.
- Update `docs/implementation-status.md` and `implementation-plan.md` after verification.

If the request is unclear, ask whether it is a `preview` or `stable` release before changing anything.
