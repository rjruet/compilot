---
description: Run the Lekhok build/test workflow with the mandatory skill
---

Before doing anything else, read `docs/POLICY.md`. If it is missing or unreadable, halt and report the defect; do not proceed against an unknown policy. Then load the `lekhok-dev-workflow` skill by ID and follow it exactly.

Task: $ARGUMENTS

Mandatory rules:

- Read `docs/POLICY.md`, `implementation-plan.md`, `docs/implementation-status.md`, and the relevant part of `gaps.md` first.
- Classify independent jobs and run them in parallel; keep shared-file writes, Git operations, and release steps serial.
- Use separate worktrees for separate code streams and separate `CARGO_TARGET_DIR` values for parallel Cargo jobs.
- Run the relevant tests and benchmark gates before updating docs.
- Update `docs/implementation-status.md`, `tested_checklist.md`, `gaps.md`, and `implementation-plan.md` with real evidence.
- Do not commit, push, tag, or release unless the skill’s gate checklist is complete.
- Report the commands run, results, and anything left unverified.

If no task is supplied, run the full local gate for the current change.
