//! In-app updates from the public preview release repository.
//!
//! The updater checks only the public `rjruet/compilot-release` GitHub
//! releases, never sends user text, and downloads the standalone app binary
//! over HTTPS. Before anything is installed, the file must match the release's
//! `SHA256SUMS.txt` entry byte-for-byte. A small PowerShell helper then waits
//! for this process to exit, replaces the running exe atomically enough for the
//! next launch, and restarts it with `--updated`.

use std::cmp::Ordering;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager};

use super::{report_issue, save_desktop_settings, show_notice_toast, DesktopState, QUITTING};

const RELEASES_FEED: &str = "https://github.com/rjruet/compilot-release/releases.atom";
const DOWNLOAD_PREFIX: &str = "https://github.com/rjruet/compilot-release/releases/download/";
const UPDATE_ASSET: &str = "lekhok-desktop.exe";
const SUMS_ASSET: &str = "SHA256SUMS.txt";
const SIGNING_ASSET: &str = "WINDOWS-SIGNING.txt";
const MAX_UPDATE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_TEXT_BYTES: u64 = 512 * 1024;
const UPDATE_INITIAL_DELAY: Duration = Duration::from_secs(12);
const UPDATE_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

static UPDATE_BUSY: AtomicBool = AtomicBool::new(false);
static UPDATE_MESSAGE: Mutex<String> = Mutex::new(String::new());
static NOTIFIED_VERSION: Mutex<Option<String>> = Mutex::new(None);
static AUTO_LOOP_STARTED: AtomicBool = AtomicBool::new(false);

fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Vec<String>,
}

fn parse_version(raw: &str) -> Option<Version> {
    let trimmed = raw.trim();
    let trimmed = trimmed.strip_prefix('v').unwrap_or(trimmed);
    let (core, pre) = match trimmed.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (trimmed, None),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    let pre = match pre {
        None => Vec::new(),
        Some(text) => {
            if text.is_empty() {
                return None;
            }
            let mut identifiers = Vec::new();
            for identifier in text.split('.') {
                if identifier.is_empty()
                    || !identifier
                        .chars()
                        .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
                {
                    return None;
                }
                identifiers.push(identifier.to_string());
            }
            identifiers
        }
    };
    Some(Version {
        major,
        minor,
        patch,
        pre,
    })
}

fn compare_versions(left: &Version, right: &Version) -> Ordering {
    let core = (left.major, left.minor, left.patch).cmp(&(right.major, right.minor, right.patch));
    if core != Ordering::Equal {
        return core;
    }
    match (left.pre.is_empty(), right.pre.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            for (a, b) in left.pre.iter().zip(right.pre.iter()) {
                if a == b {
                    continue;
                }
                return match (a.parse::<u64>(), b.parse::<u64>()) {
                    (Ok(a_num), Ok(b_num)) => a_num.cmp(&b_num),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => a.cmp(b),
                };
            }
            left.pre.len().cmp(&right.pre.len())
        }
    }
}

fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(latest), Some(current)) => compare_versions(&latest, &current) == Ordering::Greater,
        _ => false,
    }
}

fn valid_tag(tag: &str) -> bool {
    !tag.is_empty()
        && tag.len() <= 64
        && !tag.contains("..")
        && tag
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'))
}

/// Extract the release tag from each Atom entry's alternate link without
/// pulling in an XML parser. Only tags from the trusted release repository
/// prefix are kept; malformed tags are skipped.
fn atom_tags(feed: &str) -> Result<Vec<String>, String> {
    if !feed.contains("<feed") {
        return Err("The update service returned an unexpected response.".to_string());
    }
    let mut tags = Vec::new();
    let mut rest = feed;
    while let Some(start) = rest.find("<entry") {
        let after = &rest[start + "<entry".len()..];
        let Some(end) = after.find("</entry>") else {
            break;
        };
        let entry = &after[..end];
        let marker = "https://github.com/rjruet/compilot-release/releases/tag/";
        if let Some(position) = entry.find(marker) {
            let tail = &entry[position + marker.len()..];
            let length = tail
                .find(|ch: char| ch == '"' || ch == '<' || ch.is_whitespace())
                .unwrap_or(tail.len());
            let tag = tail[..length].trim();
            if valid_tag(tag) && tag.starts_with('v') {
                tags.push(tag.to_string());
            }
        }
        rest = &after[end + "</entry>".len()..];
    }
    Ok(tags)
}

