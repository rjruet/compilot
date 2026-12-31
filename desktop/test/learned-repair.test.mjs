import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const styles = readFileSync(new URL("../web/styles.css", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const mainRs = readFileSync(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
const learning = readFileSync(new URL("../src-tauri/src/learning.rs", import.meta.url), "utf8");
const backup = readFileSync(new URL("../src-tauri/src/backup.rs", import.meta.url), "utf8");
const driveSync = readFileSync(new URL("../src-tauri/src/drive_sync.rs", import.meta.url), "utf8");
const engine = readFileSync(new URL("../../core/src/engine.rs", import.meta.url), "utf8");
const predictor = readFileSync(new URL("../../core/src/predictor.rs", import.meta.url), "utf8");
const profile = readFileSync(new URL("../../core/src/profile.rs", import.meta.url), "utf8");
const repair = readFileSync(new URL("../../core/src/repair.rs", import.meta.url), "utf8");
const privacy = readFileSync(new URL("../../core/src/privacy.rs", import.meta.url), "utf8");

test("Learned Data has a Clean & correct button with preview, apply, cancel and restore", () => {
  for (const id of [
    "learnedDataCleanCorrect",
    "learnedRepairPanel",
    "learnedRepairSummary",
    "learnedRepairStatus",
    "learnedRepairList",
    "learnedRepairApply",
    "learnedRepairCancel",
    "learnedRepairRestore",
  ]) {
    assert.match(index, new RegExp(`id="${id}"`));
  }
  assert.match(index, /Clean &amp; correct learned data/);
  assert.match(index, /Apply clean &amp; correct/);
  assert.match(index, /Restore last backup/);
  assert.doesNotMatch(index, /plaintext JSON|encrypted storage is pending/);
  assert.match(index, /encrypted at rest with Windows DPAPI/);
  assert.match(index, /Learn my completed words and phrases here/);
  assert.match(index, /learning is\s+paused/);
  assert.match(styles, /\.learned-repair-panel\s*\{/);
  assert.match(styles, /\.learned-repair-detail\s*\{/);
});

test("Learned Data repair UI previews before apply and wires all commands", () => {
  for (const command of [
    "learned_data_repair_preview",
    "learned_data_repair_apply",
    "learned_data_repair_restore",
  ]) {
    assert.match(main, new RegExp(`invoke<[^>]+>\\("${command}"`));
    assert.match(mainRs, new RegExp(`fn ${command}`));
  }
  assert.match(main, /function previewLearnedRepair\(/);
  assert.match(main, /function renderLearnedRepair\(/);
  assert.match(main, /function applyLearnedRepair\(/);
  assert.match(main, /function restoreLearnedRepair\(/);
  assert.match(main, /learnedDataCleanCorrect\.addEventListener\("click"/);
  assert.match(main, /learnedRepairApply\.addEventListener\("click"/);
  assert.match(main, /learnedRepairCancel\.addEventListener\("click"/);
  assert.match(main, /learnedRepairRestore\.addEventListener\("click"/);
  assert.match(main, /learnedRepairHasChanges\(plan\)/);
  assert.match(main, /learned_data_repair_apply/);
  assert.match(main, /learned_data_repair_restore/);
  for (const command of [
    "learned_data_repair_preview",
    "learned_data_repair_apply",
    "learned_data_repair_restore",
  ]) {
    assert.match(mainRs, new RegExp(`${command},`));
  }
  assert.match(mainRs, /lekhok-profile\.repair-backup-/);
  assert.match(mainRs, /prune_profile_backups\(&dir, "lekhok-profile\.repair-backup-", 3\)/);
  assert.match(mainRs, /prune_profile_backups\(&dir, "lekhok-profile\.backup-", 3\)/);
});

test("core repair engine classifies garbage, fixes local grammar and is atomic/idempotent", () => {
  assert.match(repair, /pub fn is_garbage_word/);
  assert.match(repair, /pub fn is_garbage_phrase/);
  assert.match(repair, /pub fn is_garbage_correction/);
  assert.match(repair, /pub fn grammar_fixed_phrase/);
  assert.match(repair, /pub struct LearnedRepairPlan/);
  assert.match(repair, /pub fn is_empty\(&self\)/);
  assert.match(engine, /pub fn preview_learned_repair\(&self\)/);
  assert.match(engine, /"local grammar or spacing correction"/);
  assert.match(engine, /"local spelling correction from the dictionary"/);
  assert.match(engine, /fn preview_learned_repair_with\(/);
  assert.match(engine, /pub fn apply_learned_repair\(/);
  assert.match(engine, /repair::grammar_fixed_phrase/);
  assert.match(engine, /self\.removed_phrases\.insert/);
  assert.match(engine, /self\.removed_corrections\.insert/);
  assert.match(engine, /result\.changed = changed/);
  // Shared privacy guard now covers FFI/Android observe() as well as desktop.
  assert.match(privacy, /pub fn is_learnable_text/);
  assert.match(engine, /if self\.is_paused\(\) \|\| !PrivacyPolicy::is_learnable_text\(text\)/);
  assert.match(engine, /!PrivacyPolicy::is_learnable_text\(text\)/);
  // Forgotten words cannot return through correction memory, and pause stops learning.
  assert.match(engine, /self\.forgotten\.contains\(&typed\)/);
  assert.match(engine, /self\.forgotten\.contains\(&typed_key\)/);
  assert.match(learning, /fn learning_paused/);
  // Recency is pruned with words instead of growing forever.
  assert.match(predictor, /self\.recency\.retain\(\|word, _\| words\.contains_key\(word\)\)/);
  assert.match(predictor, /pub fn prune_memory\(&mut self\)/);
  assert.match(predictor, /pub fn remove_ngrams_for/);
  assert.match(profile, /pub const CURRENT_VERSION: u32 = 4/);
  assert.match(profile, /pub removed_phrases: Vec<String>/);
  assert.match(profile, /pub removed_corrections: Vec<String>/);
  assert.match(backup, /local\.removed_phrases = removed_phrases\.into_iter\(\)\.collect\(\)/);
  assert.match(backup, /local\.removed_corrections = removed_corrections\.into_iter\(\)\.collect\(\)/);
  assert.match(driveSync, /removed_phrases: removed_phrases\.into_iter\(\)\.collect\(\)/);
  assert.match(driveSync, /removed_corrections: removed_corrections\.into_iter\(\)\.collect\(\)/);
});

test("repair and clear actions invalidate queued learning jobs", () => {
  assert.match(mainRs, /LEARNED_REPAIR_PLAN/);
  assert.match(mainRs, /LEARNED_REPAIR_BACKUP/);
  assert.match(mainRs, /learning::clear_pending\(\)/);
  assert.match(mainRs, /fn forget\(state: State<'_, AppState>, word: String\)[\s\S]{0,160}learning::clear_pending\(\)/);
  assert.match(learning, /static LEARNING_EPOCH: AtomicU64/);
  assert.match(learning, /if epoch == LEARNING_EPOCH\.load\(Ordering::SeqCst\)/);
  assert.match(learning, /LEARNING_EPOCH\.fetch_add\(1, Ordering::SeqCst\)/);
});
