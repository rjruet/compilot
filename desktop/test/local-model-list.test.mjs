import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..", "..");
const desktop = path.resolve(here, "..");
const index = fs.readFileSync(path.join(desktop, "web", "index.html"), "utf8");
const main = fs.readFileSync(path.join(desktop, "src", "main.ts"), "utf8");
const localModel = fs.readFileSync(
  path.join(desktop, "src-tauri", "src", "local_model.rs"),
  "utf8",
);
const catalogText = fs.readFileSync(
  path.join(root, "core", "catalog", "local-models.json"),
  "utf8",
);
const catalog = JSON.parse(catalogText);
const gradle = fs.readFileSync(path.join(root, "android", "app", "build.gradle.kts"), "utf8");

test("local AI models share one unified list instead of separate catalog and Ollama lists", () => {
  assert.match(index, /id="localModelSection"/);
  assert.match(index, /id="localModelList"/);
  assert.match(index, /id="localPackInstall"/);
  assert.match(index, /id="gpuOffload"/);
  assert.doesNotMatch(index, /id="catalogSection"/);
  assert.doesNotMatch(index, /id="localPackSection"/);
  assert.doesNotMatch(index, /Recommended on-device model/);
  assert.doesNotMatch(index, /Free on-device model/);
  assert.doesNotMatch(index, /localGetRuntime|localCheck/);
  assert.match(main, /function renderUnifiedLocalModels/);
  assert.match(main, /invoke<CatalogResponse>\("model_catalog"\)/);
  assert.match(main, /invoke<LocalModelStatus>\("local_model_status"\)/);
  assert.match(main, /model_catalog_install/);
  assert.match(main, /model_catalog_cancel/);
  assert.match(main, /event\.phase === "packing"/);
  assert.match(main, /event\.phase === "cancelled"/);
  assert.match(main, /Download cancelled\. Nothing was installed\./);
});