#[derive(Debug, Clone)]
struct ReleaseInfo {
    version: String,
    exe_url: String,
    sums_url: String,
    signing_url: String,
}

fn select_release_from_tags(tags: &[String], current: &str) -> Result<Option<ReleaseInfo>, String> {
    let current_parsed = parse_version(current)
        .ok_or_else(|| "The current app version is not valid.".to_string())?;
    let mut best: Option<(Version, ReleaseInfo)> = None;
    for tag in tags {
        if !valid_tag(tag) || !tag.starts_with('v') {
            continue;
        }
        let version_text = tag.trim_start_matches('v');
        let Some(version) = parse_version(version_text) else {
            continue;
        };
        // Never move a stable install onto a preview build.
        if !version.pre.is_empty() && current_parsed.pre.is_empty() {
            continue;
        }
        if compare_versions(&version, &current_parsed) != Ordering::Greater {
            continue;
        }
        let base = format!("{DOWNLOAD_PREFIX}{tag}");
        let info = ReleaseInfo {
            version: version_text.to_string(),
            exe_url: format!("{base}/{UPDATE_ASSET}"),
            sums_url: format!("{base}/{SUMS_ASSET}"),
            signing_url: format!("{base}/{SIGNING_ASSET}"),
        };
        if best.as_ref().is_none_or(|(best_version, _)| {
            compare_versions(&version, best_version) == Ordering::Greater
        }) {
            best = Some((version, info));
        }
    }
    Ok(best.map(|(_, info)| info))
}

fn checksum_for(sums: &str, filename: &str) -> Option<String> {
    for line in sums.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(name) = parts.next() else {
            continue;
        };
        let name = name.trim_start_matches('*');
        if name != filename {
            continue;
        }
        if hash.len() != 64 || !hash.chars().all(|ch| ch.is_ascii_hexdigit()) {
            return None;
        }
        return Some(hash.to_ascii_lowercase());
    }
    None
}

fn friendly_http(error: &ureq::Error) -> String {
    match error {
        ureq::Error::Status(code, _) => format!("Release service returned HTTP {code}."),
        ureq::Error::Transport(error) => format!("Network error: {error}"),
    }
}

fn fetch_text(
    url: &str,
    accept: &str,
    max_bytes: u64,
    timeout: Duration,
) -> Result<String, String> {
    let response = lekhok_core::ai::http_agent()
        .get(url)
        .timeout(timeout)
        .set("User-Agent", &format!("Lekhok/{}", current_version()))
        .set("Accept", accept)
        .call()
        .map_err(|error| friendly_http(&error))?;
    if let Some(length) = response
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok())
    {
        if length > max_bytes {
            return Err("The update response is too large.".to_string());
        }
    }
    let mut text = String::new();
    response
        .into_reader()
        .take(max_bytes.saturating_add(1))
        .read_to_string(&mut text)
        .map_err(|error| format!("Could not read the update response: {error}"))?;
    if text.len() as u64 > max_bytes {
        return Err("The update response is too large.".to_string());
    }
    Ok(text)
}

fn fetch_latest_release() -> Result<Option<ReleaseInfo>, String> {
    let body = fetch_text(
        RELEASES_FEED,
        "application/atom+xml",
        MAX_TEXT_BYTES,
        Duration::from_secs(20),
    )?;
    let tags = atom_tags(&body)?;
    select_release_from_tags(&tags, current_version())
}

