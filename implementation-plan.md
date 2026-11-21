# Lekhok implementation plan

**Date:** 2026-11-21
**Source:** [gaps.md](gaps.md)
**Baseline:** `core` 73 tests passing (1 ignored); `desktop/src-tauri` 11 tests passing. The repository is not a git repository, so work is partitioned by file instead of by worktree.

This plan turns the gap audit into shippable slices. It is ordered by release risk, not by feature size. Correctness and measurability come before breadth.

---

## 1. Release definition

**v0.2 "Niche-first"** is complete when all of the following are true:

1. Three workflows are **Verified** through the real UI: Notepad document body, Gmail compose in Chrome, and Word document body.
2. A suggestion shown at the caret is exactly the text `Tab` inserts; accepting never rewrites unrelated text.
3. Suggestions work at the caret in the middle of a sentence and preserve the suffix after the caret.
4. Typo/grammar corrections are scoped to the current token/edit and are previewed before acceptance.
5. Per-app disable and the privacy block list are enforced in the OS-wide assist path, not only in the playground.
6. Local prediction p95 is at or below 50 ms; external ghost paint p95 is at or below 250 ms on the three workflows.
7. The floating bar uses a solid-colour palette (no gradients), shows the active app/mode, and exposes preview/accept/dismiss/undo affordances.
8. The free distribution surface is present: signed Windows build, auto-update path, privacy policy, support route, changelog.
9. The README, `docs/`, and this plan agree with the code.

**Not in v0.2:** a third language pack, macOS, bundled local models, team dictionaries, paid tiers, or trial/licensing code.

---

## 2. Architectural decisions

| Decision | Rationale | Consequence |
|---|---|---|
| Language packs are data, not a hard-coded enum pair | v0.2 ships EN + BN, but the next language must not require touching the engine | Add a `LanguagePack` registry in `core`; keep `Language` as a selector over packs. |
| Corrections carry an exact edit span | Whole-line replacement is the root cause of preview/accept mismatch | `Suggestion` gains an optional `edit` span; the assist overlay shows the changed span, and accept applies only that span. |
| The assist path passes real app identity | Privacy and per-app controls are dead code without it | `FocusedField` carries `app_id`; `PredictRequest.app_id` is set; `Engine::predict` enforces `disabled_apps`. |
| Mid-line is a first-class read | A caret in the middle of a sentence is normal writing | `line_from_text_pattern` returns before-caret text **and** suffix; offers carry the suffix and reject stale suffix changes. |
| Bengali direct input is a separate input track | A prediction overlay cannot emit a Bengali glyph on key-down | Build a key-level hook/IME spike behind a feature flag; do not label Latin-then-Tab as UniBijoy. |
| No gradients in product chrome | Explicit product direction | Solid palette tokens only; CI grep rejects `gradient(` in `desktop/web/styles.css`. |
| Parallel work is file-partitioned | No git worktree isolation | Each agent owns a disjoint file set; the main session integrates and runs the full build. |

---

## 3. Phases and workstreams

### Phase 0 — Baseline and guardrails (done)

- [x] Record baseline test counts.
- [x] Confirm no git repository; document file-partitioned parallel work.
- [x] Measure current assist latency constants: `TICK = 200 ms`, `STABLE_TICKS = 2` (≈400 ms before an offer).
- [x] Confirm the three launch workflows.

### Phase 1 — P0 correctness slice (this build)

**Goal:** make the existing OS-wide offer trustworthy before adding breadth.

