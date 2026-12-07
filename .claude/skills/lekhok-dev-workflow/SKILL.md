---
name: lekhok-dev-workflow
description: Step-by-step development, documentation, commit, push, and release workflow for Lekhok. Use when implementing a plan phase, fixing a bug, updating docs, committing, opening a PR, tagging a build, or publishing a preview/stable release. Enforces local test gates, benchmark evidence, truthful status updates, CI checks, signing, rollback, and mandatory parallel workstreams for independent jobs.
---

# Lekhok development and release workflow

This is the standard path for every Lekhok change. Follow it after any development step: implement, test, update docs, commit, push, wait for CI, then release only when the gate allows it.

**Policy gate:** before any build, test, benchmark, commit, push, or release, read `docs/POLICY.md`. If it is missing or unreadable, halt and report the defect; do not proceed against an unknown policy.

**Every build rule:** before any build, test, benchmark, commit, push, or release, read `implementation-plan.md` and follow the current phase and exit gate. No build command is valid unless it maps to that plan.

**Source of truth:** `docs/POLICY.md` owns governance, privacy, security, and evidence rules. `implementation-plan.md` owns phase scope and gates. `docs/opencode/verdict-1.md` owns architecture and long-range direction. `docs/implementation-status.md` owns current recorded status. `gaps.md` owns the detailed gap audit.

**Repository enforcement:** `AGENTS.md` is loaded automatically in every OpenCode session. `/build` and `/release` are the enforced entry points and explicitly load this skill. Direct shell commands are still possible for a human, so CI is the final backstop.

**One rule above all:** a passing build is not a compatibility result, and a fast wrong suggestion is a regression.

---

## 0. Non-negotiables

- Every build, test, benchmark, commit, push, or release must map to a phase and exit gate in `implementation-plan.md`. If it does not map, do not run it.
- Work one phase or one vertical slice at a time.
- Keep Tier 0 working with zero model, zero network, and zero permissions.
- Do not mark a workflow **Verified** without a real UI test in the named app.
- Do not enable untested apps by default when Write anywhere is on.
- Do not put AI or any network call on the keystroke path.
- Do not commit secrets, signing keys, tokens, keystores, or personal profiles.
- Do not publish a stable release unsigned.
- Use JDK 21 for Android. JDK 25 fails the Gradle build.
- Do not rewrite a published stable tag or silently replace a stable asset. Ship a patch release.

---

## 1. Preflight

Run this before touching code:

```powershell
git status --short
git branch --show-current
git log -1 --oneline
```

Then read:

1. `docs/POLICY.md` — the governance, privacy, security, and evidence gate.
2. `implementation-plan.md` — the phase and exit gate you are working on.
3. `docs/implementation-status.md` — what is actually recorded.
4. `gaps.md` — the specific gap or P0 item.
5. `tested_checklist.md` — what has actually been tested.

Check for unrelated user changes. If the working tree is dirty, do not overwrite or revert them. Either include them deliberately or use a separate worktree.

**Output of preflight:** one sentence describing the slice and its gate, plus a two-column list of parallel-safe jobs and serial-only jobs. Example: “Phase 0: add p99 and cold-start output to the bench report; exit gate is a reproducible JSON report. Parallel: core report, desktop paint trace, docs. Serial: final combined bench run.”

---

## 2. Create a branch or worktree

Never develop directly on `main` unless the repository owner explicitly asks for it.

```powershell
git fetch origin
git switch main
git pull --ff-only
git switch -c feat/phase-2-neural-reranker
```

For parallel agents, use a worktree:

```powershell
git worktree add ..\lekhok-phase-2 -b feat/phase-2-neural-reranker
```

Branch naming:

- `feat/<phase>-<slice>` — new capability
- `fix/<area>-<problem>` — bug or policy defect
- `docs/<area>` — documentation only
- `test/<area>` — tests only
- `release/v<version>` — release preparation

