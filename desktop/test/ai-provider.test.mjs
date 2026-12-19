import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const coreAi = readFileSync(new URL("../../core/src/ai.rs", import.meta.url), "utf8");

test("Google AI Studio is a first-class preset with model discovery wired", () => {
  assert.match(index, /data-preset="google">Google AI Studio<\/button>/);
  assert.match(index, /<option value="google">Google AI Studio \(Gemini\)<\/option>/);
  assert.match(main, /google: \{\s*label: "Google AI Studio \(Gemini\)",\s*format: "google",\s*baseUrl: "https:\/\/generativelanguage\.googleapis\.com\/v1beta"/);
  assert.match(main, /invoke<ModelInfo\[\]>\("ai_list_models"\)/);
});

test("Gemini model list uses the models endpoint with an api-key header", () => {
  assert.match(coreAi, /if config\.format == ApiFormat::Google \{\s*return join_url\(base, "models"\);/);
  assert.match(coreAi, /call = call\.set\("x-goog-api-key", key\)/);
  assert.match(coreAi, /parse_google_models/);
  assert.match(coreAi, /supportedGenerationMethods/);
  assert.match(coreAi, /"generateContent"/);
  assert.match(coreAi, /if config\.format == ApiFormat::Google \{\s*if !key\.is_empty\(\) \{\s*call = call\.set\("x-goog-api-key", key\);/);
});

test("model picker groups free, paid and pricing-unknown Gemini models", () => {
  assert.match(main, /\["Free tier available", models\.filter\(\(model\) => model\.free === true\)\]/);
  assert.match(main, /\["Paid", models\.filter\(\(model\) => model\.free === false\)\]/);
  assert.match(main, /"Pricing unknown — check Google AI Studio"/);
  assert.match(main, /unknown > 0 \? `\$\{unknown\} pricing unknown`/);
});

test("AI connectivity retries transient failures and keeps a calm retry state", () => {
  assert.match(coreAi, /fn transient_http_status\(status: u16\) -> bool \{\s*status == 408 \|\| status == 429 \|\| \(500\.\.=599\)\.contains\(&status\)/);
  assert.match(coreAi, /fn auth_http_status\(status: u16\) -> bool \{\s*status == 401 \|\| status == 403/);
  assert.match(coreAi, /fn retryable_http_status\(status: u16, body: &str\) -> bool/);
  assert.match(coreAi, /fn quota_like_body\(body: &str\) -> bool/);
  assert.match(coreAi, /fn retry_after_secs/);
  assert.match(coreAi, /if retryable_http_status\(status, &body\) && transient_attempts < 2/);
  assert.match(main, /function formatAiError/);
  assert.match(main, /AI endpoint connection was unstable — retried automatically/);
  assert.match(main, /Quota or billing limit reached/);
  assert.match(main, /API key rejected/);
  assert.match(main, /aiStatus\.textContent = `Last failed: \$\{formatAiError\(error\)\}`/);
  assert.match(main, /failed \? "Retry" : "Test"/);
});
