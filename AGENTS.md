# Lekhok agent instructions

## Mandatory workflow

Before running **any** build, test, benchmark, commit, push, tag, or release command:

1. Read `docs/POLICY.md`. If it is missing or unreadable, halt and report the defect; do not plan or build against an unknown policy.
2. Load the `lekhok-dev-workflow` skill.
3. Read `implementation-plan.md` for the current phase and exit gate.
4. Read `docs/implementation-status.md` and `gaps.md` for the recorded state.
5. Classify the work into parallel-safe jobs and serial-only jobs.
6. Follow the skill’s test → docs → commit → push → CI → release path.

This applies to commands such as:

- `cargo test`
- `cargo build`
- `cargo run`
- `cargo fmt`
- `npm run build`
- `npx tauri build`
- `gradlew`
- `git commit`
- `git push`
- `git tag`
- `gh workflow run`
- any release or signing command

Do not run a raw release, tag, or publish command before the skill is loaded and its gate checklist is complete.

## Parallelism

Run independent jobs concurrently. Use separate worktrees for separate code streams, and separate `CARGO_TARGET_DIR` values for parallel Cargo jobs.

Keep these serial:

- writes to the same file,
- Git mutations,
- installing/uninstalling the TSF IME while testing it,
- profile migrations,
- version bump → tag → CI → publish → verify,
- signing, rollback, and release-asset deletion.

Record why any independent job ran serially.

## Evidence rules

- A passing build is not a compatibility result.
- Do not mark a workflow **Verified** without a real UI check in the named app.
- Do not record a test count without running the test.
- Update `docs/implementation-status.md`, `tested_checklist.md`, `gaps.md`, and `implementation-plan.md` in the same change.
- Use JDK 21 for Android; JDK 25 fails the Gradle build.
- Never commit secrets, signing keys, tokens, keystores, or personal profiles.

## Source of truth

`docs/POLICY.md` owns governance, privacy, security, and evidence rules. `implementation-plan.md` owns phase scope and gates. `docs/opencode/verdict-1.md` owns architecture and long-range direction. `docs/implementation-status.md` owns recorded status. `gaps.md` owns the detailed gap audit.