---

## 3. Implement the smallest useful slice

- Change only the files needed for the gate.
- Add or update tests in the same change.
- Preserve the `Offer` contract: `base`, `replacement`, `suffix`, `app_id`, `allow_replace`.
- Preserve code-point slicing, not UTF-16 units.
- Keep app identity, privacy, disabled-app, and secret checks on every accept path.
- If an interface changes, update `implementation-plan.md`, the architecture doc, and the FFI surface together.
- If a benchmark changes, update the baseline and thresholds deliberately, never to hide a regression.

Stop and reassess if the slice needs more than one phase’s worth of changes.

### 3.1 Parallel execution — mandatory for independent work

**MUST:** run every independent job concurrently. Parallelism is the default and the expected execution mode, not an optimization to skip.

A job may run sequentially only when:

- it depends on another job’s output,
- it writes the same file or shared state as another job,
- it is a Git mutation or a release/publish step, or
- the tool or machine cannot isolate it safely.

If an independent job is run serially, record the reason in the change notes. “It was simpler” is not a reason.

The main session owns integration and the final serial gate.

**Safe to run in parallel**

- Read-only discovery: `git status`, searches, file reads, logs, benchmark reports.
- Independent builds/tests: desktop web build, Android build, Windows IME build, docs checks.
- Separate worktrees for separate code streams.
- Docs changes in different files.
- Independent subagents: core, Windows shell, Android, QA, docs. Give each one exact files, gate, and expected output.

**Must stay serial**

- Two writes to the same file.
- Git mutations: `switch`, `add`, `commit`, `tag`, `push`, merge.
- Version bump → tag → CI → publish → verify.
- Installing/uninstalling the TSF IME while testing it.
- Profile migrations or anything that writes a real user profile.
- Signing, publishing, rollback, or deleting release assets.

**Cargo lock rule**

Cargo commands sharing the same target directory block on a package-cache lock. That is expected, not a failure. Either run them sequentially or isolate them:

```powershell
$env:CARGO_TARGET_DIR = "C:\My_Java_Home\keyboard\compilot\target-parallel\core"
cargo test --manifest-path core/Cargo.toml

$env:CARGO_TARGET_DIR = "C:\My_Java_Home\keyboard\compilot\target-parallel\ffi"
cargo test --manifest-path core-ffi/Cargo.toml
```

Use separate worktrees when two streams need different code, not just different build dirs.

**Parallel test matrix**

| Job | Command | Isolation |
|---|---|---|
| Core | `cargo test --manifest-path core/Cargo.toml --all-targets` | Own target dir/worktree |
| Bench | `cargo run --release --manifest-path bench/Cargo.toml -- --check` | Own target dir/worktree |
| Desktop | `npm run build --prefix desktop` + `cargo test --manifest-path desktop/src-tauri/Cargo.toml` | Independent of core |
| FFI | `cargo test --manifest-path core-ffi/Cargo.toml` | Own target dir/worktree |
| Windows IME | `cargo test --manifest-path windows-ime/Cargo.toml` | Own target dir/worktree |
| Mobile core | `cargo test --manifest-path core/Cargo.toml --no-default-features` | Separate target dir from core tests |
| Android | `.\gradlew :app:assembleDebug` with JDK 21 | Independent of Cargo |

**Workflow**

1. Start with parallel read-only calls: status, plan, gaps, tests, logs.
2. Split independent code streams into worktrees/subagents with disjoint file ownership.
3. Run independent verification jobs in parallel.
4. Wait for all results, then run the integration gate serially on the combined tree.
5. If two jobs need the same file, stop and give it one owner. Never hand-merge parallel edits to the same file.

**Parallelism gate (required before starting work)**