fn update_dir(version: &str) -> Result<std::path::PathBuf, String> {
    let safe: String = version
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if safe.is_empty() {
        return Err("The update version is not valid.".to_string());
    }
    Ok(std::env::temp_dir().join("lekhok-updates").join(safe))
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file =
        File::open(path).map_err(|error| format!("Could not read the update file: {error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("Could not verify the update file: {error}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

fn download_to_file(
    url: &str,
    destination: &Path,
    max_bytes: u64,
    on_progress: &mut dyn FnMut(u64, u64),
) -> Result<(u64, String), String> {
    let part = destination.with_extension("part");
    let user_agent = format!("Lekhok/{}", current_version());
    let mut options =
        lekhok_core::download::DownloadOptions::new(url, destination, &part, max_bytes);
    options.user_agent = &user_agent;
    options.max_attempts = 4;
    options.read_timeout = Duration::from_secs(45);
    let outcome = lekhok_core::download::download_to_file(&options, on_progress)
        .map_err(|error| error.to_string())?;
    let digest = sha256_file(destination)?;
    Ok((outcome.bytes, digest))
}

fn ps_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn write_update_script(
    script: &Path,
    target: &Path,
    source: &Path,
    pid: u32,
) -> Result<(), String> {
    let target = target
        .to_str()
        .ok_or_else(|| "The app path is not valid UTF-8.".to_string())?;
    let source = source
        .to_str()
        .ok_or_else(|| "The update path is not valid UTF-8.".to_string())?;
    let content = format!(
        "\u{feff}$ErrorActionPreference = 'SilentlyContinue'\n\
$pidToWait = {pid}\n\
$target = {}\n\
$source = {}\n\
try {{ Wait-Process -Id $pidToWait -Timeout 20 -ErrorAction SilentlyContinue }} catch {{ }}\n\
Start-Sleep -Milliseconds 350\n\
$copied = $false\n\
for ($i = 0; $i -lt 60; $i++) {{\n\
  try {{\n\
    Copy-Item -LiteralPath $source -Destination $target -Force -ErrorAction Stop\n\
    $copied = $true\n\
    break\n\
  }} catch {{ Start-Sleep -Milliseconds 250 }}\n\
}}\n\
if ($copied) {{\n\
  Start-Process -FilePath $target -ArgumentList '--updated' | Out-Null\n\
  Remove-Item -LiteralPath $source -Force -ErrorAction SilentlyContinue\n\
}}\n\
Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue\n",
        ps_quote(target),
        ps_quote(source),
    );
    fs::write(script, content)
        .map_err(|error| format!("Could not write the update helper: {error}"))
}

#[cfg(windows)]
fn spawn_update_helper(script: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
        ])
        .arg(script)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not start the update helper: {error}"))
}

#[cfg(not(windows))]
fn spawn_update_helper(_script: &Path) -> Result<(), String> {
    Err("Installing an update is supported on Windows only.".to_string())
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct UpdateEvent {
    state: String,
    message: String,
    version: Option<String>,
    percent: Option<u8>,
}

fn emit_status(
    app: &AppHandle,
    state: &str,
    message: impl Into<String>,
    version: Option<&str>,
    percent: Option<u8>,
) {
    let message = message.into();
    if let Ok(mut slot) = UPDATE_MESSAGE.lock() {
        *slot = message.clone();
    }
    let _ = app.emit(
        "lekhok-update-status",
        UpdateEvent {
            state: state.to_string(),
            message,
            version: version.map(str::to_string),
            percent,
        },
    );
}

fn notify_update_available(app: &AppHandle, release: &ReleaseInfo) {
    if let Ok(mut slot) = NOTIFIED_VERSION.lock() {
        if slot.as_deref() == Some(release.version.as_str()) {
            return;
        }
        *slot = Some(release.version.clone());
    }
    show_notice_toast(
        app,
        "update.available",
        "info",
        &format!(
            "Lekhok {} is available. Open Settings → Updates to install it, or turn on automatic updates.",
            release.version
        ),
        "updates",
    );
}

fn auto_update_enabled(app: &AppHandle) -> bool {
    app.try_state::<DesktopState>()
        .and_then(|state| {
            state
                .settings
                .lock()
                .ok()
                .map(|settings| settings.auto_update)
        })
        .unwrap_or(false)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UpdateError {
    stage: &'static str,
    detail: String,
}

impl UpdateError {
    fn new(stage: &'static str, detail: impl Into<String>) -> Self {
        Self {
            stage,
            detail: detail.into(),
        }
    }

    fn user_message(&self) -> String {
        format!("Update failed during {}: {}", self.stage, self.detail)
    }

    fn issue_message(&self, automatic: bool) -> String {
        if automatic {
            format!(
                "Automatic update failed during {}. Open Settings → Updates to try again.",
                self.stage
            )
        } else {
            format!(
                "The update failed during {}. Open Settings → Updates and try Update now again.",
                self.stage
            )
        }
    }

    /// Network/check/download/verify problems are expected and stay in status
    /// and diagnostics only. Checksum, helper and permission failures indicate
    /// a release/install defect worth reporting with sanitized stage details.
    fn is_reportable(&self) -> bool {
        matches!(self.stage, "checksum" | "permission" | "helper")
    }
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.detail)
    }
}

fn run_update_inner(app: &AppHandle, manual: bool) -> Result<(), UpdateError> {
    emit_status(app, "checking", "Checking for updates…", None, None);
    let Some(release) = fetch_latest_release().map_err(|error| UpdateError::new("check", error))?
    else {
        emit_status(
            app,
            "up-to-date",
            &format!("Lekhok {} is up to date.", current_version()),
            Some(current_version()),
            None,
        );
        return Ok(());
    };
    emit_status(
        app,
        "available",
        &format!("Lekhok {} is available.", release.version),
        Some(&release.version),
        None,
    );
    let install = if manual {
        true
    } else if cfg!(debug_assertions) {
        false
    } else {
        auto_update_enabled(app)
    };
    if !install {
        notify_update_available(app, &release);
        return Ok(());
    }
    let sums = fetch_text(
        &release.sums_url,
        "text/plain",
        MAX_TEXT_BYTES,
        Duration::from_secs(30),
    )
    .map_err(|error| UpdateError::new("verify", error))?;
    let expected = checksum_for(&sums, UPDATE_ASSET).ok_or_else(|| {
        UpdateError::new(
            "checksum",
            "The release checksum file does not list lekhok-desktop.exe.",
        )
    })?;
    let signing = fetch_text(
        &release.signing_url,
        "text/plain",
        MAX_TEXT_BYTES,
        Duration::from_secs(15),
    )
    .ok()
    .map(|text| text.trim().to_string())
    .filter(|text| !text.is_empty())
    .unwrap_or_else(|| "signing note unavailable".to_string());
    let dir =
        update_dir(&release.version).map_err(|error| UpdateError::new("permission", error))?;
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
    fs::create_dir_all(&dir).map_err(|error| {
        UpdateError::new(
            "permission",
            format!("Could not create the update folder: {error}"),
        )
    })?;
    let exe_path = dir.join(UPDATE_ASSET);
    emit_status(
        app,
        "downloading",
        &format!("Downloading Lekhok {}…", release.version),
        Some(&release.version),
        Some(0),
    );
    let mut last_percent = 255u8;
    let mut progress = |done: u64, total: u64| {
        let percent = if total > 0 {
            ((done.min(total).saturating_mul(100) / total).min(100)) as u8
        } else {
            0
        };
        if percent != last_percent {
            last_percent = percent;
            emit_status(
                app,
                "downloading",
                &format!("Downloading Lekhok {}…", release.version),
                Some(&release.version),
                Some(percent),
            );
        }
    };
    let (bytes, actual) =
        match download_to_file(&release.exe_url, &exe_path, MAX_UPDATE_BYTES, &mut progress) {
            Ok(result) => result,
            Err(error) => {
                let _ = fs::remove_dir_all(&dir);
                return Err(UpdateError::new("download", error));
            }
        };
    if bytes < 1024 {
        let _ = fs::remove_dir_all(&dir);
        return Err(UpdateError::new(
            "verify",
            "The downloaded update file is unexpectedly small.",
        ));
    }
    emit_status(
        app,
        "verifying",
        "Verifying the update SHA-256…",
        Some(&release.version),
        Some(100),
    );
    if !actual.eq_ignore_ascii_case(&expected) {
        let _ = fs::remove_dir_all(&dir);
        return Err(UpdateError::new(
            "checksum",
            "The downloaded update failed SHA-256 verification. Nothing was installed.",
        ));
    }
    let current_exe = std::env::current_exe().map_err(|error| {
        UpdateError::new(
            "permission",
            format!("Could not locate the running app file: {error}"),
        )
    })?;
    let script = dir.join("apply-update.ps1");
    if let Err(error) = write_update_script(&script, &current_exe, &exe_path, std::process::id()) {
        let _ = fs::remove_dir_all(&dir);
        return Err(UpdateError::new("helper", error));
    }
    if let Err(error) = spawn_update_helper(&script) {
        let _ = fs::remove_dir_all(&dir);
        return Err(UpdateError::new("helper", error));
    }
    emit_status(
        app,
        "ready",
        &format!(
            "Update {} verified ({}). Restarting to install…",
            release.version, signing
        ),
        Some(&release.version),
        Some(100),
    );
    let exit_app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(600));
        QUITTING.store(true, AtomicOrdering::SeqCst);
        exit_app.exit(0);
    });
    Ok(())
}

