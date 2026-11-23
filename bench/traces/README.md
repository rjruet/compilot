# Paint, battery and A/B traces

No real trace is checked in. These directories are for evidence captured on the
named build and device; a synthetic example must stay labelled synthetic.

## Paint / battery JSONL

One row per sample:

```json
{"keystrokeToPaintMs": 18.4, "paintMs": 2.1}
{"keystrokes": 10000, "batteryDeltaPercent": 1.4, "baselineDeltaPercent": 1.0}
```

Report:

```powershell
cargo run --release --manifest-path bench/Cargo.toml --bin paint_report -- traces/paint.jsonl 40
```

The second argument is the budget in milliseconds (40 desktop, 80 mobile).
`keystrokeToPaintMs` must come from the native shell's input timestamp to the
webview `requestAnimationFrame`; a stopwatch number is not acceptable evidence.
The report refuses an empty trace.

## Blind A/B JSONL

One row per participant/document:

```json
{"participant":"p01","document":"email-1","choice":"a","latencyAMs":18.2,"latencyBMs":22.9,"modelA":"lekhok","modelB":"baseline"}
```

`choice` is `a`, `b`, or `tie`. The harness rejects a participant who votes
twice, reports ties both ways, and prints latency percentiles. Arm names are
only revealed in the report; the capture tool must not show them to the voter.

## Current evidence

- Real desktop editor trace: `desktop-paint-2026-11-23.json`
  - Tauri dev debug build, WebView2 157, Windows 11 build 26200 x64
  - 69 keystroke→paint samples
  - p50 22.3 ms, p95 33.7 ms, p99 37.1 ms; paint p95 13.6 ms
  - 40 ms budget: **PASS**
  - This is the editor-webview path, not the external UIA/ghost overlay.
- Synthetic LID: `bench/results/langpacks.json` (100% on 60 hand-authored cases;
  not a product-quality claim).
- Tier 1 ablation: `bench/results/ablation.json` (0.0 top-1 delta; the model
  stays in shadow mode).
- Real external ghost/battery/A/B: **not captured**.

To recapture the editor trace:

```powershell
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9222"
# in desktop/: npx tauri dev
node scripts/paint-trace.mjs "type a realistic sentence here"
```

The script reloads the app page, types through CDP key events, waits for the
debounce and one animation frame, then reads `paint_metrics`.
