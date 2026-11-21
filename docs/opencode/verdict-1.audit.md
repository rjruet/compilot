## Verdict

**No — `gaps.md` is not completely implemented.** It is a living gap analysis, and its own status columns still mark most of the product as **Partial**, **Untested**, or **Open**. The Phase 1 P0 slice is largely in code, but only two of the ten P0 backlog items are fully done at code level, and even those are not UI-verified.

The release gate is also unmet: **none of the three launch workflows is Verified**, because no real Word/Gmail/Notepad UI pass has been recorded.

## Evidence I verified

| Check | Result |
|---|---|
| `core` tests | **90 passed, 0 failed, 1 ignored** |
| Desktop tests | **15 passed, 0 failed** |
| Web build | **exit 0** |
| Android debug APK | **BUILD SUCCESSFUL** |
| `predict_bench` release, 640 calls | p50 **0.2710 ms**, p95 **0.6661 ms**, mean **0.3123 ms**, 0 blocked, 190 non-empty |
| Gradients in `desktop/web/styles.css` | **0** |
| CSP | **`"csp": null`** — still disabled |
| Signing / updater / privacy policy / terms | **none found** |
| Android tests | **no test directory** |
| Android release hardening | `isMinifyEnabled = false`, no signing config |

The published benchmark p95 of 0.3317 ms was not reproduced on this run, though it remains far below the 25/50 ms target.

## P0 backlog status

| # | Item | Status |
|---|---|---|
| 1 | Bengali direct-input spike | **Missing** — external apps still type Latin, then replace on `Tab` |
| 2 | Preview/accept integrity | **Implemented in code** — exact `base`/`replacement`, suffix-safe; **UI unverified** |
| 3 | Mid-sentence acceptance | **Implemented in code** — before-caret/suffix read; **UI unverified** |
| 4 | Focused typo/grammar correction | **Partial** — grammar is caret-scoped, but typo quality has no adjacency, Bengali dictionary, or accept/reject learning |
| 5 | Latency work | **Partial** — 80 ms poll, one stable tick; no UIA events, no external paint trace |
| 6 | Niche-first workflows | **Partial** — site/editor rules, UI checks, and correct default policy still missing |
| 7 | Floating bar redesign | **Partial** — solid palette and context header exist; selection actions, bar undo, command palette missing |
| 8 | Free-release trust surface | **Missing** — no signed installer/APK, updater, privacy policy, terms, support, changelog |
| 9 | Language-pack architecture | **Missing** — `Language` is still an `Auto`/`English`/`Bengali` enum |
| 10 | CI, benchmark, docs truth | **Partial** — CI and benchmark exist; hosted CI unverified; docs still stale |

## Serious contradictions in the “✅” areas

These are the most important findings, because they make some claimed-complete behavior unsafe or incomplete.

1. **Untested apps are enabled by default once Write anywhere is turned on.**
   `gaps.md` requires suggestions to be off in unverified apps. The Settings UI ships all eight app switches checked, including Edge, Slack, Teams, VS Code, and WhatsApp. None of the three launch workflows is Verified. See `desktop/web/index.html:428-459`.

2. **Disabling an app does not dismiss a pending preview.**
   `set_app_enabled` calls `assist::refresh`, but `refresh` only hides the overlay when the global assist flag is off (`assist.rs:221-225`). The loop sees the existing offer still matches the line and leaves it in place. `apply_offer` also has no app-disabled check. So a pending offer can still be accepted after the app is disabled.

3. **“Fix grammar and continue with AI” is on by default when Write anywhere is enabled.**
   `assist_ai` defaults to `true` (`main.rs:84-87`), and the UI force-checks it when assist is enabled (`main.ts:1384-1388`). If a model/key is already configured, enabling Write anywhere can send text to the endpoint on the first pause. This contradicts “AI is off by default” and the privacy invariant in the README.

4. **The external Bengali/UniBijoy path bypasses the privacy and per-app gate.**
   In phonetic mode, `build_local_offer` returns `finished_word_offer(...)` before calling `engine.predict` (`assist.rs:709-715`). That path never checks `disabled_apps`, the app block list, or secret content. A blocked finance/password-manager process with a normal text field can still receive a Latin-to-Bengali offer.

5. **Gmail Search is not actually excluded.**
   The field classifier recognizes Search (`assist.rs:1242-1244`), but `FieldKind::Search` is not sensitive in `model.rs:20-29`. There is also no `mail.google.com` host rule. Gmail Search, and other search boxes, can therefore receive suggestions despite §2.2 saying Search is out of scope. To/Subject are blocked as `Email`; Search is not.