- [ ] I listed the jobs that can run concurrently.
- [ ] I listed the jobs that must stay serial and why.
- [ ] I assigned disjoint files/worktrees to parallel code jobs.
- [ ] I isolated parallel Cargo jobs with separate target dirs.
- [ ] I will run the final integration gate after all parallel jobs finish.
- [ ] If any independent job is serial, I recorded the reason.

Do not run the whole task sequentially when independent slices exist. Do not let “faster” turn into a red build, a stale doc, or a race between two writers.

---

## 4. Run the test gates

### 4.1 Fast loop during development

Run the narrowest relevant test first:

```powershell
cargo test --manifest-path core/Cargo.toml <test_name>
cargo test --manifest-path desktop/src-tauri/Cargo.toml <test_name>
cargo test --manifest-path windows-ime/Cargo.toml <test_name>
cargo test --manifest-path core-ffi/Cargo.toml <test_name>
```

Format before every commit:

```powershell
cargo fmt --manifest-path core/Cargo.toml --all -- --check
cargo fmt --manifest-path bench/Cargo.toml --all -- --check
cargo fmt --manifest-path desktop/src-tauri/Cargo.toml --all -- --check
cargo fmt --manifest-path windows-ime/Cargo.toml --all -- --check
cargo fmt --manifest-path core-ffi/Cargo.toml --all -- --check
```

### 4.2 Full local gate before a PR

```powershell
# Core
cargo test --manifest-path core/Cargo.toml --all-targets
cargo run --release --manifest-path core/Cargo.toml --example predict_bench

# Accuracy and latency gate
cargo run --release --manifest-path bench/Cargo.toml -- --check

# Desktop
npm ci --prefix desktop
npm run build --prefix desktop
cargo test --manifest-path desktop/src-tauri/Cargo.toml

# FFI
cargo test --manifest-path core-ffi/Cargo.toml

# Windows TSF IME
cargo test --manifest-path windows-ime/Cargo.toml
cargo build --release --manifest-path windows-ime/Cargo.toml

# Mobile core without AI/network
cargo test --manifest-path core/Cargo.toml --no-default-features

# Android (JDK 21)
$env:JAVA_HOME = "C:\Program Files\Java\jdk-21"
$env:Path = "$env:JAVA_HOME\bin;$env:Path"
Push-Location android
.\gradlew :app:assembleDebug
Pop-Location
```

If a device or emulator is attached, also run:

```powershell
Push-Location android
.\gradlew :app:connectedDebugAndroidTest
Pop-Location
```

### 4.3 Manual workflow gate

For any Windows input/ghost/accept change, run the ten checks in `implementation-plan.md` §10 and record:

- Windows version
- App and browser versions
- Pass/fail
- The exact behavior seen
- Whether the suffix, undo, and stale-offer checks passed

Only then may a row become **Verified**.

### 4.4 Release gate

Before a release candidate, also run:

```powershell
# Windows installer
npm run build --prefix desktop
Push-Location desktop
npx tauri build
Pop-Location

# Android release shape
$env:JAVA_HOME = "C:\Program Files\Java\jdk-21"
$env:Path = "$env:JAVA_HOME\bin;$env:Path"
Push-Location android
.\gradlew :app:assembleRelease :app:bundleRelease
Pop-Location
```

Stable release additionally requires signing secrets and the three Verified workflows. Do not proceed on a preview-only build.

---

## 5. Update the documentation in the same commit

Documentation is part of the change, not a follow-up.

| File | Update when |
|---|---|
| `docs/implementation-status.md` | Test counts, phase status, known limitations, compatibility rows |
| `tested_checklist.md` | A test was actually run; only check a box when it passed |
| `gaps.md` | A gap is closed, a new gap is found, or evidence changes |
| `implementation-plan.md` | Phase status, metric, risk, decision, or status log changes |
| `bench/README.md` | Accuracy/latency baseline changes |
| `README.md` | User-facing capability, install, privacy, or roadmap changes |
| `docs/architecture.md` | Interface, process, or data-flow change |
| `docs/release-notes/<version>.md` | Any release |
| `docs/release-setup.md` | Signing, workflow, or release-secret change |

