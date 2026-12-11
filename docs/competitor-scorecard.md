# Competitor scorecard — Lekhok Phase 0

**Scorecard date:** 2026-12-05
**Next review:** 2027-03-05 (quarterly, per `implementation-plan.md` §3.5 / Phase 9)
**Scope:** Lightkey, Typeahead, Foretype, TypeSeer. Gboard and SwiftKey appear only where their mobile coverage or privacy posture is relevant.

## Purpose

Phase 0 needs a dated, honest baseline before Lekhok makes competitive claims. This page records what each vendor publicly claims, what Lekhok has actually measured, and where the two cannot be compared. It is not a product review and not a benchmark of competitor software: **no competitor product was installed, run, or measured for this scorecard.**

**Legend:** **V** = vendor claim from the cited page; **M** = measured or recorded by Lekhok in this repository; **U** = not published, or not verifiable from a public source. No version number, benchmark, or date is inferred. “Not published” is used where the vendor does not state it.

## Scorecard

| Vendor/Product | Version & date | Platforms | Languages | Claimed accuracy/savings | Latency/memory | Privacy | Pricing | Evidence | Lekhok comparison |
|---|---|---|---|---|---|---|---|---|---|
| **Lightkey** (desktop + browser extension) | U: exact build and release date not published; blog download link says 26.02; product relaunch 2026-10-13 | V: Windows 7+; Chrome and Edge extensions | V: 80+; 68 content domains | V: up to 18 words per prediction, punctuation included; no accuracy or keystroke-savings metric; a 2016 post claimed “up to 30%” efficiency | U: no vendor latency or model-size figure | V: content local and offline; **Pro sends numerical usage data by default (opt-out)**; Business/AT/ZeroBit editions differ | V: $49.95/yr or $229.95 lifetime; Pro $69.95/yr or $299.95; 30-day trial | [S1][S2][S3][S4][S5][S6] | Lekhok has 2 languages vs 80+, but ships BN plus an offline Android IME and no telemetry by default. Windows Notepad/Gmail/Word remain **Untested**. |
| **Typeahead** | U: exact build not published; 2.0 launched 2026-07-06 | V: macOS 14+ | V: 16 | V: “up to 30% faster”; no accuracy metric | U: no ms figure; 8 GB RAM minimum; about 4 GB model | V: local and offline after setup; no telemetry or analytics in the app; licence and update checks only | V: $10/mo, $96/yr, $149 lifetime; 14-day trial; 30-day money-back | [S7][S8][S9][S10][S11] | Lekhok is not on macOS; it has a local `.lekhokmodel` runtime, Ollama and BYOK, plus a curated Qwen catalog, streaming and a bundled Vulkan runtime measured on an Intel UHD 630 (slower than CPU; no discrete-GPU result). Tier 0 is fast (p95 0.005 ms, 2026-12-04) but engine-only and not comparable to an LLM path. |
| **Foretype** | **V:** Windows beta installer 0.1.1; **U:** macOS version and release date not published | V: macOS 14+; Windows 10 22H2/11 x64 and Windows 11 ARM64 beta; Linux testing, no public download | V: 40+ on Mac; Windows language quality “still being checked” | U: no accuracy or savings number | U: no ms figure; Compact model about 3.8 GB; 8 GB RAM (Compact), 16 GB (Balanced) | V: local inference, offline after model download; licence/update checks; optional anonymous statistics off by default on Mac | V: free 200 accepted completions/day; Plus $3/mo (1 Mac); Pro $6/mo (3 Macs); 30-day trial | [S12][S13][S14] | A direct Windows local-LLM competitor. Lekhok has BN, a real TSF IME, an opt-in local ghost pack and a curated Qwen catalog, but no 40+ languages and no Windows beta evidence. |
| **TypeSeer** | **V:** 1.6.14; released 2026-11-16 | V: macOS 14+ Apple silicon; Windows 10/11 64-bit | V: 15 dictionaries; Simplified Chinese suggestions | U: no accuracy or savings number; “noticeably improved” context claim is not quantified | U: no ms figure; 3.8 GB base model; 6.2 GB optional model | V: local, offline after model download; licence check works up to 7 days offline; optional Cloud for slow Windows PCs (field text encrypted, not saved) | V: $3.99/mo, $34.99/yr, $79.99 lifetime; 14-day trial; Cloud $9.99/mo | [S15][S16][S17][S18] | Same local-LLM category on Mac/Windows. Lekhok has no system-wide English LLM; privacy claims are comparable but neither side publishes an audit. |
| **Gboard** | U: exact version not published; Play listing updated 2026-11-19 | V: Android; iOS; Wear OS | V: hundreds of varieties; Google’s 2019 paper says 900+ language varieties | U: no accuracy or keystroke-savings metric | U: no current model-size or latency figure | V: typed text not sent except searches, voice, and usage statistics; federated learning on by default sends model updates, not text | Free | [S19][S20][S20b][S21] | Mobile-only. Lekhok Android has BN and no `INTERNET` permission, but far fewer languages and no glide/voice parity. |
| **SwiftKey** | U: exact version and release date not published | V: Android; iOS | V: 700+ Android, 600+ iOS; up to 5 languages (Android) or 2 (iOS) at once | U: no accuracy or savings number; “more accurate” is marketing only | U: no vendor figure | V: local by default; optional account/Backup & Sync to OneDrive; typing-data sharing opt-in; password fields excluded by design | Free | [S22][S23][S24][S25] | Mobile-only. Lekhok Android is narrower but has no account or cloud path by default. |
| **Lekhok** (baseline) | **M:** 0.1.3; 2026-12-11 local build | Windows TSF IME (Avro/UniBijoy) plus opt-in UIA ghost and caret AI icon; Android IME | EN + BN, plus 20 LID packs (synthetic slices) | **M:** Core 156 tests; desktop 62; English next-word top-1 **96.6%** (pre-removal reference; empty-profile current 0.0%); held-out **7.5%** (pre-removal reference); Bengali typos **12 @ 100%**; Bengali grammar **13 @ F0.5 1.000**; 20-pack synthetic LID **100%** | **M:** bench p95 **0.005 ms** (2026-12-04, 175 samples; p50 0.002, p99 0.014); cold start p50 **0.560 ms**, first predict p50 **0.007 ms**, RSS **4.8 MB**; local Qwen3 0.6B Q8_0 warm first token **62 ms CPU / 88 ms Vulkan**, **16.0 / 11.6 tok/s** (Intel UHD 630, 2026-12-10) | **M:** no telemetry; Android IME has no `INTERNET` (offline); desktop BYOK opt-in; CSP restrictive but not runtime-verified | Free v1; no account | Repo: [S26] | Baseline. TSF Avro/UniBijoy verified in RichEdit + Chrome; Android full 175+50 corpus passes on five emulator classes. The opt-in UIA ghost now has ranked alternatives, rebindable chords, host-font matching, an explicit app allow-list, opt-in sentence learning, a curated Qwen catalog, streaming, 4K KV reuse, a bundled/measured Vulkan runtime (Intel iGPU slower than CPU), and a caret menu with clipboard fallback and Enter/Esc, but no named-app UI run. Notepad/Gmail/Word **Untested**; 20-pack scores are synthetic, not licensed. |

