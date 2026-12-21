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

test("private LAN OpenAI-compatible endpoints allow keyless plain HTTP", () => {
  const assist = readFileSync(new URL("../src-tauri/src/assist.rs", import.meta.url), "utf8");
  const rustMain = readFileSync(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
  assert.match(coreAi, /fn base_host\(base: &str\)/);
  assert.match(coreAi, /fn is_local_or_private_base\(base: &str\)/);
  assert.match(coreAi, /pub fn endpoint_accepts_keyless\(config: &AiConfig\)/);
  assert.match(coreAi, /if is_http && !is_local_or_private_base\(base\)/);
  assert.match(coreAi, /16\.\.=31/);
  assert.match(coreAi, /b == 168/);
  assert.match(coreAi, /Plain http:\/\/ is only allowed for a loopback or private LAN server/);
  assert.match(coreAi, /private_lan_endpoints_allow_http_and_keyless_requests/);
  assert.match(coreAi, /config\.provider == AiProvider::Other/);
  assert.match(assist, /if key\.trim\(\)\.is_empty\(\) && !ai::endpoint_accepts_keyless\(&config\)/);
  assert.match(rustMain, /if key\.trim\(\)\.is_empty\(\) && !ai::endpoint_accepts_keyless\(&config\)/);
  assert.match(main, /function ipv4Octets\(host: string\)/);
  assert.match(main, /function isPrivateLanBase\(baseUrl: string\)/);
  assert.match(main, /b >= 16 && b <= 31/);
  assert.match(main, /b === 168/);
  assert.match(main, /Private network server · no key needed/);
  assert.match(index, /LAN HTTP is unencrypted/);
  assert.match(index, /private-network server/);
  assert.match(index, /Public endpoints require <code>https:\/\/<\/code>/);
});

test("Custom endpoint chip follows DeepSeek and keeps its own URL and model", () => {
  assert.match(
    index,
    /data-preset="deepseek">DeepSeek<\/button>\s*<button class="chip" type="button" data-preset="custom">Custom<\/button>/,
  );
  assert.match(
    main,
    /if \(key === "custom"\) \{\s*aiConfig = collectAiConfig\(\);\s*aiPreset\.value = "custom";\s*aiConfig\.provider = "other";[\s\S]*?if \(customEndpointDraft\.baseUrl\) \{\s*aiConfig\.baseUrl = customEndpointDraft\.baseUrl;\s*aiConfig\.model = customEndpointDraft\.model;\s*aiBaseUrl\.value = aiConfig\.baseUrl;\s*aiModel\.value = aiConfig\.model;\s*\}[\s\S]*?markPresetChips\("custom"\);[\s\S]*?return;\s*\}\s*customPresetActive = false;/,
  );
  assert.match(
    main,
    /customPresetActive && config\.provider === "other" \? "custom" : detectPreset\(config\)/,
  );
  assert.match(main, /aiBaseUrl\.value = config\.baseUrl;/);
  assert.match(main, /no key is needed/);
  assert.match(
    main,
    /if \(aiSource\.value === "lekhokmodel" && aiPreset\.value !== "custom"\)/,
  );
  assert.doesNotMatch(
    main,
    /if \(key === "custom"\)[\s\S]{0,700}aiConfig\.baseUrl = preset\.baseUrl/,
  );
});