Rules:

- State the date and commit/build type with benchmark numbers.
- Say “Untested” when it is untested.
- Do not copy old counts forward. Re-run and record.
- If a doc and the code disagree, fix the doc before merging.
- Do not add a new Markdown file if an existing one owns that topic. Delete or fold stale docs instead.

---

## 6. Review the diff and commit

```powershell
git diff --stat
git diff
git status --short
```

Check for:

- Unrelated files
- Generated build output
- Secrets or local paths
- Temporary files
- A doc claim that the code does not support

Stage explicit paths, not the whole tree:

```powershell
git add core/src/engine.rs core/src/runtime.rs
git add implementation-plan.md docs/implementation-status.md
git commit -m "feat(core): add neural reranker shadow mode"
```

Commit message format:

```text
<type>(<area>): <short imperative summary>

Why:
- <problem or gate>

What:
- <change>

Evidence:
- <tests/bench/manual checks>
```

Types: `feat`, `fix`, `test`, `docs`, `refactor`, `perf`, `chore`, `release`.

---

## 7. Push and wait for CI

```powershell
git push -u origin HEAD
gh pr create --fill
gh pr checks --watch
```

Do not merge while a check is red or pending.

If CI fails:

1. Read the failing job log.
2. Reproduce locally with the same command.
3. Fix on the same branch.
4. Push again; do not open a second PR for the same slice.

Merge only after:

- Core, bench, desktop, FFI, Windows IME, and Android jobs pass.
- The diff is reviewed.
- The docs are updated.
- No P0 or P1 defect is left open in the changed area.

```powershell
gh pr merge --squash --delete-branch
git switch main
git pull --ff-only
```

---

## 8. Release

### 8.1 Choose the channel

| Channel | Use when | Signing |
|---|---|---|
| `preview` | Internal test, design partner, or early build | Optional; unsigned build is labelled |
| `stable` | Public release with all gates met | Required for Windows and Android |

### 8.2 Stable-release checklist

- [ ] `implementation-plan.md` phase gate is met.
- [ ] Three launch workflows are **Verified**: Notepad, Gmail/Chrome, Word.
- [ ] No open P0 defect in the release scope.
- [ ] Privacy policy, support route, and changelog are published.
- [ ] Windows Authenticode secrets are configured.
- [ ] Android keystore secrets are configured.
- [ ] The version matches every version file.
- [ ] Rollback path is tested.
- [ ] The previous stable release is still downloadable.

### 8.3 Prepare the version

Update every version file required by the release verifier, then check:

```powershell
node scripts/verify-version.mjs v0.2.0
```

Update `docs/release-notes/<version>.md` with:

- What changed
- What is fixed
- Known limitations
- Signing status
- Checksums after the build

### 8.4 Tag and release

Preferred: push a tag.

```powershell
git switch main
git pull --ff-only
git tag -a v0.2.0 -m "Lekhok v0.2.0"
git push origin v0.2.0
```

Alternative: run the workflow manually.

```powershell
gh workflow run release.yml `
  -f version=v0.2.0 `
  -f channel=preview `
  -f publish=true