## Local model choices (public claims)

| Vendor | Autocomplete model | Confidence |
|---|---|---|
| **Foretype** | Official tiers are **Compact / Balanced / Smart** plus bring-your-own GGUF; the official site does not name the GGUFs. A namesake open-source repo documents **Qwen3 0.6B**, **Qwen3 1.7B** (default), **Qwen3 4B** and **Gemma 4 E2B** | Tiers confirmed; exact GGUFs **unconfirmed for the paid app** |
| **TypeSeer** | **Gemma 4 E2B** built in (~3.8 GB); **Gemma 4 E4B** (~6.2 GB) on 16 GB+ Macs; any Hugging Face GGUF. Grammar uses **Apple Intelligence** on macOS 26 | **Confirmed** by the vendor features page |
| **Typeahead** | **Gemma** and **Qwen** built in, recommended by RAM; custom GGUF (Llama, Mistral). Official pages do not state versions; a third-party review names Gemma 3 4B, Qwen 3 4B and Qwen 3 1.7B | Families **confirmed**; versions **third-party only** |
| **Lightkey** | No LLM. Its own non-generative prediction engine, 68 content domains, 80+ languages | **Confirmed** by the vendor AI page |
| **Lekhok** | Any verified `.lekhokmodel` GGUF through pinned llama.cpp, Ollama, or BYOK cloud; curated Qwen3/Qwen2.5 catalog with verified download | **M:** repo |