| Workstream | Files | Work | Done when |
|---|---|---|---|
| **1A. Latency** | `desktop/src-tauri/src/assist.rs`, `desktop/web/main.js` | Poll at 80 ms with one stable tick; reduce Balanced debounce from 110 ms to ~45 ms; trace engine time. | A keystroke at a line end produces a local offer in ≤250 ms p95 in a debug trace; editor prediction debounce ≤50 ms in Balanced. |
| **1B. Mid-line acceptance** | `assist.rs` | Read before/after caret; store `suffix`; replace only the before-caret span; compare suffix on accept. | Typing `hel` in `hello world` and accepting `hello` preserves ` world`. |
| **1C. Exact preview/accept** | `assist.rs`, `desktop/web/assist.html`, `assist.js` inline script | Offers carry the changed span; fix overlay shows `old → new`; accept applies the same plan; no whole-line silent rewrite. | The overlay label and the inserted text are produced from the same `base`/`replacement` pair; tests cover completion, typo, grammar, and Bengali. |
| **1D. Focused grammar/typo** | `core/src/grammar.rs`, `core/src/engine.rs` | Expose hard edits as spans; build suggestions local to the edit nearest the caret; keep whole-line `check` for compatibility. | `he dont know ` yields a suggestion replacing only `dont`; prefix `he ` is untouched. |
| **1E. App policy and privacy** | `assist.rs`, `core/src/engine.rs`, `core/src/model.rs`, `main.rs` | Resolve PID → process name; pass `app_id`; enforce `disabled_apps`; add `AppDisabled`; add commands. | A disabled app and a password-manager process get no offer; Settings can toggle the three workflows. |
| **1F. Forgotten seed words** | `core/src/engine.rs`, `core/src/predictor.rs` | Re-apply `forgotten` after `merge_seed`. | A forgotten seed word never returns after profile load. |
| **1G. Solid bar** | `desktop/web/styles.css`, `index.html`, `main.js` | Replace gradient tokens with solid palette; add app/context surface and per-app toggles. | `grep -n 'gradient' styles.css` finds none; the bar is readable in dark, light, and colorful themes. |
| **1H. Editor accept integrity** | `desktop/web/main.js` | Slice by code points, not UTF-16 units; do not append a space mid-sentence or when one already exists. | Bengali and emoji accept correctly; `hello` accepted in `hello world` yields `hello world`, not `hello  world`. |
| **1I. Free-release guardrails** | `.github/workflows/ci.yml`, docs | CI for core, desktop, web; truthful docs; CSP and Android release notes in the plan. | CI runs the same commands a contributor runs locally. |

**Parallel ownership for Phase 1**

| Owner | Files |
|---|---|
| Agent A (core) | `core/src/engine.rs`, `core/src/grammar.rs`, `core/src/predictor.rs`, `core/examples/predict_bench.rs` |
| Agent B (web) | `desktop/web/styles.css`, `desktop/web/index.html`, `desktop/web/main.js` |
| Agent C (CI/docs) | `.github/workflows/ci.yml`, `docs/implementation-status.md` |
| Main session | `assist.rs`, `main.rs`, `assist.html`, `implementation-plan.md`, final `gaps.md` update |

No two owners touch the same file in Phase 1.

### Phase 2 — Bengali direct input (v0.2-B)

This is deliberately separate from Phase 1 because it changes the input path, not the suggestion path.

1. **Spike A — low-level hook.** `WH_KEYBOARD_LL` maps the active UniBijoy/Avro key to a Bengali code point; inject with `SendInput`/`KEYEVENTF_UNICODE`; suppress the Latin key. Test in Notepad, Chrome, Word.
2. **Spike B — TSF/IME.** If the hook leaks Latin, races the target app, or fails in elevated windows, build a TSF text service instead.
3. **Composition state.** Handle vowel signs, hasant, `্` + `া` composition, backspace, and undo as a small state machine. Unit-test the state machine without Windows.
4. **Gating.** Off by default; enable per app; a visible badge says "Direct Bengali input". Never show Latin transliteration at the caret.
5. **Fallback.** Keep the current Tab-to-fix path only as an explicitly labelled "Bengali transliteration fix (Tab)", not as UniBijoy.

**Exit criterion:** key-down in a Verified workflow paints the Bengali glyph with zero Latin characters at the caret, p95 ≤50 ms, and `Ctrl+Z` undoes one composed word.

