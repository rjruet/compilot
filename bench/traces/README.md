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

## Local model trace (JSON)

One file per host/date, produced by `scripts/measure-local-model.ps1`:

```json
{
  "date": "2026-12-10",
  "host": {"os": "Windows 11", "cpu": "Intel i7-8700K", "gpu": "Intel UHD 630", "gpu_driver": "31.0.101.2140"},
  "runtime": {"version": "v1.0.0", "commit": "b1b770d", "source": "llama.cpp b12359 pre-release", "asset_sha256": "..."},
  "model": {"file": "qwen3-0.6b-q8_0-1.0.0.lekhokmodel", "bytes": 0, "sha256": "..."},
  "runs": [
    {"backend": "cpu", "gpu_active": false, "load_first_token_ms": 0, "load_total_ms": 0, "warm_first_token_ms": 0, "warm_total_ms": 0, "tokens": 0, "decode_tok_per_s": 0, "rss_before_mb": 0, "rss_loaded_mb": 0, "peak_rss_mb": 0, "rss_after_unload_mb": 0},
    {"backend": "vulkan", "gpu_active": true, "load_first_token_ms": 0, "load_total_ms": 0, "warm_first_token_ms": 0, "warm_total_ms": 0, "tokens": 0, "decode_tok_per_s": 0, "rss_before_mb": 0, "rss_loaded_mb": 0, "peak_rss_mb": 0, "rss_after_unload_mb": 0}
  ]
}
```

Rules:

- Both a CPU and a Vulkan row are required; a single-backend file is not a
  comparison.
- `gpu_active` must be `true` for the Vulkan row. A silent CPU fallback
  invalidates the trace, even if the timings look better.
- First-token timing includes prompt prefill; warm timing excludes the first
  call and the model load.
- `rss_*` fields are this process's working set in MiB; `peak_rss_mb` is the
  Windows peak working set. `rss_after_unload_mb` records what remains after
  `unload()`, so a backend that retains driver memory is visible.
- Record the host GPU, driver, runtime asset hash and model hash. Numbers
  without those fields are not evidence.
- An integrated GPU result is labelled as such; it is not a discrete-GPU claim.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/measure-local-model.ps1 `
  -ModelPack C:\path\to\qwen3-0.6b-q8_0-1.0.0.lekhokmodel
```