Sources: Foretype home/Windows page and the namesake `DaraSingh1998/foretype` README; TypeSeer features page; Typeahead local-AI/help pages and the `learnwirepro` review; Lightkey “Predictions in your words” page.

## What this means for Phase 0

1. **The comparison is mostly qualitative.** We found no reproducible accuracy, keystroke-savings, or latency result on a shared corpus on the cited public pages. Lekhok’s 0.005 ms p95 (175 samples, 2026-12-04) is an engine measurement, not an end-to-end or paint number; do not place it beside a vendor’s “faster” claim.
2. **The honest quality number is held-out 7.5% (pre-removal).** The 96.6% English slice is seed-aligned and is a regression signal, not evidence of parity with Lightkey or Typeahead. Seed removal reset the current empty-profile next-word score to 0.0%, so 7.5% is a reference from the earlier baseline, not current state. Phase 2 must move the held-out number, not the seed number.
3. **Language coverage is the largest visible gap.** Lightkey claims 80+, Gboard 900+ varieties (2019 paper), SwiftKey 700+, Foretype 40+ (Mac), Typeahead 16, TypeSeer 15; Lekhok has EN + BN. Phase 3’s 20 evaluated languages is the first credible step; 80+ remains Phase 8.
4. **Privacy is a real wedge, but it needs evidence.** Lightkey Pro submits usage data by default, Gboard federated learning is on by default, and SwiftKey offers an optional cloud account. Lekhok’s no-telemetry and no-`INTERNET` claims still need packet-capture and permission evidence before marketing repeats them.
5. **Windows parity is unproven.** Lightkey claims native coverage of Notepad, Word, Gmail, Teams, Slack, and VS Code. Lekhok has TSF Bengali verified only in RichEdit + Chrome, and the opt-in UIA ghost is implemented but not run in a named app. Notepad/Gmail/Word are still **Untested**; Windows excellence cannot be claimed until those rows are **Verified**.
6. **Free v1 is a wedge, not a moat.** Paid competitors sit roughly at $35–$150 per year, or $80–$300 lifetime. Lekhok’s differentiation must be BN quality, exact preview/accept behaviour, deterministic latency, and privacy that is demonstrated, not just stated.
7. **Model delivery is now the top parity gap - mostly closed.** The ghost mechanics (alternatives, chords, font matching, app allow-list, opt-in learning), a curated Qwen catalog with verified one-click download, streaming, cancellation, 4K KV prefix reuse, opt-in visible-window context and a bundled/measured Vulkan runtime exist. Competitors still lead on discrete-GPU performance; named-app proof remains missing.

## Unverified and not published

- **All competitors:** we found no competitor-published reproducible accuracy, keystroke-savings, end-to-end latency, memory, or model-size measurement. Vendor percentages are marketing claims, not benchmarks.
- **Lightkey:** current build number and release date; whether 26.02 is the relaunched build; current memory/latency figures.
- **Typeahead:** exact current build; whether the “up to 30% faster” claim has a published method or sample.
- **Foretype:** macOS version; whether the 40+ language claim applies to Windows; latency and accuracy figures.
- **TypeSeer:** exact model quality, latency, and memory beyond the vendor’s model-size statements.
- **Gboard:** current language-variety count (900+ is from a 2019 paper; 2026 secondary sources disagree); exact version.
- **SwiftKey:** exact version; any published accuracy or savings metric.
- **Lekhok:** engine p99, cold start, first-predict, and RSS are measured; end-to-end input-to-paint, battery, and UI paint remain Phase 0 gaps. Android has no full 137/38/50 on-device corpus run.