6. **The bar labels any Chrome field as a launch workflow.**
   `context_for` marks `chrome` as “Launch workflow” based only on the process name (`assist.rs:156-168`). It does not know the host or editor. Gmail Search, Chrome settings, or any other Chrome text box will show the same label.

7. **The overlay still has no caret-unknown fallback.**
   `show_offer` only repositions when `caret` is `Some`; if UIA gives no caret, it shows the window without moving it (`assist.rs:501-503`). It should use a deliberate bubble or suppress the preview, as `gaps.md` A.1.3 says.

8. **`apply_offer` does not re-check app identity.**
   It compares only line and suffix (`assist.rs:2086-2097`). `Offer` has no `app_id`/target, so switching to a different field with identical text could still accept. The line comparison also trims trailing whitespace, weakening stale detection.

9. **The docs are now stale.**
   `docs/implementation-status.md` says the checkout is not a git repository; it now has `.git` and an `origin` remote. The CI “never run” statement is unverified. `docs/mvp-scope.md` still lists “licensing, trial” under v2 despite the free-product direction. `gaps.md` says AI is not called mid-line, but `maybe_ai` does call it with a suffix, which the code handles correctly.

10. **The internal editor’s password simulator still learns on Enter.**
    `observe` is called unconditionally on Enter (`main.ts:1198-1208`), while `demoFieldKind` only gates `predict`. The simulator therefore learns text even when set to password/email/URL, which undercuts the privacy demo.

## What is genuinely implemented

These are real and should be preserved:

- Exact local/AI preview/accept plans with suffix preservation.
- Mid-line caret reading and stale-suffix rejection.
- Caret-scoped grammar edits and nearest-edit selection.
- Real PID/process app identity and `disabled_apps` enforcement in the normal prediction path.
- Forgotten words re-applied after seed merge.
- 600-character focused context and 1,200-character value/editor context.
- Bilingual Auto ranking and script filtering.
- Semantic field classification for password/email/URL/number/code roles.
- Solid-colour themes, no gradients.
- AI context and privacy checks, 520 ms idle gate, suffix-safe AI offers.
- Android offline IME with no `INTERNET`, direct Bengali layout, local grammar/spell suggestions.
- Core benchmark, CI workflow, 90 core tests, 15 desktop tests.
- `Ctrl+Alt+F` forced review.

## What remains, by priority

**P0 — before calling the niche release complete**

- Fix the four policy defects above: untested apps off by default, dismiss offers on per-app disable, AI opt-in explicit, privacy gate on the phonetic path.
- Add site/editor rules for Gmail and block Search.
- Run the ten §2.5 checks in Notepad, Gmail/Chrome, and Word and record versions/results.
- Add caret fallback, app identity to `Offer`, and re-check app/disabled/privacy on accept.
- Build the Bengali key-level input track (hook + `SendInput` Unicode, or TSF if the hook fails).
- Add signing, updater, privacy policy, terms, support, changelog, signed Android release.
- Replace `"csp": null`; enable Android minification/signing.
- Correct the docs and re-record the benchmark.

**P1 — parity after release**

- Language-pack registry, third language, UI localization.
- Typo/grammar precision/recall corpus; keyboard adjacency, Bengali dictionary, accept/reject learning.
- Clipboard context, styles, learning search/filter/forget-all/import/export/backup, insights.
- Accessibility baseline: reduced motion, focus visibility, screen-reader labels, color-blind palettes, read-aloud.
- Android: voice, toolbar/emoji/GIF, Avro layout, resizing, themes, tests.
- Browser extension, configurable accept keys, onboarding/self-diagnostics, font/zoom/DPI matching.
- Snippets, clipboard history, incognito/no-learn mode, stronger PII detection, encrypted profile storage.

**P2 — later**

- More languages/domain tuning, bundled GGUF models, team lexicon, macOS/Linux, iOS, marketing site, diagnostics export.

## Recommended order

1. **Policy truth pass** — fix the four unsafe defaults and the Search/phonetic bypass, add tests, and update the docs.
2. **Verify the three workflows** — Notepad, Gmail/Chrome, Word; record pass/fail and versions.
3. **Bengali input track** — hook/TSF spike; do not call Latin-then-Tab UniBijoy typing.
4. **Release trust surface** — signing, updater, policy, support, Android release hardening.
5. **P1 parity work** — language packs, correction quality, accessibility, learning/insights, Android parity.

