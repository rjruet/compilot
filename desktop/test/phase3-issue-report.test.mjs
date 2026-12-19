import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const index = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
const toast = readFileSync(new URL("../web/issue-toast.html", import.meta.url), "utf8");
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

test("GitHub issue reporting targets compilot-release directly with a Credential Manager token", () => {
  assert.match(issueReport, /pub const GITHUB_REPO: &str = "rjruet\/compilot-release"/);
  assert.match(issueReport, /CREDENTIAL_SERVICE: &str = "app\.lekhok\.desktop\.github"/);
  assert.match(issueReport, /CREDENTIAL_ACCOUNT: &str = "github-token"/);
  assert.match(issueReport, /Authorization/);
  assert.match(issueReport, /Bearer \{token\}/);
  assert.match(issueReport, /api\.github\.com/);
  assert.match(issueReport, /X-GitHub-Api-Version/);
  assert.match(issueReport, /User-Agent/);
  assert.match(issueReport, /pub fn save_token/);
  assert.match(issueReport, /pub fn load_token/);
  assert.match(issueReport, /pub fn clear_token/);
  assert.match(issueReport, /pub fn create_github_issue/);
  assert.match(issueReport, /pub fn list_github_issues/);
  assert.match(issueReport, /pub fn test_github_connection/);
  assert.match(issueReport, /\/repos\/\{GITHUB_REPO\}\/issues/);
  assert.match(issueReport, /\/search\/issues/);
  assert.match(issueReport, /dedupe_search_query/);
  assert.match(issueReport, /Lekhok-Issue-ID:/);

  for (const command of [
    "issues_local_list",
    "issue_report_now",
    "github_token_status",
    "github_token_save",
    "github_token_test",
    "github_token_remove",
    "github_issues_list",
    "github_issue_open",
  ]) {
    assert.match(rustMain, new RegExp(`fn ${command}\\b`));
    assert.match(rustMain, new RegExp(`\\b${command},`));
  }
  for (const removed of [
    "issue_report_preview",
    "issue_report_open",
    "desktop_persisted_issues",
    "desktop_issues",
  ]) {
    assert.ok(!rustMain.includes(`fn ${removed}`), `removed command ${removed}`);
    assert.ok(!main.includes(removed), `frontend still references ${removed}`);
  }
  assert.doesNotMatch(rustMain, /issue_report_preview,|issue_report_open,/);
});

test("report payload is metadata-only and scrubs sensitive content before posting", () => {
  for (const field of [
    "pub struct ReportIssue",
    "pub struct ReportContext",
    "pub struct ReportDraft",
    "app_version",
    "os",
    "arch",
    "build",
    "flags",
    "scrub_metadata_text",
    "pub fn build_issue_report",
    "MAX_BODY_BYTES",
    "scrub_app_id",
  ]) {
    assert.ok(issueReport.includes(field), `report missing ${field}`);
  }
  for (const marker of [
    "[redacted-url]",
    "[redacted-email]",
    "[redacted-path]",
    "[redacted-token]",
    "[redacted-number]",
  ]) {
    assert.ok(issueReport.includes(marker), `missing ${marker}`);
  }
  assert.match(issueReport, /typed text, window titles, URLs, file paths, AI keys/);
  assert.match(rustMain, /MAX_PERSISTED_ISSUES: usize = 200/);
  assert.match(rustMain, /lekhok-issue-reports\.json/);
  assert.match(rustMain, /fn merged_issues/);
  assert.match(rustMain, /fn normalize_issue/);
  assert.match(rustMain, /legacy_issue_id/);
  assert.match(rustMain, /fn issue_report_now/);
  assert.match(rustMain, /save_issue_reports/);
  assert.match(rustMain, /githubNumber|github_number/);
});

