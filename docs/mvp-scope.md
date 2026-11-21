# Scope: what is in, what is next

Source of truth for scope: section ৫ (feature coverage matrix) and section ৬
(roadmap) of `lightkey-typeahead-feature-plan-bn.md`. This files tracks the
**MVP column only**, plus a short v1/v2 summary. Status is what the code in this
repository actually does today, not what the plan intends.

## MVP items

| # | Capability | Status | Where / notes |
|---|---|---|---|
| 1 | Word / phrase prediction (both) | ✅ | `core/src/predictor.rs`, both shells |
| 3 | One suggestion up to 18 words | ✅ desktop, ◐ Android | Desktop slider 1–18; Android chain caps at 3 words |
| 4 | Inline ghost text | ◐ | Suggestion bar under the editor / above the keyboard; not yet rendered inside the text run |
| 5 | Tab / → / Esc | ✅ desktop, ◐ Android | Desktop: Tab = all, → = first word, Esc = dismiss. Android: tap chip, ✕ dismisses |
| 7 | Real-time spelling correction | ✅ | Edit distance, script-compatible typo map, context-biased ranking and min word frequency |
| 11 | Typing-speed adaptation | ✅ | `core/src/adaptive.rs`, timing preference, WPM |
| 12 | Personal learning on-device | ✅ | Word/bigram/trigram counts; desktop profile JSON, Android SharedPreferences |
| 22 | Windows desktop app | ✅ app, ◐ system-wide | Tauri app with its own editor, plus the opt-in Write-anywhere UI Automation overlay; no TSF/IME service yet |
| 25 | Manually add any app | ◐ | Per-app switch list plus semantic UIA field roles for password, email headers, URL, number/OTP and code surfaces; arbitrary app profiles and browser host rules are still open |
| 26 | Password / finance block | ✅ | Core field kinds + app patterns + secret scan; Android input-type gate |
| 28 | No telemetry | ✅ | No analytics, no crash upload, no network in the IME |
| 30 | Offline mode | ✅ | Prediction and learning never touch the network |
| 43 | 30-day trial, no card | n/a | Product direction changed on 2026-11-21: Lekhok is free to use, with no trial, licence, account, ads, or subscription |
| 45 | Auto-update | ✗ | Installer is manual; Tauri updater not configured |

Legend: ✅ done, ◐ partial, ✗ not started.

## Deliberate deviations

- **AI is not an MVP requirement in the plan.** It was added at the user's
  request as an optional Layer C feature, explicit-action only, BYOK. It cannot
  run on a keystroke and is off by default.
- **"Compilot" name dropped.** Trademark overlap flagged in the plan; shipping
  as **Lekhok**. Folder/package stems were kept to avoid churn, except the
  Android application id which is `com.lekhok.keyboard`.
- **Android before macOS.** The user's priority is Windows first, then Android
  mobile, so macOS remains v2.

## v1 — next

- Browser site/field rules (for example Gmail compose only), and a TSF/IME path for
  direct Bengali input in other apps. True inline ghost text inside the text run
  where UI Automation exposes ranges.
- Finish the app compatibility record: the opt-in overlay and per-app allow/deny
  list exist, but the three launch workflows still need the §2.5 UI checks.
- Per-app style and custom instructions; clipboard context (opt-in with secrecy
  filter).
- Learning management UI: search, filter, forget-all, vocabulary import.
- More languages (plan target starts at 20), remaining UI localization.
- Read-aloud, screen-reader pass, dyslexia-friendly mode, color-blind themes.
- Android: link the Rust core via UniFFI, add word-level learning controls,
  emoji row, and a Bengali phonetic (Avro-style) layout alongside direct input.

## v2 — later

- macOS system-wide support.
- Custom GGUF models / model marketplace, model sleep and memory management.
- Profile backup/restore, 16-language UI.
- Team dictionary, team analytics, silent enterprise deployment.
- Auto-update (signed, with a privacy-preserving update check). Lekhok is free;
  there is no licence, trial or paywall.

## Non-functional targets

From plan section ৭, and where the build stands:

| Area | Target | Current |
|---|---|---|
| Latency | < 50 ms keystroke → suggestion | Engine benchmark (`predict_bench`, release): p50 0.27 ms, p95 0.33 ms over 640 EN/BN calls with Auto ranking. Overlay poll cadence is 80 ms and reads up to 600 characters of earlier context; AI refinement starts after a 520 ms idle gate. End-to-end eye-to-screen latency in Write anywhere is bounded by UIA and the poll, not the engine |
| Memory | < 300 MB idle | Desktop Tauri app ~40–80 MB debug; Android IME small |
| Privacy | No network by default | Enforced: IME has no INTERNET; desktop AI off by default |
| Accessibility | WCAG 2.2 AA etc. | Not audited yet (v1) |
| Stability | Hook failure must not crash | No hook yet; engine calls are error-tolerant in both shells |
| Updates | Signed, rollback | Not built |