### Phase 3 — Language-pack architecture

1. Define `LanguagePack` in `core`: id, display name, script, tokenizer rules, seed words, grammar rules, input schemes, font stack.
2. Move EN and BN seed data and grammar rules behind the registry. Keep the existing tests as the contract.
3. Add `PredictRequest.language_pack: Option<String>`; `Language::Auto` resolves from the focused text.
4. Add a third pack in a test-only fixture to prove no engine code changes are needed.
5. Add per-language profile sections and UI strings.

**Exit criterion:** adding a fixture pack requires no changes outside `core/src/language/` and its tests.

### Phase 4 — Trust, distribution, and measurement

1. **Signing:** Authenticode certificate for the NSIS installer and executable; document the thumbprint and timestamp server.
2. **Auto-update:** Tauri updater with a signed manifest; staged rollout; rollback instructions.
3. **Privacy/terms/support:** public privacy policy, terms, support email, changelog, and a data-flow diagram that matches `core/src/privacy.rs`.
4. **Android release:** signing config, minify/shrink, Play data-safety answers, no `INTERNET` permission.
5. **CSP:** replace `"csp": null` with a restrictive policy; keep `withGlobalTauri` only if required.
6. **Benchmarks:** `core/examples/predict_bench.rs` in CI (report-only) plus a UI performance-mark harness.
7. **Compatibility record:** run the ten checks in `gaps.md` §2.5 for each workflow; record Windows/app/browser versions and limitations.

### Phase 5 — Parity features (after v0.2)

- Larger EN/BN dictionaries and a curated typo corpus.
- Bengali spellfix and phonetic/adjacency matching.
- Paragraph/thread context, opt-in clipboard context, URL/code/secret filtering.
- Learning management (search, forget-all, import/export, backup/restore, per-app learning).
- Insights (weekly, per-app, per-language, time saved, local export).
- Styles (rule-based or explicit assisted mode).
- Accessibility baseline (labels, keyboard-only, contrast, color-blind palette, read-aloud).
- Android emoji row, Avro layout, release minification.

---

## 4. Interfaces added in Phase 1

### Core

```rust
// model.rs
pub enum BlockReason { Paused, Disabled, AppDisabled, SensitiveField, SensitiveApp, SensitiveContent }

// grammar.rs
pub struct LocalEdit {
    pub start: usize,          // byte offset in the line
    pub end: usize,            // byte offset, exclusive
    pub replacement: String,
    pub note: &'static str,
}
pub fn local_edits(text: &str) -> Vec<LocalEdit>;

// engine.rs
// predict() now enforces disabled_apps before privacy.check()
// grammar suggestions use (line_len - edit.start_char) as replace_chars
```

### Desktop commands

```rust
#[tauri::command] fn disabled_apps(state: State<AppState>) -> Vec<String>;
#[tauri::command] fn set_app_enabled(state: State<AppState>, app_id: String, enabled: bool) -> Vec<String>;
#[tauri::command] fn assist_current_context() -> Option<AssistContext>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistContext {
    pub app_id: String,
    pub app_name: String,
    pub support: String, // "Launch workflow" | "Untested"
    pub mode: String,    // "caret" | "value"
}
```

### Events

- `lekhok-assist-context` — emitted by the assist loop when the focused app/mode changes.
- Existing: `lekhok-assist-show`, `lekhok-assist-hide`, `lekhok-assist-enabled`, `lekhok-language`.

### Offer contract (`assist.rs`)

```rust
struct Offer {
    base: String,        // text before the caret when the offer was built
    replacement: String, // full before-caret text after accepting
    suffix: String,      // text after the caret; must be unchanged at accept time
    allow_replace: bool, // false for value-only fields
}
```

`apply_offer` rejects the offer when `base` **or** `suffix` changed. `replacement_plan(base, replacement)` deletes only the common-prefix difference and inserts the new tail; the suffix is never touched.

---

## 5. KPI measurement plan