## Sources

All URLs read **2026-11-22**. Vendor pages can change without preserving old claims.

- [S1] Lightkey home — https://www.lightkey.io/
- [S2] Lightkey plans and pricing — https://www.lightkey.io/editions
- [S3] Lightkey privacy policy (last updated November 2026) — https://www.lightkey.io/privacy-policy
- [S4] “The New Lightkey” relaunch, 2026-10-13 — https://www.lightkey.io/post/the-new-lightkey-brings-personal-private-predictive-typing-to-virtually-every-app-where-modern-work
- [S5] Lightkey blog, download link for 26.02 — https://www.lightkey.io/post/how-to-activate-lightkey-using-a-serial-key
- [S6] Lightkey 2016 “up to 30%” post — https://www.lightkey.io/post/mobile-phone-text-prediction-vs-lightkey-s-text-prediction-explained
- [S7] Typeahead home — https://www.typeahead.ai/
- [S8] Typeahead pricing — https://www.typeahead.ai/pricing
- [S9] Typeahead 16 languages — https://www.typeahead.ai/features/languages
- [S10] Typeahead privacy policy, updated 2026-10-12 — https://www.typeahead.ai/privacy
- [S11] Typeahead 2.0 launch, 2026-07-06 — https://www.producthunt.com/products/typeahead
- [S12] Foretype home — https://foretype.app/
- [S13] Foretype Windows beta — https://foretype.app/windows
- [S14] Foretype privacy policy, updated 2026-10-02 — https://foretype.app/privacy
- [S15] TypeSeer home — https://typeseer.com/
- [S16] TypeSeer features and languages — https://typeseer.com/features.html
- [S17] TypeSeer changelog (1.6.14, 2026-11-16) — https://typeseer.com/changelog.html
- [S18] TypeSeer pricing — https://typeseer.com/pricing.html
- [S19] Gboard on Google Play, updated 2026-11-19 — https://play.google.com/store/apps/details?id=com.google.android.inputmethod.latin
- [S20] Google Gboard federated-learning help — https://support.google.com/gboard/answer/12373137
- [S20b] Gboard privacy: what it sends to Google — https://support.google.com/gboard/answer/9058584
- [S21] Google, “Writing Across the World’s Languages” (900+ varieties), 2019 — https://arxiv.org/pdf/1912.01218
- [S22] Microsoft SwiftKey supported languages — https://support.microsoft.com/en-us/swiftkey-keyboard/what-languages-are-currently-supported-for-microsoft-swiftkey-keyboard
- [S23] Microsoft SwiftKey privacy questions — https://support.microsoft.com/en-us/swiftkey-keyboard/microsoft-swiftkey-keyboard-privacy-questions-and-your-data
- [S24] Microsoft SwiftKey typing-data FAQ — https://support.microsoft.com/en-us/swiftkey-keyboard/microsoft-swiftkey-keyboard-sharing-your-typing-data-faq
- [S25] Microsoft SwiftKey product page — https://www.microsoft.com/en-us/swiftkey
- [S26] Repo evidence: `docs/implementation-status.md`, `tested_checklist.md`, `bench/README.md`, `implementation-plan.md` (2026-11-22; desktop slices updated 2026-12-05)
- [S27] TypeSeer features, model choices — https://typeseer.com/features.html
- [S28] Typeahead local AI and model help — https://www.typeahead.ai/features/local-ai and https://www.typeahead.ai/help/features/choosing-and-switching-ai-models
- [S29] Foretype namesake open-source repo (model table; not confirmed for the paid app) — https://github.com/DaraSingh1998/foretype
- [S30] Lightkey “Predictions in your words” — https://www.lightkey.io/ai-powered-predictions-feature