test("Windows issue popup has Fix, Report and Close wired to direct posting", () => {
  for (const token of [
    'id="fix"',
    'id="report"',
    'id="close"',
    ">Fix<",
    ">Report<",
    ">Close<",
    '"issue_report_now", { issueId: current.id }',
    '"issue_toast_busy", { busy: true }',
    '"issue_toast_busy", { busy: false }',
    '"issue_toast_close"',
    '"desktop_open_settings"',
    'isUpdate || !current.id',
    'Sent #" + number',
  ]) {
    assert.ok(toast.includes(token), `issue toast missing ${token}`);
  }
  assert.doesNotMatch(toast, /A-<\/button>|â€¦/);
  assert.match(rustMain, /fn issue_toast_busy/);
  assert.match(rustMain, /ISSUE_TOAST_BUSY/);
  assert.match(rustMain, /inner_size\(430\.0, 132\.0\)/);
});

test("Issues menu is a compact GitHub issue manager and removes preview/consent flow", () => {
  assert.match(index, /id="issuesSection"/);
  for (const id of [
    "githubConnectionSection",
    "githubTokenStatus",
    "githubTokenInput",
    "githubTokenSave",
    "githubTokenTest",
    "githubTokenRemove",
    "githubConnectionMessage",
    "issuesList",
    "issuesStatus",
    "githubIssuesList",
    "githubIssuesStatus",
    "githubIssuesRefresh",
  ]) {
    assert.ok(index.includes(`id="${id}"`), `Issues panel missing #${id}`);
  }
  for (const removed of [
    "issueReportSection",
    "issueReportPreviewButton",
    "issueReportStatus",
    "issueReportPreview",
    "issueReportConsent",
    "issueReportOpen",
    "Preview metadata report",
    "Open GitHub issue",
  ]) {
    assert.ok(!index.includes(removed), `old issue-report UI still present: ${removed}`);
  }
  assert.match(main, /interface LocalIssueView/);
  assert.match(main, /"issues_local_list"/);
  assert.match(main, /"issue_report_now"/);
  assert.match(main, /"github_token_status"/);
  assert.match(main, /"github_token_save"/);
  assert.match(main, /"github_token_test"/);
  assert.match(main, /"github_token_remove"/);
  assert.match(main, /"github_issues_list"/);
  assert.match(main, /"github_issue_open"/);
  assert.match(main, /Report Now/);
  assert.match(main, /Reporting…/);
  assert.match(main, /Sent #\$\{issue\.githubNumber\}/);
  assert.match(main, /issue-meta/);
  assert.match(main, /issue-status-sent/);
  assert.match(main, /issue-state-/);
  assert.match(main, /Open on GitHub/);
  assert.match(main, /loadGitHubTokenStatus\(\)/);
  assert.match(main, /loadGitHubIssues\(/);
  assert.doesNotMatch(main, /issue_report_preview|issue_report_open|issueReportConsent/);
  assert.match(backup, /pub\(crate\) fn open_external_url/);
});

test("GitHub issues menu fetches only open issues", () => {
  const productionIssueReport = issueReport.slice(
    0,
    issueReport.indexOf("#[cfg(test)]"),
  );
  assert.match(
    productionIssueReport,
    /\/issues\?state=open&sort=updated&direction=desc&per_page=30/,
  );
  assert.doesNotMatch(productionIssueReport, /state=all/);
  assert.match(
    productionIssueReport,
    /issue\.state\.eq_ignore_ascii_case\("open"\)/,
  );
  assert.match(index, /Open issues from rjruet\/compilot-release\./);
  assert.match(index, /Open Refresh to fetch open GitHub issues\./);
  assert.doesNotMatch(
    index,
    /Open and closed issues from rjruet\/compilot-release/,
  );
  assert.match(index, /Refresh open issues/);
  assert.match(main, /No open GitHub issues found\./);
  assert.match(main, /Fetching open GitHub issues…/);
  assert.match(main, /Fetched \$\{issues\.length\} open GitHub/);
  assert.match(main, /state\.textContent = "Open"/);
});
