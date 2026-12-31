import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const desktop = path.resolve(here, "..");
const read = (...parts) => fs.readFileSync(path.join(desktop, ...parts), "utf8");

test("AI spelling fallback setting is explicit, off by default, and wired end-to-end", () => {
  const html = read("web", "index.html");
  const main = read("src", "main.ts");
  const rust = read("src-tauri", "src", "main.rs");

  assert.match(html, /id="learningAiSpelling"/);
  assert.match(html, /Use AI to correct unknown learned words/);
  assert.match(html, /local dictionary first/i);
  assert.match(html, /only unresolved words still\s+missing/i);
  assert.match(html, /cloud endpoint receives only those unresolved words/i);
  assert.match(html, /Never runs while paused, in incognito/i);
  assert.match(html, /Off by default/);

  assert.match(main, /learningAiSpelling: boolean;/);
  assert.match(main, /const learningAiSpelling = element<HTMLInputElement>\("learningAiSpelling"\)/);
  assert.match(main, /learningAiSpelling: false,/);
  assert.match(main, /learningAiSpelling\.checked = Boolean\(settings\.learningAiSpelling\)/);
  assert.match(main, /learningAiSpelling: learningAiSpelling\.checked,/);

  assert.match(rust, /learning_ai_spelling: bool,/);
  assert.match(rust, /learning_ai_spelling: false,/);
  assert.match(rust, /"learningAiSpelling": settings\.learning_ai_spelling/);
  assert.match(rust, /set_bool!\(learning_ai_spelling, "learningAiSpelling"\)/);
  // The AI toggle must not be disabled by the Write-anywhere-only control set.
  const tuning = main.slice(main.indexOf("function refreshAssistTuning"), main.indexOf("const GHOST_COLOR_LABELS"));
  assert.doesNotMatch(tuning, /learningAiSpelling/);
});

test("desktop learning pipeline is local-first, spell-only AI, insert-only and policy-gated", () => {
  const learning = read("src-tauri", "src", "learning.rs");
  const mainRust = read("src-tauri", "src", "main.rs");
  const assist = read("src-tauri", "src", "assist.rs");
  const coreEngine = read("..", "core", "src", "engine.rs");
  const corePredictor = read("..", "core", "src", "predictor.rs");

  assert.match(learning, /fn resolve_locally/);
  assert.match(learning, /lookup\.correction\(&lower\)/);
  assert.match(learning, /lookup\.is_dictionary\(raw\)/);
  assert.match(learning, /lookup\.builtin_fix\(raw\)/);
  assert.match(learning, /lookup\.dictionary_typo\(raw\)/);
  assert.match(learning, /AiAction::SpellCorrect/);
  assert.match(learning, /fn validate_ai_spelling/);
  assert.match(learning, /fn spelling_corrections_between/);
  assert.match(learning, /fn collect_dictionary_known_words/);
  assert.match(learning, /engine\.learn_corrected/);
  assert.match(learning, /text\.chars\(\)\.count\(\) > MAX_LEARN_CHARS/);
  assert.match(learning, /crate::assist::is_learnable_text\(text\)/);
  assert.match(learning, /learning_ai_spelling && !settings\.assist_incognito/);
  assert.match(learning, /SyncSender<\(u64, String\)>/);
  assert.match(learning, /try_send\(\(LEARNING_EPOCH\.load\(Ordering::SeqCst\), text\)\)/);
  assert.match(learning, /pub fn clear_pending\(\)/);
  // AI spelling sends only unresolved tokens, never the surrounding line.
  assert.match(learning, /let unknown_text = local\.unknown\.join\(" "\)/);
  assert.match(learning, /text: unknown_text\.clone\(\)/);
  assert.match(learning, /fn apply_spelling_pairs/);
  assert.match(learning, /fn learning_paused/);
  assert.doesNotMatch(learning, /text: local\.text\.clone\(\)/);

  // Editor/external learning now goes through the single non-blocking worker.
  assert.match(mainRust, /learning::start\(app\.handle\(\)\.clone\(\)\)/);
  assert.match(mainRust, /learning::submit\(text\)/);
  const observe = mainRust.slice(mainRust.indexOf("fn observe("), mainRust.indexOf("fn record_keystroke"));
  assert.doesNotMatch(observe, /\.observe\(&text\)/);
  assert.match(observe, /learning::submit\(text\)/);
  assert.match(assist, /crate::learning::submit\(candidate\.to_string\(\)\)/);

  // Strict insert-only exact-match skip lives in core and leaves old observe intact.
  assert.match(corePredictor, /pub fn observe_new_only/);
  assert.match(corePredictor, /if self\.counts\.words\.contains_key\(word\)/);
  assert.match(corePredictor, /skip_phrases\.contains\(&phrase\)/);
  assert.match(corePredictor, /!self\.counts\.phrases\.contains_key\(&phrase\)/);
  assert.match(coreEngine, /pub fn learn_corrected/);
  assert.match(coreEngine, /skip_words/);
  assert.match(coreEngine, /skip_phrases/);
  assert.match(learning, /collect_dictionary_known_phrases/);
  assert.match(learning, /allowed_unknown/);
});

test("editor learning skips AI-inserted text, captures blur commits, and keeps AI chips out", () => {
  const main = read("src", "main.ts");
  assert.match(main, /function rememberAiInserted/);
  assert.match(main, /rememberAiInserted\(fix\.replacement\)/);
  assert.match(main, /rememberAiInserted\(snippet\)/);
  const continuation = main.slice(
    main.indexOf("function acceptAiContinuation("),
    main.indexOf("function scheduleInlineCheck("),
  );
  assert.match(continuation, /rememberAiInserted\(suffix\)/);
  assert.match(main, /function editorLearningLines/);
  assert.match(main, /queueEditorLearning\(editorLearningLines\(\)\)/);
  assert.match(main, /line\.length <= 2000/);
});