fn spawn_update_task(app: AppHandle, manual: bool) -> Result<(), String> {
    if manual && cfg!(debug_assertions) {
        return Err("Updates are disabled in development builds.".to_string());
    }
    if UPDATE_BUSY
        .compare_exchange(false, true, AtomicOrdering::SeqCst, AtomicOrdering::SeqCst)
        .is_err()
    {
        return Err(if manual {
            "An update is already in progress.".to_string()
        } else {
            String::new()
        });
    }
    let app_for_thread = app.clone();
    std::thread::spawn(move || {
        let result = run_update_inner(&app_for_thread, manual);
        UPDATE_BUSY.store(false, AtomicOrdering::SeqCst);
        if let Err(error) = result {
            if manual {
                let message = error.user_message();
                emit_status(&app_for_thread, "error", &message, None, None);
                if error.is_reportable() {
                    report_issue(
                        &app_for_thread,
                        "update.failed",
                        "warning",
                        &error.issue_message(false),
                        "updates",
                        "",
                    );
                }
            } else {
                let auto = auto_update_enabled(&app_for_thread);
                let message = if auto {
                    format!("Automatic {}", error.user_message().to_lowercase())
                } else {
                    format!(
                        "Update check failed during {}: {}",
                        error.stage, error.detail
                    )
                };
                emit_status(&app_for_thread, "error", &message, None, None);
                if auto && error.is_reportable() {
                    report_issue(
                        &app_for_thread,
                        "update.failed",
                        "warning",
                        &error.issue_message(true),
                        "updates",
                        "",
                    );
                }
            }
        }
    });
    Ok(())
}