test("desktop and Android consume the same canonical shared catalog source", () => {
  assert.ok(Array.isArray(catalog.models) && catalog.models.length >= 9);
  const ids = new Set(catalog.models.map((model) => model.id));
  for (const expected of [
    "qwen3-0.6b-q8_0",
    "qwen3-1.7b-q8_0",
    "qwen3-4b-q4_k_m",
    "qwen2.5-1.5b-instruct-q4_k_m",
    "qwen2.5-0.5b-instruct-q4_k_m",
    "llama-3.2-1b-instruct-q4_k_m",
    "gemma-3-1b-it-q4_k_m",
    "smollm2-360m-instruct-q8_0",
    "gemma-3-270m-it-q8_0",
  ]) {
    assert.ok(ids.has(expected), `missing shared catalog model ${expected}`);
  }
  assert.ok(catalog.promptFormats.chatml && catalog.promptFormats.llama3 && catalog.promptFormats.gemma3);
  for (const model of catalog.models) {
    assert.match(model.url, /^https:\/\//);
    assert.match(model.sha256, /^[0-9a-f]{64}$/);
    assert.ok(model.bytes > 0);
    assert.ok(model.promptFormat in catalog.promptFormats);
  }
  assert.match(localModel, /lekhok_core::local_catalog/);
  assert.match(localModel, /render_prompt/);
  assert.match(localModel, /prompt_format/);
  assert.match(gradle, /\.\.\/\.\.\/core\/catalog/);
  assert.doesNotMatch(localModel, /pub const CATALOG:/);
});

test("local download path uses resumable transport and cancellation", () => {
  const mainRust = fs.readFileSync(
    path.join(desktop, "src-tauri", "src", "main.rs"),
    "utf8",
  );
  assert.match(localModel, /lekhok_core::download/);
  assert.match(localModel, /download_to_file/);
  assert.match(localModel, /fn cancel_catalog_install/);
  assert.match(localModel, /catalog_cancel/);
  assert.match(mainRust, /fn model_catalog_cancel/);
  assert.match(mainRust, /"phase": "cancelled"/);
  assert.match(localModel, /"phase": "installing"/);
  assert.match(localModel, /expected_sha256/);
  const coreDownload = fs.readFileSync(path.join(root, "core", "src", "download.rs"), "utf8");
  assert.match(coreDownload, /timeout_read/);
  assert.match(coreDownload, /"Range"/);
  assert.match(coreDownload, /Content-Range|parse_content_range/);
  assert.doesNotMatch(coreDownload, /\.timeout\(Duration::from_secs\(60\)\)/);
});

test("Android unified Local AI list uses shared catalog and offline verified import", () => {
  const androidModelCatalog = fs.readFileSync(
    path.join(root, "android", "app", "src", "main", "java", "com", "lekhok", "keyboard", "ModelCatalog.kt"),
    "utf8",
  );
  const androidStore = fs.readFileSync(
    path.join(root, "android", "app", "src", "main", "java", "com", "lekhok", "keyboard", "ModelPackStore.kt"),
    "utf8",
  );
  const androidMain = fs.readFileSync(
    path.join(root, "android", "app", "src", "main", "java", "com", "lekhok", "keyboard", "MainActivity.kt"),
    "utf8",
  );
  const androidPrompt = fs.readFileSync(
    path.join(root, "android", "app", "src", "main", "java", "com", "lekhok", "keyboard", "PromptBuilder.kt"),
    "utf8",
  );
  assert.match(androidModelCatalog, /local-models\.json/);
  assert.match(androidModelCatalog, /promptFormat/);
  assert.match(androidPrompt, /CatalogPromptFormat/);
  assert.match(androidStore, /installCatalogGguf/);
  assert.match(androidStore, /firstOrNull \{\s*it\.bytes == bytes/);
  assert.match(androidMain, /ModelCatalog\.load\(this\)/);
  assert.match(androidMain, /modelRow\(/);
  assert.match(androidMain, /Import model file/);
  assert.match(androidMain, /ACTION_VIEW/);
});

test("selecting or installing a local pack persists it as the AI source", () => {
  const mainRust = fs.readFileSync(
    path.join(desktop, "src-tauri", "src", "main.rs"),
    "utf8",
  );
  assert.match(index, /id="assistAiSourceHint"/);
  assert.match(main, /function renderLocalAiSourceHint/);
  assert.match(main, /Active local pack: /);
  assert.match(main, /appendActivePackStatus/);
  assert.match(main, /Use for AI/);
  assert.match(main, /function renderDesktopSettings[\s\S]*?aiSource\.value =\s*settings\.assistAiSource === "local" \? "lekhokmodel" : "configured"/);
  assert.match(main, /invoke<DesktopSettings>\("desktop_set_local_ai_source"\)/);
  assert.match(main, /assistAiSource\.value = saved\.assistAiSource/);
  assert.match(main, /async function activateLocalAiSource/);
  assert.match(main, /async function markLocalPackSelected/);
  const selectBlock = main.slice(
    main.indexOf("async function selectLocalPack"),
    main.indexOf("async function removeLocalPack"),
  );
  assert.match(selectBlock, /await markLocalPackSelected\(/);
  assert.match(main, /Model installed, verified and selected as the local AI source/);
  assert.match(main, /Model verified, installed and selected as the local AI source/);
  assert.match(mainRust, /fn select_local_ai_source/);
  assert.match(mainRust, /fn desktop_set_local_ai_source/);
  assert.match(mainRust, /desktop_set_local_ai_source,/);
});

test("local runtime RAM guard uses weights and headroom instead of transient free RAM vs minRamMb", () => {
  const normalized = localModel.replace(/\r\n/g, "\n");
  const runStart = normalized.indexOf("fn run_inner_streaming");
  assert.ok(runStart > 0, "run_inner_streaming exists");
  const runBlock = normalized.slice(
    runStart,
    normalized.indexOf("\n    }\n", runStart),
  );
  assert.doesNotMatch(normalized, /available\s*<\s*u64::from\([^)]*min_ram_mb/);
  const needIndex = runBlock.indexOf("model_needs_load(");
  const guardIndex = runBlock.indexOf("ensure_available_ram(");
  const loadIndex = runBlock.indexOf("LoadedModel::load(");
  assert.ok(needIndex > 0, "load decision exists");
  assert.ok(
    guardIndex > needIndex && loadIndex > guardIndex,
    "free-RAM guard runs only in the load branch",
  );
  assert.doesNotMatch(
    runBlock.slice(0, needIndex),
    /ensure_available_ram/,
    "resident model requests skip the free-RAM guard",
  );
  assert.match(normalized, /fn model_needs_load/);
  assert.match(normalized, /const RUNTIME_RAM_HEADROOM_MIN_MB: u64 = 512/);
  assert.match(normalized, /fn runtime_required_ram_mb/);
  assert.match(normalized, /fn ensure_available_ram/);
});

test("local ghost skips busy/cancel and does not report a false runtime failure", () => {
  const assist = fs.readFileSync(
    path.join(desktop, "src-tauri", "src", "assist.rs"),
    "utf8",
  );
  assert.match(localModel, /fn qwen3_no_think_suffix/);
  assert.match(localModel, /qwen3_no_think_suffix\(model_id, format_key\)/);
  assert.match(localModel, /\/no_think/);
  assert.match(localModel, /fn strip_think_blocks/);
  assert.match(localModel, /clean_local_output_strips_think_blocks/);
  assert.match(assist, /fn classify_local_ghost_failure/);
  assert.match(assist, /ModelPackError::Busy \| ModelPackError::Cancelled => LocalGhostFailure::Silent/);
  assert.match(assist, /local ghost cancelled:/);
  assert.match(assist, /local ghost skipped:/);
  assert.match(assist, /clean_local_output\(&streamed\)/);
  assert.match(assist, /local\.insufficient_ram/);
  assert.doesNotMatch(assist, /Reinstall the runtime or switch to Cloud/);
  assert.doesNotMatch(
    assist,
    /if matches!\(result, Err\(crate::local_model::ModelPackError::Busy\)\)/,
  );
});
