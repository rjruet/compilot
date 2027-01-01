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
| 4 | Inline ghost text | ✅ | Inline ghost at the caret in the editor, plus the opt-in OS-wide UIA ghost with host font matching and a fix label |
| 5 | Tab / → / Esc | ✅ desktop, ◐ Android | Desktop: Tab = all, → = first word, Esc = dismiss. Android: tap chip, ✕ dismisses |
| 7 | Real-time spelling correction | ✅ | Edit distance, script-compatible typo map, context-biased ranking and min word frequency |
| 11 | Typing-speed adaptation | ✅ | `core/src/adaptive.rs`, timing preference, WPM |
| 12 | Personal learning on-device | ✅ | Word/bigram/trigram counts; desktop profile JSON, Android SharedPreferences |
| 22 | Windows desktop app | ✅ app, ◐ system-wide | Tauri app with its own editor, the app-owned non-activating Lekhok Keyboard (English, Avro, UniBijoy, optional UniBijoy Old), and the opt-in Write-anywhere UIA overlay; no TSF/system keyboard install, full host matrix live checks recorded in `tested_checklist.md` |
| 25 | Manually add any app | ◐ | Explicit per-app allow-list with discovery for any app, semantic UIA field roles, and Gmail compose rules; arbitrary per-app profiles and browser host rules beyond Gmail remain open |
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

- Browser site/field rules beyond Gmail compose, and the remaining direct-Bengali
  host matrix for the TSF service (Word, Gmail/Chrome, 32-bit, elevated, secure
  desktop). The inline ghost already lives in the text run where UIA exposes ranges.
- Finish the app compatibility record: the opt-in overlay, dynamic allow-list and
  per-app discovery exist, but the three launch workflows still need the §2.5 UI checks.
- Per-app style and custom instructions; clipboard context (opt-in with secrecy
  filter).
- Learning management UI: search, filter, forget-all, vocabulary import; encrypted
  profile at rest.
- More languages (plan target starts at 20), remaining UI localization.
- Read-aloud, screen-reader pass, dyslexia-friendly mode; the seven color-blind
  ghost palettes exist.
- Android: word-level learning controls and an emoji row; the Rust core link and
  both Avro/Bijoy layouts exist.

## v2 — later

- macOS system-wide support.
- Custom GGUF models beyond the current side-loaded pack: a discrete-GPU
  measurement, a richer action model, and fully managed model sleep/memory UI.
  The curated catalog, recommended-model download, bundled Vulkan runtime and
  GPU-offload plumbing exist.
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
| Stability | Hook failure must not crash | The low-level accept/dismiss hook exists only while a ghost is visible; engine calls are error-tolerant in both shells |
| Updates | Signed, rollback | Not built |