/// Start the background update notifier. It checks the public release feed
/// shortly after launch and every six hours. When auto-update is on it installs
/// a verified update; otherwise it shows one non-activating notice per version
/// and leaves the choice to the writer.
pub(crate) fn start_auto_update_loop(app: AppHandle) {
    if AUTO_LOOP_STARTED.swap(true, AtomicOrdering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(UPDATE_INITIAL_DELAY);
        loop {
            let _ = spawn_update_task(app.clone(), false);
            std::thread::sleep(UPDATE_INTERVAL);
        }
    });
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct UpdateState {
    current_version: String,
    auto_update: bool,
    busy: bool,
    message: String,
    dev_build: bool,
}

fn state_payload(app: &AppHandle) -> serde_json::Value {
    let payload = UpdateState {
        current_version: current_version().to_string(),
        auto_update: auto_update_enabled(app),
        busy: UPDATE_BUSY.load(AtomicOrdering::SeqCst),
        message: UPDATE_MESSAGE
            .lock()
            .ok()
            .map(|slot| slot.clone())
            .unwrap_or_default(),
        dev_build: cfg!(debug_assertions),
    };
    serde_json::to_value(payload).unwrap_or(serde_json::Value::Null)
}

#[tauri::command]
pub fn desktop_update_state(app: AppHandle) -> serde_json::Value {
    state_payload(&app)
}

#[tauri::command]
pub fn desktop_update_now(app: AppHandle) -> Result<String, String> {
    spawn_update_task(app, true)?;
    Ok("Checking for updates…".to_string())
}