| KPI | Instrument | Gate |
|---|---|---|
| Core prediction p50/p95 | `core/examples/predict_bench.rs` over 500 lines | p50 ≤25 ms, p95 ≤50 ms |
| Editor debounce → paint | `performance.mark` around `invoke("predict")` and render | p95 ≤100 ms |
| External ghost paint | `Instant` trace in `build_local_offer`/`show_offer` | p95 ≤250 ms |
| Preview/accept integrity | Unit tests for `ghost_text`, `first_word_offer`, `replacement_plan`, `change_label` | 100% |
| Mid-line preservation | Unit test with suffix ` world` | 100% |
| App policy | Core test for disabled app; UI check for a blocked process | 0 offers |
| Forgotten word | Core test after `apply_profile` | 0 offers |
| Crash-free sessions | Local crash log; no upload | ≥99.5% before public release |
| Bengali key → glyph | Hook/IME trace (Phase 2) | p95 ≤50 ms, zero Latin leak |

**Rule:** a fast wrong suggestion is a regression, not an optimization. Every latency change keeps the correctness tests green.

---

## 6. Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| UIA exposes only a value, not a caret | Unsafe replacement | `allow_replace = false`; append-only, or no offer. |
| Chrome renderer PID differs from browser PID | Per-app/site rules miss | Resolve process image name; treat browser surfaces as `chrome`; add site detection only after a verified UIA signal. |
| Low-level hook leaks Latin or races elevated apps | Bengali input looks broken | Spike both hook and TSF; ship only the path that passes the three workflows. |
| Polling at 80 ms raises CPU | Battery/CPU regression | Measure idle CPU; back off when no editable field is focused; keep the loop read-only. |
| Suffix changes between preview and accept | Wrong text inserted | Compare full `suffix` on accept; drop stale offers. |
| Whole-line grammar still exists in older callers | Preview mismatch | Keep `check()` for compatibility, but the assist/editor path uses `local_edits`. |
| No git worktrees | Parallel edits collide | Disjoint file ownership; main session integrates and builds. |

---

## 7. Verification commands

```powershell
cd C:\My_Java_Home\keyboard\compilot\core
cargo test
cargo run --release --example predict_bench

cd ..\desktop
npm run build

cd src-tauri
cargo test
cargo build
```

Manual workflow checks (record the result in `gaps.md` §2.5):

1. Notepad: type a sentence, pause, confirm ghost text, `Tab`, `Ctrl+Z`.
2. Notepad: type `hel` in the middle of `hello world`, accept, confirm suffix.
3. Chrome/Gmail: compose body, ghost text, `Tab`, dismiss with `Esc`, stale test by typing.
4. Word: body text, ghost text, `Tab`, `Ctrl+Z`; check font size/position.
5. Disable Chrome in Settings, confirm no offer in Gmail.
6. Open a password field, confirm no offer.
7. Switch apps with a pending offer, confirm it disappears.
8. Type in a value-only field, confirm no destructive offer.
9. Bengali: confirm the current path is labelled transliteration, not UniBijoy.
10. Themes: dark/light/colorful, confirm solid colours and AA contrast.

---

## 8. Status log

| Date | Item | Status |
|---|---|---|
| 2026-11-21 | Baseline tests | 73 core + 11 desktop passing |
| 2026-11-21 | Phase 1 implementation | Complete in code: 1A–1I landed |
| 2026-11-21 | Automated tests | 79 core (1 ignored) + 13 desktop passing; `npm run build` and `cargo build` exit 0 |
| 2026-11-21 | Prediction benchmark | Release, 640 calls: p50 0.090 ms, p95 0.111 ms, mean 0.077 ms, 0 blocked |
| 2026-11-21 | Workflow compatibility | All three **Untested** until the UI checks above are run |
| 2026-11-21 | Phases 2–5 | Not started |

*Update this log and `gaps.md` after each phase. A passing build is not a compatibility result.*