```

For a stable release, use `channel=stable` only after the checklist in §8.2 is complete.

### 8.5 Verify the published release

```powershell
gh run list --workflow release.yml --limit 5
gh run watch <run-id>
gh release view v0.2.0 --repo rjruet/compilot-release
```

Verify:

- Windows installer, portable ZIP, and signing note exist.
- Android APK/AAB and signing note exist.
- `SHA256SUMS.txt` matches every asset.
- A clean-profile install works.
- Uninstall works.
- The app starts, suggests, accepts, undoes, and blocks a password field.
- No unexpected network call is made by the keyboard/IME process.

### 8.6 If the release is bad

- Do not overwrite the stable tag or asset.
- Mark the release as broken in the release notes.
- Publish a patch release with the fix.
- If the fix is not ready, remove the stable release from the public channel and keep the previous stable available.
- Update `docs/implementation-status.md` with the incident and the rollback result.

---

## 9. Close the phase

A phase is closed only when:

- Its exit gate in `implementation-plan.md` is met.
- The evidence is recorded in `docs/implementation-status.md` and `tested_checklist.md`.
- Any changed metric is updated in `bench/README.md` or the plan.
- The status log has a dated row.
- CI is green on `main`.
- The next phase’s prerequisites are satisfied.

Do not start the next phase with a red gate, a stale doc, or an unverified workflow.

---

## 10. Quick checklist

Copy this into the PR or commit note:

```text
[ ] Branch/worktree created
[ ] Smallest slice implemented
[ ] Targeted tests pass
[ ] Parallelism gate completed: independent jobs concurrent, serial jobs justified
[ ] Shared files serialized; no two writers on one file
[ ] Full local gate passes
[ ] Benchmark gate passes
[ ] Manual workflow checks recorded, if applicable
[ ] Docs updated (status, checklist, gaps, plan, bench)
[ ] Diff reviewed; no secrets or generated files
[ ] Commit message explains why and evidence
[ ] Pushed; CI green
[ ] PR merged
[ ] Release version matches
[ ] Signing present for stable
[ ] Assets and SHA256SUMS verified
[ ] Post-release status updated
```

---

## 11. Command reference

| Task | Command |
|---|---|
| Core tests | `cargo test --manifest-path core/Cargo.toml --all-targets` |
| Core benchmark | `cargo run --release --manifest-path core/Cargo.toml --example predict_bench` |
| Accuracy/latency gate | `cargo run --release --manifest-path bench/Cargo.toml -- --check` |
| Desktop web build | `npm run build --prefix desktop` |
| Desktop tests | `cargo test --manifest-path desktop/src-tauri/Cargo.toml` |
| FFI tests | `cargo test --manifest-path core-ffi/Cargo.toml` |
| Windows TSF tests | `cargo test --manifest-path windows-ime/Cargo.toml` |
| Mobile core | `cargo test --manifest-path core/Cargo.toml --no-default-features` |
| Android debug | `$env:JAVA_HOME="C:\Program Files\Java\jdk-21"; .\gradlew :app:assembleDebug` |
| Android device tests | `.\gradlew :app:connectedDebugAndroidTest` |
| Version check | `node scripts/verify-version.mjs v0.2.0` |
| Tag release | `git tag -a v0.2.0 -m "Lekhok v0.2.0"; git push origin v0.2.0` |
| Manual release | `gh workflow run release.yml -f version=v0.2.0 -f channel=preview -f publish=true` |
| Watch CI | `gh pr checks --watch` |
| Watch release | `gh run watch <run-id>` |
| Verify release | `gh release view v0.2.0 --repo rjruet/compilot-release` |

---

## 12. Failure rules

- **Test failure:** fix the code or the test; never delete a correctness test to get green.
- **Benchmark regression:** treat it as a regression until proven a measurement artifact. Re-run on a quiet machine, then update the baseline only with a written justification.
- **CI-only failure:** reproduce with the same command and runner assumptions; check JDK, Node, and action versions.
- **Cargo lock messages during parallel work:** expected contention; isolate with `CARGO_TARGET_DIR` or sequence the jobs. Do not treat a file-lock wait as a test failure.
- **Android JDK error:** switch to JDK 21; do not “fix” it by changing Gradle compatibility.
- **Signing failure:** stop the release; do not publish a stable build unsigned.
- **Privacy failure:** stop the release; fix the gate before any distribution.
- **Doc conflict:** the code and the controlling plan win until the doc is corrected. Never leave two contradictory docs.
- **Release mistake:** publish a patch; never rewrite a published stable tag.