#[tauri::command]
pub fn desktop_update_auto(app: AppHandle, enabled: bool) -> Result<serde_json::Value, String> {
    let snapshot = {
        let desktop = app
            .try_state::<DesktopState>()
            .ok_or_else(|| "Desktop settings are unavailable.".to_string())?;
        let mut settings = desktop
            .settings
            .lock()
            .map_err(|_| "Desktop settings are busy.".to_string())?;
        settings.auto_update = enabled;
        settings.clone()
    };
    save_desktop_settings(&app, &snapshot)?;
    if enabled && !cfg!(debug_assertions) {
        // If a check is already running, retry shortly so turning auto-update
        // on still installs the release it just found.
        let app_for_check = app.clone();
        std::thread::spawn(move || {
            if spawn_update_task(app_for_check.clone(), false).is_err() {
                std::thread::sleep(Duration::from_secs(2));
                let _ = spawn_update_task(app_for_check, false);
            }
        });
    }
    Ok(state_payload(&app))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_ordering_handles_preview_and_stable_tags() {
        assert!(is_newer_version("0.1.13-preview", "0.1.12-preview"));
        assert!(!is_newer_version("0.1.12-preview", "0.1.12-preview"));
        assert!(is_newer_version("v0.1.13-preview", "0.1.12-preview"));
        assert!(is_newer_version("0.2.0", "0.1.12-preview"));
        assert!(!is_newer_version("0.1.12-preview", "0.1.12"));
        assert!(is_newer_version("0.1.13-preview.2", "0.1.13-preview.1"));
        assert!(!is_newer_version("0.1.13-preview.1", "0.1.13-preview.2"));
        assert!(!is_newer_version("not-a-version", "0.1.12-preview"));
    }

    #[test]
    fn checksum_parser_requires_exact_file_and_hex() {
        let sums = "\
c09ef83426e2b2ee4b814b31110a1c448d15957bccc88fb3d1ab7e8614e700d3  Lekhok_1_android-debug.apk
3ddb486025bd607b24c081d4a231c585c9ad87905d7064900482ab5ee7a286ad  lekhok-desktop.exe
";
        assert_eq!(
            checksum_for(sums, "lekhok-desktop.exe").as_deref(),
            Some("3ddb486025bd607b24c081d4a231c585c9ad87905d7064900482ab5ee7a286ad")
        );
        assert_eq!(checksum_for(sums, "missing.exe"), None);
        assert_eq!(
            checksum_for("abcd  lekhok-desktop.exe", "lekhok-desktop.exe"),
            None
        );
        assert_eq!(
            checksum_for(
                "3DDB486025BD607B24C081D4A231C585C9AD87905D7064900482AB5EE7A286AD *lekhok-desktop.exe",
                "lekhok-desktop.exe"
            )
            .as_deref(),
            Some("3ddb486025bd607b24c081d4a231c585c9ad87905d7064900482ab5ee7a286ad")
        );
    }

    fn atom_entry(tag: &str) -> String {
        format!(
            "<entry><id>tag:github.com,2008:Repository/1/{tag}</id>\
<link rel=\"alternate\" type=\"text/html\" \
href=\"https://github.com/rjruet/compilot-release/releases/tag/{tag}\"/>\
<title>Lekhok {tag}</title></entry>"
        )
    }

    #[test]
    fn atom_feed_tags_are_extracted_from_the_trusted_release_url() {
        let feed = format!(
            "<feed>{}{}{}</feed>",
            atom_entry("v0.1.12-preview"),
            atom_entry("v0.1.11-preview"),
            "<entry><link href=\"https://evil.example/releases/tag/v9.9.9\"/></entry>",
        );
        assert_eq!(
            atom_tags(&feed).unwrap(),
            vec!["v0.1.12-preview".to_string(), "v0.1.11-preview".to_string()]
        );
        assert!(atom_tags("<html>no feed</html>").is_err());
    }

    #[test]
    fn release_selection_picks_highest_newer_preview_and_skips_stable_to_preview() {
        let tags = vec![
            "v0.1.11-preview".to_string(),
            "v0.1.13-preview".to_string(),
            "v0.1.12-preview".to_string(),
        ];
        let selected = select_release_from_tags(&tags, "0.1.12-preview")
            .unwrap()
            .expect("a newer release");
        assert_eq!(selected.version, "0.1.13-preview");
        assert_eq!(
            selected.exe_url,
            format!("{DOWNLOAD_PREFIX}v0.1.13-preview/{UPDATE_ASSET}")
        );
        assert!(selected.exe_url.starts_with(DOWNLOAD_PREFIX));
        assert!(selected.sums_url.starts_with(DOWNLOAD_PREFIX));
        assert_eq!(
            selected.signing_url,
            format!("{DOWNLOAD_PREFIX}v0.1.13-preview/{SIGNING_ASSET}")
        );

        // A stable install is not offered a preview build.
        assert!(
            select_release_from_tags(&["v0.1.13-preview".to_string()], "0.1.12")
                .unwrap()
                .is_none()
        );
        // And an equal version is up to date.
        assert!(
            select_release_from_tags(&["v0.1.12-preview".to_string()], "0.1.12-preview")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn update_helper_quotes_single_quotes_in_paths() {
        assert_eq!(ps_quote("C:\\A B\\x.exe"), "'C:\\A B\\x.exe'");
        assert_eq!(ps_quote("C:\\O'Brien\\x.exe"), "'C:\\O''Brien\\x.exe'");
    }

    #[test]
    fn update_errors_report_stage_not_generic_network_blame() {
        let error = UpdateError::new(
            "download",
            "The download timed out because the connection stalled.",
        );
        assert_eq!(error.stage, "download");
        assert!(error.user_message().contains("failed during download"));
        let issue = error.issue_message(false);
        assert!(issue.contains("during download"));
        assert!(!issue.contains("Check Network"));
        let automatic = error.issue_message(true);
        assert!(automatic.starts_with("Automatic update failed during download."));
        assert!(!error.is_reportable());
    }

    #[test]
    fn only_unexpected_update_stages_are_reportable() {
        for stage in ["check", "download", "verify"] {
            assert!(
                !UpdateError::new(stage, "expected").is_reportable(),
                "expected network/check stage {stage} must not be reportable"
            );
        }
        for stage in ["checksum", "permission", "helper"] {
            assert!(
                UpdateError::new(stage, "unexpected").is_reportable(),
                "install/release stage {stage} should remain reportable"
            );
        }
    }

    #[test]
    fn auto_update_defaults_off_and_state_payload_has_version() {
        let settings = super::super::DesktopSettings::default();
        assert!(!settings.auto_update);
        assert_eq!(current_version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    #[ignore = "hits the public GitHub release feed"]
    fn live_release_feed_is_parseable() {
        let result = fetch_latest_release();
        assert!(result.is_ok(), "live release feed failed: {result:?}");
        if let Ok(Some(release)) = result {
            assert!(valid_tag(&release.version) || valid_tag(&format!("v{}", release.version)));
            assert!(!release.exe_url.is_empty());
            assert!(release.exe_url.starts_with(DOWNLOAD_PREFIX));
            assert!(release.sums_url.starts_with(DOWNLOAD_PREFIX));
            assert!(release.signing_url.starts_with(DOWNLOAD_PREFIX));
        }
    }

    #[test]
    #[ignore = "downloads the public preview release asset"]
    fn live_release_asset_matches_checksum() {
        let feed = fetch_text(
            RELEASES_FEED,
            "application/atom+xml",
            MAX_TEXT_BYTES,
            Duration::from_secs(20),
        )
        .expect("release feed");
        let tags = atom_tags(&feed).expect("atom tags");
        let tag = tags.first().expect("at least one release");
        let base = format!("{DOWNLOAD_PREFIX}{tag}");
        let sums = fetch_text(
            &format!("{base}/{SUMS_ASSET}"),
            "text/plain",
            MAX_TEXT_BYTES,
            Duration::from_secs(30),
        )
        .expect("checksum list");
        let expected = checksum_for(&sums, UPDATE_ASSET).expect("checksum entry");
        let dir = update_dir("live-test").expect("temp dir");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        let path = dir.join(UPDATE_ASSET);
        let (bytes, actual) = download_to_file(
            &format!("{base}/{UPDATE_ASSET}"),
            &path,
            MAX_UPDATE_BYTES,
            &mut |_, _| {},
        )
        .expect("download");
        let _ = fs::remove_dir_all(&dir);
        assert!(bytes > 1024 * 1024, "unexpectedly small download: {bytes}");
        assert_eq!(actual, expected);
    }
}
