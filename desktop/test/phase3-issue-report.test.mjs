import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const issueReport = readFileSync(
  new URL("../src-tauri/src/issue_report.rs", import.meta.url),
  "utf8",
);
const rustMain = readFileSync(
  new URL("../src-tauri/src/main.rs", import.meta.url),
  "utf8",
);
const backup = readFileSync(
  new URL("../src-tauri/src/backup.rs", import.meta.url),
  "utf8",
);

test("issue reporting is opt-in, previewed and never automatic telemetry", () => {
  assert.match(
    issueReport,
    /PUBLIC_ISSUE_URL: &str = "https:\/\/github\.com\/rjruet\/compilot\/issues\/new"/,
  );
  assert.match(issueReport, /No network request is made by this module/);
  assert.doesNotMatch(issueReport, /http_agent|ureq::/);
  assert.match(rustMain, /fn issue_report_preview/);
  assert.match(rustMain, /fn issue_report_open/);
  assert.match(rustMain, /confirmed: bool/);
  assert.match(rustMain, /preview\.fingerprint != fingerprint/);
  assert.match(rustMain, /backup::open_external_url\(&url\)/);
  assert.match(rustMain, /issue_report_preview,\s*issue_report_open,/);
  assert.match(backup, /pub\(crate\) fn open_external_url/);
  assert.match(backup, /starts_with\("https:\/\/"\)/);
});

test("report is metadata-only and scrubs sensitive content before preview", () => {
  for (const field of [
    "app_version",
    "os",
    "arch",
    "build",
    "flags",
    "issues",
  ]) {
    assert.ok(issueReport.includes(field), `report missing ${field}`);
  }
  assert.match(
    issueReport,
    /no typed text, window titles, URLs, file paths, AI keys/,
  );
  assert.match(issueReport, /scrub_metadata_text/);
  assert.match(issueReport, /\[redacted-url\]/);
  assert.match(issueReport, /\[redacted-email\]/);
  assert.match(issueReport, /\[redacted-path\]/);
  assert.match(issueReport, /\[redacted-token\]/);
  assert.match(issueReport, /\[redacted-number\]/);
  assert.match(issueReport, /MAX_REPORT_ISSUES: usize = 5/);
  assert.match(issueReport, /MAX_URL_BYTES/);
  assert.match(issueReport, /pub fn report_url/);
  assert.match(issueReport, /pub fn build_report/);
  assert.match(issueReport, /let fingerprint = sha256_hex/);
  assert.match(rustMain, /fn collect_report_issues/);
  assert.match(rustMain, /read_persisted_issues\(app\)/);
});

test("Settings Issues panel has explicit preview, consent and open controls", () => {
  assert.match(index, /id="issueReportSection"/);
  for (const id of [
    "issueReportPreviewButton",
    "issueReportStatus",
    "issueReportPreview",
    "issueReportConsent",
    "issueReportOpen",
  ]) {
    assert.ok(index.includes(`id="${id}"`), `missing #${id}`);
  }
  assert.match(index, /Nothing is sent automatically/);
  assert.match(index, /never includes typed text, window titles, URLs/);
  assert.match(index, /I reviewed this metadata-only report/);
  assert.match(index, /id="issueReportOpen"[^>]*disabled/);
  assert.match(main, /interface IssueReportPreviewView/);
  assert.match(main, /issue_report_preview/);
  assert.match(main, /issue_report_open/);
  assert.match(main, /issueReportConsent\.checked/);
  assert.match(main, /issueReportPreviewButton\.addEventListener\("click"/);
  assert.match(main, /issueReportOpen\.addEventListener\("click"/);
  assert.match(main, /Nothing was submitted by Lekhok/);
  assert.match(main, /currentIssueReport/);
});
