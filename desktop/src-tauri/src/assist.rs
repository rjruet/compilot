//! OS-wide ghost suggestions, opt-in only.
//!
//! While **Write anywhere** is enabled, a background thread reads the focused
//! editable field through Windows UI Automation at a gentle two-ticks-per-second
//! pace. It keeps only the current line, in memory, long enough to build a
//! suggestion. Nothing is stored, logged or learned from another application.
//!
//! Password fields and Lekhok's own windows are skipped. A keyboard hook is
//! installed only while a suggestion is on screen, and only to catch the
//! writer's accept, next-word and dismiss keys (Tab, →, Esc by default; each
//! is rebindable in Settings); it never records keystrokes.
//!
//! Layer A suggests instantly. If the user opted in and configured a model,
//! the same line is sent to that model for a grammar correction plus a short
//! continuation. A local `.lekhokmodel` pack or an Ollama model keeps that on
//! the machine; the settings sheet says plainly when a remote endpoint will
//! receive text.

use std::collections::BTreeMap;
use std::sync::atomic::{
    AtomicBool, AtomicIsize, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering,
};
use std::sync::mpsc::{self, SyncSender};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use lekhok_caret_icon::{
    Appearance, CaretIcon, CaretIconConfig, Dpi, IconEvent, IconPlacement, Point, Rect as IconRect,
    Rgb, VisibilityEligibility,
};
use lekhok_core::ai::{self, AiAction, AiActionRequest, AiConfig, AiProvider, OpenCodeLane};
use lekhok_core::{FieldKind, Language, PredictRequest, PrivacyPolicy};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::{dictionary, read_ai_key, save_ai_config, unix_now, AppState, DesktopState};

const TICK: Duration = Duration::from_millis(40);
/// One stable tick (about 80 ms) before anything is offered. The old 2 × 200 ms
/// pacing put the earliest ghost at roughly 0.4 s, which read as lag. The loop
/// is read-only and backs off as soon as no editable field is focused.
const STABLE_TICKS: u32 = 1;
const MIN_CHARS: usize = 4;
pub(crate) const MAX_LINE_CHARS: usize = 600;
/// Earlier text kept for statistical context. The whole preceding field text
/// is passed in, up to this bound, so earlier paragraphs can shape the next
/// word or sentence; the cap only guards memory on very long documents.
pub(crate) const MAX_CONTEXT_CHARS: usize = 8000;
/// Explicitly move the UIA reading window back by this many characters. A
/// whole-line read alone can be shorter than the useful focus context; this
/// covers the entire document up to `MAX_CONTEXT_CHARS`.
const FOCUS_CONTEXT_CHARS: i32 = 8000;
/// Let local prediction paint immediately, then give the writer a short pause
/// before asking a model. The interval only limits distinct requests; a
/// cancelled stream is discarded by generation, so it does not need a long
/// cooldown. These values keep the common pause under ~0.25 s before the model
/// call, while `pause` still protects a slow or metered endpoint.
const AI_IDLE: Duration = Duration::from_millis(120);
const AI_MIN_INTERVAL: Duration = Duration::from_millis(150);
/// Automatic local generation is heavier than the cloud path. The background
/// ghost/proofread pass waits for a real pause before waking the model, and
/// needs a longer pause before starting a cold model load. Explicit actions
/// (Suggest now, caret menu, meaning lookup, translation) bypass these gates.
const LOCAL_AI_IDLE_INSTANT: Duration = Duration::from_millis(250);
const LOCAL_AI_IDLE_BALANCED: Duration = Duration::from_millis(400);
const LOCAL_AI_IDLE_PAUSE: Duration = Duration::from_millis(900);
const LOCAL_AI_COLD_IDLE: Duration = Duration::from_millis(1_600);
const EXPLICIT_LOCAL_AI_WAIT: Duration = Duration::from_secs(20);
/// Local Tier 0 ghost paint waits for a quiet line so keystrokes do not flash
/// a stale suggestion hide/show cycle. Stale offers are still hidden at once
/// and can never be accepted.
const LOCAL_GHOST_PAINT_INSTANT: Duration = Duration::from_millis(40);
const LOCAL_GHOST_PAINT_BALANCED: Duration = Duration::from_millis(140);
const LOCAL_GHOST_PAINT_PAUSE: Duration = Duration::from_millis(300);
/// A confirmed read-only UIA classification must stay stable for this long
/// before the caret icon is hidden; transient Electron wrapper focus changes
/// must not toggle visibility.
const READ_ONLY_CONFIRM: Duration = Duration::from_millis(300);
/// A short pause at a completed word boundary commits a learning chunk, so
/// short phrases are learned without waiting for a full sentence.
const LEARN_IDLE: Duration = Duration::from_millis(700);
/// A dedicated proofreading pass is slower than continuation and should not
/// fire while the writer is mid-word. It is separate from the continuation
/// delay and only runs when the explicit opt-in is enabled.
const PROOFREAD_IDLE: Duration = Duration::from_millis(350);
const PROOFREAD_MIN_INTERVAL: Duration = Duration::from_millis(600);
/// Ceiling for a single-line correction/continuation answer. The actual budget
/// is sized to the input text (`proofread_token_budget`).
const PROOFREAD_MAX_TOKENS: u32 = 512;
const PROOFREAD_TIMEOUT_SECS: u64 = 5;
const AI_MIN_CHARS: usize = 6;
const ASSIST_WIDTH: f64 = 450.0;
const ASSIST_HEIGHT: f64 = 72.0;
/// Themed caret action popup: header, action picker, preview, and footer.
const CARET_MENU_WIDTH: f64 = 368.0;
/// The native AI entry icon sits a little above the caret so it does not sit on
/// the writing baseline or cover the ghost.
const CARET_ICON_LIFT_PX: u32 = 16;
const CARET_ICON_DIAMETER_PX: u32 = 28;
const CARET_ICON_GAP_PX: u32 = 18;
const CARET_MENU_HEIGHT: f64 = 436.0;
/// The caret action popup transforms the whole focused field when there is no
/// selection. Keep that memory-only snapshot bounded to the shared AI input
/// budget; a longer field opens the panel with an explanation and asks for a
/// shorter selection instead of silently truncating or replacing too much.
pub(crate) const MENU_FIELD_MAX_CHARS: usize = 8_000;
/// Preview/Apply result bound for whole-field actions. The core already caps a
/// response at 20,000 characters; keep the same ceiling in the panel.
const MENU_RESULT_MAX_CHARS: usize = 20_000;
/// Bounded prompt for the New action. Prompt text is memory-only and is never
/// persisted or logged; the panel textarea uses the same limit.
pub(crate) const MENU_PROMPT_MAX_CHARS: usize = 2_000;
/// Fixed reply instruction. The incoming message is passed as Text; the model
/// only drafts a reply body and never rewrites the message itself.
const MENU_REPLY_INSTRUCTION: &str = "Write only a reply to the message in Text. Match the sender's language and tone. Be clear and helpful, and do not invent facts. Return only the reply body, with no subject line, quotes, label, markdown or explanation.";
/// Fixed new-draft instruction. Text carries the writer's explicit drafting
/// request from the New prompt field, not text to rewrite.
const MENU_NEW_INSTRUCTION: &str = "Draft new text that satisfies the request in Text. Text is the user's drafting request, not text to rewrite. Follow the request exactly and return only the requested text, with no quotes, label, markdown or explanation.";
/// How long the chord watcher waits for the opening keys to be released before
/// arming the popup-close chord. This prevents Ctrl+Shift+Space auto-repeat
/// from opening and immediately closing the popup.
const MENU_CHORD_RELEASE_WAIT: Duration = Duration::from_millis(2_000);
/// How long the caret icon/menu stays pinned to its last valid surface while
/// UIA reports a transient miss (focus handoff, our own panel, a repaint).
const SURFACE_GRACE: Duration = Duration::from_millis(900);
/// Backoff after a surface is known not to expose an editable UIA pattern, so
/// unsupported apps are not polled at 60 ms forever.
const SURFACE_BACKOFF: Duration = Duration::from_millis(260);
/// Transient UIA misses while the same non-sensitive app stays in front must
/// not hide a stable ghost or cancel its in-flight model request.
const GHOST_SURFACE_GRACE: Duration = Duration::from_millis(700);

/// How much continuation a ghost may draw, chosen in Settings. `short` stays
/// at phrase length, `medium` is the previous 480-character ceiling, and
/// `long` allows a full following sentence.
const GHOST_SHORT: usize = 80;
const GHOST_MEDIUM: usize = 480;
const GHOST_LONG: usize = 900;
/// A ghost is one correction-aware continuation. 512 tokens is only a safety
/// ceiling; `ghost_token_budget` sizes each request to the echoed corrected
/// line plus the writer's chosen continuation length.
const GHOST_MAX_TOKENS: u32 = 512;

/// Local-model token budget for one correction-aware ghost answer: enough to
/// restate the corrected line plus the chosen continuation length, never a
/// paragraph. Cloud endpoints keep the full `GHOST_MAX_TOKENS` ceiling because
/// reasoning models can spend a small budget before returning visible text
/// (live 2026-12-31: 63 tokens gave an empty TokenLimit answer).
fn ghost_token_budget(base: &str, length: &str) -> u32 {
    let continuation = match length {
        "short" => 16,
        "long" => 120,
        _ => 40,
    };
    let echo = ((base.chars().count() + 2) / 3) as u32 + 16;
    (echo + continuation).clamp(32, GHOST_MAX_TOKENS)
}

/// Local-model budget for a proofread/assist answer: the echoed corrected
/// line plus a small margin. Cloud endpoints keep `PROOFREAD_MAX_TOKENS` for
/// the same reasoning-budget reason as the ghost.
fn proofread_token_budget(text: &str) -> u32 {
    let echo = ((text.chars().count() + 2) / 3) as u32 + 32;
    echo.clamp(96, PROOFREAD_MAX_TOKENS)
}
/// Ghost context is the current line plus the last sentence or two. Sending the
/// whole 8k field adds prompt latency without improving a one-sentence
/// continuation.
const GHOST_CONTEXT_CHARS: usize = 300;
/// A ghost that misses this deadline is not useful; fail closed to local.
const GHOST_TIMEOUT_SECS: u64 = 5;
/// OpenCode Go ghost model. It is used only for the inline ghost; explicit AI
/// actions keep the writer's configured model. Haiku sometimes spent the whole
/// ghost budget on hidden reasoning and returned no content, so the ghost uses
/// a fast model that reliably emits content first.
const GHOST_GO_MODEL: &str = "gpt-6-luna";

static AI_GHOST_BLOCKS: OnceLock<Mutex<BTreeMap<String, Instant>>> = OnceLock::new();

fn ai_ghost_blocks() -> &'static Mutex<BTreeMap<String, Instant>> {
    AI_GHOST_BLOCKS.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn ai_ghost_block_key(config: &AiConfig) -> String {
    format!(
        "{}|{}|{:?}|{:?}",
        config.active_base_url(),
        config.active_model(),
        config.provider,
        config.opencode_lane
    )
}

fn ai_ghost_blocked(config: &AiConfig) -> bool {
    let Ok(mut blocks) = ai_ghost_blocks().lock() else {
        return false;
    };
    let now = Instant::now();
    blocks.retain(|_, until| *until > now);
    blocks
        .get(&ai_ghost_block_key(config))
        .is_some_and(|until| *until > now)
}

fn block_ai_ghost(config: &AiConfig, duration: Duration) {
    if let Ok(mut blocks) = ai_ghost_blocks().lock() {
        blocks.insert(ai_ghost_block_key(config), Instant::now() + duration);
    }
}

fn block_ai_ghost_all(configs: &[AiConfig], duration: Duration) {
    if let Ok(mut blocks) = ai_ghost_blocks().lock() {
        let until = Instant::now() + duration;
        for config in configs {
            blocks.insert(ai_ghost_block_key(config), until);
        }
    }
}

fn clear_ai_ghost_block(config: &AiConfig) {
    if let Ok(mut blocks) = ai_ghost_blocks().lock() {
        blocks.remove(&ai_ghost_block_key(config));
    }
}

pub(crate) fn clear_ai_ghost_blocks() {
    if let Ok(mut blocks) = ai_ghost_blocks().lock() {
        blocks.clear();
    }
}

/// Ordered model candidates for the inline ghost. OpenCode Go tries the
/// writer's configured fast lane model first and keeps `gpt-6-luna` as the
/// fallback; other providers have a single configured model.
fn ghost_model_chain(config: &AiConfig) -> Vec<String> {
    if config.provider == AiProvider::OpenCode && config.opencode_lane == OpenCodeLane::Go {
        let mut models = Vec::new();
        let configured = config.opencode_go_model.trim();
        if !configured.is_empty() {
            models.push(configured.to_string());
        }
        if !models
            .iter()
            .any(|model| model.eq_ignore_ascii_case(GHOST_GO_MODEL))
        {
            models.push(GHOST_GO_MODEL.to_string());
        }
        models
    } else {
        let model = config.active_model().trim();
        if model.is_empty() {
            Vec::new()
        } else {
            vec![model.to_string()]
        }
    }
}

fn ai_ghost_failure_duration(error: &ai::AiError) -> Option<Duration> {
    if error.is_auth() {
        return Some(Duration::from_secs(24 * 60 * 60));
    }
    if error.is_quota() {
        return Some(Duration::from_secs(30 * 60));
    }
    match error {
        // A reasoning model spending a short ghost budget is model-specific:
        // cool that candidate down briefly and try the next model instead of
        // silently disabling the AI ghost for half an hour.
        ai::AiError::EmptyResponse {
            reason: ai::EmptyReason::TokenLimit,
            ..
        } => Some(Duration::from_secs(60)),
        ai::AiError::EmptyResponse {
            reason: ai::EmptyReason::Empty,
            ..
        } => Some(Duration::from_secs(60)),
        ai::AiError::EmptyResponse {
            reason: ai::EmptyReason::Refusal,
            ..
        } => Some(Duration::from_secs(10 * 60)),
        ai::AiError::Request(_) => Some(Duration::from_secs(5 * 60)),
        ai::AiError::Disabled
        | ai::AiError::MissingKey
        | ai::AiError::MissingModel
        | ai::AiError::InvalidConfig(_)
        | ai::AiError::BudgetExceeded => Some(Duration::from_secs(60 * 60)),
        _ => None,
    }
}

fn should_stop_ai_fallback(error: &ai::AiError) -> bool {
    error.is_auth()
        || error.is_quota()
        || matches!(
            error,
            ai::AiError::EmptyResponse {
                reason: ai::EmptyReason::TokenLimit | ai::EmptyReason::Refusal,
                ..
            } | ai::AiError::Request(_)
                | ai::AiError::Disabled
                | ai::AiError::MissingKey
                | ai::AiError::MissingModel
                | ai::AiError::InvalidConfig(_)
                | ai::AiError::BudgetExceeded
                | ai::AiError::SensitiveContent
                | ai::AiError::EmptyInput
                | ai::AiError::InputTooLong
                | ai::AiError::Cancelled
        )
}

/// The model the inline ghost uses on the OpenCode Go lane. Exposed for the
/// release build-info check; explicit AI actions keep the configured model.
pub fn ghost_model() -> &'static str {
    GHOST_GO_MODEL
}

/// One keyboard binding for the ghost. The low-level hook runs on the OS hook
/// thread, so bindings are encoded into atomics instead of taking a mutex that
/// could stall the writer's keyboard. Modifier flags make chords expressible
/// without stealing the plain key from the host application.
#[derive(Clone, Copy, PartialEq, Eq)]
struct KeyBinding {
    vk: u32,
    ctrl: bool,
    alt: bool,
    shift: bool,
}

impl KeyBinding {
    const NONE: Self = Self {
        vk: 0,
        ctrl: false,
        alt: false,
        shift: false,
    };

    fn parse(name: &str) -> Self {
        let mut binding = Self::NONE;
        for part in name.trim().to_ascii_lowercase().split('+') {
            match part.trim() {
                "" | "none" => {}
                "ctrl" | "control" => binding.ctrl = true,
                "alt" => binding.alt = true,
                "shift" => binding.shift = true,
                "tab" => binding.vk = 0x09,
                "enter" | "return" => binding.vk = 0x0D,
                "esc" | "escape" => binding.vk = 0x1B,
                "right" | "arrowright" => binding.vk = 0x27,
                "left" | "arrowleft" => binding.vk = 0x25,
                "up" | "arrowup" => binding.vk = 0x26,
                "down" | "arrowdown" => binding.vk = 0x28,
                "home" => binding.vk = 0x24,
                "end" => binding.vk = 0x23,
                "pageup" => binding.vk = 0x21,
                "pagedown" => binding.vk = 0x22,
                "insert" => binding.vk = 0x2D,
                "delete" | "del" => binding.vk = 0x2E,
                "backspace" => binding.vk = 0x08,
                "space" => binding.vk = 0x20,
                "backtick" | "backquote" | "`" => binding.vk = 0xC0,
                "win" | "super" | "meta" => {}
                _ => {
                    // Letters, digits and F1-F12 are accepted so the global
                    // "Suggest now" chord can also be ignored by the hook.
                    let bytes = part.as_bytes();
                    if bytes.len() == 1 && bytes[0].is_ascii_lowercase() {
                        binding.vk = 0x41 + u32::from(bytes[0] - b'a');
                    } else if bytes.len() == 1 && bytes[0].is_ascii_digit() {
                        binding.vk = 0x30 + u32::from(bytes[0] - b'0');
                    } else if let Some(number) = part.strip_prefix('f') {
                        if let Ok(number) = number.parse::<u32>() {
                            if (1..=12).contains(&number) {
                                binding.vk = 0x70 + number - 1;
                            }
                        }
                    }
                }
            }
        }
        binding
    }

    fn encode(self) -> u32 {
        self.vk
            | (u32::from(self.ctrl) << 8)
            | (u32::from(self.alt) << 9)
            | (u32::from(self.shift) << 10)
    }

    fn decode(value: u32) -> Self {
        Self {
            vk: value & 0xFF,
            ctrl: value & (1 << 8) != 0,
            alt: value & (1 << 9) != 0,
            shift: value & (1 << 10) != 0,
        }
    }

    fn matches(self, vk: u32, ctrl: bool, alt: bool, shift: bool) -> bool {
        self.vk != 0 && self.vk == vk && self.ctrl == ctrl && self.alt == alt && self.shift == shift
    }

    fn label(self) -> String {
        if self.vk == 0 {
            return "None".to_string();
        }
        let mut parts: Vec<&str> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(match self.vk {
            0x09 => "Tab",
            0x0D => "Enter",
            0x1B => "Esc",
            0x27 => "→",
            0x25 => "←",
            0x20 => "Space",
            0xC0 => "`",
            _ => "?",
        });
        parts.join("+")
    }
}

/// Key bindings are cached in atomics because the low-level keyboard hook runs
/// on the OS hook thread: taking a mutex there can stall every application's
/// keyboard while the settings lock is held.
static ACCEPT_KEY: AtomicU32 = AtomicU32::new(0x09); // Tab
static WORD_KEY: AtomicU32 = AtomicU32::new(0x27); // Right
static DISMISS_KEY: AtomicU32 = AtomicU32::new(0x1B); // Esc
/// Cycles through the other suggestions the engine returned for the same
/// caret. `Alt+→` is swallowed only while a ghost is visible.
static CYCLE_KEY: AtomicU32 = AtomicU32::new(0x27 | (1 << 9));
/// The global "Suggest now" chord. The hook ignores it instead of treating
/// its letter as a normal key that hides the offer the chord just asked for.
static FORCE_KEY: AtomicU32 = AtomicU32::new(0x47 | (1 << 8) | (1 << 9));
/// Registered global shortcut chords, encoded atomically so the hook never
/// takes a lock. Matching keys pass straight through without hiding an offer;
/// this keeps global shortcuts responsive while a ghost is visible.
static GLOBAL_KEYS: [AtomicU32; 16] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];

/// Publish the effective global shortcut chords for lock-free hook pass-through.
pub fn bind_global_keys(keys: &[String]) {
    for (index, slot) in GLOBAL_KEYS.iter().enumerate() {
        let encoded = keys
            .get(index)
            .filter(|value| value.as_str() != "none")
            .map(|value| KeyBinding::parse(value).encode())
            .unwrap_or(0);
        slot.store(encoded, Ordering::SeqCst);
    }
}

fn is_registered_global_key(vk: u32, ctrl: bool, alt: bool, shift: bool) -> bool {
    GLOBAL_KEYS.iter().any(|slot| {
        let encoded = slot.load(Ordering::SeqCst);
        encoded != 0 && KeyBinding::decode(encoded).matches(vk, ctrl, alt, shift)
    })
}

/// The choices Settings may store. Keeping them here means validation and the
/// hook cannot drift apart.
pub const ACCEPT_KEY_CHOICES: &[&str] = &["tab", "enter", "shift+tab", "ctrl+enter", "backtick"];
pub const WORD_KEY_CHOICES: &[&str] = &["right", "ctrl+right", "backtick", "none"];
pub const DISMISS_KEY_CHOICES: &[&str] = &["esc", "shift+esc", "backtick", "none"];
pub const CYCLE_KEY_CHOICES: &[&str] = &["alt+right", "ctrl+right", "backtick", "none"];

/// Collision detection is by physical chord: `right` and `ctrl+right` are
/// different bindings, but two actions on the same chord are not allowed.
pub fn binding_id(value: &str) -> u32 {
    KeyBinding::parse(value).encode()
}

/// Validate one Settings choice and return the canonical string.
pub fn normalize_key_choice(value: &str, choices: &[&str], fallback: &str) -> String {
    let value = value.trim().to_ascii_lowercase();
    if choices.contains(&value.as_str()) {
        value
    } else {
        fallback.to_string()
    }
}

/// Publish the writer's key choices to the hook thread. Called at startup and
/// after every settings save; a zero code disables that action.
pub fn bind_keys(accept: &str, word: &str, dismiss: &str, cycle: &str, force: &str) {
    ACCEPT_KEY.store(KeyBinding::parse(accept).encode(), Ordering::SeqCst);
    WORD_KEY.store(KeyBinding::parse(word).encode(), Ordering::SeqCst);
    DISMISS_KEY.store(KeyBinding::parse(dismiss).encode(), Ordering::SeqCst);
    CYCLE_KEY.store(KeyBinding::parse(cycle).encode(), Ordering::SeqCst);
    FORCE_KEY.store(KeyBinding::parse(force).encode(), Ordering::SeqCst);
}

fn ghost_char_limit(length: &str) -> usize {
    match length {
        "short" => GHOST_SHORT,
        "long" => GHOST_LONG,
        _ => GHOST_MEDIUM,
    }
}

fn ai_delay(name: &str) -> Duration {
    match name {
        "instant" => Duration::from_millis(80),
        "pause" => Duration::from_millis(900),
        _ => AI_IDLE,
    }
}

fn ai_min_interval(name: &str) -> Duration {
    match name {
        "instant" => Duration::from_millis(200),
        "pause" => Duration::from_millis(1_600),
        _ => AI_MIN_INTERVAL,
    }
}

fn local_ai_delay(name: &str) -> Duration {
    match name {
        "instant" => LOCAL_AI_IDLE_INSTANT,
        "pause" => LOCAL_AI_IDLE_PAUSE,
        _ => LOCAL_AI_IDLE_BALANCED,
    }
}

/// Local Tier 0 offers paint immediately without waiting for an AI quiet
/// window. This legacy helper remains for AI pacing tests/config labels.
fn ghost_paint_idle(name: &str) -> Duration {
    match name {
        "instant" => LOCAL_GHOST_PAINT_INSTANT,
        "pause" => LOCAL_GHOST_PAINT_PAUSE,
        _ => LOCAL_GHOST_PAINT_BALANCED,
    }
}

/// Automatic local requests wait for the configured pause; a cold model load
/// requires a longer pause so a short typing gap cannot wake a 4B model and
/// block explicit actions or slow keystrokes.
fn should_start_auto_local_ai(idle: Duration, delay: &str, loaded: bool) -> bool {
    idle >= local_ai_delay(delay) && (loaded || idle >= LOCAL_AI_COLD_IDLE)
}

/// Timestamp-based hysteresis for a confirmed read-only UIA classification.
fn read_only_should_hide(
    since: &mut Option<Instant>,
    now: Instant,
    confirmed: bool,
    hold: Duration,
) -> bool {
    if !confirmed {
        *since = None;
        return false;
    }
    let started = since.get_or_insert(now);
    now.saturating_duration_since(*started) >= hold
}

fn line_without_linebreaks(value: &str) -> &str {
    value.trim_end_matches(['\r', '\n'])
}

/// Exact offer identity with line breaks normalized but trailing spaces kept:
/// spaces are meaningful to the predictor and a trailing-space line must not
/// be treated as a new or missing snapshot on every poll.
fn offer_matches_line(offer: &Offer, line: &str, suffix: &str) -> bool {
    line_without_linebreaks(&offer.base) == line && line_without_linebreaks(&offer.suffix) == suffix
}

fn same_offer_line(left: &str, right: &str) -> bool {
    line_without_linebreaks(left) == line_without_linebreaks(right)
}

fn offer_same_identity(left: &Offer, right: &Offer) -> bool {
    left.base == right.base
        && left.replacement == right.replacement
        && left.suffix == right.suffix
        && left.allow_replace == right.allow_replace
        && left.app_id == right.app_id
        && left.target == right.target
        && left.origin == right.origin
}

fn shown_matches(left: &Shown, right: &Shown) -> bool {
    left.index == right.index
        && left.caret.left == right.caret.left
        && left.caret.top == right.caret.top
        && left.caret.right == right.caret.right
        && left.caret.bottom == right.caret.bottom
        && left.font_px.to_bits() == right.font_px.to_bits()
        && left.font_style == right.font_style
        && left.dark == right.dark
        && left.offers.len() == right.offers.len()
        && left
            .offers
            .iter()
            .zip(right.offers.iter())
            .all(|(a, b)| offer_same_identity(a, b))
        && left.chips.len() == right.chips.len()
        && left.chips.iter().zip(right.chips.iter()).all(|(a, b)| {
            a.offer_index == b.offer_index && a.label == b.label && a.source == b.source
        })
}

/// Automatic AI ghost/proofread is strictly a fallback: only after the local
/// learned/dictionary pipeline has been evaluated for the quiet line and left
/// no visible offer.
fn should_request_auto_ai(local_quiet: bool, has_local_offer: bool) -> bool {
    local_quiet && !has_local_offer
}

fn completion_char(ch: char) -> bool {
    ch.is_alphabetic() || ('\u{0980}'..='\u{09FF}').contains(&ch)
}

/// Trailing word prefix for deterministic local dictionary completion.
fn trailing_completion_prefix(line: &str) -> Option<(usize, &str)> {
    let last = line.chars().last()?;
    if !completion_char(last) {
        return None;
    }
    let start = line
        .char_indices()
        .rev()
        .take_while(|(_, ch)| completion_char(*ch))
        .last()
        .map(|(index, _)| index)?;
    let prefix = &line[start..];
    let chars = prefix.chars().count();
    if !(2..=32).contains(&chars) {
        return None;
    }
    let has_latin = prefix.chars().any(|ch| ch.is_ascii_alphabetic());
    let has_bengali = prefix
        .chars()
        .any(|ch| ('\u{0980}'..='\u{09FF}').contains(&ch));
    if has_latin == has_bengali {
        return None;
    }
    Some((start, prefix))
}

fn match_completion_case(prefix: &str, candidate: &str) -> String {
    let mut chars = candidate.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    if prefix.chars().next().is_some_and(char::is_uppercase) {
        let mut out = first.to_uppercase().collect::<String>();
        out.push_str(&chars.as_str().to_lowercase());
        out
    } else {
        candidate.to_string()
    }
}

fn dictionary_completion_offers(
    app: &AppHandle,
    line: &str,
    suffix: &str,
    exact: bool,
    app_id: &str,
    target: isize,
    field_kind: FieldKind,
) -> Vec<Offer> {
    if !exact || !suffix.trim().is_empty() {
        return Vec::new();
    }
    let privacy = PrivacyPolicy::default();
    if privacy
        .check(field_kind, Some(app_id), line, true)
        .is_some()
        || prose_has_sensitive_data(line)
    {
        return Vec::new();
    }
    let Some((start, prefix)) = trailing_completion_prefix(line) else {
        return Vec::new();
    };
    let Some(dictionary) = app.try_state::<dictionary::DictionaryState>() else {
        return Vec::new();
    };
    if dictionary.is_valid_word(prefix) {
        return Vec::new();
    }
    let (candidates, origin) = {
        let local = dictionary.complete_local(prefix, 3);
        if local.is_empty() {
            (
                dictionary.complete_shared(prefix, 3),
                OfferOrigin::DictionaryShared,
            )
        } else {
            (local, OfferOrigin::DictionaryLocal)
        }
    };
    let mut offers = Vec::new();
    for candidate in candidates {
        let replacement_word = match_completion_case(prefix, &candidate);
        if replacement_word.is_empty() || replacement_word.eq_ignore_ascii_case(prefix) {
            continue;
        }
        let mut replacement = line[..start].to_string();
        replacement.push_str(&replacement_word);
        if offers
            .iter()
            .any(|offer: &Offer| offer.replacement == replacement)
        {
            continue;
        }
        offers.push(Offer {
            base: line.to_string(),
            replacement,
            suffix: String::new(),
            allow_replace: exact,
            app_id: app_id.to_string(),
            target,
            origin,
        });
        if offers.len() >= 3 {
            break;
        }
    }
    if !offers.is_empty() {
        trace(format!(
            "dictionary completion offers={} source={}",
            offers.len(),
            source_label(offers[0].origin)
        ));
    }
    offers
}

/// A snapshot of the settings the ghost and its keyboard hook need. Read once
/// per loop tick; no field is used outside this module's policy checks.
#[derive(Clone)]
struct AssistPrefs {
    ai_on: bool,
    incognito: bool,
    learning_on: bool,
    ai_source: String,
    length: String,
    delay: String,
    opacity: f64,
    bold: bool,
    ghost_color: String,
    accept_key: String,
    /// Opt-in: automatic AI grammar/typo proofread runs even while local
    /// corrections are visible. Local fixes stay primary; AI only adds
    /// non-overlapping alternates. Off by default.
    parallel_proofread: bool,
}

fn prefs(app: &AppHandle) -> AssistPrefs {
    app.try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop.settings.lock().ok().map(|settings| AssistPrefs {
                ai_on: settings.assist_ai,
                incognito: settings.assist_incognito,
                learning_on: settings.assist_learning,
                ai_source: settings.assist_ai_source.clone(),
                length: settings.assist_length.clone(),
                delay: settings.assist_delay.clone(),
                opacity: settings.assist_opacity,
                bold: settings.assist_bold,
                ghost_color: settings.assist_ghost_color.clone(),
                accept_key: settings.accept_key.clone(),
                parallel_proofread: settings.assist_parallel_proofread,
            })
        })
        .unwrap_or(AssistPrefs {
            ai_on: false,
            incognito: false,
            learning_on: false,
            ai_source: "remote".into(),
            length: "medium".into(),
            delay: "balanced".into(),
            opacity: 1.0,
            bold: false,
            ghost_color: "auto".into(),
            accept_key: "tab".into(),
            parallel_proofread: false,
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OfferOrigin {
    Local,
    LocalFix,
    DictionaryLocal,
    DictionaryShared,
    Ai,
    AiFix,
    Phonetic,
    Review,
}

fn source_label(origin: OfferOrigin) -> &'static str {
    match origin {
        OfferOrigin::Local => "local",
        OfferOrigin::LocalFix => "local-fix",
        OfferOrigin::DictionaryLocal => "local-dictionary",
        OfferOrigin::DictionaryShared => "shared-dictionary",
        OfferOrigin::Ai => "ai",
        OfferOrigin::AiFix => "ai-fix",
        OfferOrigin::Phonetic => "phonetic",
        OfferOrigin::Review => "review",
    }
}

#[derive(Clone)]
struct Offer {
    base: String,
    replacement: String,
    /// Text after the caret when the offer was built. Accepting must leave it
    /// untouched, so a changed suffix makes the offer stale.
    suffix: String,
    /// True when the value can replace an earlier span. Value-only fields are
    /// append-only.
    allow_replace: bool,
    /// The surface the offer was built for. Accepting re-checks this so a
    /// preview cannot land in another application with identical text.
    app_id: String,
    target: isize,
    /// Where the offer came from. Only explicit accepts of local offers may
    /// feed the personal profile; model text is never learned as typing.
    origin: OfferOrigin,
}

impl Offer {
    fn with_identity(mut self, app_id: &str, target: isize) -> Self {
        self.app_id = app_id.to_string();
        self.target = target;
        self
    }
}

#[derive(Clone)]
struct Shown {
    /// Ranked offers for the same caret. Index 0 is the engine's best
    /// suggestion; the cycle key walks the list without rebuilding it.
    offers: Vec<Offer>,
    index: usize,
    /// Kept so cycling can resize and reposition the overlay for a longer or
    /// shorter alternative.
    caret: RECT,
    font_px: f64,
    font_style: FontStyle,
    dark: bool,
    /// Anchored fix-chip geometry for this offer list (may be empty).
    chips: Vec<ChipSpec>,
}

#[derive(Clone)]
struct ChipSpec {
    offer_index: usize,
    label: String,
    source: String,
    anchor: Option<RECT>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct ChipPayload {
    label: String,
    source: String,
    active: bool,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

/// Local-first ghost lifecycle. `AiPending` freezes whatever the writer can
/// already see: no placeholder, token reprojection, replacement or relayout
/// happens until the model returns a final, still-fresh answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GhostPhase {
    Idle,
    LocalResolving,
    LocalShown,
    AiPending,
    AiReady,
    Accepted,
    Dismissed,
}

impl GhostPhase {
    fn as_str(self) -> &'static str {
        match self {
            GhostPhase::Idle => "idle",
            GhostPhase::LocalResolving => "local-resolving",
            GhostPhase::LocalShown => "local-shown",
            GhostPhase::AiPending => "ai-pending",
            GhostPhase::AiReady => "ai-ready",
            GhostPhase::Accepted => "accepted",
            GhostPhase::Dismissed => "dismissed",
        }
    }
}

/// Session-only memo keyed by a non-persisted fingerprint of the line, caret,
/// context, app and style. Model results are cached only after they pass the
/// same freshness checks as the visible ghost.
#[derive(Clone)]
struct GhostCacheEntry {
    fingerprint: u64,
    offer: Offer,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GhostAppMetrics {
    pub app_id: String,
    pub shown: u64,
    pub accepted: u64,
}

#[derive(Debug, Clone, Default)]
struct GhostMetrics {
    shown: u64,
    accepted: u64,
    word_accepted: u64,
    dismissed: u64,
    model_started: u64,
    model_completed: u64,
    model_cancelled: u64,
    model_failed: u64,
    first_token_ms: Vec<u64>,
    apps: Vec<GhostAppMetrics>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GhostMetricsView {
    pub shown: u64,
    pub accepted: u64,
    pub word_accepted: u64,
    pub dismissed: u64,
    pub model_started: u64,
    pub model_completed: u64,
    pub model_cancelled: u64,
    pub model_failed: u64,
    pub acceptance_rate: f64,
    pub first_token_samples: usize,
    pub first_token_p50_ms: u64,
    pub first_token_p95_ms: u64,
    pub apps: Vec<GhostAppMetrics>,
}

impl GhostMetrics {
    fn app(&mut self, app_id: &str) -> Option<&mut GhostAppMetrics> {
        let id = app_id.trim().to_ascii_lowercase();
        if id.is_empty() {
            return None;
        }
        if let Some(index) = self.apps.iter().position(|app| app.app_id == id) {
            return self.apps.get_mut(index);
        }
        if self.apps.len() >= 64 {
            return None;
        }
        self.apps.push(GhostAppMetrics {
            app_id: id,
            shown: 0,
            accepted: 0,
        });
        self.apps.last_mut()
    }

    fn record_shown(&mut self, app_id: &str) {
        self.shown = self.shown.saturating_add(1);
        if let Some(app) = self.app(app_id) {
            app.shown = app.shown.saturating_add(1);
        }
    }

    fn record_accepted(&mut self, app_id: &str) {
        self.accepted = self.accepted.saturating_add(1);
        if let Some(app) = self.app(app_id) {
            app.accepted = app.accepted.saturating_add(1);
        }
    }

    fn record_word_accepted(&mut self) {
        self.word_accepted = self.word_accepted.saturating_add(1);
    }

    fn record_dismissed(&mut self) {
        self.dismissed = self.dismissed.saturating_add(1);
    }

    fn record_first_token(&mut self, ms: u64) {
        if self.first_token_ms.len() >= 128 {
            self.first_token_ms.remove(0);
        }
        self.first_token_ms.push(ms);
    }

    fn snapshot(&self) -> GhostMetricsView {
        let mut samples = self.first_token_ms.clone();
        samples.sort_unstable();
        let percentile = |fraction: f64| -> u64 {
            if samples.is_empty() {
                return 0;
            }
            let index = ((samples.len() as f64 - 1.0) * fraction).round() as usize;
            samples[index.min(samples.len() - 1)]
        };
        GhostMetricsView {
            shown: self.shown,
            accepted: self.accepted,
            word_accepted: self.word_accepted,
            dismissed: self.dismissed,
            model_started: self.model_started,
            model_completed: self.model_completed,
            model_cancelled: self.model_cancelled,
            model_failed: self.model_failed,
            acceptance_rate: if self.shown == 0 {
                0.0
            } else {
                self.accepted as f64 / self.shown as f64
            },
            first_token_samples: samples.len(),
            first_token_p50_ms: percentile(0.50),
            first_token_p95_ms: percentile(0.95),
            apps: self.apps.clone(),
        }
    }
}

struct AssistState {
    shown: Mutex<Option<Shown>>,
    last_ai: Mutex<Option<AiMemo>>,
    last_proofread: Mutex<Option<AiMemo>>,
    ai_busy: AtomicBool,
    ai_cancel: AtomicBool,
    proofread_busy: AtomicBool,
    proofread_cancel: AtomicBool,
    metrics: Mutex<GhostMetrics>,
    generation: AtomicU64,
    phase: Mutex<GhostPhase>,
    ghost_cache: Mutex<Vec<GhostCacheEntry>>,
    /// The base line the writer dismissed with Esc. Local offers stay hidden
    /// for this line until the text or caret changes, so the next tick
    /// cannot immediately repaint what the writer just dismissed.
    dismissed: Mutex<String>,
    /// Last payload sent to the overlay webview and its physical window box.
    /// Keeping these lets repeated identical results skip Tauri IPC, DOM
    /// rebuilds and SetWindowPos calls that would otherwise flicker.
    last_payload: Mutex<Option<AssistPayload>>,
    last_window_rect: Mutex<Option<RECT>>,
    /// True after a show event until a hide event is emitted. Quiet stale
    /// clears keep the mapped overlay's last pixels until a replacement or
    /// empty local result arrives, avoiding a blank frame on every keystroke.
    dom_visible: AtomicBool,
}

struct AiMemo {
    at: Instant,
    key: String,
}

/// Latest-wins local Tier 0 pipeline. The assist loop only enqueues a snapshot
/// and immediately returns to UIA reading; one worker builds the local offers,
/// drops superseded jobs, and paints the newest result. The 400 ms snapshot
/// cache absorbs repeated polls after an empty result without re-scanning.
const LOCAL_CACHE_TTL: Duration = Duration::from_millis(400);
const LOCAL_CACHE_MAX: usize = 16;

struct LocalJob {
    seq: u64,
    fingerprint: u64,
    generation: u64,
    queued_at: Instant,
    line: String,
    suffix: String,
    caret: Option<RECT>,
    font_px: f64,
    font_style: FontStyle,
    dark: bool,
    exact: bool,
    app_id: String,
    target: isize,
    context: String,
    field_kind: FieldKind,
}

struct LocalCacheEntry {
    fingerprint: u64,
    at: Instant,
    offers: Vec<Offer>,
}

struct LocalWorker {
    pending: Mutex<Option<LocalJob>>,
    active: Mutex<Option<(u64, u64)>>,
    cache: Mutex<Vec<LocalCacheEntry>>,
    wake: Condvar,
    started: AtomicBool,
}

static LOCAL_WORKER: OnceLock<LocalWorker> = OnceLock::new();
static LOCAL_WORKER_INIT: Mutex<()> = Mutex::new(());
static LOCAL_LATEST_SEQ: AtomicU64 = AtomicU64::new(0);

fn local_worker() -> &'static LocalWorker {
    LOCAL_WORKER.get_or_init(|| LocalWorker {
        pending: Mutex::new(None),
        active: Mutex::new(None),
        cache: Mutex::new(Vec::new()),
        wake: Condvar::new(),
        started: AtomicBool::new(false),
    })
}

struct LocalActiveGuard;

impl Drop for LocalActiveGuard {
    fn drop(&mut self) {
        if let Ok(mut slot) = local_worker().active.lock() {
            *slot = None;
        }
    }
}

fn local_job_fresh(
    job_seq: u64,
    latest_seq: u64,
    job_generation: u64,
    current_generation: u64,
) -> bool {
    job_seq == latest_seq && job_generation == current_generation
}

fn note_local_drop() {
    diag_update(|value| value.local_worker_drops = value.local_worker_drops.saturating_add(1));
}

fn invalidate_local_work() {
    LOCAL_LATEST_SEQ.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut slot) = local_worker().pending.lock() {
        if slot.take().is_some() {
            note_local_drop();
        }
    }
}

fn local_work_pending() -> bool {
    let latest = LOCAL_LATEST_SEQ.load(Ordering::SeqCst);
    let worker = local_worker();
    if worker
        .pending
        .lock()
        .ok()
        .is_some_and(|slot| slot.as_ref().is_some_and(|job| job.seq == latest))
    {
        return true;
    }
    worker
        .active
        .lock()
        .ok()
        .is_some_and(|slot| slot.is_some_and(|(seq, _)| seq == latest))
}

fn local_work_for(fingerprint: u64) -> bool {
    let latest = LOCAL_LATEST_SEQ.load(Ordering::SeqCst);
    let worker = local_worker();
    if worker.pending.lock().ok().is_some_and(|slot| {
        slot.as_ref()
            .is_some_and(|job| job.seq == latest && job.fingerprint == fingerprint)
    }) {
        return true;
    }
    worker.active.lock().ok().is_some_and(|slot| {
        slot.is_some_and(|(seq, active_fingerprint)| {
            seq == latest && active_fingerprint == fingerprint
        })
    })
}

fn clear_local_cache() {
    if let Ok(mut cache) = local_worker().cache.lock() {
        cache.clear();
    }
}

fn local_cache_put(fingerprint: u64, offers: &[Offer]) {
    if let Ok(mut cache) = local_worker().cache.lock() {
        let now = Instant::now();
        cache.retain(|entry| {
            entry.fingerprint != fingerprint && now.duration_since(entry.at) < LOCAL_CACHE_TTL
        });
        cache.push(LocalCacheEntry {
            fingerprint,
            at: now,
            offers: offers.to_vec(),
        });
        if cache.len() > LOCAL_CACHE_MAX {
            let drop = cache.len() - LOCAL_CACHE_MAX;
            cache.drain(..drop);
        }
    }
}

fn local_cache_get(fingerprint: u64) -> Option<Vec<Offer>> {
    let mut cache = local_worker().cache.lock().ok()?;
    let now = Instant::now();
    cache.retain(|entry| now.duration_since(entry.at) < LOCAL_CACHE_TTL);
    cache
        .iter()
        .find(|entry| entry.fingerprint == fingerprint)
        .map(|entry| entry.offers.clone())
}

fn overlay_dom_visible() -> bool {
    state().dom_visible.load(Ordering::SeqCst)
}

/// Snapshot identity for the Tier 0 path. Includes every input that can change
/// local offers (text, caret suffix, context, field policy, phonetic/language
/// settings and app/dictionary switches) so a cache hit is equivalent to a
/// fresh computation.
fn local_snapshot_fingerprint(
    app: &AppHandle,
    app_id: &str,
    target: isize,
    line: &str,
    suffix: &str,
    context: &str,
    exact: bool,
    field_kind: FieldKind,
) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    "local-tier0".hash(&mut hasher);
    app_id.to_ascii_lowercase().hash(&mut hasher);
    target.hash(&mut hasher);
    line.hash(&mut hasher);
    suffix.hash(&mut hasher);
    context.hash(&mut hasher);
    exact.hash(&mut hasher);
    format!("{field_kind:?}").hash(&mut hasher);
    phonetic_active(app).hash(&mut hasher);
    format!("{:?}", ghost_language(app)).hash(&mut hasher);
    app_disabled(app, app_id).hash(&mut hasher);
    dictionary_typos_enabled(app).hash(&mut hasher);
    hasher.finish()
}

fn ensure_local_worker(app: &AppHandle) {
    if local_worker().started.load(Ordering::SeqCst) {
        return;
    }
    let Ok(_guard) = LOCAL_WORKER_INIT.lock() else {
        return;
    };
    if local_worker().started.load(Ordering::SeqCst) {
        return;
    }
    local_worker().started.store(true, Ordering::SeqCst);
    let handle = app.clone();
    let spawned = std::thread::Builder::new()
        .name("lekhok-ghost-local".into())
        .spawn(move || local_worker_loop(handle));
    if spawned.is_err() {
        local_worker().started.store(false, Ordering::SeqCst);
    }
}

fn queue_local_job(
    app: &AppHandle,
    fingerprint: u64,
    line: &str,
    suffix: &str,
    caret: Option<RECT>,
    font_px: f64,
    font_style: FontStyle,
    dark: bool,
    exact: bool,
    app_id: &str,
    target: isize,
    context: &str,
    field_kind: FieldKind,
) {
    ensure_local_worker(app);
    let seq = LOCAL_LATEST_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
    let generation = state().generation.load(Ordering::SeqCst);
    let job = LocalJob {
        seq,
        fingerprint,
        generation,
        queued_at: Instant::now(),
        line: line.to_string(),
        suffix: suffix.to_string(),
        caret,
        font_px,
        font_style,
        dark,
        exact,
        app_id: app_id.to_string(),
        target,
        context: context.to_string(),
        field_kind,
    };
    let worker = local_worker();
    let replaced = match worker.pending.lock() {
        Ok(mut slot) => slot.replace(job).is_some(),
        Err(poisoned) => poisoned.into_inner().replace(job).is_some(),
    };
    if replaced {
        note_local_drop();
    }
    diag_update(|value| {
        value.local_worker_jobs = value.local_worker_jobs.saturating_add(1);
    });
    if !state().ai_busy.load(Ordering::SeqCst) {
        set_ghost_phase(GhostPhase::LocalResolving);
    }
    worker.wake.notify_one();
}

fn local_worker_loop(app: AppHandle) {
    let worker = local_worker();
    loop {
        let job = {
            let mut slot = match worker.pending.lock() {
                Ok(slot) => slot,
                Err(poisoned) => poisoned.into_inner(),
            };
            loop {
                if let Some(job) = slot.take() {
                    break job;
                }
                slot = match worker.wake.wait(slot) {
                    Ok(slot) => slot,
                    Err(poisoned) => poisoned.into_inner(),
                };
            }
        };
        if job.seq != LOCAL_LATEST_SEQ.load(Ordering::SeqCst) {
            note_local_drop();
            continue;
        }
        if let Ok(mut active) = worker.active.lock() {
            *active = Some((job.seq, job.fingerprint));
        }
        let _active_guard = LocalActiveGuard;
        if !state().ai_busy.load(Ordering::SeqCst) {
            set_ghost_phase(GhostPhase::LocalResolving);
        }
        let build_started = Instant::now();
        let result = prepare_local_offers(
            &app,
            &job.line,
            &job.suffix,
            &job.context,
            job.exact,
            &job.app_id,
            job.target,
            job.field_kind,
        );
        let build_us = build_started.elapsed().as_micros().min(u64::MAX as u128) as u64;
        let fresh = local_job_fresh(
            job.seq,
            LOCAL_LATEST_SEQ.load(Ordering::SeqCst),
            job.generation,
            state().generation.load(Ordering::SeqCst),
        ) && !dismissed_for(&job.line);
        if !fresh {
            note_local_drop();
            continue;
        }
        let elapsed_us = job.queued_at.elapsed().as_micros().min(u64::MAX as u128) as u64;
        match result {
            Ok(offers) => {
                let shown = present_local_offers(
                    &app,
                    offers.clone(),
                    job.caret,
                    job.font_px,
                    job.font_style,
                    job.dark,
                    Some((job.seq, job.generation)),
                );
                diag_update(|value| {
                    value.last_local_us = elapsed_us;
                    value.last_local_build_us = build_us;
                });
                trace(format!(
                    "local worker shown={shown} build_us={build_us} total_us={elapsed_us}"
                ));
                if shown {
                    local_cache_put(job.fingerprint, &offers);
                } else if !state().ai_busy.load(Ordering::SeqCst) {
                    set_ghost_phase(GhostPhase::Idle);
                    diag_update(|value| value.last_hide_reason = "local-show-failed".into());
                }
            }
            Err(reason) => {
                local_cache_put(job.fingerprint, &[]);
                let ai_on = prefs(&app).ai_on;
                diag_update(|value| {
                    value.last_local_us = elapsed_us;
                    value.last_local_build_us = build_us;
                    value.last_hide_reason = reason.into();
                });
                trace(format!(
                    "local worker empty reason={reason} build_us={build_us} total_us={elapsed_us}"
                ));
                if !state().ai_busy.load(Ordering::SeqCst) {
                    set_ghost_phase(GhostPhase::Idle);
                }
                if !ai_on {
                    clear_offer_keep_window(&app);
                    diag_update(|value| value.last_hide_reason = "no-local-offer-ai-off".into());
                } else {
                    hide_stale_dom(&app);
                    diag_update(|value| {
                        value.last_hide_reason = "no-local-offer-ai-waiting".into()
                    });
                }
            }
        }
    }
}

static STATE: OnceLock<AssistState> = OnceLock::new();
static APP: OnceLock<AppHandle> = OnceLock::new();
static CARET_ICON: OnceLock<Mutex<Option<CaretIcon>>> = OnceLock::new();

/// Lightweight command worker for pressing keys while a ghost is visible.
/// The low-level hook must return to Windows immediately, so it only
/// `try_send`s one of these fixed commands; accepted text waits for key
/// release on a separate worker and cannot stall ordinary hide/cycle events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GhostCommand {
    Hide,
    Dismiss,
    Cycle,
    ForceSuggest,
    Accept,
    AcceptWord,
}

static GHOST_KEY_COMMANDS: OnceLock<SyncSender<GhostCommand>> = OnceLock::new();
static GHOST_ACCEPT_COMMANDS: OnceLock<SyncSender<GhostCommand>> = OnceLock::new();
static GHOST_WORKERS_INIT: Mutex<()> = Mutex::new(());
static FORCE_AI_PENDING: AtomicBool = AtomicBool::new(false);
static FORCE_AI_VARIANT: AtomicU32 = AtomicU32::new(0);

fn ensure_ghost_workers(app: &AppHandle) {
    if GHOST_KEY_COMMANDS.get().is_some() && GHOST_ACCEPT_COMMANDS.get().is_some() {
        return;
    }
    let Ok(_guard) = GHOST_WORKERS_INIT.lock() else {
        return;
    };
    if GHOST_KEY_COMMANDS.get().is_none() {
        let (sender, receiver) = mpsc::sync_channel::<GhostCommand>(32);
        let handle = app.clone();
        let spawned = std::thread::Builder::new()
            .name("lekhok-ghost-keys".into())
            .spawn(move || {
                while let Ok(command) = receiver.recv() {
                    match command {
                        GhostCommand::Hide => hide(&handle),
                        GhostCommand::Dismiss => dismiss(&handle),
                        GhostCommand::Cycle => cycle(&handle),
                        GhostCommand::ForceSuggest => force_suggest(&handle),
                        GhostCommand::Accept | GhostCommand::AcceptWord => {}
                    }
                }
            });
        if spawned.is_ok() {
            let _ = GHOST_KEY_COMMANDS.set(sender);
        }
    }
    if GHOST_ACCEPT_COMMANDS.get().is_none() {
        let (sender, receiver) = mpsc::sync_channel::<GhostCommand>(8);
        let handle = app.clone();
        let spawned = std::thread::Builder::new()
            .name("lekhok-ghost-accept".into())
            .spawn(move || {
                while let Ok(command) = receiver.recv() {
                    match command {
                        GhostCommand::Accept => accept(&handle),
                        GhostCommand::AcceptWord => accept_word(&handle),
                        _ => {}
                    }
                }
            });
        if spawned.is_ok() {
            let _ = GHOST_ACCEPT_COMMANDS.set(sender);
        }
    }
}

fn send_ghost_command(app: &AppHandle, command: GhostCommand) {
    ensure_ghost_workers(app);
    let sender = match command {
        GhostCommand::Accept | GhostCommand::AcceptWord => GHOST_ACCEPT_COMMANDS.get(),
        _ => GHOST_KEY_COMMANDS.get(),
    };
    if let Some(sender) = sender {
        let _ = sender.try_send(command);
    }
}

/// Queue a command from the hook callback. Workers are started at app setup
/// and this path never blocks, allocates or spawns a thread.
fn send_hook_command(command: GhostCommand) {
    let sender = match command {
        GhostCommand::Accept | GhostCommand::AcceptWord => GHOST_ACCEPT_COMMANDS.get(),
        _ => GHOST_KEY_COMMANDS.get(),
    };
    if let Some(sender) = sender {
        let _ = sender.try_send(command);
    }
}

/// Non-blocking entry point for the global "Suggest now" shortcut.
pub fn queue_force_suggest(app: &AppHandle) {
    send_ghost_command(app, GhostCommand::ForceSuggest);
}
/// The last sentence learned from an external app. Prevents the same UIA
/// snapshot from being counted again when focus or context changes.

/// Set when a suggestion is accepted so the next poll does not learn the
/// accepted text as if the writer had typed it. Cleared by the next matching
/// line or after a short timeout.
struct AcceptedText {
    app_id: String,
    replacement: String,
    at: Instant,
    /// Whole-field replacements can span multiple lines; keep the entire app
    /// out of incremental learning for the guard window so model text cannot
    /// slip in line by line.
    whole_field: bool,
}
static LAST_ACCEPTED: Mutex<Option<AcceptedText>> = Mutex::new(None);
/// Opt-in window context. Read only from the focused text control's visible
/// ranges, never from screen pixels or arbitrary window children.
static WINDOW_CONTEXT_ENABLED: AtomicBool = AtomicBool::new(false);
/// UIA visible-range reads are comparatively expensive. Keep the last result
/// for ~900 ms so the 80 ms assist tick does not re-read the whole control.
static WINDOW_LAST: Mutex<Option<(Instant, String)>> = Mutex::new(None);

pub fn set_window_context(enabled: bool) {
    WINDOW_CONTEXT_ENABLED.store(enabled, Ordering::SeqCst);
    if !enabled {
        if let Ok(mut slot) = WINDOW_LAST.lock() {
            *slot = None;
        }
    }
}

#[cfg(windows)]
fn window_context_text(
    pattern: &windows::Win32::UI::Accessibility::IUIAutomationTextPattern,
) -> String {
    let now = Instant::now();
    if let Ok(slot) = WINDOW_LAST.lock() {
        if let Some((at, text)) = slot.as_ref() {
            if now.duration_since(*at) < Duration::from_millis(900) {
                return text.clone();
            }
        }
    }
    let text = visible_text(pattern, MAX_CONTEXT_CHARS);
    if let Ok(mut slot) = WINDOW_LAST.lock() {
        *slot = Some((now, text.clone()));
    }
    text
}

/// Diagnostics. Debug builds always write; release builds write only when
/// `LEKHOK_TRACE=1` is set, so an installed build can be measured without
/// shipping a chatty log by default.
pub(crate) fn trace(message: impl AsRef<str>) {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let enabled = *ENABLED.get_or_init(|| {
        cfg!(debug_assertions) || std::env::var_os("LEKHOK_TRACE").is_some_and(|value| value == "1")
    });
    if !enabled {
        return;
    }
    use std::io::Write;
    let path = std::env::temp_dir().join("lekhok-debug.log");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "[assist] {}", message.as_ref());
    }
}

pub(crate) fn trace_meaning(message: impl AsRef<str>) {
    trace(format!("meaning {}", message.as_ref()));
}

/// True while an accept worker is deleting/retyping in the target field. The
/// assist loop skips intermediate text so it cannot spawn AI/local suggestions
/// on half-deleted text or learn it.
static ACCEPTING: AtomicBool = AtomicBool::new(false);

struct AcceptingGuard;

impl AcceptingGuard {
    fn begin() -> Self {
        ACCEPTING.store(true, Ordering::SeqCst);
        AcceptingGuard
    }
}

impl Drop for AcceptingGuard {
    fn drop(&mut self) {
        ACCEPTING.store(false, Ordering::SeqCst);
    }
}

fn state() -> &'static AssistState {
    STATE.get_or_init(|| AssistState {
        shown: Mutex::new(None),
        last_ai: Mutex::new(None),
        last_proofread: Mutex::new(None),
        ai_busy: AtomicBool::new(false),
        ai_cancel: AtomicBool::new(false),
        proofread_busy: AtomicBool::new(false),
        proofread_cancel: AtomicBool::new(false),
        metrics: Mutex::new(GhostMetrics::default()),
        generation: AtomicU64::new(0),
        phase: Mutex::new(GhostPhase::Idle),
        ghost_cache: Mutex::new(Vec::new()),
        dismissed: Mutex::new(String::new()),
        last_payload: Mutex::new(None),
        last_window_rect: Mutex::new(None),
        dom_visible: AtomicBool::new(false),
    })
}

fn set_ghost_phase(phase: GhostPhase) {
    if let Ok(mut slot) = state().phase.lock() {
        *slot = phase;
    }
    diag_update(|value| value.ghost_phase = phase.as_str().to_string());
}

fn ghost_fingerprint(
    app_id: &str,
    target: isize,
    base: &str,
    suffix: &str,
    reference: &str,
    length: &str,
    style: &str,
) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    app_id.to_ascii_lowercase().hash(&mut hasher);
    target.hash(&mut hasher);
    base.hash(&mut hasher);
    suffix.hash(&mut hasher);
    tail_chars(reference, GHOST_CONTEXT_CHARS).hash(&mut hasher);
    length.hash(&mut hasher);
    style.hash(&mut hasher);
    hasher.finish()
}

fn ghost_cache_get(fingerprint: u64) -> Option<Offer> {
    state().ghost_cache.lock().ok().and_then(|entries| {
        entries
            .iter()
            .find(|entry| entry.fingerprint == fingerprint)
            .map(|entry| entry.offer.clone())
    })
}

fn ghost_cache_put(fingerprint: u64, offer: &Offer) {
    if let Ok(mut entries) = state().ghost_cache.lock() {
        entries.retain(|entry| entry.fingerprint != fingerprint);
        entries.push(GhostCacheEntry {
            fingerprint,
            offer: offer.clone(),
        });
        if entries.len() > 16 {
            let drop = entries.len() - 16;
            entries.drain(..drop);
        }
    }
}

/// A second, non-active preview rendered below the primary ghost. Used for a
/// streaming AI draft or an AI alternate while a local suggestion stays
/// primary. It never changes what the accept key applies.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct SecondaryPayload {
    text: String,
    label: String,
    fix: bool,
    source: String,
    /// Final AI alternate state; pending requests never paint a draft here.
    state: String,
}

/// Inline ghost line payload: only the continuation text and enough type
/// information to sit on the writer's caret as if it were part of the text.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct AssistPayload {
    text: String,
    font_px: f64,
    /// Host line box height in CSS logical pixels, so the overlay baseline
    /// matches the application's line layout.
    line_height_px: f64,
    dark: bool,
    /// True when the suggestion rewrites text before the caret. A ghost line
    /// cannot show that honestly, so the overlay shows the exact change.
    fix: bool,
    /// For a fix: the changed text (`dont → doesn't`, or `hello`). Empty for a
    /// pure continuation ghost.
    label: String,
    /// `local`, `ai`, `ai-fix`, `phonetic`, or `review`.
    source: String,
    /// Final AI alternate while the primary stays local. Kept for payload and
    /// diagnostics compatibility; the ghost UI cycles alternates inline and
    /// reports the active source in the top-caret badge instead of a second
    /// line under the suggestion.
    secondary: Option<SecondaryPayload>,
    /// The writer's accept key, so the key hint never names a key that will
    /// not accept the suggestion.
    accept_label: String,
    /// How many ranked suggestions exist for this caret, and which one is
    /// painted. `1` means there is nothing to cycle.
    alternatives: usize,
    alternative_index: usize,
    /// Ghost strength, 0.35–1.0. Painter stays at 1.0 by default.
    opacity: f64,
    bold: bool,
    /// `auto`, or a named color-blind-safe palette entry.
    color: String,
    /// Host font read through UI Automation, so the ghost sits in the same
    /// face as the writer's text. Empty when the surface exposes only a value.
    font_family: String,
    /// Host font weight (100–900); 400 when it is unavailable.
    font_weight: u32,
    italic: bool,
    underline: bool,
    /// Ghost box inside the overlay window, in CSS pixels.
    ghost_left: f64,
    ghost_top: f64,
    ghost_width: f64,
    ghost_height: f64,
    /// Small LOCAL/AI badge above the caret, in overlay CSS pixels.
    badge_left: f64,
    badge_top: f64,
    badge_width: f64,
    badge_height: f64,
    /// Fix chips anchored above their corrected spans, in overlay CSS pixels.
    chips: Vec<ChipPayload>,
    /// Physical screen box for the overlay window; not sent to the webview.
    #[serde(skip)]
    window_rect: Option<RECT>,
}

/// Metadata-only snapshot for Settings → Write-anywhere diagnostics. It never
/// contains field text, window titles, URLs, keys, or file paths.
#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WriteAnywhereDiagnostics {
    pub enabled: bool,
    pub app_id: String,
    pub app_name: String,
    pub field_kind: String,
    /// `uia-text`, `uia-value`, `scintilla`, or `none`.
    pub reader: String,
    pub gate: String,
    pub line_chars: usize,
    pub has_caret: bool,
    pub exact: bool,
    pub learned_words: u64,
    pub local_offers: usize,
    pub alternatives: usize,
    pub active_source: String,
    pub ai_state: String,
    pub ghost_phase: String,
    pub proofread_state: String,
    pub last_local_us: u64,
    pub last_local_build_us: u64,
    pub local_worker_jobs: u64,
    pub local_worker_drops: u64,
    pub local_cache_hits: u64,
    pub overlay_emit_skips: u64,
    pub overlay_place_skips: u64,
    pub last_uia_read_us: u64,
    pub last_ai_first_token_ms: u64,
    pub last_hide_reason: String,
    pub floating_ai_enabled: bool,
    pub icon_visible: bool,
    pub icon_hidden_reason: String,
    pub icon_transitions: u64,
    pub uia_available: bool,
}

static DIAGNOSTICS: OnceLock<Mutex<WriteAnywhereDiagnostics>> = OnceLock::new();
static LAST_READ_ISSUE: OnceLock<Mutex<String>> = OnceLock::new();
static ICON_VISIBLE: AtomicBool = AtomicBool::new(false);
static ICON_REASON: OnceLock<Mutex<String>> = OnceLock::new();
static ICON_TRANSITIONS: AtomicU64 = AtomicU64::new(0);

fn note_icon_state(visible: bool, reason: &str) {
    let previous = ICON_VISIBLE.swap(visible, Ordering::SeqCst);
    if previous != visible {
        ICON_TRANSITIONS.fetch_add(1, Ordering::SeqCst);
        trace(format!(
            "caret icon state={} reason={reason}",
            if visible { "visible" } else { "hidden" }
        ));
    }
    if let Ok(mut slot) = ICON_REASON.get_or_init(|| Mutex::new(String::new())).lock() {
        slot.clear();
        slot.push_str(reason);
    }
}

fn note_icon_reason(reason: &str) {
    if let Ok(mut slot) = ICON_REASON.get_or_init(|| Mutex::new(String::new())).lock() {
        slot.clear();
        slot.push_str(reason);
    }
}

fn diag() -> &'static Mutex<WriteAnywhereDiagnostics> {
    DIAGNOSTICS.get_or_init(|| Mutex::new(WriteAnywhereDiagnostics::default()))
}

fn diag_update(update: impl FnOnce(&mut WriteAnywhereDiagnostics)) {
    if let Ok(mut value) = diag().lock() {
        update(&mut value);
    }
}

fn note_read_issue(reason: &str) {
    let slot = LAST_READ_ISSUE.get_or_init(|| Mutex::new(String::new()));
    if let Ok(mut value) = slot.lock() {
        value.clear();
        value.push_str(reason);
    }
}

fn last_read_issue() -> String {
    LAST_READ_ISSUE
        .get_or_init(|| Mutex::new(String::new()))
        .lock()
        .map(|value| value.clone())
        .unwrap_or_default()
}

fn clear_read_issue() {
    note_read_issue("");
}

/// On-demand diagnostics for Settings. Text is never stored in the snapshot;
/// the learned-word count comes from the shared local profile status.
pub fn diagnostics(app: &AppHandle) -> WriteAnywhereDiagnostics {
    let mut snapshot = diag().lock().map(|value| value.clone()).unwrap_or_default();
    snapshot.learned_words = app
        .try_state::<AppState>()
        .and_then(|state| {
            state
                .engine
                .lock()
                .ok()
                .map(|engine| engine.status().stats.learned_words)
        })
        .unwrap_or(0);
    snapshot.floating_ai_enabled = floating_ai_enabled(app);
    snapshot.icon_visible = ICON_VISIBLE.load(Ordering::SeqCst);
    snapshot.icon_hidden_reason = ICON_REASON
        .get_or_init(|| Mutex::new(String::new()))
        .lock()
        .map(|value| value.clone())
        .unwrap_or_default();
    snapshot.icon_transitions = ICON_TRANSITIONS.load(Ordering::SeqCst);
    snapshot.uia_available = cfg!(windows) && automation().is_some();
    snapshot
}

/// What the floating bar shows about the surface the ghost line is reading.
/// It is deliberately small: app name, whether a caret was exposed, and whether
/// the app is one of the three workflows this release verifies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistContext {
    pub app_id: String,
    pub app_name: String,
    pub support: String,
    pub mode: String,
}

static CONTEXT: Mutex<Option<AssistContext>> = Mutex::new(None);
static CARET_MENU_APP: Mutex<String> = Mutex::new(String::new());
static CARET_MENU_APP_ID: Mutex<String> = Mutex::new(String::new());
static CARET_MENU_FIELD_EMPTY: AtomicBool = AtomicBool::new(false);
static CARET_MENU_VISIBLE: AtomicBool = AtomicBool::new(false);
static CARET_MENU_LIST_OPEN: AtomicBool = AtomicBool::new(false);
/// True while the New action's prompt input owns keyboard input. The menu key
/// hook passes every key through and the panel temporarily activates so the
/// writer can type or use an IME in the prompt normally.
static MENU_PROMPT_EDITING: AtomicBool = AtomicBool::new(false);
/// Foreground window before prompt editing activated the panel; restored when
/// editing ends so the target field keeps focus for Run/Apply.
static MENU_PROMPT_PREV_HWND: AtomicIsize = AtomicIsize::new(0);
static CARET_MENU_GENERATION: AtomicU64 = AtomicU64::new(0);
/// The app and caret that opened the action panel. While the panel is visible,
/// transient UIA failures must not close it; only a real foreground change does.
#[derive(Debug, Clone)]
struct MenuTarget {
    pid: u32,
    app_id: String,
}
static MENU_TARGET: Mutex<Option<MenuTarget>> = Mutex::new(None);
/// The focused field captured when the action panel opened. The panel is
/// non-activating, but our own WebView can still transiently win UIA focus;
/// Run/Apply must keep using the field the writer opened the panel on.
static MENU_FIELD: Mutex<Option<FocusedField>> = Mutex::new(None);
/// The show payload the page should display. The webview can finish loading
/// after the first show event, so the page also pulls this via
/// `caret_menu_context`; it holds no document text, only app/selection counts.
static MENU_SHOW_PAYLOAD: Mutex<Option<serde_json::Value>> = Mutex::new(None);
/// The result currently shown in the panel. Applying or copying consumes this
/// memory-only snapshot; nothing here is persisted or logged.
static PENDING_MENU_RESULT: Mutex<Option<PendingMenuResult>> = Mutex::new(None);
/// The last surface the caret icon observed. Used as a short-lived click
/// fallback when UIA briefly reports our own panel or no focused element.
static LAST_SURFACE: Mutex<Option<CaretSurface>> = Mutex::new(None);
/// A menu close can be followed by the global shortcut seeing the same keydown.
/// Ignore an immediate reopen so one press is one toggle.
static MENU_CLOSED_AT: Mutex<Option<Instant>> = Mutex::new(None);
/// True once the opening Ctrl+Shift+Space keys have been released. The menu
/// hook ignores auto-repeated opening chords until this is armed.
static MENU_CHORD_ARMED: AtomicBool = AtomicBool::new(true);

#[cfg(windows)]
fn arm_menu_chord_when_released() {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    MENU_CHORD_ARMED.store(false, Ordering::SeqCst);
    std::thread::spawn(move || {
        let started = Instant::now();
        while started.elapsed() < MENU_CHORD_RELEASE_WAIT {
            let held = [0x11u32, 0x10, 0x20]
                .into_iter()
                .any(|vk| unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 });
            if !held {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        MENU_CHORD_ARMED.store(true, Ordering::SeqCst);
    });
}

#[cfg(not(windows))]
fn arm_menu_chord_when_released() {
    MENU_CHORD_ARMED.store(true, Ordering::SeqCst);
}
/// Clipboard fallback is bounded and memory-only. The policy allows a read only
/// on an explicit action (Run with the checkbox) and forbids storing the text.
const CLIPBOARD_MAX_CHARS: usize = 4_000;

pub fn current_context() -> Option<AssistContext> {
    CONTEXT.lock().ok().and_then(|slot| slot.clone())
}

fn ai_source_label(app: &AppHandle) -> String {
    let local = app
        .try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| settings.assist_ai_source == "local")
        })
        .unwrap_or(false);
    if local {
        return "Local model pack".to_string();
    }
    let config = crate::load_ai_config(app);
    if !config.enabled || config.active_model().trim().is_empty() {
        return "Cloud not configured".to_string();
    }
    let host = config
        .base_url
        .split("://")
        .nth(1)
        .unwrap_or(&config.base_url)
        .split('/')
        .next()
        .unwrap_or(&config.base_url);
    format!("Cloud · {host}")
}

/// The selected desktop theme, normalized to the three values the webview
/// styles understand. Used only for presentation; no document text is read.
fn normalize_theme(theme: &str) -> &'static str {
    match theme {
        "light" => "light",
        "colorful" => "colorful",
        _ => "dark",
    }
}

fn theme_name(app: &AppHandle) -> String {
    app.try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| settings.theme.clone())
        })
        .map(|theme| normalize_theme(&theme).to_string())
        .unwrap_or_else(|| "dark".to_string())
}

pub fn caret_menu_context(app: &AppHandle) -> serde_json::Value {
    if let Some(payload) = MENU_SHOW_PAYLOAD.lock().ok().and_then(|slot| slot.clone()) {
        return payload;
    }
    let empty = CARET_MENU_FIELD_EMPTY.load(Ordering::SeqCst);
    serde_json::json!({
        "appName": CARET_MENU_APP
            .lock()
            .ok()
            .map(|slot| slot.clone())
            .unwrap_or_default(),
        "source": ai_source_label(app),
        "fieldEmpty": empty,
        "fieldChars": 0,
        "fieldReady": true,
        "fieldTooLong": false,
        "hasSelection": false,
        "openSource": "keyboard",
        "scope": if empty { "empty" } else { "field" },
        "selectionChars": 0,
        "charLimit": ai::MAX_INPUT_CHARS,
        "writable": false,
        "ghostMode": "neutral",
        "theme": theme_name(app),
    })
}

/// Frontend notification for whether the action listbox currently owns
/// digits/up/down/escape. The temporary menu hook reads this so an open list
/// can consume those keys without closing the popup.
pub fn set_caret_menu_list_open(open: bool) {
    CARET_MENU_LIST_OPEN.store(open, Ordering::SeqCst);
}

/// Whether the caret action panel is currently visible. Used by the floating
/// bar button for its pressed state; exposes no field text or app content.
pub fn caret_menu_visible() -> bool {
    CARET_MENU_VISIBLE.load(Ordering::SeqCst)
}

pub fn metrics_snapshot() -> GhostMetricsView {
    state()
        .metrics
        .lock()
        .map(|metrics| metrics.snapshot())
        .unwrap_or_else(|_| GhostMetrics::default().snapshot())
}

pub fn reset_metrics() {
    if let Ok(mut metrics) = state().metrics.lock() {
        *metrics = GhostMetrics::default();
    }
}

/// Exact reference block the next model call would receive, for the Settings
/// preview. Reads the focused field on demand only; nothing is stored.
pub fn preview_context() -> Option<String> {
    let field = read_focused_field()?;
    if field.field_kind.is_sensitive() {
        return None;
    }
    let reference = ai_reference(&field);
    if reference.trim().is_empty() {
        return None;
    }
    if PrivacyPolicy::default()
        .check(field.field_kind, Some(&field.app_id), &reference, true)
        .is_some()
    {
        return None;
    }
    Some(reference)
}

/// One application Write anywhere has seen, for the Settings allow-list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedApp {
    pub app_id: String,
    pub app_name: String,
}

static DETECTED_APPS: Mutex<Vec<DetectedApp>> = Mutex::new(Vec::new());

/// Apps seen in a focused editable field since launch. IDs and display names
/// only; no text, titles or paths are stored.
pub fn detected_apps() -> Vec<DetectedApp> {
    DETECTED_APPS
        .lock()
        .map(|apps| apps.clone())
        .unwrap_or_default()
}

fn remember_app(field: &FocusedField) {
    if field.app_id.is_empty() {
        return;
    }
    let Ok(mut apps) = DETECTED_APPS.lock() else {
        return;
    };
    if apps.len() >= 64 || apps.iter().any(|app| app.app_id == field.app_id) {
        return;
    }
    apps.push(DetectedApp {
        app_id: field.app_id.clone(),
        app_name: app_name(&field.app_id),
    });
    apps.sort_by(|left, right| left.app_name.cmp(&right.app_name));
}

fn app_name(app_id: &str) -> String {
    match app_id {
        "notepad" => "Notepad",
        "notepad++" => "Notepad++",
        "winword" => "Microsoft Word",
        "chrome" => "Google Chrome",
        "msedge" => "Microsoft Edge",
        "code" => "VS Code",
        "slack" => "Slack",
        "ms-teams" => "Microsoft Teams",
        "whatsapp" => "WhatsApp",
        "" => "No field",
        other => other,
    }
    .to_string()
}

fn context_for(field: &FocusedField) -> AssistContext {
    let site =
        crate::site_rules::classify(&field.app_id, &field.window_title, "", field.field_kind);
    // None of the launch workflows has passed the §2.5 UI gate yet. Say
    // "unverified" until a real Notepad/Gmail/Word pass is recorded.
    let support = if site.surface == crate::site_rules::Surface::GmailCompose {
        format!("{} (unverified)", site.label)
    } else if matches!(
        field.app_id.as_str(),
        "notepad" | "notepad++" | "winword" | "chrome" | "msedge"
    ) {
        "Launch workflow (unverified)".to_string()
    } else {
        "Untested".to_string()
    };
    AssistContext {
        app_id: field.app_id.clone(),
        app_name: app_name(&field.app_id),
        support,
        mode: if field.exact { "caret" } else { "value" }.to_string(),
    }
}

/// Publish the focused surface to the bar when it changes. This is metadata
/// about the app and the field kind, never its text.
fn publish_context(app: &AppHandle, field: &FocusedField) {
    let next = context_for(field);
    let changed = CONTEXT
        .lock()
        .map(|mut slot| {
            if slot.as_ref() == Some(&next) {
                false
            } else {
                *slot = Some(next.clone());
                true
            }
        })
        .unwrap_or(false);
    if changed {
        let _ = app.emit("lekhok-assist-context", next);
    }
}

fn clear_context(app: &AppHandle) {
    let changed = CONTEXT
        .lock()
        .map(|mut slot| slot.take().is_some())
        .unwrap_or(false);
    if changed {
        let _ = app.emit("lekhok-assist-context", Option::<AssistContext>::None);
    }
}

fn settings_snapshot(app: &AppHandle) -> (bool, bool, String) {
    let (enabled, ai_on, language) = app
        .try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop.settings.lock().ok().map(|settings| {
                (
                    settings.assist_enabled,
                    settings.assist_ai,
                    settings.suggestion_language.clone(),
                )
            })
        })
        .unwrap_or((false, false, "auto".into()));
    (enabled, ai_on, language)
}

fn assist_enabled(app: &AppHandle) -> bool {
    settings_snapshot(app).0
}

/// Map the stored Settings choice to the engine's language lock. Kept pure so
/// the mapping is testable without an app handle.
fn language_from_name(value: &str) -> Language {
    match value {
        "english" => Language::English,
        "bengali" => Language::Bengali,
        _ => Language::Auto,
    }
}

/// The writer's explicit language choice must reach the OS ghost too; before
/// this the ghost always sent Auto and silently ignored the Settings lock.
fn ghost_language(app: &AppHandle) -> Language {
    app.try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| language_from_name(&settings.suggestion_language))
        })
        .unwrap_or(Language::Auto)
}

fn floating_ai_enabled(app: &AppHandle) -> bool {
    app.try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| settings.floating_ai_enabled)
        })
        .unwrap_or(false)
}

fn hide_caret_icon() {
    if !ICON_VISIBLE.swap(false, Ordering::SeqCst) {
        return;
    }
    ICON_TRANSITIONS.fetch_add(1, Ordering::SeqCst);
    if let Some(slot) = CARET_ICON.get() {
        if let Ok(icon) = slot.lock() {
            if let Some(icon) = icon.as_ref() {
                let _ = icon.hide();
            }
        }
    }
}

/// Reference-counted AI work so overlapping automatic and popup model calls
/// keep the caret icon in its busy animation until the last one finishes.
struct BusyCounter(AtomicUsize);

impl BusyCounter {
    const fn new() -> Self {
        Self(AtomicUsize::new(0))
    }

    /// Returns true when this acquire moved the count from idle to busy.
    fn acquire(&self) -> bool {
        self.0.fetch_add(1, Ordering::SeqCst) == 0
    }

    /// Returns true when this release moved the count from busy to idle.
    fn release(&self) -> bool {
        self.0.fetch_sub(1, Ordering::SeqCst) == 1
    }

    #[cfg(test)]
    fn active(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

static AI_BUSY_COUNT: BusyCounter = BusyCounter::new();

struct AiBusyGuard;

impl AiBusyGuard {
    fn begin() -> Self {
        if AI_BUSY_COUNT.acquire() {
            trace("AI busy on");
            set_caret_busy(true);
        }
        Self
    }
}

impl Drop for AiBusyGuard {
    fn drop(&mut self) {
        if AI_BUSY_COUNT.release() {
            trace("AI busy off");
            set_caret_busy(false);
        }
    }
}

/// Clears the single automatic-proofread slot even on early returns, panics,
/// or cancellation inside the worker thread.
struct ProofreadBusyGuard;

impl Drop for ProofreadBusyGuard {
    fn drop(&mut self) {
        state().proofread_busy.store(false, Ordering::SeqCst);
    }
}

/// Explicit user-initiated local AI actions preempt speculative background
/// ghost/proofread work and stop new automatic requests while they wait for
/// the single local runtime slot.
static EXPLICIT_AI_ACTIVE: AtomicUsize = AtomicUsize::new(0);

struct ExplicitAiGuard;

impl ExplicitAiGuard {
    fn begin() -> Self {
        EXPLICIT_AI_ACTIVE.fetch_add(1, Ordering::SeqCst);
        state().ai_cancel.store(true, Ordering::SeqCst);
        state().proofread_cancel.store(true, Ordering::SeqCst);
        Self
    }
}

impl Drop for ExplicitAiGuard {
    fn drop(&mut self) {
        EXPLICIT_AI_ACTIVE.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Switch the caret icon between the sparkle and three animated busy dots.
/// The icon is non-activating, so this never steals focus or cancels a stream.
fn set_caret_busy(busy: bool) {
    if let Some(slot) = CARET_ICON.get() {
        if let Ok(icon) = slot.lock() {
            if let Some(icon) = icon.as_ref() {
                let _ = icon.set_busy(busy);
            }
        }
    }
}

/// Called after settings are saved and once at startup. Any settings change
/// (global off, app disabled, language switch) must withdraw a pending preview
/// immediately; the next loop tick can build a fresh one if it is still valid.
pub fn refresh(app: &AppHandle) {
    hide(app);
    hide_caret_icon();
    clear_dismissed();
}

/// Create the always-on-top, never-focused overlay window.
pub fn create_window(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window("assist").is_some() {
        return Ok(());
    }
    let window = tauri::WebviewWindowBuilder::new(
        app,
        "assist",
        tauri::WebviewUrl::App("assist.html".into()),
    )
    .title("Lekhok suggestion")
    .inner_size(ASSIST_WIDTH, ASSIST_HEIGHT)
    .resizable(false)
    .maximizable(false)
    .minimizable(false)
    .decorations(false)
    .shadow(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .focused(false)
    .visible(false)
    .build()?;

    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        };
        let hwnd = window.hwnd()?;
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            style | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize,
        );
    }
    // No mouse interaction: Tab accepts, Esc dismisses, and a click should reach
    // the document underneath instead of pulling focus out of the field.
    let _ = window.set_ignore_cursor_events(true);
    Ok(())
}

/// Create the clickable caret menu. It is always-on-top and non-activating so
/// the target field keeps the caret while the writer picks a mode.
pub fn create_caret_menu(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window("caret-menu").is_some() {
        return Ok(());
    }
    let window = tauri::WebviewWindowBuilder::new(
        app,
        "caret-menu",
        tauri::WebviewUrl::App("caret-menu.html".into()),
    )
    .title("Lekhok actions")
    .inner_size(CARET_MENU_WIDTH, CARET_MENU_HEIGHT)
    .resizable(false)
    .maximizable(false)
    .minimizable(false)
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .focused(false)
    .visible(false)
    .build()?;

    apply_caret_menu_noactivate_style(&window);
    Ok(())
}

/// Keep the caret menu non-activating. Tauri resets the extended window style
/// after creation/show, so the flag must be asserted before each show: a
/// WS_EX_NOACTIVATE panel receives clicks without taking foreground from the
/// target app (needed so WebView2 composers keep keyboard focus for Apply).
#[cfg(windows)]
fn apply_caret_menu_noactivate_style(window: &tauri::WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW,
    };
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let wanted = (style | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize)
                & !(WS_EX_APPWINDOW.0 as isize);
            if wanted != style {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, wanted);
            }
        }
    }
}

#[cfg(not(windows))]
fn apply_caret_menu_noactivate_style(_window: &tauri::WebviewWindow) {}

#[cfg(windows)]
fn show_caret_menu_window(window: &tauri::WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_SHOWWINDOW, SW_SHOWNOACTIVATE,
    };
    apply_caret_menu_noactivate_style(window);
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            // Keep the panel above other topmost windows (an always-on-top host)
            // without taking foreground.
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    } else {
        let _ = window.show();
    }
    apply_caret_menu_noactivate_style(window);
}

#[cfg(not(windows))]
fn show_caret_menu_window(window: &tauri::WebviewWindow) {
    let _ = window.show();
}

#[cfg(windows)]
fn hide_caret_menu_window(window: &tauri::WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
    // Keep Tauri's own visibility bookkeeping in sync when it is available.
    let _ = window.hide();
}

#[cfg(not(windows))]
fn hide_caret_menu_window(window: &tauri::WebviewWindow) {
    let _ = window.hide();
}

#[cfg(windows)]
fn set_caret_menu_prompt_style(window: &tauri::WebviewWindow, editing: bool) {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW,
    };
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let mut wanted = (style | WS_EX_TOOLWINDOW.0 as isize) & !(WS_EX_APPWINDOW.0 as isize);
            if editing {
                wanted &= !(WS_EX_NOACTIVATE.0 as isize);
            } else {
                wanted |= WS_EX_NOACTIVATE.0 as isize;
            }
            if wanted != style {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, wanted);
            }
        }
    }
}

#[cfg(not(windows))]
fn set_caret_menu_prompt_style(_window: &tauri::WebviewWindow, _editing: bool) {}

/// Temporarily allow the New prompt field to receive keyboard input. The
/// panel activates only while the writer edits the prompt; ending editing
/// re-asserts the non-activating style and restores the pinned target window.
pub fn set_caret_menu_prompt_editing(app: &AppHandle, active: bool) -> Result<(), String> {
    if !CARET_MENU_VISIBLE.load(Ordering::SeqCst) {
        MENU_PROMPT_EDITING.store(false, Ordering::SeqCst);
        MENU_PROMPT_PREV_HWND.store(0, Ordering::SeqCst);
        return Ok(());
    }
    let window = app
        .get_webview_window("caret-menu")
        .ok_or("The action panel is not open.")?;
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, IsWindow, SetForegroundWindow, SetWindowPos, HWND_TOPMOST,
            SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        };
        if active {
            if MENU_PROMPT_EDITING.swap(true, Ordering::SeqCst) {
                return Ok(());
            }
            let Ok(hwnd) = window.hwnd() else {
                MENU_PROMPT_EDITING.store(false, Ordering::SeqCst);
                return Err("The action panel is unavailable.".to_string());
            };
            unsafe {
                let previous = GetForegroundWindow();
                if !previous.0.is_null() && previous != hwnd {
                    MENU_PROMPT_PREV_HWND.store(previous.0 as isize, Ordering::SeqCst);
                }
            }
            set_caret_menu_prompt_style(&window, true);
            unsafe {
                let _ = SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
                let _ = SetForegroundWindow(hwnd);
            }
        } else {
            MENU_PROMPT_EDITING.store(false, Ordering::SeqCst);
            set_caret_menu_prompt_style(&window, false);
            let previous = MENU_PROMPT_PREV_HWND.swap(0, Ordering::SeqCst);
            if previous != 0 {
                let hwnd = HWND(previous as *mut core::ffi::c_void);
                unsafe {
                    if IsWindow(Some(hwnd)).as_bool() {
                        let _ = SetForegroundWindow(hwnd);
                    }
                }
            }
            if let Ok(hwnd) = window.hwnd() {
                unsafe {
                    let _ = SetWindowPos(
                        hwnd,
                        Some(HWND_TOPMOST),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                    );
                }
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (&window, active);
        MENU_PROMPT_EDITING.store(active, Ordering::SeqCst);
    }
    Ok(())
}

/// The live caret icon window, used only to keep the action panel from covering
/// it when the panel has to flip above the caret.
#[cfg(windows)]
fn caret_icon_window_rect() -> Option<RECT> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowRect};
    let title: Vec<u16> = "Lekhok caret icon\0".encode_utf16().collect();
    let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
    if hwnd.is_null() {
        return None;
    }
    let mut rect = unsafe { std::mem::zeroed::<windows_sys::Win32::Foundation::RECT>() };
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return None;
    }
    Some(RECT {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    })
}

#[cfg(not(windows))]
fn caret_icon_window_rect() -> Option<RECT> {
    None
}

fn place_caret_menu(window: &tauri::WebviewWindow, caret: RECT) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let width = (CARET_MENU_WIDTH * scale).round() as i32;
    let height = (CARET_MENU_HEIGHT * scale).round() as i32;
    let caret_height = (caret.bottom - caret.top).max(0);
    let text_caret = (8..=64).contains(&caret_height);
    let icon = caret_icon_window_rect();
    let mut x = caret.left;
    // Place below the caret and the icon. For an empty field UIA often reports
    // the whole control as a 280 px "caret"; the icon's real rect is the only
    // reliable anchor then.
    let mut y = if text_caret {
        caret
            .bottom
            .max(icon.map(|r| r.bottom).unwrap_or(caret.bottom))
            + 8
    } else {
        icon.map(|r| r.bottom + 8)
            .unwrap_or(caret.top + CARET_ICON_DIAMETER_PX as i32 + 4)
    };
    if let Ok(Some(monitor)) = window.monitor_from_point(caret.left as f64, caret.bottom as f64) {
        let work = monitor.work_area();
        let left = work.position.x;
        let top = work.position.y;
        let right = left + work.size.width as i32;
        let bottom = top + work.size.height as i32;
        x = x.clamp(left, (right - width).max(left));
        if y + height > bottom {
            // Flip above both the caret and the icon so the icon stays
            // clickable for the close gesture.
            y = if text_caret {
                caret.top.min(icon.map(|r| r.top).unwrap_or(caret.top)) - height - 8
            } else {
                icon.map(|r| r.top - height - 8).unwrap_or(caret.top + 4)
            };
        }
        y = y.clamp(top, (bottom - height).max(top));
    }
    let _ = window.set_size(tauri::PhysicalSize::new(width as u32, height as u32));
    let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    trace(format!(
        "caret menu place caret={},{},{},{} size={}x{} at {},{}",
        caret.left, caret.top, caret.right, caret.bottom, width, height, x, y
    ));
}

fn hide_caret_menu(app: &AppHandle) {
    CARET_MENU_VISIBLE.store(false, Ordering::SeqCst);
    let _ = app.emit("lekhok-caret-menu-visibility", false);
    CARET_MENU_LIST_OPEN.store(false, Ordering::SeqCst);
    MENU_KEYS_DOWN.store(0, Ordering::SeqCst);
    MENU_MODIFIERS.store(0, Ordering::SeqCst);
    MENU_CHORD_ARMED.store(true, Ordering::SeqCst);
    if let Ok(mut slot) = MENU_TARGET.lock() {
        *slot = None;
    }
    if let Ok(mut slot) = MENU_SHOW_PAYLOAD.lock() {
        *slot = None;
    }
    uninstall_menu_hook();
    MENU_PROMPT_EDITING.store(false, Ordering::SeqCst);
    MENU_PROMPT_PREV_HWND.store(0, Ordering::SeqCst);
    if let Some(window) = app.get_webview_window("caret-menu") {
        apply_caret_menu_noactivate_style(&window);
        hide_caret_menu_window(&window);
    }
}

pub fn close_caret_menu(app: &AppHandle) {
    // Invalidate an in-flight model result; Esc must not paint later.
    CARET_MENU_GENERATION.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut slot) = MENU_CLOSED_AT.lock() {
        *slot = Some(Instant::now());
    }
    if let Ok(mut slot) = PENDING_MENU_RESULT.lock() {
        *slot = None;
    }
    if let Ok(mut slot) = MENU_FIELD.lock() {
        *slot = None;
    }
    hide_caret_menu(app);
}

enum MenuLookup {
    Field(FocusedField),
    ReadOnlyNeedsSelection,
    Unsupported,
}

fn report_read_only_needs_selection(app: &AppHandle) {
    trace("caret menu: read-only surface needs a selection");
    crate::show_notice_toast(
        app,
        "surface.read-only",
        "warning",
        "This view is read-only. Select text to use actions, then copy the result.",
        "details",
    );
}

#[cfg(windows)]
fn focused_read_only_surface(app: &AppHandle) -> bool {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Accessibility::{
        IUIAutomationTextPattern, IUIAutomationValuePattern, UIA_TextPatternId, UIA_ValuePatternId,
    };
    let _uia_guard = lock_uia_access();
    let Some(automation) = automation() else {
        return false;
    };
    let Ok(element) = (unsafe { automation.GetFocusedElement() }) else {
        return false;
    };
    let Ok(pid) = (unsafe { element.CurrentProcessId() }) else {
        return false;
    };
    if pid as u32 == std::process::id() {
        return false;
    }
    let app_id = process_name(pid as u32).unwrap_or_default();
    if app_id.is_empty()
        || app_disabled(app, &app_id)
        || PrivacyPolicy::default().app_blocked(Some(&app_id))
    {
        return false;
    }
    let name = unsafe { element.CurrentName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let automation_id = unsafe { element.CurrentAutomationId() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let class_name = unsafe { element.CurrentClassName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let field_kind = classify_field_text(&app_id, &name, &automation_id, &class_name);
    if field_kind.is_sensitive()
        || unsafe { element.CurrentIsPassword().ok() }
            .map(|value| value.as_bool())
            .unwrap_or(true)
    {
        return false;
    }
    let hwnd = unsafe { element.CurrentNativeWindowHandle().ok() }.filter(|hwnd| !hwnd.0.is_null());
    let target = hwnd.map(|hwnd| hwnd.0 as isize).unwrap_or(pid as isize);
    let title = window_title(target);
    if crate::site_rules::classify(&app_id, &title, &name, field_kind).blocked {
        return false;
    }
    if let Some(hwnd) = hwnd {
        if native_control_read_only(hwnd) == Some(true) {
            return true;
        }
    }
    if let Some(fg) = foreground_hwnd() {
        let parent = HWND(fg as *mut core::ffi::c_void);
        if native_control_read_only(parent) == Some(true) {
            return true;
        }
        if let Some(child) = find_scintilla_child_deep(parent) {
            if native_control_read_only(child) == Some(true) {
                return true;
            }
        }
    }
    let has_pattern = unsafe {
        element
            .GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
            .is_ok()
            || element
                .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                .is_ok()
    };
    if !has_pattern {
        return false;
    }
    if is_terminal_surface(&app_id, &class_name) {
        return true;
    }
    let access = probe_writable_element(&element, hwnd);
    if access.writable {
        return false;
    }
    // Only an explicit read-only signal is a confirmed read-only surface.
    // `writable-unknown` is a transient/uncertain UIA state on Electron and
    // Chromium wrappers and is handled by the caller's grace window instead of
    // toggling the icon/ghost off on a single poll.
    access.reason == "read-only-field"
}

#[cfg(not(windows))]
fn focused_read_only_surface(_app: &AppHandle) -> bool {
    false
}

fn lookup_menu_field(app: &AppHandle) -> MenuLookup {
    if let Some(field) = read_menu_field()
        .or_else(read_selection_field)
        .or_else(last_surface_field)
    {
        return MenuLookup::Field(field);
    }
    if focused_read_only_surface(app) {
        MenuLookup::ReadOnlyNeedsSelection
    } else {
        MenuLookup::Unsupported
    }
}

/// Toggle the caret action panel from the icon or Ctrl+Shift+Space. The panel
/// stays open until the same control is used again, Esc, or focus moves away.
pub fn toggle_caret_menu(app: &AppHandle) {
    if CARET_MENU_VISIBLE.load(Ordering::SeqCst) {
        close_caret_menu(app);
        return;
    }
    if let Ok(slot) = MENU_CLOSED_AT.lock() {
        if slot
            .as_ref()
            .is_some_and(|at| at.elapsed() < Duration::from_millis(300))
        {
            return;
        }
    }
    let field = match lookup_menu_field(app) {
        MenuLookup::Field(field) => field,
        MenuLookup::ReadOnlyNeedsSelection => {
            report_read_only_needs_selection(app);
            return;
        }
        MenuLookup::Unsupported => {
            trace("caret menu toggle: no focused field");
            crate::show_notice_toast(
                app,
                "surface.unsupported",
                "warning",
                "This field does not expose a text caret. Try another field.",
                "details",
            );
            return;
        }
    };
    if app_disabled(app, &field.app_id)
        || field.field_kind.is_sensitive()
        || PrivacyPolicy::default().app_blocked(Some(&field.app_id))
    {
        trace(format!("caret menu toggle refused for {}", field.app_id));
        return;
    }
    show_caret_menu(app, &field, "keyboard");
}

fn show_caret_menu(app: &AppHandle, field: &FocusedField, open_source: &str) {
    if create_caret_menu(app).is_err() {
        return;
    }
    let Some(window) = app.get_webview_window("caret-menu") else {
        return;
    };
    let selection_chars = field
        .selection
        .as_deref()
        .filter(|text| !menu_text_is_blank(text))
        .map(|text| text.chars().count());
    let has_selection = selection_chars.is_some();
    // A read-only surface is selection-only. Never open a whole-field action
    // panel without selected text.
    if !field.writable && !has_selection {
        return;
    }
    let whole = field.whole_text.as_deref();
    let empty = !has_selection && whole.is_some_and(menu_text_is_blank);
    let field_ready = has_selection || whole.is_some();
    let field_chars = selection_chars.unwrap_or_else(|| {
        whole
            .map(|text| text.chars().count())
            .unwrap_or_else(|| field.line.chars().count())
    });
    let scope = if has_selection {
        "selection"
    } else if empty {
        "empty"
    } else {
        "field"
    };
    CARET_MENU_FIELD_EMPTY.store(empty, Ordering::SeqCst);
    if let Ok(mut slot) = CARET_MENU_APP_ID.lock() {
        *slot = field.app_id.clone();
    }
    CARET_MENU_GENERATION.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut slot) = MENU_FIELD.lock() {
        *slot = Some(field.clone());
    }
    if let Ok(mut slot) = PENDING_MENU_RESULT.lock() {
        *slot = None;
    }
    if let Ok(mut slot) = MENU_TARGET.lock() {
        *slot = Some(MenuTarget {
            pid: foreground_pid().unwrap_or(0),
            app_id: field.app_id.clone(),
        });
    }
    CARET_MENU_VISIBLE.store(true, Ordering::SeqCst);
    let _ = app.emit("lekhok-caret-menu-visibility", true);
    CARET_MENU_LIST_OPEN.store(false, Ordering::SeqCst);
    // Install the temporary key hook before showing the non-activating panel.
    // If Enter/digits arrive immediately after the opening chord, the hook must
    // already be live or the first key is lost to the host app.
    install_menu_hook(app.clone());
    let hook_started = Instant::now();
    while MENU_HOOK.load(Ordering::SeqCst) == 0
        && hook_started.elapsed() < Duration::from_millis(150)
    {
        std::thread::sleep(Duration::from_millis(1));
    }
    let payload = serde_json::json!({
        "appName": app_name(&field.app_id),
        "appId": field.app_id.clone(),
        "ghostMode": ghost_mode_label(&app_style(app, &field.app_id), &prefs(app).length),
        "source": ai_source_label(app),
        "fieldEmpty": empty,
        "fieldChars": field_chars,
        "fieldReady": field_ready,
        "fieldTooLong": field.whole_text_too_long,
        "hasSelection": has_selection,
        "openSource": open_source,
        "scope": scope,
        "selectionChars": selection_chars.unwrap_or(0),
        "charLimit": ai::MAX_INPUT_CHARS,
        "writable": field.writable,
        "theme": theme_name(app),
    });
    if let Ok(mut slot) = CARET_MENU_APP.lock() {
        *slot = app_name(&field.app_id);
    }
    if let Ok(mut slot) = MENU_SHOW_PAYLOAD.lock() {
        *slot = Some(payload.clone());
    }
    let _ = window.emit("lekhok-caret-menu-show", payload);
    if let Some(caret) = field.caret {
        place_caret_menu(&window, caret);
    } else {
        trace("caret menu shown without a caret rectangle");
    }
    MENU_PROMPT_EDITING.store(false, Ordering::SeqCst);
    MENU_PROMPT_PREV_HWND.store(0, Ordering::SeqCst);
    show_caret_menu_window(&window);
    arm_menu_chord_when_released();
    let _ = window.emit("lekhok-caret-menu-reveal", ());
    trace(format!(
        "caret menu shown source={open_source} scope={scope} chars={field_chars} selection={has_selection}"
    ));
}

/// Warm the endpoint on launch when the writer already enabled cloud ghosts.
/// Sends no user text and never runs in incognito or local mode.
fn prewarm_ai(app: &AppHandle) {
    let assist = prefs(app);
    if !assist.ai_on || assist.incognito || assist.ai_source != "remote" {
        return;
    }
    let config = crate::load_ai_config(app);
    if !config.enabled || config.provider != AiProvider::OpenCode {
        return;
    }
    let key = read_ai_key().unwrap_or_default();
    if key.trim().is_empty() {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let started = Instant::now();
        match ai::prewarm(&config, &key) {
            Ok(()) => trace(format!(
                "AI prewarm ok in {}ms",
                started.elapsed().as_millis()
            )),
            Err(error) => {
                trace(format!("AI prewarm skipped: {error}"));
                crate::show_notice_toast(
                    &app,
                    "ai.prewarm",
                    "warning",
                    "Cloud prewarm failed. The first suggestion may be slower; check the proxy or AI settings.",
                    "ai",
                );
            }
        }
    });
}

/// Start the read-only assist loop. It does nothing until the user enables the
/// feature in Settings.
pub fn start(app: &AppHandle) {
    let _ = APP.set(app.clone());
    ensure_ghost_workers(app);
    ensure_local_worker(app);
    prewarm_ai(app);
    let handle = app.clone();
    std::thread::spawn(move || {
        let (enabled, ai_on, language) = settings_snapshot(&handle);
        trace(format!(
            "assist start: enabled={enabled} ai={ai_on} language={language:?} phonetic={}",
            phonetic_active(&handle)
        ));
        let mut last_target: isize = 0;
        let mut last_line = String::new();
        let mut last_suffix = String::new();
        let mut last_context = String::new();
        let mut last_window = String::new();
        let mut last_change = Instant::now();
        let mut stable: u32 = 0;
        let mut learn_prefix = String::new();
        let mut learn_last_line = String::new();
        let mut learn_target: isize = -1;
        let mut learn_app = String::new();
        let mut learn_field_kind = FieldKind::default();
        let mut learn_changed_at = Instant::now();
        let mut learn_dirty = false;
        // Adaptive read cadence: keep the whole loop near TICK when UIA is
        // cheap, and avoid piling a fixed sleep on top of a slow UIA read.
        let mut adaptive_tick = TICK;
        let mut last_valid_read = Instant::now() - GHOST_SURFACE_GRACE;
        let mut last_valid_pid: Option<u32> = None;
        loop {
            std::thread::sleep(adaptive_tick);
            // An accept worker is rewriting the focused field right now.
            // Intermediate delete/paste states must not feed local/AI offers
            // or learning; the final line is read on the next tick.
            if ACCEPTING.load(Ordering::SeqCst) {
                adaptive_tick = TICK;
                continue;
            }
            if !assist_enabled(&handle) {
                if learn_dirty {
                    flush_learned_profile(&handle);
                    learn_dirty = false;
                }
                state().ai_cancel.store(true, Ordering::SeqCst);
                state().proofread_cancel.store(true, Ordering::SeqCst);
                invalidate_local_work();
                if current_offer().is_some() || overlay_dom_visible() {
                    hide(&handle);
                }
                clear_local_cache();
                clear_context(&handle);
                last_target = 0;
                last_line.clear();
                last_suffix.clear();
                last_context.clear();
                last_window.clear();
                stable = 0;
                last_valid_pid = None;
                learn_prefix.clear();
                learn_last_line.clear();
                learn_target = -1;
                learn_app.clear();
                diag_update(|value| {
                    value.enabled = false;
                    value.app_id.clear();
                    value.app_name.clear();
                    value.field_kind.clear();
                    value.reader = "none".into();
                    value.gate = "assist-off".into();
                    value.line_chars = 0;
                    value.has_caret = false;
                    value.exact = false;
                    value.local_offers = 0;
                    value.alternatives = 0;
                    value.active_source.clear();
                    value.ai_state = "off".into();
                    value.proofread_state = "off".into();
                    value.last_hide_reason = "assist-off".into();
                });
                // Nothing to read while disabled; wake slowly instead of
                // polling UIA twenty-five times a second.
                adaptive_tick = Duration::from_millis(250);
                continue;
            }
            // While the writer is in Lekhok's own editor, the OS-wide UIA
            // reader is not useful (own windows are skipped by policy). Avoid
            // the COM read entirely and keep the loop light so typing stays
            // responsive.
            let foreground = foreground_pid();
            let own_window = foreground == Some(std::process::id());
            let foreground_name = if own_window {
                None
            } else {
                foreground.and_then(process_name)
            };
            if let Some(app) = foreground_name
                .as_deref()
                .filter(|app| app_disabled(&handle, app))
            {
                // An opted-out app must never be read or polled at 25 Hz.
                // Clear stale local/AI work and wake slowly until focus moves.
                if learn_dirty {
                    flush_learned_profile(&handle);
                    learn_dirty = false;
                }
                state().ai_cancel.store(true, Ordering::SeqCst);
                state().proofread_cancel.store(true, Ordering::SeqCst);
                invalidate_local_work();
                if current_offer().is_some() || overlay_dom_visible() {
                    hide(&handle);
                }
                clear_local_cache();
                clear_context(&handle);
                last_target = 0;
                last_line.clear();
                last_suffix.clear();
                last_context.clear();
                last_window.clear();
                stable = 0;
                last_valid_pid = None;
                learn_prefix.clear();
                learn_last_line.clear();
                learn_target = -1;
                learn_app.clear();
                let app_id = app.to_string();
                let app_display = app_name(app);
                diag_update(|value| {
                    value.enabled = true;
                    value.app_id = app_id;
                    value.app_name = app_display;
                    value.field_kind.clear();
                    value.reader = "none".into();
                    value.gate = "app-disabled".into();
                    value.line_chars = 0;
                    value.has_caret = false;
                    value.exact = false;
                    value.local_offers = 0;
                    value.alternatives = 0;
                    value.active_source.clear();
                    value.ai_state = "app-disabled".into();
                    value.proofread_state = "app-disabled".into();
                    value.last_hide_reason = "app-disabled".into();
                });
                adaptive_tick = Duration::from_millis(250);
                continue;
            }
            let read_started = Instant::now();
            let field_result = if own_window {
                note_read_issue("own-window");
                None
            } else {
                read_focused_field_poll()
            };
            let read_us = read_started.elapsed().as_micros().min(u64::MAX as u128) as u64;
            let busy = Duration::from_micros(read_us);
            adaptive_tick = if own_window {
                Duration::from_millis(90)
            } else if busy >= TICK {
                Duration::from_millis(8)
            } else {
                TICK.saturating_sub(busy).max(Duration::from_millis(12))
            };
            let Some(field) = field_result else {
                // A transient UIA miss for the same non-sensitive foreground
                // app must not hide a stable ghost or cancel an in-flight model
                // request. Do not extend `last_valid_read` on misses: a truly
                // read-only or unsupported surface still hides once the grace
                // window from the last successful read expires. Confirmed
                // sensitive/refused focus hides immediately.
                let foreground = foreground_pid();
                let pending_work = current_offer().is_some()
                    || state().ai_busy.load(Ordering::SeqCst)
                    || state().proofread_busy.load(Ordering::SeqCst)
                    || local_work_pending()
                    || overlay_dom_visible();
                let within_grace = !own_window
                    && pending_work
                    && last_valid_pid.is_some()
                    && foreground == last_valid_pid
                    && last_valid_read.elapsed() < GHOST_SURFACE_GRACE;
                if within_grace && !focused_field_refused() {
                    diag_update(|value| {
                        value.last_hide_reason = "transient-uia-miss".into();
                    });
                    continue;
                }
                if learn_dirty {
                    flush_learned_profile(&handle);
                    learn_dirty = false;
                }
                state().ai_cancel.store(true, Ordering::SeqCst);
                state().proofread_cancel.store(true, Ordering::SeqCst);
                invalidate_local_work();
                if current_offer().is_some() || overlay_dom_visible() {
                    hide(&handle);
                }
                clear_local_cache();
                clear_context(&handle);
                last_target = 0;
                last_line.clear();
                last_suffix.clear();
                last_context.clear();
                last_window.clear();
                stable = 0;
                last_valid_pid = None;
                learn_prefix.clear();
                learn_last_line.clear();
                learn_target = -1;
                learn_app.clear();
                let reason = last_read_issue();
                diag_update(|value| {
                    value.enabled = true;
                    value.app_id.clear();
                    value.app_name.clear();
                    value.field_kind.clear();
                    value.reader = "none".into();
                    value.gate = if reason.is_empty() {
                        "no-editable-field".into()
                    } else {
                        reason.clone()
                    };
                    value.line_chars = 0;
                    value.has_caret = false;
                    value.exact = false;
                    value.local_offers = 0;
                    value.alternatives = 0;
                    value.active_source.clear();
                    value.last_hide_reason = "no-field".into();
                    value.last_uia_read_us = read_us;
                });
                continue;
            };
            if !field.writable {
                trace("auto path ignored: read-only field");
                if learn_dirty {
                    flush_learned_profile(&handle);
                    learn_dirty = false;
                }
                state().ai_cancel.store(true, Ordering::SeqCst);
                state().proofread_cancel.store(true, Ordering::SeqCst);
                invalidate_local_work();
                if current_offer().is_some() || overlay_dom_visible() {
                    hide(&handle);
                }
                clear_local_cache();
                clear_context(&handle);
                last_target = 0;
                last_line.clear();
                last_suffix.clear();
                last_context.clear();
                last_window.clear();
                stable = 0;
                last_valid_pid = None;
                learn_prefix.clear();
                learn_last_line.clear();
                learn_target = -1;
                learn_app.clear();
                diag_update(|value| {
                    value.enabled = true;
                    value.gate = "read-only".into();
                    value.line_chars = 0;
                    value.has_caret = false;
                    value.exact = false;
                    value.ai_state = "read-only".into();
                    value.proofread_state = "read-only".into();
                    value.last_hide_reason = "not-writable".into();
                    value.last_uia_read_us = read_us;
                });
                continue;
            }
            last_valid_read = Instant::now();
            last_valid_pid = foreground_pid();
            publish_context(&handle, &field);
            remember_app(&field);
            let reader = if field.app_id.eq_ignore_ascii_case("notepad++")
                || field.app_id.eq_ignore_ascii_case("scite")
            {
                "scintilla"
            } else if field.exact {
                "uia-text"
            } else {
                "uia-value"
            };
            let gate = if app_disabled(&handle, &field.app_id) {
                "app-disabled"
            } else if field.field_kind.is_sensitive() {
                "sensitive-field"
            } else {
                "eligible"
            };
            diag_update(|value| {
                value.enabled = true;
                value.app_id = field.app_id.clone();
                value.app_name = app_name(&field.app_id);
                value.field_kind = format!("{:?}", field.field_kind).to_lowercase();
                value.reader = reader.into();
                value.gate = gate.into();
                value.line_chars = field.line.chars().count();
                value.has_caret = field.caret.is_some();
                value.exact = field.exact;
                value.last_uia_read_us = read_us;
            });
            // Keep trailing spaces: they are what tell the engine the writer
            // finished a word and wants the next one. Trimming them turned
            // every pause into a "complete this word" request that usually
            // had no answer.
            let line = field.line.trim_end_matches(['\r', '\n']).to_string();
            let suffix = field.suffix.trim_end_matches(['\r', '\n']).to_string();
            let line_ended_enter = field.line.ends_with(['\r', '\n']);
            // Incremental habit learning: observe newly completed words and
            // short phrases on a pause or sentence punctuation, not only full
            // 4–60 word sentences at the end of a field.
            if field.target != learn_target || field.app_id != learn_app {
                // Focus moved to another field/app: finalize any completed text
                // after the last observed prefix, including a trailing word that
                // had no space/punctuation boundary yet. The same privacy,
                // sensitive-field, accepted-text and sensitive-content guards
                // apply, and accepted/generated text stays out.
                if !learn_app.is_empty()
                    && learn_last_line.starts_with(&learn_prefix)
                    && learn_last_line.len() > learn_prefix.len()
                {
                    let trailing = learn_last_line[learn_prefix.len()..].trim();
                    if !trailing.is_empty() {
                        let _ = learn_typed_chunk_for(
                            &handle,
                            trailing,
                            &learn_app,
                            learn_field_kind,
                            &learn_last_line,
                        );
                    }
                }
                if learn_dirty {
                    flush_learned_profile(&handle);
                    learn_dirty = false;
                }
                learn_target = field.target;
                learn_app = field.app_id.clone();
                learn_field_kind = field.field_kind;
                learn_prefix = line.clone();
                learn_last_line = line.clone();
                learn_changed_at = Instant::now();
            } else if accepted_line_guard(&field.app_id, &line) {
                // The current line still carries recently accepted text
                // (possibly model output). Never learn any chunk from this
                // line; resume on the next line or after the guard expires.
                learn_prefix = line.clone();
                learn_last_line = line.clone();
            } else {
                if line_ended_enter
                    && learn_last_line.starts_with(&learn_prefix)
                    && learn_last_line.len() > learn_prefix.len()
                {
                    // Enter commits the pending word/phrase even when the host
                    // exposes no literal newline in the next focused line.
                    let trailing = learn_last_line[learn_prefix.len()..].trim();
                    if !trailing.is_empty()
                        && learn_typed_chunk_for(
                            &handle,
                            trailing,
                            &field.app_id,
                            field.field_kind,
                            &learn_last_line,
                        )
                    {
                        learn_dirty = true;
                    }
                    learn_prefix = learn_last_line.clone();
                }
                if line != learn_last_line {
                    if !line.starts_with(&learn_prefix) {
                        // A newline/commit or an edit rewrote the observed line.
                        // Finalize the uncommitted tail first so pressing Enter
                        // in another app still feeds self-learning exactly once.
                        if learn_last_line.len() > learn_prefix.len()
                            && learn_last_line.starts_with(&learn_prefix)
                        {
                            let trailing = learn_last_line[learn_prefix.len()..].trim();
                            if !trailing.is_empty()
                                && learn_typed_chunk_for(
                                    &handle,
                                    trailing,
                                    &field.app_id,
                                    field.field_kind,
                                    &learn_last_line,
                                )
                            {
                                learn_dirty = true;
                            }
                        }
                        learn_prefix = line.clone();
                    }
                    learn_last_line = line.clone();
                    learn_changed_at = Instant::now();
                }
                let due = learn_changed_at.elapsed() >= LEARN_IDLE
                    || line.ends_with(['.', '!', '?', '।', '\n', '\r'])
                    || line.ends_with(char::is_whitespace);
                if due {
                    if let Some((candidate, new_prefix)) = learning_delta(&learn_prefix, &line) {
                        learn_prefix = new_prefix;
                        if learn_typed_chunk(&handle, &candidate, &field, &line) {
                            learn_dirty = true;
                        }
                    }
                }
                if learn_dirty
                    && (learn_changed_at.elapsed() >= LEARN_IDLE
                        || line.ends_with(['.', '!', '?', '।']))
                {
                    flush_learned_profile(&handle);
                    learn_dirty = false;
                }
            }
            // A phonetic word is worth converting even when the whole line is
            // still short: "ami " is four characters and must become আমি.
            let phonetic = phonetic_latin(&handle, &line);
            let short_line = line.chars().count() < MIN_CHARS;
            // Known word completions can appear after two characters even on a
            // short line; keep AI out of this path until the line reaches the
            // normal minimum.
            if short_line && !phonetic && !short_completion_probe(&line) {
                invalidate_local_work();
                if current_offer().is_some() || overlay_dom_visible() {
                    clear_offer_keep_window(&handle);
                }
                last_target = field.target;
                last_line = line;
                last_suffix = suffix;
                last_context = field.context.clone();
                last_window = field.window_context.clone();
                last_change = Instant::now();
                stable = 0;
                diag_update(|value| value.last_hide_reason = "short-line".into());
                continue;
            }
            let edit_changed = field.target != last_target
                || line != last_line
                || suffix != last_suffix
                || field.context != last_context;
            let window_changed = field.window_context != last_window;
            if edit_changed || window_changed {
                trace(format!(
                    "field target={} chars={} after={} ctx={} caret={} exact={} app={}",
                    field.target,
                    line.chars().count(),
                    suffix.chars().count(),
                    field.context.chars().count(),
                    field.caret.is_some(),
                    field.exact,
                    field.app_id
                ));
                if edit_changed {
                    last_target = field.target;
                    last_line = line.clone();
                    last_suffix = suffix.clone();
                    last_context = field.context.clone();
                    last_change = Instant::now();
                    stable = 0;
                    invalidate_local_work();
                    state().ai_cancel.store(true, Ordering::SeqCst);
                    state().proofread_cancel.store(true, Ordering::SeqCst);
                    clear_dismissed();
                    let stale = current_offer()
                        .map(|offer| !offer_matches_line(&offer, &line, &suffix))
                        .unwrap_or(false);
                    if stale {
                        // Drop the actionable offer and hook at once, but let
                        // the soon-to-arrive local result replace the painted
                        // ghost instead of blanking it for a frame.
                        clear_shown_state_quiet(&handle);
                    }
                }
                if window_changed {
                    last_window = field.window_context.clone();
                    // Automatic ghost/proofread no longer use window_context
                    // as a reference, so a background page repaint must not
                    // cancel an in-flight request or drop a valid AI offer.
                    // Only a changed focused line/suffix/app/target cancels.
                    trace("window context changed; active suggestion kept");
                }
                if edit_changed {
                    diag_update(|value| value.last_hide_reason = "line-changed".into());
                }
            }
            stable = stable.saturating_add(1);
            if stable < STABLE_TICKS {
                continue;
            }
            let missing = current_offer()
                .map(|offer| !offer_matches_line(&offer, &line, &suffix))
                .unwrap_or(true);
            let ghost_idle = ghost_paint_idle(&prefs(&handle).delay);
            let local_quiet = last_change.elapsed() >= ghost_idle;
            // Optimistic Tier 0: enqueue local work on the first observed
            // changed snapshot instead of waiting for the AI idle delay. The
            // latest-wins worker paints at once; only the automatic model pass
            // waits for `local_quiet`.
            if missing {
                if dismissed_for(&line) {
                    diag_update(|value| value.last_hide_reason = "dismissed".into());
                    hide_stale_dom(&handle);
                    continue;
                }
                let probe = local_snapshot_fingerprint(
                    &handle,
                    &field.app_id,
                    field.target,
                    &line,
                    &suffix,
                    &field.context,
                    field.exact,
                    field.field_kind,
                );
                if let Some(cached) = local_cache_get(probe) {
                    diag_update(|value| {
                        value.local_cache_hits = value.local_cache_hits.saturating_add(1);
                    });
                    if cached.is_empty() {
                        hide_stale_dom(&handle);
                    } else {
                        let started = Instant::now();
                        let shown = present_local_offers(
                            &handle,
                            cached,
                            field.caret,
                            field.font_px,
                            field.font_style.clone(),
                            field.dark,
                            None,
                        );
                        let elapsed_us = started.elapsed().as_micros().min(u64::MAX as u128) as u64;
                        diag_update(|value| {
                            value.last_local_us = elapsed_us;
                            value.last_local_build_us = 0;
                        });
                        if !shown {
                            hide_stale_dom(&handle);
                        }
                    }
                } else if local_work_for(probe) {
                    // The latest-wins worker already owns this exact snapshot;
                    // leave the loop free to read the next keystroke.
                } else {
                    queue_local_job(
                        &handle,
                        probe,
                        &line,
                        &suffix,
                        field.caret,
                        field.font_px,
                        field.font_style.clone(),
                        field.dark,
                        field.exact,
                        &field.app_id,
                        field.target,
                        &field.context,
                        field.field_kind,
                    );
                }
            }
            // The hook is removed on every hide. If an offer is visible but
            // the handle was lost to an unwinding hook thread, reinstall it
            // so the next accept key is never swallowed by the host app.
            if current_offer().is_some() {
                install_hook(handle.clone());
            }
            // A phonetic Latin line is unfinished Bengali. Sending it to a
            // model would put English words back at the caret, which is the
            // one thing phonetic mode must never show. Short lines keep only
            // the immediate learned completion probe (AI is not called here).
            if !phonetic && !short_line {
                let ai_idle = last_change.elapsed();
                if should_request_auto_ai(local_quiet, current_offer().is_some())
                    && !local_work_pending()
                {
                    // One correction-aware Assist request returns span fixes
                    // and the continuation based on the corrected text.
                    maybe_ai(&handle, &field, ai_idle);
                } else {
                    // Opt-in parallel AI pass: local fixes stay primary, while
                    // the combined Assist answer may add non-overlapping AI fix
                    // chips and cache the continuation for the corrected line.
                    // It runs off the input path; typing cancels and drops it.
                    if !local_work_pending() && prefs(&handle).parallel_proofread {
                        maybe_ai(&handle, &field, ai_idle);
                    }
                    if current_offer().is_some() {
                        // Local learned/dictionary/fix suggestion won the
                        // snapshot; wait for an explicit action or a local miss.
                        diag_update(|value| value.ai_state = "local-first".into());
                    } else if local_work_pending() {
                        diag_update(|value| value.ai_state = "local-resolving".into());
                    }
                }
            }
        }
    });
}

fn icon_accent(name: &str, dark: bool) -> Rgb {
    match name {
        "slate" => Rgb::new(100, 116, 139),
        "blue" => Rgb::new(59, 130, 246),
        "teal" => Rgb::new(20, 184, 166),
        "green" => Rgb::new(34, 197, 94),
        "amber" => Rgb::new(245, 158, 11),
        "violet" => Rgb::new(139, 92, 246),
        "rose" => Rgb::new(244, 63, 94),
        _ if dark => Rgb::new(56, 189, 248),
        _ => Rgb::new(37, 99, 235),
    }
}

/// Anchor the native icon above the caret, centered horizontally on the caret.
/// `IconPlacement` adds its own side gap to the preferred x, so subtract that
/// gap and half the icon diameter here.
fn caret_icon_anchor(caret: RECT, dpi: Dpi) -> Point {
    let lift = dpi.scale(CARET_ICON_LIFT_PX).unwrap_or(CARET_ICON_LIFT_PX) as i32;
    let diameter = dpi
        .scale(CARET_ICON_DIAMETER_PX)
        .unwrap_or(CARET_ICON_DIAMETER_PX) as i32;
    let gap = dpi.scale(CARET_ICON_GAP_PX).unwrap_or(CARET_ICON_GAP_PX) as i32;
    Point::new(
        caret.left.saturating_sub(diameter / 2 + gap),
        caret.top.saturating_sub(lift),
    )
}

/// Start the metadata-only caret icon. It never reads field text; clicking it
/// opens the same explicit AI Assist panel as Ctrl+Alt+A.
pub fn start_caret_icon(app: &AppHandle) {
    let (icon, events) = match CaretIcon::new(CaretIconConfig {
        options: lekhok_caret_icon::IconOptions {
            logical_diameter_px: 28,
            logical_gap_px: 18,
        },
        ..CaretIconConfig::default()
    }) {
        Ok(pair) => pair,
        Err(error) => {
            eprintln!("caret AI icon unavailable: {error}");
            return;
        }
    };
    let _ = CARET_ICON.set(Mutex::new(Some(icon)));

    let event_app = app.clone();
    std::thread::spawn(move || {
        for event in events {
            if event == IconEvent::Clicked {
                trace("caret icon clicked");
                if CARET_MENU_VISIBLE.load(Ordering::SeqCst) {
                    close_caret_menu(&event_app);
                    continue;
                }
                // A selection is a first-class action surface. If UIA briefly
                // reports our own window or no focused element, fall back to
                // the last surface the icon observed for the same popup.
                let field = match lookup_menu_field(&event_app) {
                    MenuLookup::Field(field) => field,
                    MenuLookup::ReadOnlyNeedsSelection => {
                        report_read_only_needs_selection(&event_app);
                        continue;
                    }
                    MenuLookup::Unsupported => {
                        hide_caret_icon();
                        crate::show_notice_toast(
                            &event_app,
                            "surface.unsupported",
                            "warning",
                            "This field does not expose a text caret. Try another field.",
                            "details",
                        );
                        continue;
                    }
                };
                if app_disabled(&event_app, &field.app_id) {
                    crate::show_notice_toast(
                        &event_app,
                        "app.disabled",
                        "warning",
                        "Suggestions are off for this app. Enable it in Settings → Apps.",
                        "apps",
                    );
                }
                let allowed = !app_disabled(&event_app, &field.app_id)
                    && !field.field_kind.is_sensitive()
                    && !PrivacyPolicy::default().app_blocked(Some(&field.app_id));
                if !allowed {
                    trace(format!("caret menu refused for {}", field.app_id));
                    hide_caret_icon();
                    continue;
                }
                show_caret_menu(&event_app, &field, "mouse");
            }
        }
    });

    let handle = app.clone();
    std::thread::spawn(move || {
        let mut last_surface: Option<CaretSurface> = None;
        let mut last_seen = Instant::now();
        let mut icon_visible = false;
        let mut last_appearance: Option<Appearance> = None;
        let mut last_accent: Option<Rgb> = None;
        let mut last_placement: Option<IconPlacement> = None;
        let mut last_none_pid: Option<u32> = None;
        let mut last_none_at = Instant::now() - SURFACE_BACKOFF;
        let mut read_only_since: Option<Instant> = None;
        loop {
            // 60 ms keeps the icon on the caret between keystrokes without
            // pinning a CPU core; the UIA read itself is the expensive part.
            std::thread::sleep(Duration::from_millis(60));
            if !floating_ai_enabled(&handle) {
                trace("caret icon disabled by settings");
                hide_caret_icon();
                note_icon_state(false, "icon-off");
                close_caret_menu(&handle);
                last_surface = None;
                last_placement = None;
                icon_visible = false;
                if let Ok(mut slot) = LAST_SURFACE.lock() {
                    *slot = None;
                }
                read_only_since = None;
                std::thread::sleep(Duration::from_millis(190));
                continue;
            }
            if foreground_pid() == Some(std::process::id()) {
                // Own editor/window: skip the expensive UIA read and let the
                // caret icon stay hidden while we call attention to it.
                hide_caret_icon();
                note_icon_state(false, "own-window");
                last_surface = None;
                last_placement = None;
                icon_visible = false;
                read_only_since = None;
                std::thread::sleep(Duration::from_millis(80));
                continue;
            }
            let surface = match read_caret_surface(false) {
                Some(surface) => {
                    read_only_since = None;
                    last_surface = Some(surface.clone());
                    last_seen = Instant::now();
                    last_none_pid = None;
                    if let Ok(mut slot) = LAST_SURFACE.lock() {
                        *slot = Some(surface.clone());
                    }
                    surface
                }
                None => {
                    // The caret menu is a non-activating window, but showing it
                    // can transiently make UIA report our own process or no
                    // focused element. While the panel is open, keep it pinned
                    // to its target; close it only when the foreground moves to
                    // a different app or focus lands on a refused field.
                    let menu_open = CARET_MENU_VISIBLE.load(Ordering::SeqCst);
                    if menu_open {
                        let target = MENU_TARGET.lock().ok().and_then(|slot| slot.clone());
                        let fg = foreground_pid();
                        let target_lost = target
                            .as_ref()
                            .is_some_and(|target| menu_target_lost(target.pid, fg));
                        if !target_lost {
                            if focused_field_refused() {
                                trace("caret menu closed: focused field is refused");
                                close_caret_menu(&handle);
                            } else {
                                // Keep the icon at its last placement; a
                                // transient UIA miss must not close the panel.
                                continue;
                            }
                        } else {
                            if let Some(target) = target.as_ref() {
                                trace(format!(
                                    "caret menu closed: foreground changed from {}",
                                    target.app_id
                                ));
                            }
                            close_caret_menu(&handle);
                        }
                    }
                    let confirmed_read_only = focused_read_only_surface(&handle);
                    if confirmed_read_only {
                        let same_app = last_surface.as_ref().is_some_and(|surface| {
                            foreground_app_id()
                                .is_some_and(|app| app.eq_ignore_ascii_case(&surface.app_id))
                        });
                        let hide_now = !same_app
                            || read_only_should_hide(
                                &mut read_only_since,
                                Instant::now(),
                                true,
                                READ_ONLY_CONFIRM,
                            );
                        if hide_now {
                            if ICON_VISIBLE.load(Ordering::SeqCst) {
                                trace("caret icon hidden: focused surface is read-only");
                            }
                            hide_caret_icon();
                            note_icon_state(false, "read-only-surface");
                            last_surface = None;
                            last_placement = None;
                            icon_visible = false;
                            read_only_since = None;
                            if let Ok(mut slot) = LAST_SURFACE.lock() {
                                *slot = None;
                            }
                            continue;
                        }
                    } else {
                        read_only_since = None;
                    }
                    match last_surface.clone() {
                        Some(cached) if last_seen.elapsed() < SURFACE_GRACE => cached,
                        _ => {
                            // Unsupported surfaces (custom-drawn apps, canvas
                            // panes, menus) can report no editable pattern at
                            // all. Back off on the same foreground process
                            // instead of polling it at 60 ms and flickering.
                            let fg = foreground_pid();
                            if fg.is_some()
                                && fg == last_none_pid
                                && last_none_at.elapsed() < SURFACE_BACKOFF
                            {
                                std::thread::sleep(SURFACE_BACKOFF);
                                continue;
                            }
                            last_none_pid = fg;
                            last_none_at = Instant::now();
                            if ICON_VISIBLE.load(Ordering::SeqCst) {
                                trace("caret icon has no eligible focused surface");
                            }
                            hide_caret_icon();
                            note_icon_state(false, "no-eligible-surface");
                            last_surface = None;
                            last_placement = None;
                            icon_visible = false;
                            read_only_since = None;
                            continue;
                        }
                    }
                }
            };
            let app_allowed = !app_disabled(&handle, &surface.app_id)
                && !PrivacyPolicy::default().app_blocked(Some(&surface.app_id));
            if CARET_MENU_VISIBLE.load(Ordering::SeqCst) {
                let target = MENU_TARGET.lock().ok().and_then(|slot| slot.clone());
                let target_lost = target
                    .as_ref()
                    .is_some_and(|target| menu_target_lost(target.pid, foreground_pid()));
                let menu_app = CARET_MENU_APP_ID
                    .lock()
                    .map(|value| value.clone())
                    .unwrap_or_default();
                let same_app = menu_app.eq_ignore_ascii_case(&surface.app_id);
                if target_lost || (same_app && (!app_allowed || surface.field_kind.is_sensitive()))
                {
                    trace("caret menu closed: target or eligibility changed");
                    close_caret_menu(&handle);
                } else {
                    // The panel is anchored and pinned. Ignore transient UIA
                    // surfaces (including our own panel) so a transient focus
                    // read cannot hide the popup or drag the icon away.
                    continue;
                }
            }
            if app_disabled(&handle, &surface.app_id) {
                hide_caret_icon();
                note_icon_state(false, "app-disabled");
                last_placement = None;
                icon_visible = false;
                continue;
            }
            if surface.field_kind.is_sensitive() {
                hide_caret_icon();
                note_icon_state(false, "sensitive-field");
                last_placement = None;
                icon_visible = false;
                continue;
            }
            if !surface.writable {
                hide_caret_icon();
                note_icon_state(false, "read-only-surface");
                last_surface = None;
                last_placement = None;
                icon_visible = false;
                if let Ok(mut slot) = LAST_SURFACE.lock() {
                    *slot = None;
                }
                continue;
            }
            let Some((work_area, dpi)) = monitor_geometry(surface.caret) else {
                hide_caret_icon();
                note_icon_state(false, "monitor-unavailable");
                icon_visible = false;
                last_placement = None;
                continue;
            };
            let placement = IconPlacement {
                anchor: caret_icon_anchor(surface.caret, dpi),
                work_area,
                reserved: assist_reserved(&handle),
                dpi,
                eligibility: VisibilityEligibility {
                    assistant_enabled: true,
                    caret_known: true,
                    app_allowed,
                    sensitive: surface.field_kind.is_sensitive(),
                },
            };
            let appearance = if surface.dark {
                Appearance::Dark
            } else {
                Appearance::Light
            };
            let accent = icon_accent(&prefs(&handle).ghost_color, surface.dark);
            let placement_moved = last_placement.map_or(true, |previous| {
                previous.eligibility != placement.eligibility
                    || previous.dpi != placement.dpi
                    || previous.work_area != placement.work_area
                    || (previous.anchor.x - placement.anchor.x).abs() > 2
                    || (previous.anchor.y - placement.anchor.y).abs() > 2
            });
            if let Some(slot) = CARET_ICON.get() {
                if let Ok(icon) = slot.lock() {
                    if let Some(icon) = icon.as_ref() {
                        if last_appearance != Some(appearance) {
                            let _ = icon.set_appearance(appearance);
                            last_appearance = Some(appearance);
                        }
                        if last_accent != Some(accent) {
                            let _ = icon.set_accent(accent);
                            last_accent = Some(accent);
                        }
                        if icon_visible && !placement_moved {
                            // Same resolved anchor/eligibility: avoid a
                            // SetWindowPos storm and the visual jitter it causes.
                            continue;
                        }
                        let placed = if icon_visible {
                            icon.update_position(placement)
                        } else {
                            icon.show_at(placement)
                        };
                        match placed {
                            Ok(()) => {
                                icon_visible = true;
                                last_placement = Some(placement);
                                if !ICON_VISIBLE.load(Ordering::SeqCst) {
                                    note_icon_state(true, "visible");
                                }
                            }
                            Err(error) => {
                                icon_visible = false;
                                last_placement = None;
                                note_icon_state(false, "placement-failed");
                                trace(format!("caret icon placement failed: {error}"));
                            }
                        }
                    }
                }
            }
        }
    });
}

fn assist_reserved(app: &AppHandle) -> Option<IconRect> {
    if current_offer().is_none() {
        return None;
    }
    let window = app.get_webview_window("assist")?;
    if !assist_window_is_visible(&window) {
        return None;
    }
    let position = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    Some(IconRect::new(
        position.x,
        position.y,
        size.width as i32,
        size.height as i32,
    ))
}

fn current_offer() -> Option<Offer> {
    state().shown.lock().ok().and_then(|slot| {
        slot.as_ref()
            .and_then(|shown| shown.offers.get(shown.index).cloned())
    })
}

/// The offer painted at the moment the accept key went down. Freezing here
/// keeps a streaming AI repaint from changing what Tab inserts.
struct FrozenAccept(Option<Offer>);
static PENDING_ACCEPT: Mutex<Option<FrozenAccept>> = Mutex::new(None);

fn freeze_accept() {
    let offer = state().shown.lock().ok().and_then(|slot| {
        slot.as_ref()
            .and_then(|shown| shown.offers.get(shown.index).cloned())
    });
    trace(format!("freeze accept offer={}", offer.is_some()));
    if let Ok(mut slot) = PENDING_ACCEPT.lock() {
        *slot = Some(FrozenAccept(offer));
    }
    state().ai_cancel.store(true, Ordering::SeqCst);
    state().proofread_cancel.store(true, Ordering::SeqCst);
}

fn take_frozen_accept() -> Option<FrozenAccept> {
    PENDING_ACCEPT.lock().ok().and_then(|mut slot| slot.take())
}

fn take_offer() -> Option<Offer> {
    let shown = state().shown.lock().ok()?.take()?;
    shown.offers.get(shown.index).cloned()
}

fn emit_assist_hide(app: &AppHandle) {
    let was_visible = state().dom_visible.swap(false, Ordering::SeqCst);
    if was_visible {
        if let Some(window) = app.get_webview_window("assist") {
            let _ = window.emit("lekhok-assist-hide", ());
        }
    }
    if let Ok(mut slot) = state().last_payload.lock() {
        *slot = None;
    }
}

/// Hide a quiet-cleared stale DOM ghost without touching an in-flight AI
/// request's generation or clearing the shared local snapshot cache.
fn hide_stale_dom(app: &AppHandle) {
    if overlay_dom_visible() {
        emit_assist_hide(app);
        uninstall_hook();
    }
}

fn clear_shown_state_impl(app: &AppHandle, hide_dom: bool) {
    if let Ok(mut slot) = PENDING_ACCEPT.lock() {
        *slot = None;
    }
    state().ai_cancel.store(true, Ordering::SeqCst);
    state().proofread_cancel.store(true, Ordering::SeqCst);
    if let Ok(mut slot) = state().shown.lock() {
        *slot = None;
    }
    state().generation.fetch_add(1, Ordering::SeqCst);
    invalidate_local_work();
    set_ghost_phase(GhostPhase::Idle);
    if hide_dom {
        emit_assist_hide(app);
    }
}

fn clear_shown_state(app: &AppHandle) {
    clear_shown_state_impl(app, true);
}

/// Clear the actionable offer and remove the hook immediately, but keep the
/// already-painted overlay pixels until the replacement local result (or an
/// explicit empty result) arrives. This prevents a blank frame between keys.
fn clear_shown_state_quiet(app: &AppHandle) {
    clear_shown_state_impl(app, false);
    uninstall_hook();
}

fn hide(app: &AppHandle) {
    clear_shown_state(app);
    clear_local_cache();
    if let Some(window) = app.get_webview_window("assist") {
        hide_assist_window(&window);
    }
    uninstall_hook();
}

/// Drop the stale offer content immediately while keeping a mapped transparent
/// overlay in place for the same eligible field. This avoids a native hide/show
/// flash on every keystroke; the keyboard hook is still removed immediately.
fn clear_offer_keep_window(app: &AppHandle) {
    clear_shown_state(app);
    uninstall_hook();
}

fn dismiss(app: &AppHandle) {
    if let Ok(mut metrics) = state().metrics.lock() {
        metrics.record_dismissed();
    }
    if let Some(offer) = current_offer() {
        if let Ok(mut slot) = state().dismissed.lock() {
            *slot = offer.base.trim_end().to_string();
        }
    }
    hide(app);
    set_ghost_phase(GhostPhase::Dismissed);
}

/// True while the writer has dismissed the ghost for this exact line. The
/// assist loop must not repaint it on the next tick; a text or caret change
/// clears the marker first.
fn dismissed_for(line: &str) -> bool {
    state()
        .dismissed
        .lock()
        .map(|slot| !slot.is_empty() && slot.as_str() == line.trim_end())
        .unwrap_or(false)
}

fn clear_dismissed() {
    if let Ok(mut slot) = state().dismissed.lock() {
        slot.clear();
    }
}

/// The inline ghost line: the text that would be added after the caret.
/// It only exists when the suggestion keeps everything already typed, so the
/// grey text can sit exactly where the next character would go. A suggestion
/// that rewrites earlier words returns no ghost and is offered as a fix key.
fn ghost_text(offer: &Offer) -> (String, bool) {
    // At a mid-line caret the real text after the caret already occupies the
    // space a ghost would paint. Show the exact change instead, so accepting
    // is never a surprise.
    if !offer.suffix.trim().is_empty() {
        return (String::new(), true);
    }
    let base = offer.base.trim_end();
    // Keep the trailing separator space that accepting types; the preview and
    // accepted text must be identical strings.
    let replacement = offer.replacement.as_str();
    let base_chars = base.chars().count();
    let replaced: Vec<char> = replacement.chars().collect();
    if replaced.len() > base_chars {
        let head: String = replaced[..base_chars].iter().collect();
        if head == base || head.eq_ignore_ascii_case(base) {
            let tail: String = replaced[base_chars..].iter().collect();
            if !tail.trim().is_empty() {
                // The offer itself was already clamped to the writer's chosen
                // length, so what is drawn is exactly what accepting types.
                return (tail, false);
            }
        }
    }
    (String::new(), true)
}

/// Trim a pure continuation so it ends on a word boundary within `limit`
/// characters. A replacement that rewrites earlier text is left alone: cutting
/// a correction would turn it into a different, wrong sentence.
fn clamp_continuation(base: &str, replacement: &str, limit: usize) -> String {
    let base_trim = base.trim_end();
    if !replacement.starts_with(base_trim) {
        return replacement.to_string();
    }
    let base_chars = base_trim.chars().count();
    if replacement.chars().count() <= base_chars + limit {
        return replacement.to_string();
    }
    // Cut after the last whitespace that fits inside the budget, so the drawn
    // tail ends on a whole word. With no whitespace at all, a hard cut is the
    // only option (the field itself may not allow a longer line).
    let mut best_end: Option<usize> = None;
    let mut count = 0;
    for (index, ch) in replacement.char_indices() {
        count += 1;
        if count > base_chars + limit {
            break;
        }
        if ch.is_whitespace() && count > base_chars {
            best_end = Some(index);
        }
    }
    let end = best_end.unwrap_or_else(|| {
        replacement
            .char_indices()
            .nth(base_chars + limit)
            .map(|(index, _)| index)
            .unwrap_or(replacement.len())
    });
    replacement[..end].trim_end().to_string()
}

/// One short, human-readable summary of what accepting will change, e.g.
/// `dont → doesn't` or `+ back to you`. It is built from the same two strings
/// that `replacement_plan` uses to type, so the preview cannot disagree with
/// the result.
fn change_label(base: &str, replacement: &str) -> String {
    let before: Vec<&str> = base.split_whitespace().collect();
    let after: Vec<&str> = replacement.split_whitespace().collect();
    if before == after {
        return String::new();
    }
    let cap = |text: &str| -> String { text.chars().take(32).collect() };
    // The last changed token is the one nearest the caret, which is the change
    // the writer just made or asked for. Naming it avoids a whole-line label
    // when only one word differs.
    let common = before.len().min(after.len());
    let mut changed = None;
    for index in 0..common {
        if before[index] != after[index] {
            changed = Some(index);
        }
    }
    if let Some(index) = changed {
        return format!("{} → {}", cap(before[index]), cap(after[index]));
    }
    if after.len() > before.len() {
        return format!("+ {}", cap(&after[before.len()..].join(" ")));
    }
    if before.len() > after.len() {
        return format!("− {}", cap(&before[after.len()..].join(" ")));
    }
    String::new()
}

/// Character span in `base` that a fix replaces. Trailing/leading shared
/// characters are trimmed so a typo chip anchors over the wrong word, not the
/// whole line. Pure and shared with the editor's span alignment.
fn changed_span_chars(base: &str, replacement: &str) -> Option<(usize, usize)> {
    if base == replacement {
        return None;
    }
    let before: Vec<char> = base.chars().collect();
    let after: Vec<char> = replacement.chars().collect();
    let mut prefix = 0usize;
    while prefix < before.len() && prefix < after.len() && before[prefix] == after[prefix] {
        prefix += 1;
    }
    let mut suffix = 0usize;
    while suffix < before.len() - prefix
        && suffix < after.len() - prefix
        && before[before.len() - 1 - suffix] == after[after.len() - 1 - suffix]
    {
        suffix += 1;
    }
    let end = before.len().saturating_sub(suffix);
    // Anchor over the whole corrected word when the edit is inside a word.
    let is_word = |ch: char| {
        ch.is_alphanumeric()
            || ('\u{0980}'..='\u{09FF}').contains(&ch)
            || ch == '\''
            || ch == '\u{2019}'
    };
    let mut start = prefix;
    if start >= end {
        // Pure insertion (for example `a` → `an`) changes no base character;
        // anchor the adjacent word so the chip still sits over its span.
        if start > 0 && is_word(before[start - 1]) {
            while start > 0 && is_word(before[start - 1]) {
                start -= 1;
            }
            let mut stop = end;
            while stop < before.len() && is_word(before[stop]) {
                stop += 1;
            }
            return Some((start, stop));
        }
        if end < before.len() && is_word(before[end]) {
            let mut stop = end;
            while stop < before.len() && is_word(before[stop]) {
                stop += 1;
            }
            return Some((start, stop));
        }
        return None;
    }
    let mut end = end;
    if before[start..end].iter().any(|ch| is_word(*ch)) {
        while start > 0 && is_word(before[start - 1]) {
            start -= 1;
        }
        while end < before.len() && is_word(before[end]) {
            end += 1;
        }
    }
    Some((start, end))
}

fn chip_box_width(label_chars: usize, font_px: f64, scale: f64) -> i32 {
    let width = ((label_chars as f64 + 10.0) * font_px * 0.62 + 28.0) * scale;
    width.clamp(84.0 * scale, 440.0 * scale).round() as i32
}

fn clamp_chip_rect(mut rect: RECT, work: Option<(i32, i32, i32, i32)>) -> RECT {
    if let Some((left, top, right, bottom)) = work {
        let width = (rect.right - rect.left).max(1);
        let height = (rect.bottom - rect.top).max(1);
        let margin = 4;
        let max_left = (right - margin - width).max(left + margin);
        let max_top = (bottom - margin - height).max(top + margin);
        let x = rect.left.clamp(left + margin, max_left);
        let y = rect.top.clamp(top + margin, max_top);
        rect = RECT {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        };
    }
    rect
}

/// Pure chip layout: center each chip above its UIA span rect (or fallback to
/// the caret/ghost position), stack overlapping neighbors into extra lanes,
/// and clamp every chip inside its monitor work area. Inputs/outputs are
/// physical screen pixels.
fn layout_chip_boxes(
    anchors: &[Option<RECT>],
    labels_chars: &[usize],
    fallback: RECT,
    font_px: f64,
    scale: f64,
    works: &[Option<(i32, i32, i32, i32)>],
    gap: i32,
) -> Vec<RECT> {
    let height = ((font_px * 1.8).max(20.0) * scale).round() as i32;
    let mut placed: Vec<RECT> = Vec::new();
    let mut out = Vec::with_capacity(anchors.len());
    for (index, anchor) in anchors.iter().enumerate() {
        let label_chars = labels_chars.get(index).copied().unwrap_or(4);
        let width = chip_box_width(label_chars, font_px, scale);
        let work = works.get(index).copied().flatten();
        let (base_left, anchor_top, anchor_bottom) = match anchor {
            Some(rect) => {
                let center = rect.left + (rect.right - rect.left) / 2;
                (
                    center - width / 2,
                    rect.top - height - gap,
                    rect.bottom + gap,
                )
            }
            None => (
                fallback.left,
                fallback.top - height - gap,
                fallback.bottom + gap,
            ),
        };
        let mut chosen = None;
        // Prefer lanes above the span; if there is no room above (top edge),
        // try lanes just below so neighboring chips never overlap.
        for lane in 0..8 {
            let top = if lane < 4 {
                anchor_top - lane * (height + gap)
            } else {
                anchor_bottom + (lane - 4) * (height + gap)
            };
            let candidate = clamp_chip_rect(
                RECT {
                    left: base_left,
                    top,
                    right: base_left + width,
                    bottom: top + height,
                },
                work,
            );
            let overlaps = placed.iter().any(|other| {
                candidate.left < other.right + gap
                    && other.left < candidate.right + gap
                    && candidate.top < other.bottom + gap
                    && other.top < candidate.bottom + gap
            });
            if !overlaps {
                chosen = Some(candidate);
                break;
            }
        }
        let rect = chosen.unwrap_or_else(|| {
            clamp_chip_rect(
                RECT {
                    left: base_left,
                    top: anchor_top,
                    right: base_left + width,
                    bottom: anchor_top + height,
                },
                work,
            )
        });
        placed.push(rect);
        out.push(rect);
    }
    out
}

#[cfg(windows)]
fn display_work_area(x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    unsafe {
        let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        if monitor.is_invalid() {
            return None;
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return None;
        }
        Some((
            info.rcWork.left,
            info.rcWork.top,
            info.rcWork.right,
            info.rcWork.bottom,
        ))
    }
}

#[cfg(not(windows))]
fn display_work_area(_x: i32, _y: i32) -> Option<(i32, i32, i32, i32)> {
    None
}

fn work_area_for_anchor(anchor: Option<RECT>, fallback: RECT) -> Option<(i32, i32, i32, i32)> {
    let rect = anchor.unwrap_or(fallback);
    display_work_area((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2)
}

/// Build anchored fix chips for all fix offers in the same ranked list.
/// UIA TextRange bounding rectangles are read only on this display path, never
/// from pixels or in the background, and fall back to the caret when a
/// provider exposes no range geometry.
fn build_chips(offers: &[Offer]) -> Vec<ChipSpec> {
    let mut pending: Vec<(usize, String, String, (usize, usize))> = Vec::new();
    for (index, offer) in offers.iter().enumerate() {
        if !ghost_text(offer).1 {
            continue;
        }
        let Some(span) = changed_span_chars(&offer.base, &offer.replacement) else {
            continue;
        };
        let label = change_label(&offer.base, &offer.replacement);
        if label.is_empty() {
            continue;
        }
        pending.push((index, label, source_label(offer.origin).to_string(), span));
    }
    if pending.is_empty() {
        return Vec::new();
    }
    let first_offer = offers.get(pending[0].0);
    let base = first_offer.map(|offer| offer.base.as_str()).unwrap_or("");
    let app_id = first_offer.map(|offer| offer.app_id.as_str()).unwrap_or("");
    let spans: Vec<(usize, usize)> = pending.iter().map(|entry| entry.3).collect();
    let anchors = read_fix_span_rects(base, app_id, &spans);
    pending
        .into_iter()
        .enumerate()
        .map(|(index, (offer_index, label, source, _))| ChipSpec {
            offer_index,
            label,
            source,
            anchor: anchors.get(index).copied().flatten(),
        })
        .collect()
}

#[cfg(windows)]
fn read_fix_span_rects(
    base: &str,
    expected_app: &str,
    spans: &[(usize, usize)],
) -> Vec<Option<RECT>> {
    use windows::Win32::UI::Accessibility::{
        IUIAutomationTextPattern, TextPatternRangeEndpoint_End, TextPatternRangeEndpoint_Start,
        TextUnit_Character, UIA_TextPatternId,
    };
    let _uia_guard = lock_uia_access();
    let mut out = vec![None; spans.len()];
    if spans.is_empty() {
        return out;
    }
    let Some(automation) = automation() else {
        return out;
    };
    let Ok(element) = (unsafe { automation.GetFocusedElement() }) else {
        return out;
    };
    let Ok(pid) = (unsafe { element.CurrentProcessId() }) else {
        return out;
    };
    if pid as u32 == std::process::id() {
        return out;
    }
    if !expected_app.is_empty()
        && process_name(pid as u32).is_some_and(|name| !name.eq_ignore_ascii_case(expected_app))
    {
        return out;
    }
    if unsafe { element.CurrentIsPassword().ok() }
        .map(|value| value.as_bool())
        .unwrap_or(true)
    {
        return out;
    }
    let Ok(pattern) =
        (unsafe { element.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) })
    else {
        return out;
    };
    let Ok(selection) = (unsafe { pattern.GetSelection() }) else {
        return out;
    };
    if unsafe { selection.Length().ok() } != Some(1) {
        return out;
    }
    let Ok(caret) = (unsafe { selection.GetElement(0) }) else {
        return out;
    };
    if unsafe {
        caret
            .CompareEndpoints(
                TextPatternRangeEndpoint_Start,
                &caret,
                TextPatternRangeEndpoint_End,
            )
            .ok()
    } != Some(0)
    {
        return out;
    }
    let base_chars = base.chars().count();
    for (slot, &(start, end)) in out.iter_mut().zip(spans) {
        if start >= end || end > base_chars {
            continue;
        }
        let Ok(range) = (unsafe { caret.Clone() }) else {
            continue;
        };
        let back_end = (base_chars - end) as i32;
        let back_start = (base_chars - start) as i32;
        if back_end > 0
            && unsafe {
                range.MoveEndpointByUnit(
                    TextPatternRangeEndpoint_End,
                    TextUnit_Character,
                    -back_end,
                )
            }
            .is_err()
        {
            continue;
        }
        if back_start > 0
            && unsafe {
                range.MoveEndpointByUnit(
                    TextPatternRangeEndpoint_Start,
                    TextUnit_Character,
                    -back_start,
                )
            }
            .is_err()
        {
            continue;
        }
        *slot = unsafe { range_union_rect(&range) };
    }
    out
}

#[cfg(not(windows))]
fn read_fix_span_rects(
    _base: &str,
    _expected_app: &str,
    spans: &[(usize, usize)],
) -> Vec<Option<RECT>> {
    vec![None; spans.len()]
}

fn merge_rect(left: RECT, right: RECT) -> RECT {
    RECT {
        left: left.left.min(right.left),
        top: left.top.min(right.top),
        right: left.right.max(right.right),
        bottom: left.bottom.max(right.bottom),
    }
}

/// Build the overlay payload from the selected offer. The font is physical
/// pixels from UI Automation; the webview styles in CSS pixels, so it is
/// divided by the window scale here.
fn secondary_for(shown: &Shown) -> Option<SecondaryPayload> {
    let active = shown.offers.get(shown.index)?;
    if matches!(active.origin, OfferOrigin::Ai | OfferOrigin::AiFix) {
        return None;
    }
    let (_, alternate) = shown.offers.iter().enumerate().find(|(index, offer)| {
        *index != shown.index && matches!(offer.origin, OfferOrigin::Ai | OfferOrigin::AiFix)
    })?;
    let (text, fix) = ghost_text(alternate);
    if !fix && text.is_empty() {
        return None;
    }
    Some(SecondaryPayload {
        text,
        label: change_label(&alternate.base, &alternate.replacement),
        fix,
        source: source_label(alternate.origin).into(),
        state: "ready".into(),
    })
}

/// Physical screen box for the ghost text block at the caret. Sizes are
/// calculated in CSS pixels and converted through the window DPI scale.
fn layout_ghost_box(
    caret: RECT,
    payload: &AssistPayload,
    scale: f64,
    work: Option<(i32, i32, i32, i32)>,
) -> RECT {
    let font = payload.font_px;
    // Use the host line box exactly. Falling back to a ratio only helps
    // providers that expose just a caret height without a text range.
    let line = if (8.0..=160.0).contains(&payload.line_height_px) {
        payload.line_height_px
    } else {
        (font * 1.35).clamp(14.0, 160.0)
    };
    let shown = if payload.fix {
        &payload.label
    } else {
        &payload.text
    };
    let chars = shown.chars().count() as f64;
    let active_desired = if payload.fix {
        (chars * font * 0.62 + 118.0).clamp(96.0, 420.0)
    } else {
        chars * font * 0.62 + 46.0
    };
    let desired = active_desired;
    let available = work
        .map(|(left, top, right, bottom)| {
            let _ = (left, top, bottom);
            ((right - caret.left) as f64 - 8.0).max(70.0 * scale)
        })
        .unwrap_or(900.0 * scale);
    let width_css = (desired * scale).min(available) / scale;
    let width = (width_css * scale).round().max(1.0) as i32;
    let active_lines = if payload.fix {
        1.0
    } else {
        (active_desired / width_css).ceil().clamp(1.0, 5.0)
    };
    let height = ((line * active_lines) * scale).round().max(1.0) as i32;
    // The host caret/line rectangle top anchors the inline ghost; its CSS
    // line-height is set to the same host line height, so the baseline does
    // not rely on a guessed bottom-minus-font offset.
    let mut x = caret.left;
    let mut y = caret.top;
    if let Some((left, top, right, bottom)) = work {
        x = x.clamp(left, (right - width).max(left));
        if y + height > bottom {
            let above = caret.top - height - 2;
            y = if above >= top {
                above
            } else {
                (bottom - height).max(top)
            };
        }
        y = y.clamp(top, (bottom - height).max(top));
    }
    RECT {
        left: x,
        top: y,
        right: x + width,
        bottom: y + height,
    }
}

/// Active-source marker for the small badge above the caret. Local Tier 0
/// suggestions and remote/local model results stay distinguishable without
/// putting anything beside the inline ghost text.
fn source_badge_text(origin: OfferOrigin, index: usize, alternatives: usize) -> String {
    let kind = if matches!(origin, OfferOrigin::Ai | OfferOrigin::AiFix) {
        "AI"
    } else {
        "LOCAL"
    };
    if alternatives > 1 {
        format!("{kind} {}/{}", index + 1, alternatives)
    } else {
        kind.to_string()
    }
}

/// Physical screen box for the top-caret source badge. It sits just above the
/// caret and flips below it only when the monitor work area has no room above.
fn layout_source_badge_box(
    caret: RECT,
    text_chars: usize,
    scale: f64,
    work: Option<(i32, i32, i32, i32)>,
) -> RECT {
    let width = ((text_chars as f64 * 6.6 + 14.0) * scale)
        .round()
        .max(28.0 * scale) as i32;
    let height = (15.0 * scale).round().max(11.0) as i32;
    let gap = (3.0 * scale).round().max(1.0) as i32;
    let mut left = caret.left;
    let mut top = caret.top - height - gap;
    if let Some((work_left, work_top, work_right, work_bottom)) = work {
        left = left.clamp(work_left + 2, (work_right - width - 2).max(work_left + 2));
        if top < work_top + 2 {
            top = (caret.bottom + gap).min((work_bottom - height - 2).max(work_top + 2));
        }
        top = top.clamp(work_top + 2, (work_bottom - height - 2).max(work_top + 2));
    }
    RECT {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

fn build_payload(app: &AppHandle, shown: &Shown, assist: &AssistPrefs) -> Option<AssistPayload> {
    let offer = shown.offers.get(shown.index)?;
    let (text, fix) = ghost_text(offer);
    if !fix && text.is_empty() {
        return None;
    }
    let scale = app
        .get_webview_window("assist")
        .and_then(|window| window.scale_factor().ok())
        .unwrap_or(1.0);
    let mut payload = AssistPayload {
        text,
        label: change_label(&offer.base, &offer.replacement),
        source: source_label(offer.origin).to_string(),
        secondary: secondary_for(shown),
        font_px: shown.font_px,
        line_height_px: if shown.font_style.line_height_px > 0.0 {
            shown.font_style.line_height_px
        } else {
            (shown.font_px * 1.35).clamp(14.0, 160.0)
        },
        dark: shown.dark,
        fix,
        accept_label: KeyBinding::parse(&assist.accept_key).label(),
        alternatives: shown.offers.len(),
        alternative_index: shown.index,
        opacity: assist.opacity.clamp(0.35, 1.0),
        bold: assist.bold,
        color: assist.ghost_color.clone(),
        font_family: shown.font_style.family.clone(),
        font_weight: 400,
        italic: shown.font_style.italic,
        underline: shown.font_style.underline,
        ghost_left: 0.0,
        ghost_top: 0.0,
        ghost_width: 0.0,
        ghost_height: 0.0,
        badge_left: 0.0,
        badge_top: 0.0,
        badge_width: 0.0,
        badge_height: 0.0,
        chips: Vec::new(),
        window_rect: None,
    };
    let caret = shown.caret;
    let caret_work = work_area_for_anchor(Some(caret), caret);
    let chips_only = payload.fix && !shown.chips.is_empty();
    let ghost_box = if chips_only {
        None
    } else {
        Some(layout_ghost_box(caret, &payload, scale, caret_work))
    };
    let badge_text = source_badge_text(offer.origin, shown.index, shown.offers.len());
    let badge_box = layout_source_badge_box(caret, badge_text.chars().count(), scale, caret_work);
    let mut chip_boxes = Vec::new();
    if !shown.chips.is_empty() {
        let anchors: Vec<Option<RECT>> = shown.chips.iter().map(|chip| chip.anchor).collect();
        let label_chars: Vec<usize> = shown
            .chips
            .iter()
            .map(|chip| chip.label.chars().count())
            .collect();
        let works: Vec<Option<(i32, i32, i32, i32)>> = anchors
            .iter()
            .map(|anchor| work_area_for_anchor(*anchor, caret))
            .collect();
        let gap = (4.0 * scale).round() as i32;
        chip_boxes = layout_chip_boxes(
            &anchors,
            &label_chars,
            caret,
            shown.font_px,
            scale,
            &works,
            gap,
        );
        for spec in &shown.chips {
            payload.chips.push(ChipPayload {
                label: spec.label.clone(),
                source: spec.source.clone(),
                active: spec.offer_index == shown.index,
                left: 0.0,
                top: 0.0,
                width: 0.0,
                height: 0.0,
            });
        }
    }
    let mut union: Option<RECT> = ghost_box;
    for rect in chip_boxes.iter().chain(std::iter::once(&badge_box)) {
        union = Some(match union {
            Some(previous) => merge_rect(previous, *rect),
            None => *rect,
        });
    }
    if let Some(mut overlay) = union {
        if let Some((left, top, right, bottom)) = caret_work {
            let width = (overlay.right - overlay.left).max(1);
            let height = (overlay.bottom - overlay.top).max(1);
            let x = overlay.left.clamp(left, (right - width).max(left));
            let y = overlay.top.clamp(top, (bottom - height).max(top));
            overlay = RECT {
                left: x,
                top: y,
                right: x + width,
                bottom: y + height,
            };
        }
        let origin_x = overlay.left;
        let origin_y = overlay.top;
        if let Some(ghost) = ghost_box {
            payload.ghost_left = (ghost.left - origin_x) as f64 / scale;
            payload.ghost_top = (ghost.top - origin_y) as f64 / scale;
            payload.ghost_width = (ghost.right - ghost.left) as f64 / scale;
            payload.ghost_height = (ghost.bottom - ghost.top) as f64 / scale;
        }
        for (slot, rect) in payload.chips.iter_mut().zip(chip_boxes.iter()) {
            slot.left = (rect.left - origin_x) as f64 / scale;
            slot.top = (rect.top - origin_y) as f64 / scale;
            slot.width = (rect.right - rect.left) as f64 / scale;
            slot.height = (rect.bottom - rect.top) as f64 / scale;
        }
        payload.badge_left = (badge_box.left - origin_x) as f64 / scale;
        payload.badge_top = (badge_box.top - origin_y) as f64 / scale;
        payload.badge_width = (badge_box.right - badge_box.left) as f64 / scale;
        payload.badge_height = (badge_box.bottom - badge_box.top) as f64 / scale;
        payload.window_rect = Some(overlay);
    }
    Some(payload)
}

/// Show one ranked list of offers for the current caret. Keeping the list
/// (rather than only the first result) is what makes the cycle key possible
/// without asking the engine again.
/// Send a payload to the overlay only when it differs from the last emitted
/// one, and reposition only when the physical window box changed or the window
/// was hidden. Returns false only when the assist window is unavailable.
fn present_assist_payload(app: &AppHandle, caret: RECT, payload: &AssistPayload) -> bool {
    let Some(window) = app.get_webview_window("assist") else {
        trace("assist window missing");
        return false;
    };
    let visible = assist_window_is_visible(&window);
    let same_rect = payload.window_rect.is_some_and(|current| {
        state()
            .last_window_rect
            .lock()
            .ok()
            .and_then(|slot| *slot)
            .is_some_and(|previous| previous == current)
    });
    if !visible || !same_rect {
        place_window(&window, caret, payload);
        if let Ok(mut slot) = state().last_window_rect.lock() {
            *slot = payload.window_rect;
        }
    } else {
        diag_update(|value| {
            value.overlay_place_skips = value.overlay_place_skips.saturating_add(1);
        });
    }
    let same_payload = visible
        && state()
            .last_payload
            .lock()
            .ok()
            .is_some_and(|slot| slot.as_ref() == Some(payload));
    if same_payload {
        diag_update(|value| {
            value.overlay_emit_skips = value.overlay_emit_skips.saturating_add(1);
        });
    } else {
        let _ = window.emit("lekhok-assist-show", payload);
        if let Ok(mut slot) = state().last_payload.lock() {
            *slot = Some(payload.clone());
        }
        state().dom_visible.store(true, Ordering::SeqCst);
    }
    show_assist_window(&window);
    true
}

fn expected_shown_fresh(expected: Option<(u64, u64)>) -> bool {
    expected.is_none_or(|(seq, generation)| {
        local_job_fresh(
            seq,
            LOCAL_LATEST_SEQ.load(Ordering::SeqCst),
            generation,
            state().generation.load(Ordering::SeqCst),
        )
    })
}

fn commit_shown_offer(shown: Shown, payload: &AssistPayload) {
    set_ghost_phase(
        if matches!(
            shown.offers[shown.index].origin,
            OfferOrigin::Ai | OfferOrigin::AiFix
        ) {
            GhostPhase::AiReady
        } else {
            GhostPhase::LocalShown
        },
    );
    trace(format!(
        "show alternatives={} chars={} label_chars={} source={} fix={}",
        shown.offers.len(),
        payload.text.chars().count(),
        payload.label.chars().count(),
        payload.source,
        payload.fix
    ));
    let app_id = shown.offers[shown.index].app_id.clone();
    let local_offers = shown
        .offers
        .iter()
        .filter(|offer| !matches!(offer.origin, OfferOrigin::Ai | OfferOrigin::AiFix))
        .count();
    diag_update(|value| {
        value.alternatives = shown.offers.len();
        value.local_offers = local_offers;
        value.active_source = source_label(shown.offers[shown.index].origin).to_string();
        value.last_hide_reason.clear();
    });
    let fresh = state()
        .shown
        .lock()
        .ok()
        .and_then(|slot| {
            slot.as_ref().map(|previous| {
                previous
                    .offers
                    .get(previous.index)
                    .map(|offer| offer.base != shown.offers[0].base)
                    .unwrap_or(true)
            })
        })
        .unwrap_or(true);
    if fresh {
        if let Ok(mut metrics) = state().metrics.lock() {
            metrics.record_shown(&app_id);
        }
    }
    if let Ok(mut slot) = state().shown.lock() {
        *slot = Some(shown);
    }
}

fn show_offers(
    app: &AppHandle,
    offers: Vec<Offer>,
    caret: Option<RECT>,
    font_px: f64,
    font_style: FontStyle,
    dark: bool,
) -> bool {
    show_offers_with_check(app, offers, caret, font_px, font_style, dark, None)
}

fn show_offers_with_check(
    app: &AppHandle,
    offers: Vec<Offer>,
    caret: Option<RECT>,
    font_px: f64,
    font_style: FontStyle,
    dark: bool,
    expected: Option<(u64, u64)>,
) -> bool {
    let assist = prefs(app);
    let limit = ghost_char_limit(&assist.length);
    let offers: Vec<Offer> = offers
        .into_iter()
        .map(|offer| {
            let mut offer = Offer {
                replacement: clamp_continuation(&offer.base, &offer.replacement, limit),
                ..offer
            };
            if offer.replacement != offer.base {
                decorate_ghost_spacing(&mut offer);
            }
            offer
        })
        .filter(|offer| {
            if offer.replacement == offer.base {
                return false;
            }
            let (text, fix) = ghost_text(offer);
            fix || !text.is_empty()
        })
        .collect();
    if offers.is_empty() {
        return false;
    }
    if !expected_shown_fresh(expected) {
        note_local_drop();
        return false;
    }
    // A ghost with no caret rect would paint at whatever position the window
    // last had. Suppress it instead of showing a suggestion in the wrong place.
    let Some(caret) = caret else {
        trace("ghost suppressed: caret unknown");
        hide(app);
        return false;
    };
    let chips = build_chips(&offers);
    let shown = Shown {
        offers,
        index: 0,
        caret,
        font_px,
        font_style,
        dark,
        chips,
    };
    let Some(payload) = build_payload(app, &shown, &assist) else {
        return false;
    };
    let window_exists = app.get_webview_window("assist").is_some();
    let window_visible = app
        .get_webview_window("assist")
        .map(|window| assist_window_is_visible(&window))
        .unwrap_or(false);
    let same_visible = window_visible
        && state()
            .shown
            .lock()
            .ok()
            .and_then(|slot| {
                slot.as_ref()
                    .map(|previous| shown_matches(previous, &shown))
            })
            .unwrap_or(false);
    if same_visible {
        // Same visible payload and geometry: keep the existing window, hook
        // and webview state instead of re-showing/repositioning on every poll.
        commit_shown_offer(shown, &payload);
        install_hook(app.clone());
        diag_update(|value| {
            value.overlay_emit_skips = value.overlay_emit_skips.saturating_add(1);
        });
        return true;
    }
    // Commit the shown offer BEFORE installing the hook: the hook manager
    // verifies `current_offer().is_some()` and immediately unhooks if it runs
    // before the state is committed.
    commit_shown_offer(shown, &payload);
    if window_exists {
        // Install the hook before painting: the window is the visible signal,
        // so a writer (or a test) may press Tab immediately after seeing it.
        install_hook(app.clone());
        if !hook_ready(Duration::from_millis(150)) {
            trace("hook not ready before show");
        }
        if !expected_shown_fresh(expected) {
            note_local_drop();
            return false;
        }
        present_assist_payload(app, caret, &payload);
    } else {
        if !expected_shown_fresh(expected) {
            note_local_drop();
            return false;
        }
        trace("assist window missing");
    }
    true
}

fn visible_offer_matches(base: &str, suffix: &str) -> bool {
    current_offer()
        .map(|offer| {
            same_offer_line(&offer.base, base)
                && line_without_linebreaks(&offer.suffix) == line_without_linebreaks(suffix)
        })
        .unwrap_or(false)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AiOfferOutcome {
    Empty,
    Stale,
    Duplicate,
    Updated { displayed: bool },
    Appended,
}

/// Insert or update the AI offer without changing the displayed primary local
/// suggestion. Existing AI offers are updated in place (streaming partial to
/// final); a new AI offer is appended as a cycle alternate. Duplicate text is
/// ignored and stale text is rejected.
fn merge_ai_offer(offers: &mut Vec<Offer>, current_index: usize, offer: &Offer) -> AiOfferOutcome {
    if offers.is_empty() {
        return AiOfferOutcome::Empty;
    }
    if offers.iter().any(|existing| {
        !same_offer_line(&existing.base, &offer.base)
            || !same_offer_line(&existing.suffix, &offer.suffix)
    }) {
        return AiOfferOutcome::Stale;
    }
    if let Some(index) = offers
        .iter()
        .position(|existing| existing.origin == OfferOrigin::Ai)
    {
        if offers[index].replacement == offer.replacement {
            return AiOfferOutcome::Duplicate;
        }
        offers[index] = offer.clone();
        return AiOfferOutcome::Updated {
            displayed: current_index == index,
        };
    }
    if offers
        .iter()
        .any(|existing| existing.replacement == offer.replacement)
    {
        return AiOfferOutcome::Duplicate;
    }
    offers.push(offer.clone());
    AiOfferOutcome::Appended
}

/// Show an AI offer either as the primary ghost (when no local offer exists)
/// or as an appended alternate beside the primary local suggestion (or update
/// the AI alternate that is already streaming in place).
fn show_ai_offer(
    app: &AppHandle,
    mut offer: Offer,
    caret: Option<RECT>,
    font_px: f64,
    font_style: FontStyle,
    dark: bool,
) -> bool {
    decorate_ghost_spacing(&mut offer);
    let assist = prefs(app);
    let mut emit: Option<(AssistPayload, RECT)> = None;
    let mut create_primary = false;
    let mut keep = false;
    {
        let Ok(mut slot) = state().shown.lock() else {
            return false;
        };
        if let Some(shown) = slot.as_mut() {
            let outcome = merge_ai_offer(&mut shown.offers, shown.index, &offer);
            match outcome {
                AiOfferOutcome::Empty => create_primary = true,
                AiOfferOutcome::Stale => return false,
                _ => {
                    shown.chips = build_chips(&shown.offers);
                    match outcome {
                        AiOfferOutcome::Duplicate => {
                            keep = true;
                            // Identical AI result: no DOM repaint/payload churn.
                        }
                        AiOfferOutcome::Updated { displayed } => {
                            keep = true;
                            if displayed {
                                if let Some(payload) = build_payload(app, shown, &assist) {
                                    emit = Some((payload, shown.caret));
                                }
                            }
                        }
                        AiOfferOutcome::Appended => {
                            keep = true;
                            if let Some(payload) = build_payload(app, shown, &assist) {
                                emit = Some((payload, shown.caret));
                            }
                        }
                        AiOfferOutcome::Empty | AiOfferOutcome::Stale => {}
                    }
                }
            }
            diag_update(|value| {
                value.alternatives = shown.offers.len();
                value.active_source = source_label(shown.offers[shown.index].origin).to_string();
                value.last_hide_reason.clear();
            });
        } else {
            create_primary = true;
        }
    }
    if create_primary {
        if caret.is_none() {
            trace("ghost suppressed: caret unknown");
            return false;
        }
        return show_offers(app, vec![offer], caret, font_px, font_style, dark);
    }
    if let Some((payload, caret)) = emit {
        present_assist_payload(app, caret, &payload);
    }
    keep
}

fn spans_overlap(left: (usize, usize), right: (usize, usize)) -> bool {
    left.0 < right.1 && right.0 < left.1
}

/// In optional parallel-proofread mode a local fix stays primary. Drop any AI
/// fix whose changed span overlaps an existing non-AI offer so AI never
/// competes with or overwrites the local correction for the same text.
fn retain_non_overlapping_ai_fixes(existing: &[Offer], fixes: Vec<Offer>) -> Vec<Offer> {
    let local_spans: Vec<(usize, usize)> = existing
        .iter()
        .filter(|offer| !matches!(offer.origin, OfferOrigin::Ai | OfferOrigin::AiFix))
        .filter_map(|offer| changed_span_chars(&offer.base, &offer.replacement))
        .collect();
    if local_spans.is_empty() {
        return fixes;
    }
    fixes
        .into_iter()
        .filter(|fix| {
            changed_span_chars(&fix.base, &fix.replacement)
                .is_none_or(|span| !local_spans.iter().any(|local| spans_overlap(*local, span)))
        })
        .collect()
}

/// Add or replace the proofreading fix alternates for the same line. Unlike
/// the continuation offer, multiple AI fixes can coexist; replacing them
/// never touches local offers, a local primary, or the continuation alternate.
fn show_ai_fixes(
    app: &AppHandle,
    fixes: Vec<Offer>,
    caret: Option<RECT>,
    font_px: f64,
    font_style: FontStyle,
    dark: bool,
) -> bool {
    let fixes: Vec<Offer> = fixes
        .into_iter()
        .filter(|offer| offer.origin == OfferOrigin::AiFix)
        .collect();
    if fixes.is_empty() {
        return false;
    }
    let assist = prefs(app);
    let mut emit: Option<(AssistPayload, RECT)> = None;
    let mut create_primary = false;
    {
        let Ok(mut slot) = state().shown.lock() else {
            return false;
        };
        if let Some(shown) = slot.as_mut() {
            if fixes.iter().any(|offer| {
                !same_offer_line(&offer.base, &fixes[0].base)
                    || !same_offer_line(&offer.suffix, &fixes[0].suffix)
            }) || shown.offers.iter().any(|existing| {
                !same_offer_line(&existing.base, &fixes[0].base)
                    || !same_offer_line(&existing.suffix, &fixes[0].suffix)
            }) {
                return false;
            }
            let fixes = retain_non_overlapping_ai_fixes(&shown.offers, fixes.clone());
            if fixes.is_empty() {
                return false;
            }
            if shown
                .offers
                .iter()
                .any(|existing| existing.origin == OfferOrigin::AiFix)
            {
                let mut old: Vec<String> = shown
                    .offers
                    .iter()
                    .filter(|offer| offer.origin == OfferOrigin::AiFix)
                    .map(|offer| offer.replacement.clone())
                    .collect();
                let mut next: Vec<String> = fixes
                    .iter()
                    .map(|offer| offer.replacement.clone())
                    .collect();
                old.sort();
                next.sort();
                next.dedup();
                if old == next {
                    return true;
                }
            }
            let active_was_ai_fix = shown
                .offers
                .get(shown.index)
                .is_some_and(|offer| offer.origin == OfferOrigin::AiFix);
            shown
                .offers
                .retain(|offer| offer.origin != OfferOrigin::AiFix);
            for fix in &fixes {
                if !shown
                    .offers
                    .iter()
                    .any(|existing| existing.replacement == fix.replacement)
                {
                    shown.offers.push(fix.clone());
                }
            }
            if active_was_ai_fix {
                shown.index = 0;
            }
            shown.index = shown.index.min(shown.offers.len().saturating_sub(1));
            shown.chips = build_chips(&shown.offers);
            if let Some(payload) = build_payload(app, shown, &assist) {
                emit = Some((payload, shown.caret));
            }
            diag_update(|value| {
                value.alternatives = shown.offers.len();
                value.active_source = source_label(shown.offers[shown.index].origin).to_string();
                value.last_hide_reason.clear();
            });
        } else {
            create_primary = true;
        }
    }
    if create_primary {
        if caret.is_none() {
            return false;
        }
        return show_offers(app, fixes, caret, font_px, font_style, dark);
    }
    if let Some((payload, caret)) = emit {
        return present_assist_payload(app, caret, &payload);
    }
    false
}

/// One-offer convenience wrapper used by AI and force-review paths.
fn show_offer(
    app: &AppHandle,
    offer: Offer,
    caret: Option<RECT>,
    font_px: f64,
    font_style: FontStyle,
    dark: bool,
) -> bool {
    show_offers(app, vec![offer], caret, font_px, font_style, dark)
}

/// Move to the next ranked suggestion without rebuilding it. The keyboard hook
/// calls this only while a ghost is visible.
fn cycle(app: &AppHandle) {
    let assist = prefs(app);
    let (payload, caret) = {
        let Ok(mut slot) = state().shown.lock() else {
            return;
        };
        let Some(shown) = slot.as_mut() else {
            return;
        };
        if shown.offers.len() < 2 {
            return;
        }
        shown.index = (shown.index + 1) % shown.offers.len();
        (build_payload(app, shown, &assist), shown.caret)
    };
    if let Some(payload) = payload {
        trace(format!(
            "cycle to {}/{}",
            payload.alternative_index + 1,
            payload.alternatives
        ));
        // The next alternative can be longer or a fix label, so the window
        // may need sizing, but unchanged payload/geometry still skips work.
        present_assist_payload(app, caret, &payload);
    }
}

/// Build the ranked Tier 0 offers for one snapshot and apply the shared suffix
/// and mid-word append guards. Kept free of UI and UIA work so the latest-wins
/// worker can run it off the assist loop.
fn prepare_local_offers(
    app: &AppHandle,
    line: &str,
    suffix: &str,
    context: &str,
    exact: bool,
    app_id: &str,
    target: isize,
    field_kind: FieldKind,
) -> Result<Vec<Offer>, &'static str> {
    let mut offers = build_local_offers(
        app, line, suffix, context, exact, app_id, target, field_kind,
    );
    if offers.is_empty() {
        return Err("local-empty");
    }
    for offer in &mut offers {
        offer.suffix = suffix.to_string();
    }
    // A caret inside a word must not append: accepting `hel` → `hello` before
    // `lo world` would produce `hellolo world`. Only a change that replaces
    // typed text there is safe.
    offers.retain(|offer| {
        !(suffix.chars().next().is_some_and(char::is_alphanumeric)
            && replacement_plan(line, &offer.replacement).0 == 0
            && offer.replacement != line)
    });
    if offers.is_empty() {
        trace("mid-word append offer refused");
        return Err("mid-word-append-refused");
    }
    Ok(offers)
}

fn present_local_offers(
    app: &AppHandle,
    offers: Vec<Offer>,
    caret: Option<RECT>,
    font_px: f64,
    font_style: FontStyle,
    dark: bool,
    expected: Option<(u64, u64)>,
) -> bool {
    let local_count = offers.len();
    let shown = show_offers_with_check(app, offers, caret, font_px, font_style, dark, expected);
    if shown {
        diag_update(|value| value.local_offers = local_count);
    }
    shown
}

fn show_local(
    app: &AppHandle,
    line: &str,
    suffix: &str,
    caret: Option<RECT>,
    font_px: f64,
    font_style: FontStyle,
    dark: bool,
    exact: bool,
    app_id: &str,
    target: isize,
    context: &str,
    field_kind: FieldKind,
) -> bool {
    let started = Instant::now();
    invalidate_local_work();
    if !state().ai_busy.load(Ordering::SeqCst) {
        set_ghost_phase(GhostPhase::LocalResolving);
    }
    let build_started = Instant::now();
    let result = prepare_local_offers(
        app, line, suffix, context, exact, app_id, target, field_kind,
    );
    let build_us = build_started.elapsed().as_micros().min(u64::MAX as u128) as u64;
    let shown = match result {
        Ok(offers) => present_local_offers(app, offers, caret, font_px, font_style, dark, None),
        Err(reason) => {
            if !state().ai_busy.load(Ordering::SeqCst) {
                set_ghost_phase(GhostPhase::Idle);
            }
            diag_update(|value| value.last_hide_reason = reason.into());
            false
        }
    };
    let elapsed_us = started.elapsed().as_micros().min(u64::MAX as u128) as u64;
    diag_update(|value| {
        value.last_local_us = elapsed_us;
        value.last_local_build_us = build_us;
    });
    shown
}

/// The writer pressed the explicit "Suggest now" shortcut. Build and paint the
/// inline ghost immediately instead of waiting for the 80 ms loop and its
/// debounce. Local offers win; when none exist, an enabled model may continue
/// the line. All app, privacy and sensitive-field gates still apply.
pub fn force_suggest(app: &AppHandle) {
    let (enabled, ai_on, _) = settings_snapshot(app);
    if !enabled {
        trace("force suggest ignored: assist is off");
        return;
    }
    // UIA focus handoffs can make the first read miss briefly right after the
    // global chord. Retry boundedly on this worker; never delay the hook.
    let mut field = None;
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(15));
        }
        if let Some(focused) = read_focused_field() {
            field = Some(focused);
            break;
        }
    }
    let Some(field) = field else {
        trace("force suggest ignored: no focused text field");
        return;
    };
    if !field.writable {
        trace("force suggest ignored: read-only field");
        return;
    }
    if field.field_kind.is_sensitive() {
        trace("force suggest ignored: sensitive field");
        return;
    }
    if app_disabled(app, &field.app_id) {
        trace(format!(
            "force suggest ignored: app not enabled for Write anywhere ({})",
            field.app_id
        ));
        return;
    }
    // A fresh `Ctrl+Space` while local alternatives are visible advances the
    // ranked list immediately instead of repainting the same offer.
    let can_cycle = state()
        .shown
        .lock()
        .ok()
        .and_then(|slot| slot.as_ref().map(|shown| shown.offers.len() > 1))
        .unwrap_or(false);
    if can_cycle {
        cycle(app);
        trace("force suggest cycled local alternative");
        return;
    }
    if show_local(
        app,
        &field.line,
        &field.suffix,
        field.caret,
        field.font_px,
        field.font_style.clone(),
        field.dark,
        field.exact,
        &field.app_id,
        field.target,
        &field.context,
        field.field_kind,
    ) {
        // A local learned/dictionary suggestion paints instantly; an enabled
        // model may still be asked in the background for a further alternate.
        trace("force suggest used local suggestion without AI wait");
        if ai_on {
            maybe_ai_forced(app, &field);
        }
        return;
    }
    if ai_on {
        maybe_ai_forced(app, &field);
    } else {
        trace("force suggest found no local offer and AI is off");
    }
}

/// The writer pressed the review shortcut: fix the focused line on demand,
/// even in the middle of a word, and fall back to an AI continuation when the
/// line is already clean and AI is enabled.
pub fn force_review(app: &AppHandle) {
    let (enabled, ai_on, _) = settings_snapshot(app);
    if !enabled {
        trace("force review ignored: assist is off");
        return;
    }
    let Some(field) = read_focused_field() else {
        trace("force review ignored: no focused text field");
        return;
    };
    if !field.writable {
        trace("force review ignored: read-only field");
        return;
    }
    if app_disabled(app, &field.app_id) {
        trace(format!(
            "force review ignored: app not enabled for Write anywhere ({})",
            field.app_id
        ));
        return;
    }
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let request = PredictRequest {
        text_before: field.line.clone(),
        context: Some(field.context.clone()),
        app_id: Some(field.app_id.clone()),
        field_kind: field.field_kind,
        max_words: None,
        language: Some(Language::Auto),
    };
    let reviewed = {
        let Ok(mut engine) = state.engine.lock() else {
            return;
        };
        let gate = engine.predict(&request);
        if gate.blocked.is_some() {
            trace(format!("force review blocked: {:?}", gate.blocked));
            return;
        }
        engine.review_line(&field.line, Some(&field.context))
    };
    if let Some(corrected) = reviewed {
        trace(format!(
            "force review app={} before_chars={} after_chars={}",
            field.app_id,
            field.line.chars().count(),
            corrected.chars().count()
        ));
        show_offer(
            app,
            Offer {
                base: field.line.clone(),
                replacement: corrected,
                suffix: field.suffix.clone(),
                allow_replace: field.exact,
                app_id: field.app_id.clone(),
                target: field.target,
                origin: OfferOrigin::Review,
            },
            field.caret,
            field.font_px,
            field.font_style.clone(),
            field.dark,
        );
        return;
    }
    trace(format!(
        "force review found nothing app={} line_chars={}",
        field.app_id,
        field.line.chars().count()
    ));
    if ai_on {
        maybe_ai(app, &field, AI_IDLE);
    }
}

/// True when the writer chose বাংলা and phonetic typing. In that mode the
/// Latin line is a transliteration in progress, so no Latin word may be shown
/// at the caret: only the Bengali spelling of the finished word is offered.
/// Explicit grammar/typo shortcut on the focused external field. Local work
/// runs first (learned correction memory, deterministic grammar, typo table)
/// and every matching span becomes an inline `[ old → new ]` fix chip in the
/// ghost overlay, never the caret action popup. The nearest correction is the
/// primary chip; others are reachable with the cycle key.
pub fn force_check(app: &AppHandle, mode: &str) {
    let (enabled, _, _) = settings_snapshot(app);
    if !enabled {
        trace("force check ignored: assist is off");
        return;
    }
    let Some(field) = read_focused_field() else {
        trace("force check ignored: no focused text field");
        return;
    };
    if !field.writable {
        trace("force check ignored: read-only field");
        return;
    }
    if app_disabled(app, &field.app_id) {
        trace(format!(
            "force check ignored: app not enabled for Write anywhere ({})",
            field.app_id
        ));
        return;
    }
    let corrections = crate::collect_inline_corrections(
        app,
        &field.line,
        Some(&field.context),
        field.field_kind,
        Some(&field.app_id),
    );
    let filtered: Vec<_> = corrections
        .into_iter()
        .filter(|fix| match mode {
            "grammar" => fix.source == "grammar",
            "typo" => fix.source == "typo" || fix.source == "learned",
            _ => true,
        })
        .collect();
    if filtered.is_empty() {
        trace(format!(
            "force check found nothing app={} mode={mode}",
            field.app_id
        ));
        return;
    }
    let line_chars: Vec<char> = field.line.chars().collect();
    let mut offers = Vec::new();
    for fix in filtered.iter().rev() {
        if fix.start >= fix.end || fix.end > line_chars.len() {
            continue;
        }
        let mut chars = line_chars.clone();
        let replacement_chars: Vec<char> = fix.replacement.chars().collect();
        chars.splice(fix.start..fix.end, replacement_chars);
        let replacement: String = chars.into_iter().collect();
        if replacement == field.line {
            continue;
        }
        offers.push(Offer {
            base: field.line.clone(),
            replacement,
            suffix: field.suffix.clone(),
            allow_replace: field.exact,
            app_id: field.app_id.clone(),
            target: field.target,
            origin: OfferOrigin::LocalFix,
        });
    }
    if offers.is_empty() {
        return;
    }
    trace(format!(
        "force check app={} mode={mode} fixes={}",
        field.app_id,
        offers.len()
    ));
    show_offers(
        app,
        offers,
        field.caret,
        field.font_px,
        field.font_style.clone(),
        field.dark,
    );
}

fn phonetic_active_settings(settings: &crate::DesktopSettings) -> bool {
    // Positional UniBijoy/UniBijoy Old boards and Auto must never show the
    // phonetic fix chip just because the legacy phonetic_typing flag is true.
    settings.suggestion_language == "bengali"
        && settings.bengali_input == "phonetic"
        && settings.phonetic_typing
}

fn phonetic_active(app: &AppHandle) -> bool {
    let Some(state) = app.try_state::<DesktopState>() else {
        return false;
    };
    let Ok(settings) = state.settings.lock() else {
        return false;
    };
    phonetic_active_settings(&settings)
}

fn line_has_latin(line: &str) -> bool {
    line.chars().any(|ch| ch.is_ascii_alphabetic())
}

fn line_has_bengali(line: &str) -> bool {
    line.chars()
        .any(|ch| ('\u{0980}'..='\u{09FF}').contains(&ch))
}

fn phonetic_latin(app: &AppHandle, line: &str) -> bool {
    phonetic_active(app) && !line_has_bengali(line) && line_has_latin(line)
}

/// True when a short line ends inside a word with at least two characters, so
/// the local engine can check for an immediate learned word completion without
/// waking AI on a one-character fragment.
fn short_completion_probe(line: &str) -> bool {
    lekhok_core::tokenizer::current_prefix(line).is_some_and(|prefix| prefix.chars().count() >= 2)
}

/// The Bengali input scheme the writer picked: "phonetic" (`ami` → আমি),
/// "unibijoy" (sign-first Classic, `dj` → কি), or "unibijoy_old" (historical
/// four-layer board, `jd` → কি).
fn bengali_scheme(app: &AppHandle) -> String {
    app.try_state::<DesktopState>()
        .and_then(|state| {
            state
                .settings
                .lock()
                .ok()
                .map(|settings| settings.bengali_input.clone())
        })
        .unwrap_or_else(|| "phonetic".to_string())
}

/// A finished Latin word as Bengali, under the chosen scheme. Split from the
/// handle lookup so the conversion can be tested without a running app.
fn bengali_word_with(scheme: &str, word: &str) -> String {
    match scheme {
        "unibijoy" => lekhok_core::layout::convert(word),
        "unibijoy_old" => lekhok_core::layout::old::convert(word),
        _ => lekhok_core::transliterate(word),
    }
}

/// Bengali for the Latin word that was just finished with a space, so accepting
/// the fix replaces `ki` with `কি`. Returns `None` while the word is still
/// being typed: a half-written word has no final spelling, and nothing may be
/// drawn after it.
fn finished_word_offer(
    app: &AppHandle,
    line: &str,
    exact: bool,
    app_id: &str,
    target: isize,
) -> Option<Offer> {
    finished_word_offer_with(&bengali_scheme(app), line, exact)
        .map(|offer| offer.with_identity(app_id, target))
}

/// The scheme-independent half of `finished_word_offer`.
fn finished_word_offer_with(scheme: &str, line: &str, exact: bool) -> Option<Offer> {
    // Rewriting the finished word means deleting it first. That is only safe
    // when the suggestion was read up to the caret, with nothing after it.
    if !exact {
        return None;
    }
    let trimmed = line.trim_end_matches(char::is_whitespace);
    if trimmed.len() == line.len() {
        return None;
    }
    let start = trimmed
        .char_indices()
        .rev()
        .take_while(|(_, ch)| ch.is_ascii_alphanumeric() || *ch == '+' || *ch == '\'')
        .last()
        .map(|(index, _)| index)?;
    let word = &trimmed[start..];
    if !word.chars().any(|ch| ch.is_ascii_alphabetic()) {
        return None;
    }
    let converted = bengali_word_with(scheme, word);
    if converted == word {
        return None;
    }
    let mut replacement = String::with_capacity(line.len() + converted.len());
    replacement.push_str(&line[..start]);
    replacement.push_str(&converted);
    replacement.push_str(&line[trimmed.len()..]);
    trace(format!(
        "{scheme} offer for word_len={} converted_len={}",
        word.chars().count(),
        converted.chars().count()
    ));
    Some(Offer {
        base: line.to_string(),
        replacement,
        suffix: String::new(),
        allow_replace: true,
        app_id: String::new(),
        target: 0,
        origin: OfferOrigin::Phonetic,
    })
}

fn build_local_offers(
    app: &AppHandle,
    line: &str,
    suffix: &str,
    context: &str,
    exact: bool,
    app_id: &str,
    target: isize,
    field_kind: FieldKind,
) -> Vec<Offer> {
    if app_disabled(app, app_id) {
        trace(format!("app not enabled for Write anywhere: {app_id}"));
        return Vec::new();
    }
    if phonetic_active(app) && !line_has_bengali(line) {
        // Latin input in phonetic mode is a transliteration, not English prose.
        // Never offer Latin completions at the caret; offer the Bengali word
        // that the finished token stands for. The normal prediction path is
        // gated by the engine; this branch builds the offer itself, so it must
        // run the same gate or a blocked app could receive a Bengali rewrite.
        if !line_has_latin(line) {
            return Vec::new();
        }
        let allowed = app
            .try_state::<AppState>()
            .and_then(|state| {
                state
                    .engine
                    .lock()
                    .ok()
                    .map(|engine| engine.gate(field_kind, Some(app_id), line).is_none())
            })
            .unwrap_or(false);
        if !allowed {
            trace(format!("phonetic offer blocked for {app_id}"));
            return Vec::new();
        }
        return finished_word_offer(app, line, exact, app_id, target)
            .into_iter()
            .collect();
    }
    let Some(state) = app.try_state::<AppState>() else {
        return Vec::new();
    };
    // The lock must end before the spelling fallback runs: that fallback asks
    // the same engine a question, and a guard held across the call would
    // deadlock this thread and leave the assist loop silently stopped.
    let prediction = {
        let Ok(mut engine) = state.engine.lock() else {
            return Vec::new();
        };
        engine.predict(&PredictRequest {
            text_before: line.to_string(),
            context: Some(context.to_string()),
            app_id: Some(app_id.to_string()),
            field_kind,
            max_words: None,
            language: Some(ghost_language(app)),
        })
    };
    if prediction.blocked.is_some() {
        trace(format!("local engine blocked: {:?}", prediction.blocked));
        return Vec::new();
    }
    let mut offers: Vec<Offer> = Vec::new();
    // The engine already ranks candidates. Keep the best three so the writer
    // can cycle without another prediction, and drop duplicates that arrive as
    // both a correction and a completion.
    for suggestion in prediction.suggestions.into_iter().take(3) {
        let Some(offer) = offer_from_suggestion(line, &suggestion, exact, app_id, target) else {
            continue;
        };
        if !offers
            .iter()
            .any(|existing| existing.replacement == offer.replacement)
        {
            offers.push(offer);
        }
    }
    if offers.is_empty() {
        trace("local engine had no suggestion");
        offers = dictionary_completion_offers(app, line, suffix, exact, app_id, target, field_kind);
    }
    if let Some(fix) = dictionary_typo_offer(app, line, exact, app_id, target) {
        if !offers
            .iter()
            .any(|offer| offer.replacement == fix.replacement)
        {
            offers.insert(0, fix);
        }
    }
    // A finished word can still be a typo: "whate is you neme " has no
    // continuation, but the word before the space may need a fix. Offer that
    // fix chip first even when the engine also returned a completion.
    if !offers.iter().any(|offer| ghost_text(offer).1) {
        if let Some(fix) = fix_previous_word(app, line, context, exact, app_id, target, field_kind)
        {
            if !offers
                .iter()
                .any(|offer| offer.replacement == fix.replacement)
            {
                offers.insert(0, fix);
            }
        }
    }
    offers
}

/// True when a continuation starts with punctuation that must attach to the
/// previous word without a separating space.
fn starts_with_attached_punctuation(text: &str) -> bool {
    text.trim_start().chars().next().is_some_and(|ch| {
        matches!(
            ch,
            '.' | ',' | '!' | '?' | ';' | ':' | ')' | ']' | '}' | '%' | '…' | '।'
        )
    })
}

fn ends_with_punctuation(text: &str) -> bool {
    text.trim_end().chars().last().is_some_and(|ch| {
        matches!(
            ch,
            '.' | ',' | '!' | '?' | ';' | ':' | ')' | ']' | '}' | '…' | '।' | '"' | '\''
        )
    })
}

fn uses_bengali_last_word(text: &str) -> bool {
    text.trim_end()
        .split_whitespace()
        .last()
        .is_some_and(|word| {
            word.chars()
                .any(|ch| ('\u{0980}'..='\u{09FF}').contains(&ch))
        })
}

fn looks_like_question_sentence(sentence: &str) -> bool {
    const EN: &[&str] = &[
        "what", "how", "why", "when", "where", "who", "which", "do", "does", "did", "can", "could",
        "will", "would", "should", "is", "are", "am", "was", "were",
    ];
    let lower = sentence.trim_start().to_lowercase();
    let first = lower
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_matches(|ch: char| !ch.is_alphanumeric());
    EN.contains(&first)
        || ["কী", "কি", "কেন", "কোথায়", "কখন", "কে", "কিভাবে", "কেমন"]
            .iter()
            .any(|word| sentence.trim_start().starts_with(word))
}

fn ensure_sentence_punctuation(mut replacement: String, tail: &str) -> String {
    if tail.trim().is_empty() {
        return replacement;
    }
    let trailing_start = replacement
        .char_indices()
        .rev()
        .find(|(_, ch)| !ch.is_whitespace())
        .map(|(index, ch)| (index, ch));
    let Some((index, last)) = trailing_start else {
        return replacement;
    };
    if !last.is_alphanumeric() {
        return replacement;
    }
    let sentence_start = replacement[..index + last.len_utf8()]
        .rfind(['.', '!', '?', '।'])
        .map(|pos| pos + replacement[pos..].chars().next().map_or(1, char::len_utf8))
        .unwrap_or(0);
    let sentence = &replacement[sentence_start..index + last.len_utf8()];
    let terminal = if looks_like_question_sentence(sentence) {
        '?'
    } else if uses_bengali_last_word(sentence) {
        '।'
    } else {
        '.'
    };
    replacement.insert(index + last.len_utf8(), terminal);
    replacement
}

/// Offer a completed ghost with the same separator/space preview that accepting
/// will type. Fix chips are never touched.
fn decorate_ghost_spacing(offer: &mut Offer) {
    let (text, fix) = ghost_text(offer);
    if fix || text.is_empty() || !offer.suffix.trim().is_empty() {
        return;
    }
    if !offer.replacement.ends_with(char::is_whitespace)
        && !ends_with_punctuation(&offer.replacement)
    {
        offer.replacement.push(' ');
    }
}

/// Turn one ranked engine suggestion into an offer. Returns `None` for an
/// empty text or for a rewrite that a value-only field cannot apply safely.
fn offer_from_suggestion(
    line: &str,
    suggestion: &lekhok_core::Suggestion,
    exact: bool,
    app_id: &str,
    target: isize,
) -> Option<Offer> {
    let text = suggestion.text.trim();
    if text.is_empty() {
        return None;
    }
    let keep_chars = line
        .chars()
        .count()
        .saturating_sub(suggestion.replace_chars);
    let keep_bytes = char_boundary(line, keep_chars);
    let mut replacement = line[..keep_bytes].to_string();
    if suggestion.replace_chars == 0
        && !replacement.is_empty()
        && !replacement.ends_with(char::is_whitespace)
        && !text.starts_with(' ')
        && !starts_with_attached_punctuation(text)
    {
        replacement.push(' ');
    }
    replacement.push_str(text);
    if suggestion.kind == lekhok_core::SuggestionKind::Sentence {
        replacement = ensure_sentence_punctuation(replacement, text);
    }
    if !exact && !replacement.starts_with(line) {
        // Value-only fields do not expose a caret index. Never offer anything
        // that would need deleting text there.
        return None;
    }
    trace(format!(
        "offer kind={:?} replace={} text_chars={}",
        suggestion.kind,
        suggestion.replace_chars,
        text.chars().count()
    ));
    Some(Offer {
        base: line.to_string(),
        replacement,
        suffix: String::new(),
        allow_replace: exact,
        app_id: app_id.to_string(),
        target,
        origin: OfferOrigin::Local,
    })
}

fn dictionary_typos_enabled(app: &AppHandle) -> bool {
    app.try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| settings.dictionary_typos)
        })
        .unwrap_or(false)
}

/// Dictionary-backed typo chip for the external Write-anywhere ghost. Editor
/// and external explicit checks share `collect_inline_corrections` in main.rs;
/// this gives the external automatic ghost the same opt-in dictionary source.
fn dictionary_typo_offer(
    app: &AppHandle,
    line: &str,
    exact: bool,
    app_id: &str,
    target: isize,
) -> Option<Offer> {
    if !dictionary_typos_enabled(app) {
        return None;
    }
    let dictionary = app.try_state::<dictionary::DictionaryState>()?;
    let fix = dictionary.last_typo_fix(line)?;
    let chars: Vec<char> = line.chars().collect();
    if fix.start >= fix.end || fix.end > chars.len() {
        return None;
    }
    let mut replacement: String = chars[..fix.start].iter().collect();
    replacement.push_str(&fix.replacement);
    replacement.extend(chars[fix.end..].iter());
    if replacement == line {
        return None;
    }
    trace(format!(
        "dictionary typo offer chars={} replacement_chars={}",
        fix.original.chars().count(),
        fix.replacement.chars().count()
    ));
    Some(Offer {
        base: line.to_string(),
        replacement,
        suffix: String::new(),
        allow_replace: exact,
        app_id: app_id.to_string(),
        target,
        origin: OfferOrigin::Local,
    })
}

/// Offer a spelling fix for the word just finished (the line ends in a space).
fn fix_previous_word(
    app: &AppHandle,
    line: &str,
    context: &str,
    exact: bool,
    app_id: &str,
    target: isize,
    field_kind: FieldKind,
) -> Option<Offer> {
    if !line.ends_with(char::is_whitespace) {
        return None;
    }
    let trimmed = line.trim_end_matches(char::is_whitespace);
    let (word_start, word) = trimmed
        .char_indices()
        .rev()
        .find(|(_, ch)| ch.is_whitespace())
        .map(|(index, ch)| (index + ch.len_utf8(), &trimmed[index + ch.len_utf8()..]))
        .unwrap_or((0, trimmed));
    let state = app.try_state::<AppState>()?;
    let mut engine = state.engine.lock().ok()?;
    let found = match engine.finish_word_fix(&PredictRequest {
        text_before: trimmed.to_string(),
        context: Some(context.to_string()),
        app_id: Some(app_id.to_string()),
        field_kind,
        max_words: None,
        language: Some(ghost_language(app)),
    }) {
        Ok(fix) => fix,
        Err(_) => return None,
    };
    // Without a high-confidence prefix fix from the lightweight pass, ask the
    // spelling table directly: a finished word may have a same-length slip
    // ("teh" → "the") that the in-progress length guard deliberately refuses.
    let (keep_bytes, text) = match found {
        Some(fix) => {
            let keep_chars = trimmed.chars().count().saturating_sub(fix.replace_chars);
            (
                char_boundary(trimmed, keep_chars),
                fix.text.trim().to_string(),
            )
        }
        None => (word_start, engine.fix_word(word)?),
    };
    let keep_chars = trimmed[..keep_bytes].chars().count();
    let keep_bytes = char_boundary(trimmed, keep_chars);
    let mut replacement = trimmed[..keep_bytes].to_string();
    replacement.push_str(&text);
    replacement.push(' ');
    trace(format!(
        "spelling fix for finished word: {} -> {} chars",
        word.chars().count(),
        text.chars().count()
    ));
    Some(Offer {
        base: line.to_string(),
        replacement,
        suffix: String::new(),
        allow_replace: exact,
        app_id: app_id.to_string(),
        target,
        origin: OfferOrigin::Local,
    })
}

fn char_boundary(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map(|(offset, _)| offset)
        .unwrap_or(text.len())
}

/// Shared learning guard for the editor and external paths: no secrets,
/// links, addresses, card runs or long opaque tokens may enter the profile.
pub(crate) fn is_learnable_text(text: &str) -> bool {
    let text = text.trim();
    !text.is_empty()
        && !PrivacyPolicy::default().contains_secret(text)
        && !prose_has_sensitive_data(text)
}

/// Prose that carries an obvious link, address or long identifier must not be
/// sent to a model, local or remote. Tier 0 completions do not call one, so
/// they keep working; the AI pass simply stays quiet.
fn prose_has_sensitive_data(text: &str) -> bool {
    let lower = text.to_lowercase();
    if lower.contains("http://") || lower.contains("https://") || lower.contains("www.") {
        return true;
    }
    for word in text.split_whitespace() {
        let word = word.trim_matches(|ch: char| !ch.is_alphanumeric() && !"@._-+".contains(ch));
        if let Some((local, domain)) = word.split_once('@') {
            let domain_ok = domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
                && !domain.contains('@');
            if !local.is_empty() && domain_ok {
                return true;
            }
        }
        // One long opaque token that a password manager would recognise.
        if word.len() >= 32
            && word
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || "_-+=".contains(ch))
        {
            return true;
        }
    }
    // Card and account runs, including the usual spaced or dashed grouping.
    let mut digits = 0;
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            digits += 1;
            if digits >= 13 {
                return true;
            }
        } else if !matches!(ch, ' ' | '-' | '.') {
            digits = 0;
        }
    }
    false
}

/// The last sentence in a line, if the line ends with a sentence terminator.
/// Danda is included so Bengali prose finishes a sentence the same way English
/// does.
#[cfg(test)]
fn last_finished_sentence(line: &str) -> Option<&str> {
    let line = line.trim_end();
    let last = line.chars().last()?;
    if !matches!(last, '.' | '!' | '?' | '।') {
        return None;
    }
    let boundary = line[..line.len() - last.len_utf8()]
        .char_indices()
        .rev()
        .find_map(|(index, ch)| {
            if !matches!(ch, '.' | '!' | '?' | '।') {
                return None;
            }
            // A terminator only ends a sentence when whitespace follows it.
            // Otherwise `example.com` would split into a fake sentence.
            let after = &line[index + ch.len_utf8()..];
            after
                .chars()
                .next()
                .is_some_and(|next| next.is_whitespace())
                .then_some(index + ch.len_utf8())
        })
        .unwrap_or(0);
    let sentence = line[boundary..].trim();
    (!sentence.is_empty()).then_some(sentence)
}

/// Newly completed text after `prefix` inside `line`, ending at the last word
/// boundary. Returns the text to observe and the new observed prefix.
fn learning_delta(prefix: &str, line: &str) -> Option<(String, String)> {
    if line == prefix || !line.starts_with(prefix) {
        return None;
    }
    let boundary = line
        .char_indices()
        .rev()
        .find(|(_, ch)| ch.is_whitespace() || matches!(ch, '.' | '!' | '?' | '।' | ',' | ';' | ':'))
        .map(|(index, ch)| index + ch.len_utf8())?;
    if boundary <= prefix.len() || !line.is_char_boundary(boundary) {
        return None;
    }
    let candidate = line[prefix.len()..boundary].trim();
    if candidate.is_empty() {
        return None;
    }
    Some((candidate.to_string(), line[..boundary].to_string()))
}

/// Observe a short user-authored chunk. This is the incremental path for
/// words/phrases as the writer pauses; no model or injected text may pass the
/// accepted-line guard, and sensitive fields/content stay silent.
///
/// The ordered learning worker saves each changed profile atomically from its
/// own thread. The assist loop must never call `engine.save()` inline, or a
/// UIA tick during typing could block on profile serialization/disk I/O.
fn flush_learned_profile(_app: &AppHandle) {}

fn learn_typed_chunk(
    app: &AppHandle,
    candidate: &str,
    field: &FocusedField,
    full_line: &str,
) -> bool {
    if !field.writable {
        return false;
    }
    learn_typed_chunk_for(app, candidate, &field.app_id, field.field_kind, full_line)
}

fn learn_typed_chunk_for(
    app: &AppHandle,
    candidate: &str,
    app_id: &str,
    field_kind: FieldKind,
    full_line: &str,
) -> bool {
    let assist = prefs(app);
    if !assist.learning_on || assist.incognito || app_disabled(app, app_id) {
        return false;
    }
    if accepted_chunk_skip(app_id) || accepted_line_guard(app_id, full_line) {
        return false;
    }
    let candidate = candidate.trim();
    // Guard the whole line as well as the chunk: a card number or identifier
    // split across pauses must not slip through as innocent fragments.
    if candidate.is_empty()
        || candidate.chars().count() > 300
        || full_line.chars().count() > 2000
        || PrivacyPolicy::default().contains_secret(candidate)
        || prose_has_sensitive_data(candidate)
        || PrivacyPolicy::default().contains_secret(full_line)
        || prose_has_sensitive_data(full_line)
    {
        return false;
    }
    if PrivacyPolicy::default()
        .check(field_kind, Some(app_id), full_line, true)
        .is_some()
    {
        return false;
    }
    // Queue through the single learning worker so local-first correction and
    // optional AI spelling fallback run in commit order without blocking the
    // assist loop. The worker saves the profile after applying the result.
    crate::learning::submit(candidate.to_string());
    trace(format!(
        "learned typed chunk from {} ({} chars)",
        app_id,
        candidate.chars().count()
    ));
    true
}

/// The old sentence-only learning candidate, kept for compatibility tests.
/// It requires a finished 4–60 word sentence.
#[cfg(test)]
fn learning_candidate(previous: &str, line: &str) -> Option<String> {
    let previous = previous.trim_end();
    let line = line.trim_end();
    if previous.is_empty() || line == previous || !line.starts_with(previous) {
        return None;
    }
    let sentence = last_finished_sentence(line)?;
    let words = sentence.split_whitespace().count();
    if !(4..=60).contains(&words) || sentence.chars().count() > 300 {
        return None;
    }
    if PrivacyPolicy::default().contains_secret(sentence) || prose_has_sensitive_data(sentence) {
        return None;
    }
    Some(sentence.to_string())
}

/// Pure testable rule: the current line contains the accepted suggestion for
/// the same app. Never learn that transition. The marker is intentionally not
/// cleared on the first match: the field target can change after injection.
#[cfg(test)]
fn accepted_line_matches(app_id: &str, line: &str, mark_app_id: &str, replacement: &str) -> bool {
    if app_id.is_empty() || !app_id.eq_ignore_ascii_case(mark_app_id) {
        return false;
    }
    let line = line.trim_end();
    let replacement = replacement.trim_end();
    !replacement.is_empty() && line.contains(replacement)
}

/// True when a recently accepted offer (local or model) is still part of this
/// line. The whole line stays out of learning while it carries accepted text,
/// so neither model output nor a mixed model+typed fragment can enter the
/// profile if a host mangles or delays the injection.
fn accepted_line_guard(app_id: &str, line: &str) -> bool {
    let Ok(mut slot) = LAST_ACCEPTED.lock() else {
        return false;
    };
    let Some(mark) = slot.as_ref() else {
        return false;
    };
    if mark.at.elapsed() > Duration::from_secs(30) {
        *slot = None;
        return false;
    }
    if app_id.is_empty() || !app_id.eq_ignore_ascii_case(&mark.app_id) {
        return false;
    }
    if mark.whole_field {
        return true;
    }
    let replacement = mark.replacement.trim();
    !replacement.is_empty() && line.contains(replacement)
}

/// Variant for incremental chunks: skip the short post-accept window while
/// the host is still processing the synthetic input.
fn accepted_chunk_skip(app_id: &str) -> bool {
    let Ok(mut slot) = LAST_ACCEPTED.lock() else {
        return false;
    };
    let Some(mark) = slot.as_ref() else {
        return false;
    };
    if mark.at.elapsed() > Duration::from_secs(30) {
        *slot = None;
        return false;
    }
    !app_id.is_empty()
        && app_id.eq_ignore_ascii_case(&mark.app_id)
        && mark.at.elapsed() < Duration::from_secs(5)
}

fn ai_reference_with_window(field: &FocusedField, include_window: bool) -> String {
    let mut out = String::new();
    if !field.context.trim().is_empty() {
        out.push_str("Earlier field text:\n");
        out.push_str(field.context.trim_end());
    }
    if include_window && !field.window_context.trim().is_empty() {
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str("Visible window text (read-only; do not repeat):\n");
        out.push_str(field.window_context.trim());
    }
    if !field.suffix.trim().is_empty() {
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str("Text after the caret (read-only; do not repeat):\n");
        out.push_str(field.suffix.trim_start());
    }
    out
}

/// Full reference block used by explicit caret-menu actions and the Settings
/// context preview. Window context is opt-in reference text for those actions.
fn ai_reference(field: &FocusedField) -> String {
    ai_reference_with_window(field, true)
}

/// Automatic ghost and grammar proofread never send visible-window text. The
/// window repaints on dynamic pages; excluding it keeps automatic requests
/// stable and keeps peer window text out of speculative calls.
fn automatic_ai_reference(field: &FocusedField) -> String {
    ai_reference_with_window(field, false)
}

/// Keep the tail of a reference string on a UTF-8 boundary. The ghost only
/// needs the recent prose; sending the whole 8k field makes the first token
/// slower without improving a one-sentence continuation.
fn tail_chars(text: &str, max: usize) -> &str {
    if max == 0 || text.chars().count() <= max {
        return text;
    }
    let start = text
        .char_indices()
        .rev()
        .nth(max.saturating_sub(1))
        .map(|(index, _)| index)
        .unwrap_or(0);
    &text[start..]
}

fn ai_key(field: &FocusedField, reference: &str) -> String {
    format!(
        "{}|{}|{}|{}|{}",
        field.app_id, field.target, field.line, field.suffix, reference
    )
}

/// The engine's own blocklist. The desktop shell syncs it from the same
/// settings gate, so this is a second, cheap check rather than a second policy.
fn app_vetoed(app: &AppHandle, app_id: &str) -> bool {
    app.try_state::<AppState>()
        .and_then(|state| {
            state
                .engine
                .lock()
                .ok()
                .map(|engine| engine.is_app_disabled(app_id))
        })
        .unwrap_or(true)
}

/// The one app gate used by the ghost, the caret icon and the click path.
/// `suggest_all_apps` makes every app eligible except an explicit opt-out;
/// explicit mode accepts only the saved allow-list. The engine's own list and
/// the privacy policy can still veto an app.
fn app_disabled(app: &AppHandle, app_id: &str) -> bool {
    let enabled = app
        .try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| crate::app_enabled_in_settings(&settings, app_id))
        })
        .unwrap_or(false);
    !enabled || app_vetoed(app, app_id)
}

/// Gate for Lekhok's app-owned on-screen keyboard before any synthetic text is
/// sent. The keyboard window is non-activating, so the focused element belongs
/// to the target app. Apply the same privacy decisions as Write anywhere:
/// policy-blocked apps, per-app opt-outs, password/payment/secret fields,
/// blocked site roles and read-only surfaces. No field text is read here.
pub(crate) fn keyboard_target_allowed(app: &AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        if let Some(app_id) = foreground_app_id() {
            if PrivacyPolicy::default().app_blocked(Some(&app_id)) {
                return Err("Lekhok Keyboard is off in this app for privacy.".to_string());
            }
            if app_disabled(app, &app_id) {
                return Err("Lekhok Keyboard is disabled for this app in Settings.".to_string());
            }
        }
        if focused_field_refused() {
            return Err(
                "Lekhok Keyboard is off in password, payment, secret or blocked fields."
                    .to_string(),
            );
        }
        if focused_read_only_surface(app) {
            return Err("This field is read-only. Click an editable text field first.".to_string());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        Err("Lekhok Keyboard typing is implemented on Windows only.".to_string())
    }
}

fn maybe_ai(app: &AppHandle, field: &FocusedField, idle: Duration) {
    maybe_ai_with(app, field, idle, false);
}

/// Ask the model now for an explicit "Suggest now" request. Privacy, app,
/// incognito and sensitive-field checks still run; only the idle debounce,
/// minimum-character floor and duplicate-call throttle are bypassed.
fn maybe_ai_forced(app: &AppHandle, field: &FocusedField) {
    maybe_ai_with(app, field, Duration::ZERO, true);
}

fn maybe_ai_with(app: &AppHandle, field: &FocusedField, idle: Duration, force: bool) {
    if !field.writable {
        diag_update(|value| {
            value.ai_state = "read-only".into();
            value.last_hide_reason = "not-writable".into();
        });
        return;
    }
    let assist = prefs(app);
    if !force
        && !assist.parallel_proofread
        && current_offer().is_some_and(|offer| ghost_text(&offer).1)
    {
        // Keep an automatic local typo/grammar fix chip stable. With the
        // opt-in parallel pass, AI may add non-overlapping fix chips and cache
        // the continuation for the corrected line. An explicit Suggest-now
        // press may also append a model alternate without replacing the fix.
        diag_update(|value| value.ai_state = "paused-by-fix".into());
        return;
    }
    if force {
        trace(format!(
            "maybe_ai force=true ai_on={} source={} incognito={}",
            assist.ai_on, assist.ai_source, assist.incognito
        ));
    }
    if EXPLICIT_AI_ACTIVE.load(Ordering::SeqCst) > 0 {
        diag_update(|value| value.ai_state = "explicit-active".into());
        return;
    }
    // Incognito withdraws every model call, including a local pack. The ghost
    // itself still works from Tier 0; the ghost path never learns either way.
    if !assist.ai_on || assist.incognito {
        diag_update(|value| {
            value.ai_state = if assist.incognito {
                "incognito".into()
            } else {
                "off".into()
            }
        });
        return;
    }
    let local = assist.ai_source == "local";
    if !force {
        let loaded = if local {
            app.try_state::<std::sync::Arc<crate::local_model::LocalModelRuntime>>()
                .map(|runtime| runtime.is_loaded())
                .unwrap_or(false)
        } else {
            true
        };
        let required = if local {
            local_ai_delay(&assist.delay)
        } else {
            ai_delay(&assist.delay)
        };
        if idle < required || (local && !loaded && idle < LOCAL_AI_COLD_IDLE) {
            diag_update(|value| {
                value.ai_state = if local && !loaded && idle >= required {
                    "waiting-local-cold".into()
                } else {
                    "waiting".into()
                };
            });
            return;
        }
    }
    if !local {
        let config = crate::load_ai_config(app);
        if !config.enabled || config.active_model().trim().is_empty() {
            trace(format!(
                "AI config skipped: enabled={} model={:?}",
                config.enabled,
                config.active_model()
            ));
            diag_update(|value| value.ai_state = "no-config".into());
            return;
        }
    }
    let focus_chars = field.line.chars().count() + field.context.chars().count();
    if !force && focus_chars < AI_MIN_CHARS {
        diag_update(|value| value.ai_state = "too-short".into());
        return;
    }
    if app_disabled(app, &field.app_id) {
        diag_update(|value| value.ai_state = "app-disabled".into());
        return;
    }

    let reference = automatic_ai_reference(field);
    let policy = PrivacyPolicy::default();
    let privacy_text = if reference.is_empty() {
        field.line.clone()
    } else {
        format!("{reference}\n{}", field.line)
    };
    if policy
        .check(field.field_kind, Some(&field.app_id), &privacy_text, true)
        .is_some()
    {
        trace("AI assist blocked by privacy gate");
        diag_update(|value| value.ai_state = "privacy-blocked".into());
        return;
    }
    if prose_has_sensitive_data(&privacy_text) {
        trace("AI assist blocked: prose carries a link or identifier");
        diag_update(|value| value.ai_state = "privacy-blocked".into());
        return;
    }

    let key = ai_key(field, &reference);
    if !force {
        let Ok(last) = state().last_ai.lock() else {
            return;
        };
        if let Some(memo) = last.as_ref() {
            // Never call twice for the same snapshot, and cap distinct calls
            // to roughly one per second while the writer is actively typing.
            if memo.key == key || memo.at.elapsed() < ai_min_interval(&assist.delay) {
                return;
            }
        }
    }
    let length = assist.length.clone();
    let style = app_style(app, &field.app_id);
    let request_fingerprint = ghost_fingerprint(
        &field.app_id,
        field.target,
        &field.line,
        &field.suffix,
        &reference,
        &length,
        &style,
    );
    if !force {
        if let Some(cached) = ghost_cache_get(request_fingerprint) {
            // Same surface, line, caret, context and style in this session: show
            // the validated final answer without another network call.
            if let Ok(mut last) = state().last_ai.lock() {
                *last = Some(AiMemo {
                    at: Instant::now(),
                    key,
                });
            }
            let shown = show_ai_offer(
                app,
                cached,
                field.caret,
                field.font_px,
                field.font_style.clone(),
                field.dark,
            );
            if shown {
                set_ghost_phase(GhostPhase::AiReady);
                diag_update(|value| value.ai_state = "ready-cached".into());
            }
            return;
        }
    }
    if state().ai_busy.swap(true, Ordering::SeqCst) {
        if force {
            FORCE_AI_PENDING.store(true, Ordering::SeqCst);
            trace("AI forced queued behind active request");
        }
        diag_update(|value| value.ai_state = "busy".into());
        return;
    }
    let existing_ai = current_offer()
        .is_some_and(|offer| matches!(offer.origin, OfferOrigin::Ai | OfferOrigin::AiFix));
    let variant = if force && existing_ai {
        FORCE_AI_VARIANT
            .fetch_add(1, Ordering::SeqCst)
            .wrapping_add(1)
    } else {
        0
    };
    let generation = state().generation.load(Ordering::SeqCst);
    if let Ok(mut last) = state().last_ai.lock() {
        *last = Some(AiMemo {
            at: Instant::now(),
            key,
        });
    }

    let parallel = assist.parallel_proofread;
    let app = app.clone();
    let base = field.line.clone();
    let suffix = field.suffix.clone();
    let app_id = field.app_id.clone();
    let target = field.target;
    let caret = field.caret;
    let font_px = field.font_px;
    let font_style = field.font_style.clone();
    let dark = field.dark;
    let allow_replace = field.exact;
    state().ai_cancel.store(false, Ordering::SeqCst);
    // Freeze whatever is already visible (a local ghost, fix chips, or an
    // empty slot). Pending AI never paints a placeholder or token-by-token
    // draft; only the validated final answer can appear.
    set_ghost_phase(GhostPhase::AiPending);
    diag_update(|value| value.ai_state = "requesting".into());
    if let Ok(mut metrics) = state().metrics.lock() {
        metrics.model_started = metrics.model_started.saturating_add(1);
    }
    struct AiWorkerDone {
        app: AppHandle,
    }
    impl Drop for AiWorkerDone {
        fn drop(&mut self) {
            // Keep the continuation slot owned until the result has been applied
            // or rejected. Releasing it earlier let the 40 ms loop start another
            // request that raced the queued explicit Suggest-now retry.
            state().ai_busy.store(false, Ordering::SeqCst);
            if !FORCE_AI_PENDING.swap(false, Ordering::SeqCst) {
                return;
            }
            let app = self.app.clone();
            let _ = std::thread::Builder::new()
                .name("lekhok-ghost-force".into())
                .spawn(move || {
                    if let Some(field) = read_focused_field() {
                        if field.writable
                            && !field.field_kind.is_sensitive()
                            && !app_disabled(&app, &field.app_id)
                        {
                            force_suggest(&app);
                        }
                    }
                });
        }
    }
    std::thread::spawn(move || {
        let _worker_done = AiWorkerDone { app: app.clone() };
        // Logical busy starts at request start (0 ms), not at first token. The
        // native icon performs a short smooth morph and holds a minimum dwell so
        // fast cancellations never flash. The guard stays active across model
        // fallback candidates and releases on every exit path.
        let _busy = AiBusyGuard::begin();
        let started = Instant::now();
        let mut first_token_ms: Option<u64> = None;
        let mut stream = |_partial: &str| {
            if first_token_ms.is_none() {
                first_token_ms = Some(started.elapsed().as_millis() as u64);
                let token_ms = first_token_ms.unwrap_or(0);
                // First-token time is diagnostics only. The visible ghost is
                // frozen until the final answer arrives, so nothing flickers.
                diag_update(|value| value.last_ai_first_token_ms = token_ms);
            }
        };
        let result = run_ai(
            &app,
            &base,
            &reference,
            local,
            &length,
            &style,
            variant,
            force,
            &mut stream,
            &state().ai_cancel,
        );
        drop(stream);
        trace(format!(
            "AI done ok={} first_token={:?} total={}ms",
            result.is_some(),
            first_token_ms,
            started.elapsed().as_millis()
        ));
        if let Ok(mut metrics) = state().metrics.lock() {
            if let Some(ms) = first_token_ms {
                metrics.record_first_token(ms);
            }
            if result.is_some() {
                metrics.model_completed = metrics.model_completed.saturating_add(1);
            } else if state().ai_cancel.load(Ordering::SeqCst) {
                metrics.model_cancelled = metrics.model_cancelled.saturating_add(1);
            } else {
                metrics.model_failed = metrics.model_failed.saturating_add(1);
            }
        }
        let restore_local = || {
            if current_offer().is_some() {
                set_ghost_phase(GhostPhase::LocalShown);
            } else {
                set_ghost_phase(GhostPhase::Idle);
            }
        };
        let Some(raw) = result else {
            let cancelled = state().ai_cancel.load(Ordering::SeqCst);
            diag_update(|value| {
                value.ai_state = if cancelled { "cancelled" } else { "failed" }.into();
            });
            if current_offer().is_none() {
                hide(&app);
            } else {
                restore_local();
            }
            return;
        };
        if state().ai_cancel.load(Ordering::SeqCst) {
            diag_update(|value| value.ai_state = "cancelled".into());
            restore_local();
            return;
        }
        if state().generation.load(Ordering::SeqCst) != generation {
            if !visible_offer_matches(&base, &suffix) {
                trace("AI result discarded: offer gone or changed");
                diag_update(|value| value.ai_state = "stale".into());
                restore_local();
                return;
            }
            trace("AI result kept across a repaint");
        }
        if let Some(current) = current_offer() {
            if !same_offer_line(&current.base, &base)
                || line_without_linebreaks(&current.suffix) != line_without_linebreaks(&suffix)
            {
                diag_update(|value| value.ai_state = "stale".into());
                restore_local();
                return;
            }
            if !force && !parallel && ghost_text(&current).1 {
                // A local fix chip took the slot while an automatic model
                // request was running. Explicit Suggest-now thinks; the opt-in
                // parallel lane keeps local fixes primary and adds AI fixes
                // only on non-overlapping spans.
                diag_update(|value| value.ai_state = "paused-by-fix".into());
                restore_local();
                return;
            }
        }
        let Some(fresh) = read_focused_field() else {
            diag_update(|value| value.ai_state = "stale".into());
            restore_local();
            return;
        };
        if fresh.app_id != app_id
            || fresh.target != target
            || !same_offer_line(&fresh.line, &base)
            || line_without_linebreaks(&fresh.suffix) != line_without_linebreaks(&suffix)
        {
            diag_update(|value| value.ai_state = "stale".into());
            restore_local();
            return;
        }
        let fresh_fingerprint = ghost_fingerprint(
            &fresh.app_id,
            fresh.target,
            &fresh.line,
            &fresh.suffix,
            &reference,
            &length,
            &style,
        );
        if fresh_fingerprint != request_fingerprint {
            diag_update(|value| value.ai_state = "stale".into());
            restore_local();
            return;
        }
        let Some(analysis) = analyze_assist(&base, &raw) else {
            trace("AI assist output rejected");
            diag_update(|value| value.ai_state = "rejected".into());
            restore_local();
            return;
        };
        if !analysis.edits.is_empty() {
            // Corrections stay exact span chips. The continuation was generated
            // for the corrected text, so it is cached under that line's
            // fingerprint and never previewed on the uncorrected line.
            let mut fixes = Vec::new();
            if allow_replace {
                for edit in &analysis.edits {
                    if edit.end > base.len()
                        || edit.start >= edit.end
                        || !base.is_char_boundary(edit.start)
                        || !base.is_char_boundary(edit.end)
                    {
                        continue;
                    }
                    let mut replacement = String::with_capacity(
                        base.len() - (edit.end - edit.start) + edit.replacement.len(),
                    );
                    replacement.push_str(&base[..edit.start]);
                    replacement.push_str(&edit.replacement);
                    replacement.push_str(&base[edit.end..]);
                    if replacement != base {
                        fixes.push(Offer {
                            base: base.clone(),
                            replacement,
                            suffix: suffix.clone(),
                            allow_replace,
                            app_id: app_id.clone(),
                            target,
                            origin: OfferOrigin::AiFix,
                        });
                    }
                }
            }
            if fixes.is_empty() {
                diag_update(|value| value.ai_state = "rejected".into());
                restore_local();
                return;
            }
            if let Some(merged_corrected) = analysis.merged.as_ref() {
                let corrected_fingerprint = ghost_fingerprint(
                    &app_id,
                    target,
                    &analysis.corrected_base,
                    &suffix,
                    &reference,
                    &length,
                    &style,
                );
                let cached = Offer {
                    base: analysis.corrected_base.clone(),
                    replacement: merged_corrected.clone(),
                    suffix: suffix.clone(),
                    allow_replace,
                    app_id: app_id.clone(),
                    target,
                    origin: OfferOrigin::Ai,
                };
                ghost_cache_put(corrected_fingerprint, &cached);
            }
            let shown = show_ai_fixes(&app, fixes, caret, font_px, font_style, dark);
            if shown {
                if force {
                    let active_is_ai = state()
                        .shown
                        .lock()
                        .ok()
                        .and_then(|slot| {
                            slot.as_ref().and_then(|current| {
                                current.offers.get(current.index).map(|offer| {
                                    matches!(offer.origin, OfferOrigin::Ai | OfferOrigin::AiFix)
                                })
                            })
                        })
                        .unwrap_or(true);
                    if !active_is_ai {
                        cycle(&app);
                    }
                }
                set_ghost_phase(GhostPhase::AiReady);
            } else {
                restore_local();
            }
            diag_update(|value| {
                value.ai_state = if shown { "ready-fixes" } else { "stale" }.into();
            });
            return;
        }
        let Some(replacement) = analysis.merged else {
            diag_update(|value| value.ai_state = "rejected".into());
            restore_local();
            return;
        };
        let offer = Offer {
            base,
            replacement,
            suffix,
            allow_replace,
            app_id,
            target,
            origin: OfferOrigin::Ai,
        };
        ghost_cache_put(request_fingerprint, &offer);
        let shown = show_ai_offer(&app, offer, caret, font_px, font_style, dark);
        if shown {
            if force {
                let active_is_ai = state()
                    .shown
                    .lock()
                    .ok()
                    .and_then(|slot| {
                        slot.as_ref().and_then(|current| {
                            current.offers.get(current.index).map(|offer| {
                                matches!(offer.origin, OfferOrigin::Ai | OfferOrigin::AiFix)
                            })
                        })
                    })
                    .unwrap_or(true);
                if !active_is_ai {
                    cycle(&app);
                }
            }
            set_ghost_phase(GhostPhase::AiReady);
        } else {
            restore_local();
        }
        diag_update(|value| value.ai_state = if shown { "ready" } else { "stale" }.into());
    });
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ProofEdit {
    start: usize,
    end: usize,
    replacement: String,
}

fn word_spans(text: &str) -> Vec<(usize, usize, &str)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (index, ch) in text.char_indices() {
        if ch.is_whitespace() {
            if let Some(begin) = start.take() {
                out.push((begin, index, &text[begin..index]));
            }
        } else if start.is_none() {
            start = Some(index);
        }
    }
    if let Some(begin) = start {
        out.push((begin, text.len(), &text[begin..]));
    }
    out
}

/// Convert a corrected line into exact single-token fixes. A fix can only be
/// offered when the replacement is one contiguous word span, so its preview
/// (`old → new`) is the exact text that accepting inserts. No-op, token-count
/// changes, cross-script rewrites, and large rewrites are rejected. Returned
/// edits are sorted nearest the end of the line first.
fn proofread_edits(base: &str, corrected: &str) -> Vec<ProofEdit> {
    let corrected = corrected.trim();
    if corrected.is_empty() {
        return Vec::new();
    }
    let left = word_spans(base);
    let right = word_spans(corrected);
    if left.is_empty() || left.len() != right.len() {
        return Vec::new();
    }
    let mut edits = Vec::new();
    for ((start, end, before), (_, _, after)) in left.iter().zip(right.iter()) {
        if before == after {
            continue;
        }
        if before.chars().count() > 40
            || after.chars().count() > 40
            || after.chars().any(char::is_control)
            || lekhok_core::tokenizer::script_of(before) != lekhok_core::tokenizer::script_of(after)
        {
            return Vec::new();
        }
        edits.push(ProofEdit {
            start: *start,
            end: *end,
            replacement: (*after).to_string(),
        });
    }
    if edits.len() > 4 {
        return Vec::new();
    }
    edits.sort_by(|a, b| b.start.cmp(&a.start));
    edits
}

fn proofread_offers(
    base: &str,
    suffix: &str,
    corrected: &str,
    exact: bool,
    app_id: &str,
    target: isize,
) -> Vec<Offer> {
    if !exact || base.trim().is_empty() {
        return Vec::new();
    }
    let corrected_chars = corrected.trim().chars().count();
    if corrected_chars == 0 || corrected_chars > base.chars().count().saturating_mul(2) + 120 {
        return Vec::new();
    }
    proofread_edits(base, corrected)
        .into_iter()
        .filter_map(|edit| {
            if edit.end > base.len()
                || !base.is_char_boundary(edit.start)
                || !base.is_char_boundary(edit.end)
            {
                return None;
            }
            let mut replacement = String::with_capacity(
                base.len() - (edit.end - edit.start) + edit.replacement.len(),
            );
            replacement.push_str(&base[..edit.start]);
            replacement.push_str(&edit.replacement);
            replacement.push_str(&base[edit.end..]);
            (replacement != base).then_some(Offer {
                base: base.to_string(),
                replacement,
                suffix: suffix.to_string(),
                allow_replace: true,
                app_id: app_id.to_string(),
                target,
                origin: OfferOrigin::AiFix,
            })
        })
        .collect()
}

/// Automatic model grammar/typo fixes. Runs only when the writer explicitly
/// enabled the AI pass, after a longer idle pause, and only when no local
/// deterministic/learned correction is already pending (local-first hierarchy).
/// The result is shown as inline `old → new` fix chips in the ghost overlay,
/// never in the caret action popup.
/// Legacy standalone proofreading pass (separate `AiAction::Grammar` request).
///
/// Automatic proofread now travels inside the combined `AiAction::Assist`
/// answer handled by `maybe_ai_with`, so this lane no longer runs on its own.
/// It stays for reference/tests until the separate opt-in lane is retired.
#[allow(dead_code)]
fn maybe_proofread(app: &AppHandle, field: &FocusedField, idle: Duration) {
    if !field.writable {
        diag_update(|value| value.proofread_state = "read-only".into());
        return;
    }
    let assist = prefs(app);
    if !assist.ai_on || assist.incognito {
        return;
    }
    if EXPLICIT_AI_ACTIVE.load(Ordering::SeqCst) > 0 {
        diag_update(|value| value.proofread_state = "explicit-active".into());
        return;
    }
    if idle < PROOFREAD_IDLE || !field.exact {
        return;
    }
    let local = assist.ai_source == "local";
    if local {
        let loaded = app
            .try_state::<std::sync::Arc<crate::local_model::LocalModelRuntime>>()
            .map(|runtime| runtime.is_loaded())
            .unwrap_or(false);
        if !should_start_auto_local_ai(idle, &assist.delay, loaded) {
            diag_update(|value| {
                value.proofread_state = if loaded {
                    "waiting-stable".into()
                } else {
                    "waiting-cold".into()
                }
            });
            return;
        }
    }
    let parallel = assist.parallel_proofread;
    if !parallel && current_offer().is_some_and(|offer| ghost_text(&offer).1) {
        return;
    }
    let reference = automatic_ai_reference(field);
    let key = format!(
        "proofread|parallel={parallel}\n{}",
        ai_key(field, &reference)
    );
    if let Ok(last) = state().last_proofread.lock() {
        if let Some(memo) = last.as_ref() {
            if memo.key == key || memo.at.elapsed() < PROOFREAD_MIN_INTERVAL {
                return;
            }
        }
    }
    if !parallel {
        let local_pending = app
            .try_state::<AppState>()
            .and_then(|state| {
                let engine = state.engine.lock().ok()?;
                Some(
                    !engine
                        .inline_corrections(
                            &field.line,
                            Some(&field.context),
                            field.field_kind,
                            Some(&field.app_id),
                        )
                        .is_empty(),
                )
            })
            .unwrap_or(true);
        if local_pending {
            // Remember this snapshot as "locally blocked" so the 40 ms loop does
            // not rescan the line/dictionary until the text or eligibility changes.
            if let Ok(mut last) = state().last_proofread.lock() {
                *last = Some(AiMemo {
                    at: Instant::now(),
                    key,
                });
            }
            diag_update(|value| value.proofread_state = "local-pending".into());
            return;
        }
    }
    let focus_chars = field.line.chars().count() + field.context.chars().count();
    if focus_chars < AI_MIN_CHARS || app_disabled(app, &field.app_id) {
        return;
    }
    // The cloud proofread lane is independent and may run beside a
    // continuation. The single local runtime slot still serializes local
    // continuation/proofread so a local pack is never asked twice at once.
    if local && state().ai_busy.load(Ordering::SeqCst) {
        return;
    }
    if !local {
        let config = crate::load_ai_config(app);
        if !config.enabled || config.active_model().trim().is_empty() {
            diag_update(|value| value.proofread_state = "no-config".into());
            return;
        }
    }
    let policy = PrivacyPolicy::default();
    let privacy_text = if reference.is_empty() {
        field.line.clone()
    } else {
        format!("{reference}\n{}", field.line)
    };
    if policy
        .check(field.field_kind, Some(&field.app_id), &privacy_text, true)
        .is_some()
        || prose_has_sensitive_data(&privacy_text)
    {
        diag_update(|value| value.proofread_state = "privacy-blocked".into());
        return;
    }
    if state().proofread_busy.swap(true, Ordering::SeqCst) {
        return;
    }
    let generation = state().generation.load(Ordering::SeqCst);
    if let Ok(mut last) = state().last_proofread.lock() {
        *last = Some(AiMemo {
            at: Instant::now(),
            key,
        });
    }
    let app = app.clone();
    let base = field.line.clone();
    let suffix = field.suffix.clone();
    let app_id = field.app_id.clone();
    let target = field.target;
    let caret = field.caret;
    let font_px = field.font_px;
    let font_style = field.font_style.clone();
    let dark = field.dark;
    state().proofread_cancel.store(false, Ordering::SeqCst);
    let prompt_reference = tail_chars(&reference, GHOST_CONTEXT_CHARS).to_string();
    diag_update(|value| value.proofread_state = "requesting".into());
    std::thread::spawn(move || {
        let _done = ProofreadBusyGuard;
        // Proofread now shows the same 0 ms logical busy state as the ghost;
        // the native icon fades smoothly and holds its minimum dwell.
        let _busy = AiBusyGuard::begin();
        let request = AiActionRequest {
            action: AiAction::Grammar,
            text: base.clone(),
            context: (!prompt_reference.trim().is_empty()).then_some(prompt_reference),
            instruction: None,
        };
        let started = Instant::now();
        let result = run_proofread_ai(&app, &request, local, &state().proofread_cancel).ok();
        trace(format!(
            "proofread AI done ok={} cancelled={} total={}ms",
            result.is_some(),
            state().proofread_cancel.load(Ordering::SeqCst),
            started.elapsed().as_millis()
        ));
        if state().proofread_cancel.load(Ordering::SeqCst) {
            diag_update(|value| value.proofread_state = "cancelled".into());
            return;
        }
        let Some(corrected) = result else {
            diag_update(|value| value.proofread_state = "failed".into());
            return;
        };
        if state().generation.load(Ordering::SeqCst) != generation
            && !visible_offer_matches(&base, &suffix)
        {
            diag_update(|value| value.proofread_state = "stale".into());
            return;
        }
        if let Some(current) = current_offer() {
            if !same_offer_line(&current.base, &base)
                || line_without_linebreaks(&current.suffix) != line_without_linebreaks(&suffix)
            {
                diag_update(|value| value.proofread_state = "stale".into());
                return;
            }
        }
        let Some(fresh) = read_focused_field() else {
            diag_update(|value| value.proofread_state = "stale".into());
            return;
        };
        if fresh.app_id != app_id
            || fresh.target != target
            || !same_offer_line(&fresh.line, &base)
            || line_without_linebreaks(&fresh.suffix) != line_without_linebreaks(&suffix)
        {
            diag_update(|value| value.proofread_state = "stale".into());
            return;
        }
        let offers = proofread_offers(&base, &suffix, &corrected, fresh.exact, &app_id, target);
        if offers.is_empty() {
            diag_update(|value| value.proofread_state = "no-change".into());
            return;
        }
        let shown = show_ai_fixes(&app, offers, caret, font_px, font_style, dark);
        diag_update(|value| {
            value.proofread_state = if shown {
                "ready".into()
            } else {
                "stale".into()
            }
        });
    });
}

fn assist_instruction(length: &str, style: &str) -> String {
    let target = match length {
        "short" => "at most five words",
        "long" => "up to a short paragraph of two to four sentences",
        _ => "at most one short sentence",
    };
    let base = format!(
        "Fix only clear spelling, grammar and punctuation errors in Text, keeping names, numbers, \
URLs and mixed Bengali/English words unchanged. Then continue Text naturally with {target} in \
the language of the final segment. Context is reference only: do not repeat or rewrite it. \
Return only the complete corrected and continued Text, with no labels, quotes or commentary."
    );
    let tone = match style {
        "professional" => " Use a professional, polished tone.",
        "friendly" => " Use a warm, friendly tone.",
        "concise" => " Be concise and direct.",
        "warm" => " Use a warm, considerate tone.",
        "direct" => " Be direct and plain.",
        _ => "",
    };
    format!("{base}{tone}")
}

fn style_for_app(styles: &BTreeMap<String, String>, app_id: &str) -> String {
    styles
        .get(&app_id.trim().to_ascii_lowercase())
        .cloned()
        .unwrap_or_else(|| "neutral".to_string())
}

fn ghost_mode_label(style: &str, length: &str) -> &'static str {
    match style {
        "professional" => "formal",
        "friendly" => "friendly",
        "concise" => "concise",
        _ if length == "long" => "extended",
        _ => "neutral",
    }
}

fn app_style(app: &AppHandle, app_id: &str) -> String {
    app.try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| style_for_app(&settings.assist_styles, app_id))
        })
        .unwrap_or_else(|| "neutral".to_string())
}

fn caret_instruction(mode: &str) -> &'static str {
    match mode {
        "extend" => {
            "Continue the text with one short sentence. Return only the continuation, with no quotes, label, markdown or explanation. Context is reference only; do not repeat it."
        }
        "friendly" => {
            "Rewrite Text in a warm, friendly tone. Preserve the meaning and language. Return only the rewritten Text, with no quotes, label, markdown or explanation."
        }
        "professional" => {
            "Rewrite Text in a professional, polished tone. Preserve the meaning and language. Return only the rewritten Text, with no quotes, label, markdown or explanation."
        }
        "concise" => {
            "Make Text shorter and clearer without losing meaning. Preserve the language. Return only the rewritten Text, with no quotes, label, markdown or explanation."
        }
        "warm" => {
            "Rewrite Text in a warm, considerate tone. Preserve the meaning and language. Return only the rewritten Text, with no quotes, label, markdown or explanation."
        }
        "direct" => {
            "Rewrite Text in a direct, plain tone. Preserve the meaning and language. Return only the rewritten Text, with no quotes, label, markdown or explanation."
        }
        "rephrase" => {
            "Rephrase Text without changing its meaning. Preserve the language. Return only the rewritten Text, with no quotes, label, markdown or explanation."
        }
        "proofread" => {
            "Proofread Text: correct spelling, grammar and punctuation while preserving meaning, tone and language. Return only the corrected Text, with no quotes, label, markdown or explanation."
        }
        "summarize" => {
            "Summarize Text concisely in the same language, keeping the important points. Return only the summary, with no quotes, label, markdown or explanation."
        }
        "expand" => {
            "Expand Text by elaborating its meaning clearly in the same language. Return only the expanded Text, with no quotes, label, markdown or explanation."
        }
        _ => {
            "Rewrite Text in a neutral tone. Preserve the meaning and language. Return only the rewritten Text, with no quotes, label, markdown or explanation."
        }
    }
}

/// Memory-only, trimmed, code-point bounded prompt for the New action.
fn bound_menu_prompt(prompt: Option<&str>) -> String {
    prompt
        .unwrap_or("")
        .trim()
        .chars()
        .take(MENU_PROMPT_MAX_CHARS)
        .collect()
}

fn caret_mode_instruction(mode: &str) -> String {
    match mode {
        "reply" => MENU_REPLY_INSTRUCTION.to_string(),
        "new" => MENU_NEW_INSTRUCTION.to_string(),
        _ => caret_instruction(mode).to_string(),
    }
}

fn caret_is_continuation(mode: &str) -> bool {
    mode == "extend"
}

/// Chrome/Gmail contenteditables can hold zero-width placeholder characters
/// when visually empty. Treat whitespace and common zero-width markers as blank
/// for scope/empty-field/Insert detection.
fn menu_text_is_blank(text: &str) -> bool {
    text.chars().all(|ch| {
        ch.is_whitespace()
            || matches!(
                ch,
                '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{2060}' | '\u{feff}' | '\u{fffc}'
            )
    })
}

/// Clipboard fallback is safe only when the focused line has no text to replace.
fn clipboard_fallback_allowed(field_line: &str) -> bool {
    menu_text_is_blank(field_line)
}

/// Bounded, trimmed, memory-only. Code-point slicing, not UTF-16 units.
fn bound_clipboard_text(text: &str) -> String {
    text.trim().chars().take(CLIPBOARD_MAX_CHARS).collect()
}

#[cfg(windows)]
fn read_clipboard_text() -> Option<String> {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    use windows::Win32::System::Ole::CF_UNICODETEXT;

    unsafe {
        if OpenClipboard(None).is_err() {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT.0 as u32).ok()?;
            if handle.is_invalid() {
                return None;
            }
            let global = HGLOBAL(handle.0);
            let pointer = GlobalLock(global) as *const u16;
            if pointer.is_null() {
                return None;
            }
            let units = (GlobalSize(global) / 2).min(CLIPBOARD_MAX_CHARS + 1);
            let mut length = 0usize;
            while length < units && *pointer.add(length) != 0 {
                length += 1;
            }
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(pointer, length));
            let _ = GlobalUnlock(global);
            Some(text)
        })();
        let _ = CloseClipboard();
        result
    }
}

#[cfg(not(windows))]
fn read_clipboard_text() -> Option<String> {
    None
}

/// Replace the clipboard text. The caller restores the previous text after the
/// paste; the clipboard is never logged or persisted.
#[cfg(windows)]
fn write_clipboard_text(text: &str) -> Result<(), String> {
    use windows::Win32::Foundation::{HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Ole::CF_UNICODETEXT;

    unsafe {
        OpenClipboard(None).map_err(|error| error.to_string())?;
        let result = (|| -> Result<(), String> {
            EmptyClipboard().map_err(|error| error.to_string())?;
            let mut units: Vec<u16> = text.encode_utf16().collect();
            units.push(0);
            let bytes = units.len() * 2;
            let global: HGLOBAL =
                GlobalAlloc(GMEM_MOVEABLE, bytes).map_err(|error| error.to_string())?;
            let pointer = GlobalLock(global) as *mut u16;
            if pointer.is_null() {
                return Err("clipboard memory lock failed".to_string());
            }
            std::ptr::copy_nonoverlapping(units.as_ptr(), pointer, units.len());
            let _ = GlobalUnlock(global);
            SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(global.0)))
                .map_err(|error| error.to_string())?;
            Ok(())
        })();
        let _ = CloseClipboard();
        result
    }
}

#[cfg(not(windows))]
fn write_clipboard_text(_text: &str) -> Result<(), String> {
    Err("Clipboard is available on Windows only.".to_string())
}

/// Copy every clipboard format this process can own into private handles, so a
/// paste can put the writer's clipboard back exactly. Handles are restored with
/// `SetClipboardData`, which takes ownership; a failed set leaks a small handle
/// rather than losing the writer's data.
#[cfg(windows)]
struct ClipboardSnapshot {
    items: Vec<(u32, windows::Win32::Foundation::HANDLE)>,
}

#[cfg(windows)]
unsafe fn capture_clipboard() -> Option<ClipboardSnapshot> {
    use windows::Win32::Foundation::{HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EnumClipboardFormats, GetClipboardData, OpenClipboard,
    };
    use windows::Win32::System::Memory::{
        GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
    };
    use windows::Win32::System::Ole::{CF_BITMAP, CF_OWNERDISPLAY, CF_PALETTE};
    use windows::Win32::UI::WindowsAndMessaging::{CopyImage, IMAGE_BITMAP, LR_DEFAULTCOLOR};

    if OpenClipboard(None).is_err() {
        return None;
    }
    let mut items = Vec::new();
    let mut format = 0u32;
    loop {
        format = EnumClipboardFormats(format);
        if format == 0 {
            break;
        }
        let Ok(handle) = GetClipboardData(format) else {
            continue;
        };
        if handle.is_invalid() {
            continue;
        }
        if format == CF_BITMAP.0 as u32 {
            if let Ok(copy) = CopyImage(HANDLE(handle.0), IMAGE_BITMAP, 0, 0, LR_DEFAULTCOLOR) {
                if !copy.is_invalid() {
                    items.push((format, copy));
                }
            }
            continue;
        }
        // Palette/owner-display handles are not global memory. Skipping them
        // is better than copying arbitrary bytes and restoring a broken format.
        if format == CF_PALETTE.0 as u32 || format == CF_OWNERDISPLAY.0 as u32 {
            continue;
        }
        let global = HGLOBAL(handle.0);
        let size = GlobalSize(global);
        if size == 0 {
            continue;
        }
        let source = GlobalLock(global) as *const u8;
        if source.is_null() {
            continue;
        }
        let Ok(copy) = GlobalAlloc(GMEM_MOVEABLE, size) else {
            let _ = GlobalUnlock(global);
            continue;
        };
        let destination = GlobalLock(copy) as *mut u8;
        if destination.is_null() {
            let _ = GlobalUnlock(global);
            continue;
        }
        std::ptr::copy_nonoverlapping(source, destination, size);
        let _ = GlobalUnlock(global);
        let _ = GlobalUnlock(copy);
        items.push((format, HANDLE(copy.0)));
    }
    let _ = CloseClipboard();
    Some(ClipboardSnapshot { items })
}

#[cfg(windows)]
unsafe fn restore_clipboard(snapshot: &ClipboardSnapshot) {
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };

    if OpenClipboard(None).is_err() {
        return;
    }
    let _ = EmptyClipboard();
    for (format, handle) in &snapshot.items {
        // Ownership transfers to the clipboard on success.
        let _ = SetClipboardData(*format, Some(*handle));
    }
    let _ = CloseClipboard();
}

/// Paste long text through the clipboard and put the previous clipboard back.
/// Returns `Ok(false)` when the clipboard is unavailable and the caller should
/// use Unicode keystrokes instead.
#[cfg(windows)]
fn paste_via_clipboard(text: &str) -> Result<bool, String> {
    let previous = unsafe { capture_clipboard() };
    trace(format!(
        "clipboard paste chars={} snapshot={}",
        text.chars().count(),
        previous
            .as_ref()
            .map(|snapshot| snapshot.items.len())
            .unwrap_or(0)
    ));
    let result = (|| -> Result<(), String> {
        write_clipboard_text(text)?;
        // Give the target a moment to see the new clipboard before Ctrl+V.
        std::thread::sleep(Duration::from_millis(60));
        crate::send_paste()?;
        // Notepad++'s Scintilla host can handle Ctrl+V after the keystroke
        // batch returns. Keep the text on the clipboard long enough for the
        // paste to complete before restoring the writer's clipboard.
        std::thread::sleep(Duration::from_millis(700));
        Ok(())
    })();
    if let Some(previous) = &previous {
        unsafe { restore_clipboard(previous) };
    }
    if let Err(error) = &result {
        trace(format!("clipboard paste failed: {error}"));
    }
    result.map(|_| true)
}

#[cfg(not(windows))]
fn paste_via_clipboard(_text: &str) -> Result<bool, String> {
    Ok(false)
}

/// Long accepts use the clipboard: synthetic Unicode keystrokes are dropped by
/// RichEdit hosts under load. A failure falls back to per-character Unicode.
#[cfg(windows)]
fn target_is_scintilla(target: isize) -> bool {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::GetClassNameW;

    if target == 0 {
        return false;
    }
    let mut class = [0u16; 96];
    let len = unsafe { GetClassNameW(HWND(target as *mut core::ffi::c_void), &mut class) };
    len > 0
        && String::from_utf16_lossy(&class[..len as usize])
            .to_ascii_lowercase()
            .contains("scintilla")
}

#[cfg(not(windows))]
fn target_is_scintilla(_target: isize) -> bool {
    false
}

fn insert_accepted_text(text: &str, prefer_unicode: bool) -> Result<(), String> {
    if text.chars().count() > 8 && !prefer_unicode {
        match paste_via_clipboard(text) {
            Ok(true) => return Ok(()),
            Ok(false) => {}
            Err(error) => trace(format!("clipboard paste failed: {error}")),
        }
    }
    crate::send_unicode(text)
}

/// Explicit caret-menu action. Reads the focused field on the worker thread,
/// runs the configured local/cloud model and paints the result as the normal
/// ghost or fix chip. The panel never steals focus.
fn emit_caret_error(app: &AppHandle, generation: u64, message: &str) {
    if generation != CARET_MENU_GENERATION.load(Ordering::SeqCst) {
        return;
    }
    let _ = app.emit(
        "lekhok-caret-menu-state",
        serde_json::json!({ "state": "error", "message": message }),
    );
}

fn menu_action_can_apply(action: &PendingMenuAction) -> bool {
    match action {
        PendingMenuAction::Reply { .. } => false,
        PendingMenuAction::Selection { replacement, .. }
        | PendingMenuAction::Insert { replacement } => !replacement.trim().is_empty(),
        PendingMenuAction::WholeField {
            original,
            replacement,
        } => {
            !replacement.trim().is_empty()
                && !original.trim().is_empty()
                && replacement != original
                && replacement.chars().count() <= MENU_RESULT_MAX_CHARS
        }
    }
}

/// Whether the caret menu may offer Apply for this action on this field. A
/// whole-field replacement requires a safe writer path captured by the reader;
/// `ApplyPath::Unknown` fields stay Copy-only instead of failing after Run.
fn menu_action_can_apply_with_path(field: &FocusedField, action: &PendingMenuAction) -> bool {
    if !field.writable || !menu_action_can_apply(action) {
        return false;
    }
    match action {
        PendingMenuAction::WholeField { .. } => !matches!(field.apply_path, ApplyPath::Unknown),
        _ => true,
    }
}

fn pending_menu_field() -> Option<FocusedField> {
    MENU_FIELD.lock().ok().and_then(|slot| slot.clone())
}

fn clear_pending_result() {
    if let Ok(mut slot) = PENDING_MENU_RESULT.lock() {
        *slot = None;
    }
}

/// Explicit caret-menu action. Runs the local/cloud model against the whole
/// focused field (or the selected text when one exists) captured when the
/// panel opened, and shows the result inside the panel. Nothing is written to
/// the target until the writer presses Apply.
pub fn caret_run(app: AppHandle, mode: String, use_clipboard: bool, prompt: Option<String>) {
    let handle = app.clone();
    let generation = CARET_MENU_GENERATION.load(Ordering::SeqCst);
    let busy = AiBusyGuard::begin();
    let mode = mode.trim().to_ascii_lowercase();
    let reply_mode = mode == "reply";
    let new_mode = mode == "new";
    let prompt_text = bound_menu_prompt(prompt.as_deref());
    std::thread::spawn(move || {
        let _busy = busy;
        if generation != CARET_MENU_GENERATION.load(Ordering::SeqCst) {
            return;
        }
        clear_pending_result();
        let _ = handle.emit(
            "lekhok-caret-menu-state",
            serde_json::json!({ "state": "running" }),
        );
        let Some(field) = pending_menu_field().or_else(read_menu_field) else {
            emit_caret_error(&handle, generation, "No editable field is focused.");
            return;
        };
        if app_disabled(&handle, &field.app_id)
            || field.field_kind.is_sensitive()
            || focused_field_refused()
            || PrivacyPolicy::default().app_blocked(Some(&field.app_id))
        {
            emit_caret_error(&handle, generation, "This field is not available.");
            return;
        }
        if new_mode && prompt_text.is_empty() {
            emit_caret_error(&handle, generation, "Write a prompt for the new text.");
            return;
        }
        let selection = field
            .selection
            .as_deref()
            .filter(|text| !menu_text_is_blank(text))
            .map(str::to_string);
        enum RunScope {
            Clipboard,
            Selection(String),
            WholeField(String),
            NewPrompt,
        }
        let (input, scope) = if new_mode {
            (prompt_text.clone(), RunScope::NewPrompt)
        } else if use_clipboard {
            let field_empty = !field.whole_text_too_long
                && field
                    .whole_text
                    .as_deref()
                    .is_none_or(clipboard_fallback_allowed);
            if selection.is_some() || !field_empty {
                emit_caret_error(
                    &handle,
                    generation,
                    "Clipboard fallback needs an empty field.",
                );
                return;
            }
            let Some(clipboard) = read_clipboard_text() else {
                emit_caret_error(&handle, generation, "The clipboard has no text.");
                return;
            };
            let clipboard = bound_clipboard_text(&clipboard);
            if clipboard.is_empty() {
                emit_caret_error(&handle, generation, "The clipboard has no text.");
                return;
            }
            (clipboard, RunScope::Clipboard)
        } else if let Some(selected) = selection.as_ref() {
            (
                selected.trim().to_string(),
                RunScope::Selection(selected.clone()),
            )
        } else {
            match field.whole_text.as_ref() {
                Some(text) if !menu_text_is_blank(text) => {
                    (text.clone(), RunScope::WholeField(text.clone()))
                }
                Some(_) => {
                    emit_caret_error(
                        &handle,
                        generation,
                        if reply_mode {
                            "Select the message to reply to, or tick clipboard as the source."
                        } else {
                            "Type or select something before using the action menu."
                        },
                    );
                    return;
                }
                None if field.whole_text_too_long => {
                    emit_caret_error(
                        &handle,
                        generation,
                        "This field is longer than 8,000 characters. Select a shorter section.",
                    );
                    return;
                }
                None => {
                    emit_caret_error(
                        &handle,
                        generation,
                        "Could not read the entire field. Select text and try again.",
                    );
                    return;
                }
            }
        };
        // Whole-field mode sends the complete field as the action text; it
        // must not also duplicate earlier lines as a reference. Selection and
        // clipboard actions keep the focused field's read-only reference.
        // Reply and New never pull surrounding field context into the request.
        let reference = if new_mode || reply_mode {
            String::new()
        } else {
            match &scope {
                RunScope::WholeField(_) | RunScope::NewPrompt => String::new(),
                _ => ai_reference(&field),
            }
        };
        let privacy_text = if new_mode {
            prompt_text.clone()
        } else if reference.is_empty() {
            input.clone()
        } else {
            format!("{reference}\n{input}")
        };
        if PrivacyPolicy::default()
            .check(field.field_kind, Some(&field.app_id), &privacy_text, true)
            .is_some()
            || prose_has_sensitive_data(&privacy_text)
        {
            emit_caret_error(&handle, generation, "Sensitive content is never sent.");
            return;
        }
        let request = AiActionRequest {
            action: AiAction::Custom,
            text: input.clone(),
            context: (!reference.trim().is_empty()).then_some(reference),
            instruction: Some(caret_mode_instruction(&mode)),
        };
        let output = match run_caret_ai(&handle, &request) {
            Ok(output) => output,
            Err(error) => {
                emit_caret_error(&handle, generation, &error.to_string());
                return;
            }
        };
        let model_text = output.trim().trim_matches('"').trim().to_string();
        if model_text.is_empty() {
            emit_caret_error(
                &handle,
                generation,
                "The model returned no usable text. Retry or choose another model.",
            );
            return;
        }
        let (action, preview, label) = if reply_mode {
            if model_text.chars().count() > MENU_RESULT_MAX_CHARS {
                emit_caret_error(
                    &handle,
                    generation,
                    "The model result is too long to preview safely.",
                );
                return;
            }
            (
                PendingMenuAction::Reply {
                    replacement: model_text.clone(),
                },
                model_text.clone(),
                format!("Reply draft · {} chars", model_text.chars().count()),
            )
        } else if new_mode {
            if model_text.chars().count() > MENU_RESULT_MAX_CHARS {
                emit_caret_error(
                    &handle,
                    generation,
                    "The model result is too long to preview safely.",
                );
                return;
            }
            let replacement = model_text.clone();
            let chars = replacement.chars().count();
            if let Some(selected) = selection.as_ref() {
                (
                    PendingMenuAction::Selection {
                        selected: selected.clone(),
                        replacement: replacement.clone(),
                    },
                    replacement,
                    format!("New text for selection · {chars} chars"),
                )
            } else if field.whole_text.as_deref().is_some_and(menu_text_is_blank) {
                (
                    PendingMenuAction::Insert {
                        replacement: replacement.clone(),
                    },
                    replacement,
                    format!("New text · {chars} chars"),
                )
            } else if let Some(original) = field
                .whole_text
                .as_ref()
                .filter(|text| !menu_text_is_blank(text))
            {
                (
                    PendingMenuAction::WholeField {
                        original: original.clone(),
                        replacement: replacement.clone(),
                    },
                    replacement,
                    format!("New text · {chars} chars"),
                )
            } else {
                emit_caret_error(
                    &handle,
                    generation,
                    "Could not read the field. Place the caret in an empty field or select text.",
                );
                return;
            }
        } else {
            match scope {
                RunScope::Clipboard => (
                    PendingMenuAction::Insert {
                        replacement: model_text.clone(),
                    },
                    model_text.clone(),
                    "Clipboard source".to_string(),
                ),
                RunScope::Selection(selected) => {
                    let replacement = if caret_is_continuation(&mode) {
                        match merge_field_extension(&selected, &model_text) {
                            Some(merged) => merged,
                            None => {
                                emit_caret_error(
                                    &handle,
                                    generation,
                                    "The model returned no usable change.",
                                );
                                return;
                            }
                        }
                    } else {
                        model_text.clone()
                    };
                    if replacement.trim() == selected.trim() || replacement.trim().is_empty() {
                        emit_caret_error(
                            &handle,
                            generation,
                            "The model returned no usable change.",
                        );
                        return;
                    }
                    if replacement.chars().count() > MENU_RESULT_MAX_CHARS {
                        emit_caret_error(
                            &handle,
                            generation,
                            "The model result is too long to preview safely.",
                        );
                        return;
                    }
                    (
                        PendingMenuAction::Selection {
                            selected: selected.clone(),
                            replacement: replacement.clone(),
                        },
                        replacement,
                        format!("Replace selection ({} chars)", selected.chars().count()),
                    )
                }
                RunScope::WholeField(original) => {
                    let replacement = if caret_is_continuation(&mode) {
                        match merge_field_extension(&original, &model_text) {
                            Some(merged) => merged,
                            None => {
                                emit_caret_error(
                                    &handle,
                                    generation,
                                    "The model returned no usable change.",
                                );
                                return;
                            }
                        }
                    } else {
                        model_text.clone()
                    };
                    if replacement == original || replacement.trim() == original.trim() {
                        emit_caret_error(
                            &handle,
                            generation,
                            "The model returned no usable change.",
                        );
                        return;
                    }
                    if replacement.chars().count() > MENU_RESULT_MAX_CHARS {
                        emit_caret_error(
                            &handle,
                            generation,
                            "The model result is too long to preview safely.",
                        );
                        return;
                    }
                    let from = original.chars().count();
                    let to = replacement.chars().count();
                    let label = if caret_is_continuation(&mode) {
                        format!("Entire field + continuation · {from} → {to} chars")
                    } else {
                        format!("Entire field · {from} → {to} chars")
                    };
                    (
                        PendingMenuAction::WholeField {
                            original,
                            replacement: replacement.clone(),
                        },
                        replacement,
                        label,
                    )
                }
                RunScope::NewPrompt => unreachable!("new mode is handled before scope match"),
            }
        };
        if generation != CARET_MENU_GENERATION.load(Ordering::SeqCst) {
            // The menu was closed or re-shown while the model was running.
            return;
        }
        let can_apply = menu_action_can_apply_with_path(&field, &action);
        let has_selection = matches!(action, PendingMenuAction::Selection { .. });
        let copy_only_hint =
            reply_mode.then_some("Reply ready — Copy it, then paste it into your compose field.");
        let pending = PendingMenuResult {
            field: field.clone(),
            action,
            preview: preview.clone(),
        };
        if let Ok(mut slot) = PENDING_MENU_RESULT.lock() {
            *slot = Some(pending);
        }
        let _ = handle.emit(
            "lekhok-caret-menu-result",
            serde_json::json!({
                "text": preview,
                "label": label,
                "canApply": can_apply,
                "canCopy": true,
                "hasSelection": has_selection,
                "copyOnlyHint": copy_only_hint,
                "mode": mode,
            }),
        );
        let _ = handle.emit(
            "lekhok-caret-menu-state",
            serde_json::json!({ "state": "done" }),
        );
    });
}

fn field_matches_pending(field: &FocusedField, pending: &PendingMenuResult) -> bool {
    if !field.app_id.eq_ignore_ascii_case(&pending.field.app_id) {
        return false;
    }
    if field.writable != pending.field.writable {
        return false;
    }
    if pending.field.target != 0 && field.target != 0 && field.target != pending.field.target {
        return false;
    }
    // Whole-field replacement must run through the same writer strategy that
    // captured the snapshot (Scintilla vs UIA Text vs ValuePattern). A fresh
    // read that resolves a different capability is treated as stale instead of
    // applying with the wrong writer.
    if matches!(pending.action, PendingMenuAction::WholeField { .. })
        && field.apply_path != pending.field.apply_path
    {
        return false;
    }
    match &pending.action {
        PendingMenuAction::Selection { selected, .. } => {
            field.selection.as_deref() == Some(selected.as_str())
        }
        PendingMenuAction::WholeField { original, .. } => {
            field
                .selection
                .as_deref()
                .is_none_or(|text| text.trim().is_empty())
                && field.whole_text.as_deref() == Some(original.as_str())
        }
        PendingMenuAction::Insert { .. } => {
            menu_text_is_blank(&field.line)
                && field.whole_text.as_deref().is_none_or(menu_text_is_blank)
                && field.selection.as_deref().is_none_or(menu_text_is_blank)
        }
        PendingMenuAction::Reply { .. } => false,
    }
}

fn pending_target_pid() -> u32 {
    MENU_TARGET
        .lock()
        .ok()
        .and_then(|slot| slot.as_ref().map(|target| target.pid))
        .unwrap_or(0)
}

fn foreground_is_target() -> bool {
    let target_pid = pending_target_pid();
    target_pid != 0 && foreground_pid() == Some(target_pid)
}

fn clear_accepted_text() {
    if let Ok(mut slot) = LAST_ACCEPTED.lock() {
        *slot = None;
    }
}

fn restore_hidden_caret_menu(app: &AppHandle, window: Option<&tauri::WebviewWindow>) {
    CARET_MENU_VISIBLE.store(true, Ordering::SeqCst);
    let _ = app.emit("lekhok-caret-menu-visibility", true);
    MENU_PROMPT_EDITING.store(false, Ordering::SeqCst);
    MENU_PROMPT_PREV_HWND.store(0, Ordering::SeqCst);
    MENU_MODIFIERS.store(0, Ordering::SeqCst);
    if let Some(window) = window {
        show_caret_menu_window(window);
        let _ = window.emit("lekhok-caret-menu-reveal", ());
    }
    arm_menu_chord_when_released();
    install_menu_hook(app.clone());
}

fn read_menu_field_settled() -> Option<FocusedField> {
    for attempt in 0..5 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(35));
        }
        if let Some(field) = read_menu_field() {
            return Some(field);
        }
    }
    None
}

/// Replace the complete focused field with the previewed text. The caller has
/// just re-read and matched the whole field; this function dispatches on the
/// apply path captured with the snapshot (never from `exact` alone), verifies
/// the field text again, replaces only through that field's own mechanism, and
/// confirms the result where the surface makes that readable.
fn apply_whole_field(
    field: &FocusedField,
    original: &str,
    replacement: &str,
) -> Result<(), String> {
    if !field.writable {
        return Err("This field is read-only.".to_string());
    }
    if field.app_id.eq_ignore_ascii_case("winword")
        && crate::legacy_word::is_legacy_word_window(field.target)
    {
        crate::legacy_word::select_whole_field(field.target, original).map_err(|issue| {
            format!(
                "The Word document could not be verified for replacement ({}). Nothing was applied.",
                issue.label()
            )
        })?;
        return insert_accepted_text(replacement, false);
    }
    match field.apply_path {
        ApplyPath::Scintilla { hwnd } => apply_scintilla_whole_field(hwnd, original, replacement),
        ApplyPath::ValuePattern => set_value_pattern_field(&field.app_id, original, replacement),
        ApplyPath::UiaText => {
            select_all_uia_field(&field.app_id, original)?;
            insert_accepted_text(replacement, false)
        }
        ApplyPath::LegacyWord => Err(
            "The Word document could not be verified for replacement. Nothing was applied."
                .to_string(),
        ),
        ApplyPath::Unknown => {
            Err("This field cannot be replaced safely. Copy the result instead.".to_string())
        }
    }
}

/// Replace the whole document of a Scintilla editor (Notepad++, SciTE) through
/// its own messages. The current document is re-read and compared with the
/// previewed original first; after selecting all and inserting UTF-8-compatible
/// Unicode text the result is re-read and must equal the preview.
fn apply_scintilla_whole_field(
    target: isize,
    original: &str,
    replacement: &str,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::IsWindow;
        if target == 0 {
            return Err("The editor window is no longer available.".to_string());
        }
        let hwnd = HWND(target as *mut core::ffi::c_void);
        if !unsafe { IsWindow(Some(hwnd)).as_bool() } {
            return Err("The editor window is no longer available.".to_string());
        }
        let (current, too_long) = read_scintilla_whole_text(hwnd);
        if too_long {
            return Err("The editor text changed. Nothing was applied.".to_string());
        }
        match current.as_deref() {
            Some(text) if text == original => {}
            _ => return Err("The focused text changed. Nothing was applied.".to_string()),
        }
        select_all_scintilla(target)?;
        insert_accepted_text(replacement, true)?;
        // The host applies injected text asynchronously; wait for it to land
        // and verify the whole document equals the preview.
        let deadline = Instant::now() + Duration::from_millis(1_200);
        loop {
            std::thread::sleep(Duration::from_millis(30));
            let (after, after_too_long) = read_scintilla_whole_text(hwnd);
            if !after_too_long && after.as_deref() == Some(replacement) {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err("The editor did not accept the full replacement.".to_string());
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (target, original, replacement);
        Err("Scintilla replacement is implemented on Windows only.".to_string())
    }
}

#[cfg(windows)]
fn select_all_uia_field(expected_app: &str, expected_text: &str) -> Result<(), String> {
    use windows::Win32::UI::Accessibility::{IUIAutomationTextPattern, UIA_TextPatternId};
    let automation = automation().ok_or("UI Automation is unavailable.")?;
    let element = unsafe { automation.GetFocusedElement().ok() }.ok_or("No focused field.")?;
    let pid = unsafe { element.CurrentProcessId().ok() }.ok_or("No focused process.")? as u32;
    let app_matches = process_name(pid).is_some_and(|name| name.eq_ignore_ascii_case(expected_app));
    if !app_matches {
        return Err("Focus moved to another application.".to_string());
    }
    if unsafe { element.CurrentIsPassword().ok() }
        .map(|value| value.as_bool())
        .unwrap_or(true)
    {
        return Err("This field cannot be changed.".to_string());
    }
    let pattern =
        unsafe { element.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) }
            .map_err(|_| "The field no longer exposes editable text.".to_string())?;
    let range = unsafe { pattern.DocumentRange() }
        .map_err(|_| "The field text could not be read for replacement.".to_string())?;
    let current = unsafe { range.GetText(MENU_FIELD_MAX_CHARS as i32 + 1) }
        .map_err(|_| "The field text could not be verified.".to_string())?
        .to_string();
    if current != expected_text {
        return Err("The focused text changed. Nothing was applied.".to_string());
    }
    unsafe { range.Select() }
        .map_err(|_| "The field could not be selected for replacement.".to_string())?;
    // Give the provider a beat to publish the full-field selection.
    std::thread::sleep(Duration::from_millis(35));
    let selection = unsafe { pattern.GetSelection() }
        .map_err(|_| "The field selection could not be verified.".to_string())?;
    if unsafe { selection.Length().ok() } != Some(1) {
        return Err("The field could not be selected completely.".to_string());
    }
    let selected = unsafe { selection.GetElement(0) }
        .map_err(|_| "The field selection could not be read.".to_string())?;
    let selected_text = unsafe { selected.GetText(MENU_FIELD_MAX_CHARS as i32 + 1) }
        .map_err(|_| "The field selection could not be verified.".to_string())?
        .to_string();
    if selected_text != expected_text {
        return Err("The field could not be selected completely.".to_string());
    }
    Ok(())
}

#[cfg(not(windows))]
fn select_all_uia_field(_expected_app: &str, _expected_text: &str) -> Result<(), String> {
    Err("OS-wide assist is implemented on Windows only.".to_string())
}

#[cfg(windows)]
fn select_all_scintilla(target: isize) -> Result<(), String> {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::SendMessageW;
    if target == 0 {
        return Err("The editor window is no longer available.".to_string());
    }
    let hwnd = HWND(target as *mut core::ffi::c_void);
    const SCI_GETLENGTH: u32 = 2006;
    const SCI_GETSELECTIONSTART: u32 = 2143;
    const SCI_GETSELECTIONEND: u32 = 2145;
    const SCI_SETSEL: u32 = 2160;
    let length =
        unsafe { SendMessageW(hwnd, SCI_GETLENGTH, Some(WPARAM(0)), Some(LPARAM(0))).0 } as isize;
    if length <= 0 {
        return Err("The editor has no text to replace.".to_string());
    }
    // SCI_SETSEL(0, -1) selects from the start to the end of the document.
    unsafe {
        SendMessageW(hwnd, SCI_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
    }
    std::thread::sleep(Duration::from_millis(25));
    let start = unsafe {
        SendMessageW(
            hwnd,
            SCI_GETSELECTIONSTART,
            Some(WPARAM(0)),
            Some(LPARAM(0)),
        )
        .0
    } as isize;
    let end = unsafe { SendMessageW(hwnd, SCI_GETSELECTIONEND, Some(WPARAM(0)), Some(LPARAM(0))).0 }
        as isize;
    if start != 0 || end != length {
        return Err("The editor text could not be selected completely.".to_string());
    }
    Ok(())
}

#[cfg(not(windows))]
fn select_all_scintilla(_target: isize) -> Result<(), String> {
    Err("OS-wide assist is implemented on Windows only.".to_string())
}

#[cfg(windows)]
struct ValuePatternTarget {
    element: windows::Win32::UI::Accessibility::IUIAutomationElement,
    host_pid: u32,
    webview_pid: Option<u32>,
}

#[cfg(windows)]
fn process_parent_pid(pid: u32) -> Option<u32> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE || snapshot.is_null() {
            return None;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut parent = None;
        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                if entry.th32ProcessID == pid {
                    parent = Some(entry.th32ParentProcessID);
                    break;
                }
                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }
        let _ = CloseHandle(snapshot);
        parent
    }
}

/// Resolve the element that holds the ValuePattern for the focused field.
/// WinUI WebView2 hosts (WhatsApp Desktop) report only the composition Pane on
/// `GetFocusedElement()`; the editable composer is the keyboard-focused child
/// Edit inside the foreground app's direct `msedgewebview2.exe` process, the
/// same element the reader uses. Ownership, password and focus checks stay on
/// the host element, and the child must still be a focused writable field.
#[cfg(windows)]
fn value_pattern_target(
    automation: &windows::Win32::UI::Accessibility::IUIAutomation,
    expected_app: &str,
) -> Result<ValuePatternTarget, String> {
    use windows::Win32::UI::Accessibility::{IUIAutomationValuePattern, UIA_ValuePatternId};
    let focused = unsafe { automation.GetFocusedElement().ok() }.ok_or("No focused field.")?;
    let focused_pid =
        unsafe { focused.CurrentProcessId().ok() }.ok_or("No focused process.")? as u32;
    let focused_name = process_name(focused_pid).unwrap_or_default();
    let password = |element: &windows::Win32::UI::Accessibility::IUIAutomationElement| {
        unsafe { element.CurrentIsPassword().ok() }
            .map(|value| value.as_bool())
            .unwrap_or(true)
    };
    let has_value = |element: &windows::Win32::UI::Accessibility::IUIAutomationElement| {
        unsafe { element.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId) }
            .is_ok()
    };
    if focused_name.eq_ignore_ascii_case(expected_app) {
        if password(&focused) {
            return Err("This field cannot be changed.".to_string());
        }
        if has_value(&focused) {
            return Ok(ValuePatternTarget {
                element: focused,
                host_pid: focused_pid,
                webview_pid: None,
            });
        }
        let foreground = foreground_pid().unwrap_or(0);
        let foreground_is_owned = foreground == focused_pid
            || (process_name(foreground)
                .is_some_and(|name| name.eq_ignore_ascii_case("msedgewebview2"))
                && process_parent_pid(foreground) == Some(focused_pid));
        if !foreground_is_owned {
            return Err("The field no longer exposes an editable value.".to_string());
        }
        let child = focused_webview_child(automation)
            .ok_or_else(|| "The field no longer exposes an editable value.".to_string())?;
        if password(&child) {
            return Err("This field cannot be changed.".to_string());
        }
        let child_pid =
            unsafe { child.CurrentProcessId().ok() }.ok_or("No focused process.")? as u32;
        if process_parent_pid(child_pid) != Some(focused_pid) {
            return Err("The field no longer exposes an editable value.".to_string());
        }
        return Ok(ValuePatternTarget {
            element: child,
            host_pid: focused_pid,
            webview_pid: Some(child_pid),
        });
    }
    // After SetFocus on the WebView2 child composer, the child process can own
    // the focused element and foreground directly. Accept only a direct
    // WebView2 child of the expected host app that exposes a ValuePattern.
    if focused_name.eq_ignore_ascii_case("msedgewebview2") {
        let parent =
            process_parent_pid(focused_pid).ok_or("Focus moved to another application.")?;
        if !process_name(parent).is_some_and(|name| name.eq_ignore_ascii_case(expected_app)) {
            return Err("Focus moved to another application.".to_string());
        }
        if password(&focused) {
            return Err("This field cannot be changed.".to_string());
        }
        if !has_value(&focused) {
            return Err("The field no longer exposes an editable value.".to_string());
        }
        return Ok(ValuePatternTarget {
            element: focused,
            host_pid: parent,
            webview_pid: Some(focused_pid),
        });
    }
    Err("Focus moved to another application.".to_string())
}

#[cfg(windows)]
fn send_select_all() -> Result<(), String> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL,
    };
    const VK_A: u16 = 0x41;
    let send = |vk: u16, flags: u32| -> bool {
        let mut event: INPUT = unsafe { std::mem::zeroed() };
        event.r#type = INPUT_KEYBOARD;
        event.Anonymous.ki = KEYBDINPUT {
            wVk: vk,
            wScan: 0,
            dwFlags: flags,
            time: 0,
            dwExtraInfo: 0,
        };
        let sent = unsafe { SendInput(1, &event, std::mem::size_of::<INPUT>() as i32) };
        sent != 0
    };
    if !send(VK_CONTROL, 0) {
        return Err("Windows refused the select-all keystroke.".to_string());
    }
    std::thread::sleep(Duration::from_millis(15));
    if !send(VK_A, 0) {
        let _ = send(VK_CONTROL, KEYEVENTF_KEYUP);
        return Err("Windows refused the select-all keystroke.".to_string());
    }
    std::thread::sleep(Duration::from_millis(25));
    let _ = send(VK_A, KEYEVENTF_KEYUP);
    std::thread::sleep(Duration::from_millis(10));
    let _ = send(VK_CONTROL, KEYEVENTF_KEYUP);
    Ok(())
}

#[cfg(windows)]
fn set_value_pattern_field(
    expected_app: &str,
    expected_text: &str,
    replacement: &str,
) -> Result<(), String> {
    use windows::Win32::UI::Accessibility::{IUIAutomationValuePattern, UIA_ValuePatternId};
    let automation = automation().ok_or("UI Automation is unavailable.")?;
    let target = value_pattern_target(&automation, expected_app)?;
    let pattern = unsafe {
        target
            .element
            .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
    }
    .map_err(|_| "The field no longer exposes an editable value.".to_string())?;
    if unsafe { pattern.CurrentIsReadOnly().ok() }
        .map(|value| value.as_bool())
        .unwrap_or(true)
    {
        return Err("The field is read-only.".to_string());
    }
    let current = unsafe { pattern.CurrentValue() }
        .map_err(|_| "The field text could not be verified.".to_string())?
        .to_string();
    if current != expected_text {
        return Err("The focused text changed. Nothing was applied.".to_string());
    }
    if target.webview_pid.is_none() {
        unsafe { pattern.SetValue(&windows::core::BSTR::from(replacement)) }
            .map_err(|_| "The field refused the replacement.".to_string())?;
        let after = unsafe { pattern.CurrentValue() }
            .map_err(|_| "The replacement could not be verified.".to_string())?
            .to_string();
        if after != replacement {
            return Err("The field did not accept the full replacement.".to_string());
        }
        return Ok(());
    }
    // WinUI WebView2 child (WhatsApp Desktop composer): the provider accepts
    // SetValue but keeps returning the old value. Fall back to verified input
    // on the focused composer: select all, paste/type the replacement, then
    // poll the ValuePattern until it reports the preview exactly.
    let set_verified = unsafe { pattern.SetValue(&windows::core::BSTR::from(replacement)) }.is_ok()
        && unsafe { pattern.CurrentValue() }
            .map(|value| value.to_string() == replacement)
            .unwrap_or(false);
    if set_verified {
        return Ok(());
    }
    let foreground_ok = || {
        let foreground = foreground_pid().unwrap_or(0);
        foreground == target.host_pid || target.webview_pid == Some(foreground)
    };
    if !foreground_ok() {
        return Err("Focus moved to another application.".to_string());
    }
    send_select_all()?;
    std::thread::sleep(Duration::from_millis(60));
    insert_accepted_text(replacement, false)?;
    let read_value = || {
        if let Ok(fresh) = value_pattern_target(&automation, expected_app) {
            if let Ok(pattern) = unsafe {
                fresh
                    .element
                    .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            } {
                if let Ok(value) = unsafe { pattern.CurrentValue() } {
                    return Some(value.to_string());
                }
            }
        }
        if let Ok(pattern) = unsafe {
            target
                .element
                .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
        } {
            if let Ok(value) = unsafe { pattern.CurrentValue() } {
                return Some(value.to_string());
            }
        }
        None
    };
    let deadline = Instant::now() + Duration::from_millis(1_200);
    loop {
        std::thread::sleep(Duration::from_millis(30));
        if read_value().as_deref() == Some(replacement) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err("The field did not accept the full replacement.".to_string());
        }
    }
}

#[cfg(not(windows))]
fn set_value_pattern_field(
    _expected_app: &str,
    _expected_text: &str,
    _replacement: &str,
) -> Result<(), String> {
    Err("OS-wide assist is implemented on Windows only.".to_string())
}

/// Metadata-only field descriptor for apply diagnostics (never logs text).
fn focused_field_meta(field: &FocusedField) -> String {
    format!(
        "app={} writable={} target={} path={} exact={} whole_len={:?} too_long={} sel_len={:?}",
        field.app_id,
        field.writable,
        field.target,
        field.apply_path.label(),
        field.exact,
        field.whole_text.as_ref().map(|text| text.chars().count()),
        field.whole_text_too_long,
        field.selection.as_ref().map(|text| text.chars().count()),
    )
}

/// Apply the result currently shown in the action panel to the pinned target.
/// Validation happens before any injection and again after hiding the panel;
/// a stale selection, whole-field text change or focus move is refused with no
/// text modification.
pub fn caret_apply(app: &AppHandle) -> Result<String, String> {
    let result = caret_apply_inner(app);
    match &result {
        Ok(_) => trace("caret apply ok"),
        Err(error) => trace(format!("caret apply failed: {error}")),
    }
    result
}

fn caret_apply_inner(app: &AppHandle) -> Result<String, String> {
    let Some(pending) = PENDING_MENU_RESULT
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
    else {
        return Err("Nothing to apply. Run an action first.".to_string());
    };
    if !pending.field.writable {
        return Err(
            "This surface is read-only. Copy the result instead of applying it here.".to_string(),
        );
    }
    if matches!(pending.action, PendingMenuAction::Reply { .. }) {
        return Err("Reply drafts are copy-only. Use Copy instead.".to_string());
    }
    if !menu_action_can_apply(&pending.action) {
        return Err("Nothing to apply. Run an action first.".to_string());
    }
    if matches!(pending.action, PendingMenuAction::WholeField { .. })
        && matches!(pending.field.apply_path, ApplyPath::Unknown)
    {
        return Err("This field cannot be replaced safely. Copy the result instead.".to_string());
    }
    let window = app.get_webview_window("caret-menu");
    let mut current = read_menu_field();
    if current.is_none() {
        // The non-activating panel can briefly own UIA focus on some hosts.
        // Hide it for a beat and re-read instead of trusting the old snapshot.
        if let Some(window) = window.as_ref() {
            hide_caret_menu_window(window);
        }
        std::thread::sleep(Duration::from_millis(70));
        current = read_menu_field();
    }
    let Some(field) = current else {
        if foreground_is_target() {
            restore_hidden_caret_menu(app, window.as_ref());
            return Err(
                "Could not apply: the focused field could not be verified. Nothing was applied."
                    .to_string(),
            );
        }
        close_caret_menu(app);
        return Err(
            "Could not apply: focus moved to another application. Nothing was applied.".to_string(),
        );
    };
    if !field_matches_pending(&field, &pending) {
        trace(format!(
            "caret apply mismatch fresh=[{}] pending=[{}]",
            focused_field_meta(&field),
            focused_field_meta(&pending.field)
        ));
        clear_pending_result();
        close_caret_menu(app);
        return Err(
            "Could not apply: the focused text or selection changed. Nothing was applied."
                .to_string(),
        );
    }
    let app_id = field.app_id.clone();
    let whole_field = matches!(pending.action, PendingMenuAction::WholeField { .. });
    if let Ok(mut slot) = LAST_ACCEPTED.lock() {
        *slot = Some(AcceptedText {
            app_id: app_id.clone(),
            replacement: pending.preview.clone(),
            at: Instant::now(),
            whole_field,
        });
    }
    // Suspend the menu hook before injecting. CARET_MENU_VISIBLE must be false
    // before the temporary hook is asked to quit so any synthetic key it still
    // sees is passed straight through to the target.
    CARET_MENU_VISIBLE.store(false, Ordering::SeqCst);
    uninstall_menu_hook();
    // The panel is non-activating, so the target keeps keyboard focus while it
    // is open. Read the fresh field with the panel visible; hide it for the
    // read only when a host still reported focus on the panel.
    let mut fresh_field = read_menu_field_settled();
    if fresh_field.is_none() {
        if let Some(window) = window.as_ref() {
            hide_caret_menu_window(window);
        }
        std::thread::sleep(Duration::from_millis(50));
        fresh_field = read_menu_field_settled();
    }
    let Some(fresh_field) = fresh_field else {
        clear_accepted_text();
        close_caret_menu(app);
        return Err(
            "Could not apply: the target field was not available after closing the panel. Nothing was applied."
                .to_string(),
        );
    };
    if !field_matches_pending(&fresh_field, &pending)
        || !fresh_field.writable
        || (pending_target_pid() != 0 && !foreground_is_target())
    {
        trace(format!(
            "caret apply post-panel mismatch fresh=[{}] pending=[{}] fg_target={}",
            focused_field_meta(&fresh_field),
            focused_field_meta(&pending.field),
            foreground_is_target()
        ));
        clear_accepted_text();
        close_caret_menu(app);
        return Err(
            "Could not apply: the target text changed or focus moved. Nothing was applied."
                .to_string(),
        );
    }
    let prefer_unicode = target_is_scintilla(fresh_field.target);
    let result = match &pending.action {
        PendingMenuAction::Selection { replacement, .. } => {
            // The selection was re-validated just above and the panel never
            // activated, so typing/paste overwrites exactly that selection.
            insert_accepted_text(replacement, prefer_unicode)
        }
        PendingMenuAction::Insert { replacement } => {
            if matches!(fresh_field.apply_path, ApplyPath::ValuePattern) {
                // Value-pattern fields expose no caret/keystroke editing path;
                // write the empty field through SetValue with read-back verify.
                set_value_pattern_field(&fresh_field.app_id, "", replacement)
            } else {
                insert_accepted_text(replacement, prefer_unicode)
            }
        }
        PendingMenuAction::WholeField {
            original,
            replacement,
        } => apply_whole_field(&fresh_field, original, replacement),
        PendingMenuAction::Reply { .. } => {
            Err("Reply drafts are copy-only. Use Copy instead.".to_string())
        }
    };
    match result {
        Ok(()) => {
            clear_pending_result();
            if let Ok(mut slot) = MENU_FIELD.lock() {
                *slot = None;
            }
            if let Ok(mut metrics) = state().metrics.lock() {
                metrics.record_accepted(&app_id);
            }
            close_caret_menu(app);
            Ok("Applied".to_string())
        }
        Err(error) => {
            clear_accepted_text();
            if foreground_is_target() {
                restore_hidden_caret_menu(app, window.as_ref());
            } else {
                close_caret_menu(app);
            }
            Err(format!("Could not apply: {error}"))
        }
    }
}

/// Copy the result currently shown in the action panel to the clipboard. No
/// target text is changed.
pub fn caret_copy() -> Result<String, String> {
    let Some(pending) = PENDING_MENU_RESULT
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
    else {
        return Err("Nothing to copy. Run an action first.".to_string());
    };
    if pending.preview.is_empty() {
        return Err("The result is empty.".to_string());
    }
    write_clipboard_text(&pending.preview)?;
    Ok("Copied".to_string())
}

pub(crate) fn run_caret_ai(
    app: &AppHandle,
    request: &AiActionRequest,
) -> Result<String, ai::AiError> {
    let local = assist_ai_source_is_local(app);
    run_caret_ai_with_source(app, request, local, true)
}

/// Automatic grammar/proofread passes stay lower priority than explicit user
/// actions and never wait behind them.
pub(crate) fn run_caret_ai_background(
    app: &AppHandle,
    request: &AiActionRequest,
) -> Result<String, ai::AiError> {
    let local = assist_ai_source_is_local(app);
    run_caret_ai_with_source(app, request, local, false)
}

/// Dedicated fast grammar/typo proofread lane. Uses the same bounded ghost
/// budget (512 tokens, 5 s), model fallback chain, and cancellation flag so a
/// proofread returns quickly, stops as soon as the field changes, and shares
/// the provider cooldown state with the ghost. Explicit caret-menu actions
/// still use the configured model and full budget via `run_caret_ai`.
pub(crate) fn run_proofread_ai(
    app: &AppHandle,
    request: &AiActionRequest,
    local: bool,
    cancel: &AtomicBool,
) -> Result<String, ai::AiError> {
    if local {
        let runtime = app
            .try_state::<std::sync::Arc<crate::local_model::LocalModelRuntime>>()
            .ok_or_else(|| {
                ai::AiError::InvalidConfig("Local model runtime is unavailable.".into())
            })?;
        if EXPLICIT_AI_ACTIVE.load(Ordering::SeqCst) > 0 {
            return Err(ai::AiError::Upstream(
                "Local model is serving an explicit user action.".into(),
            ));
        }
        let token_budget = proofread_token_budget(&request.text) as usize;
        let result = runtime
            .run_streaming_with_limit(request, token_budget, &mut |_| {}, cancel)
            .map_err(|error| ai::AiError::Upstream(format!("Local model: {error}")))?;
        let text = crate::local_model::clean_local_output(&result.text);
        if text.trim().is_empty() {
            return Err(ai::AiError::EmptyResponse {
                reason: ai::EmptyReason::Empty,
                message: "The local model returned no text.".into(),
            });
        }
        return Ok(text);
    }
    let mut config = crate::load_ai_config(app);
    if !config.enabled {
        return Err(ai::AiError::Disabled);
    }
    if config.active_model().trim().is_empty() {
        return Err(ai::AiError::MissingModel);
    }
    let key = read_ai_key().unwrap_or_default();
    if key.trim().is_empty() && !ai::endpoint_accepts_keyless(&config) {
        return Err(ai::AiError::MissingKey);
    }
    let mut base_call = config.clone();
    base_call.max_tokens = base_call.max_tokens.min(PROOFREAD_MAX_TOKENS);
    base_call.timeout_secs = base_call.timeout_secs.min(PROOFREAD_TIMEOUT_SECS);
    let mut candidates = Vec::new();
    for model in ghost_model_chain(&config) {
        let mut candidate = base_call.clone();
        if candidate.provider == AiProvider::OpenCode && candidate.opencode_lane == OpenCodeLane::Go
        {
            candidate.opencode_go_model = model;
        }
        candidates.push(candidate);
    }
    if candidates.is_empty() {
        return Err(ai::AiError::MissingModel);
    }
    let mut counted = false;
    let mut last_error: Option<ai::AiError> = None;
    'models: for candidate in &candidates {
        if cancel.load(Ordering::SeqCst) {
            return Err(ai::AiError::Cancelled);
        }
        if ai_ghost_blocked(candidate) {
            continue;
        }
        if let Err(error) = ai::prepare(candidate, &key, request) {
            trace(format!("proofread AI prepare failed: {error}"));
            if let Some(duration) = ai_ghost_failure_duration(&error) {
                block_ai_ghost(candidate, duration);
                if error.is_auth() || error.is_quota() {
                    block_ai_ghost_all(&candidates, duration);
                    last_error = Some(error);
                    break 'models;
                }
            }
            last_error = Some(error);
            continue 'models;
        }
        if !counted {
            config.begin_request(unix_now())?;
            counted = true;
        }
        trace(format!(
            "proofread AI request model={:?} max_tokens={} timeout={}s chars={}",
            candidate.active_model(),
            candidate.max_tokens,
            candidate.timeout_secs,
            request.text.chars().count()
        ));
        let mut stream = |_piece: &str| {};
        match ai::execute_streaming_ghost(candidate, &key, request, &mut stream, cancel) {
            Ok(result) if !result.text.trim().is_empty() => {
                clear_ai_ghost_block(candidate);
                let _ = save_ai_config(app, &config);
                return Ok(result.text);
            }
            Ok(_) => {
                last_error = Some(ai::AiError::EmptyResponse {
                    reason: ai::EmptyReason::Empty,
                    message: "The model returned no text.".into(),
                });
                continue 'models;
            }
            Err(error) => {
                trace(format!("proofread AI failed: {error}"));
                if matches!(error, ai::AiError::Cancelled) || cancel.load(Ordering::SeqCst) {
                    return Err(ai::AiError::Cancelled);
                }
                if let Some(duration) = ai_ghost_failure_duration(&error) {
                    block_ai_ghost(candidate, duration);
                    if error.is_auth() || error.is_quota() {
                        block_ai_ghost_all(&candidates, duration);
                        last_error = Some(error);
                        break 'models;
                    }
                }
                last_error = Some(error);
                continue 'models;
            }
        }
    }
    Err(last_error.unwrap_or(ai::AiError::Upstream(
        "Proofread paused after a recent provider failure.".into(),
    )))
}

/// Independent meaning/translation AI fallback (separate from the ghost's
/// `assistAiSource`): `local` uses the currently active verified pack, `cloud`
/// uses the configured Cloud AI/BYOK endpoint. `off` is handled before calling
/// this; unknown values fail closed without substituting the other source.
pub(crate) fn run_meaning_ai(
    app: &AppHandle,
    request: &AiActionRequest,
    source: &str,
) -> Result<String, ai::AiError> {
    match source {
        "local" => run_caret_ai_with_source(app, request, true, true),
        "cloud" => run_caret_ai_with_source(app, request, false, true),
        _ => Err(ai::AiError::Disabled),
    }
}

fn assist_ai_source_is_local(app: &AppHandle) -> bool {
    app.try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| settings.assist_ai_source == "local")
        })
        .unwrap_or(false)
}

fn run_caret_ai_with_source(
    app: &AppHandle,
    request: &AiActionRequest,
    local: bool,
    explicit: bool,
) -> Result<String, ai::AiError> {
    if local {
        let runtime = app
            .try_state::<std::sync::Arc<crate::local_model::LocalModelRuntime>>()
            .ok_or_else(|| {
                ai::AiError::InvalidConfig("Local model runtime is unavailable.".into())
            })?;
        if explicit && !runtime.has_active_pack() {
            return Err(ai::AiError::InvalidConfig(
                "No active verified local model pack is installed.".into(),
            ));
        }
        let result = if explicit {
            let _explicit = ExplicitAiGuard::begin();
            runtime.run_when_available(request, EXPLICIT_LOCAL_AI_WAIT)
        } else {
            if EXPLICIT_AI_ACTIVE.load(Ordering::SeqCst) > 0 {
                return Err(ai::AiError::Upstream(
                    "Local model is serving an explicit user action.".into(),
                ));
            }
            runtime.run(request)
        }
        .map_err(|error| ai::AiError::Upstream(format!("Local model: {error}")))?;
        let text = crate::local_model::clean_local_output(&result.text);
        if text.trim().is_empty() {
            return Err(ai::AiError::EmptyResponse {
                reason: ai::EmptyReason::Empty,
                message: "The local model returned no text. Try again or use a smaller model."
                    .into(),
            });
        }
        return Ok(text);
    }
    let mut config = crate::load_ai_config(app);
    if !config.enabled {
        return Err(ai::AiError::Disabled);
    }
    if config.active_model().trim().is_empty() {
        return Err(ai::AiError::MissingModel);
    }
    let key = read_ai_key().unwrap_or_default();
    ai::prepare(&config, &key, request)?;
    config.begin_request(unix_now())?;
    let result = ai::execute(&config, &key, request)?;
    let _ = save_ai_config(app, &config);
    Ok(result.text)
}

/// Throttle non-reportable local-model notices so automatic ghost retries
/// while the writer types do not spam toasts.
static LOCAL_FAILURE_NOTICE: Mutex<Option<(String, Instant)>> = Mutex::new(None);

fn local_failure_notice(app: &AppHandle, code: &str, message: &str) {
    if let Ok(mut last) = LOCAL_FAILURE_NOTICE.lock() {
        if last.as_ref().is_some_and(|(last_code, at)| {
            last_code == code && at.elapsed() < Duration::from_secs(60)
        }) {
            return;
        }
        *last = Some((code.to_string(), Instant::now()));
    }
    crate::show_notice_toast(app, code, "warning", message, "local");
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum LocalGhostFailure {
    Silent,
    Notice {
        code: &'static str,
        message: String,
    },
    Report {
        code: &'static str,
        message: &'static str,
    },
}

fn classify_local_ghost_failure(error: &crate::local_model::ModelPackError) -> LocalGhostFailure {
    use crate::local_model::ModelPackError;
    match error {
        ModelPackError::Busy | ModelPackError::Cancelled => LocalGhostFailure::Silent,
        ModelPackError::Invalid(message) if message.contains("cancelled") => {
            LocalGhostFailure::Silent
        }
        ModelPackError::InsufficientRam {
            required_mb,
            available_mb,
        } => LocalGhostFailure::Notice {
            code: "local.insufficient_ram",
            message: format!(
                "Local model needs about {required_mb} MB free RAM; {available_mb} MB is available. Close apps or switch to Cloud."
            ),
        },
        ModelPackError::UnsupportedLanguage(_) | ModelPackError::UnsupportedCapability(_) => {
            LocalGhostFailure::Notice {
                code: "local.unsupported",
                message: "The active local model does not support this action. Choose another local model or switch to Cloud.".into(),
            }
        }
        ModelPackError::EmptyInput | ModelPackError::InputTooLong | ModelPackError::SensitiveContent => {
            LocalGhostFailure::Silent
        }
        _ => LocalGhostFailure::Report {
            code: "local.runtime_missing",
            message: "Local model could not run. Re-check the runtime in Local AI Model or switch to Cloud.",
        },
    }
}

fn run_ai(
    app: &AppHandle,
    base: &str,
    reference: &str,
    local: bool,
    length: &str,
    style: &str,
    variant: u32,
    force: bool,
    on_piece: &mut dyn FnMut(&str),
    cancel: &AtomicBool,
) -> Option<String> {
    let reference = tail_chars(reference, GHOST_CONTEXT_CHARS);
    let mut instruction = assist_instruction(length, style);
    if variant > 0 {
        instruction.push_str(&format!(
            " Offer a different natural continuation (alternative {variant})."
        ));
    }
    let request = AiActionRequest {
        action: AiAction::Assist,
        text: base.to_string(),
        context: (!reference.trim().is_empty()).then(|| reference.to_string()),
        instruction: Some(instruction),
    };
    if local {
        // The downloaded pack runs on this machine and never touches a socket.
        // Stream token pieces while it generates so the ghost can update before
        // the final answer; a busy model retries once after a short beat.
        let runtime = app.try_state::<std::sync::Arc<crate::local_model::LocalModelRuntime>>()?;
        let mut streamed = String::new();
        let mut stream = |piece: &str| {
            streamed.push_str(piece);
            on_piece(&streamed);
        };
        let local_tokens = ghost_token_budget(base, length);
        let mut result =
            runtime.run_streaming_with_limit(&request, local_tokens as usize, &mut stream, cancel);
        if force {
            // An explicit Suggest-now press can land while a short local
            // proofread still owns the single runtime slot. Wait boundedly for
            // it instead of silently dropping the user's request.
            let deadline = Instant::now() + Duration::from_millis(5_000);
            while matches!(result, Err(crate::local_model::ModelPackError::Busy))
                && !cancel.load(Ordering::SeqCst)
                && Instant::now() < deadline
            {
                std::thread::sleep(Duration::from_millis(40));
                result = runtime.run_streaming_with_limit(
                    &request,
                    local_tokens as usize,
                    &mut stream,
                    cancel,
                );
            }
        }
        drop(stream);
        let result = match result {
            Ok(result) => result,
            Err(error) => {
                if cancel.load(Ordering::SeqCst) {
                    trace(format!("local ghost cancelled: {error}"));
                    return None;
                }
                if !streamed.trim().is_empty() {
                    trace(format!("local ghost failed after a partial: {error}"));
                    let cleaned = crate::local_model::clean_local_output(&streamed);
                    if cleaned.trim().is_empty() {
                        return None;
                    }
                    return Some(cleaned);
                }
                let failure = classify_local_ghost_failure(&error);
                match failure {
                    LocalGhostFailure::Silent => {
                        trace(format!("local ghost skipped: {error}"));
                        return None;
                    }
                    LocalGhostFailure::Notice { code, message } => {
                        trace(format!("local ghost failed: {error}"));
                        local_failure_notice(app, code, &message);
                        return None;
                    }
                    LocalGhostFailure::Report { code, message } => {
                        trace(format!("local ghost failed: {error}"));
                        crate::report_issue(app, code, "error", message, "local", "");
                        return None;
                    }
                }
            }
        };
        let text = if result.text.trim().is_empty() {
            streamed
        } else {
            result.text
        };
        let text = crate::local_model::clean_local_output(&text);
        return (!text.trim().is_empty()).then_some(text);
    }
    let mut config = crate::load_ai_config(app);
    if !config.enabled || config.active_model().trim().is_empty() {
        trace(format!(
            "AI skipped: enabled={} model={:?}",
            config.enabled,
            config.active_model()
        ));
        return None;
    }
    let key = read_ai_key().unwrap_or_default();
    if key.trim().is_empty() && !ai::endpoint_accepts_keyless(&config) {
        trace("AI skipped: no key in Credential Manager");
        return None;
    }
    let mut base_call = config.clone();
    base_call.max_tokens = base_call.max_tokens.min(GHOST_MAX_TOKENS);
    base_call.timeout_secs = base_call.timeout_secs.min(GHOST_TIMEOUT_SECS);
    let mut candidates = Vec::new();
    for model in ghost_model_chain(&config) {
        let mut candidate = base_call.clone();
        if candidate.provider == AiProvider::OpenCode && candidate.opencode_lane == OpenCodeLane::Go
        {
            candidate.opencode_go_model = model;
        }
        candidates.push(candidate);
    }
    if candidates.is_empty() {
        trace("AI skipped: no ghost model");
        return None;
    }
    let mut attempted = false;
    let mut counted = false;
    let mut raw_result: Option<String> = None;
    'models: for candidate in &candidates {
        if cancel.load(Ordering::SeqCst) {
            trace("AI request cancelled before send");
            return None;
        }
        if ai_ghost_blocked(candidate) {
            continue;
        }
        attempted = true;
        trace(format!(
            "AI request model={:?} max_tokens={} timeout={}s base_chars={}",
            candidate.active_model(),
            candidate.max_tokens,
            candidate.timeout_secs,
            request.text.chars().count()
        ));
        if let Err(error) = ai::prepare(candidate, &key, &request) {
            trace(format!("AI prepare failed: {error}"));
            if let Some(duration) = ai_ghost_failure_duration(&error) {
                block_ai_ghost(candidate, duration);
                if error.is_auth() || error.is_quota() {
                    block_ai_ghost_all(&candidates, duration);
                    break 'models;
                }
            }
            continue 'models;
        }
        if !counted {
            config.begin_request(unix_now()).ok()?;
            counted = true;
        }
        let last_partial = std::cell::RefCell::new(String::new());
        let stream_result = {
            let mut stream = |piece: &str| {
                last_partial.borrow_mut().push_str(piece);
                on_piece(piece);
            };
            ai::execute_streaming_ghost(candidate, &key, &request, &mut stream, cancel)
        };
        let (mut text, stream_error) = match stream_result {
            Ok(result) => (result.text, None),
            Err(error) => {
                trace(format!("AI stream failed: {error}"));
                if matches!(error, ai::AiError::Cancelled) || cancel.load(Ordering::SeqCst) {
                    trace("AI ghost cancelled");
                    return None;
                }
                if let Some(duration) = ai_ghost_failure_duration(&error) {
                    block_ai_ghost(candidate, duration);
                    if error.is_auth() || error.is_quota() {
                        block_ai_ghost_all(&candidates, duration);
                        break 'models;
                    }
                }
                let partial = last_partial.borrow().clone();
                if !partial.trim().is_empty() {
                    (partial, None)
                } else {
                    (String::new(), Some(error))
                }
            }
        };
        if text.trim().is_empty() {
            let retry_error = stream_error.as_ref();
            let can_non_stream_retry =
                retry_error.is_none_or(|error| !should_stop_ai_fallback(error));
            if can_non_stream_retry {
                match ai::execute_ghost(candidate, &key, &request) {
                    Ok(result) => text = result.text,
                    Err(error) => {
                        trace(format!("AI execute failed: {error}"));
                        if let Some(duration) = ai_ghost_failure_duration(&error) {
                            block_ai_ghost(candidate, duration);
                            if error.is_auth() || error.is_quota() {
                                block_ai_ghost_all(&candidates, duration);
                            }
                        }
                        if error.is_reportable_issue() {
                            crate::report_issue(
                                app,
                                "ai.request_failed",
                                "error",
                                &format!("Cloud request failed: {error}"),
                                "ai",
                                "",
                            );
                        }
                        if error.is_auth() || error.is_quota() {
                            break 'models;
                        }
                        continue 'models;
                    }
                }
            } else {
                continue 'models;
            }
        }
        if text.trim().is_empty() {
            trace("AI returned empty text; trying next model");
            continue 'models;
        }
        if analyze_assist(base, &text).is_some() {
            clear_ai_ghost_block(candidate);
            raw_result = Some(text);
            break 'models;
        }
        trace("AI output rejected; trying next model");
    }
    let Some(result) = raw_result else {
        if !attempted {
            trace("AI ghost paused after a provider/auth/quota or reasoning-budget failure");
        }
        return None;
    };
    let _ = save_ai_config(app, &config);
    Some(result)
}

fn merge_ai(base: &str, output: &str) -> Option<String> {
    let text = output.trim().trim_matches('"').trim().to_string();
    if text.is_empty() {
        return None;
    }
    let base_trim = base.trim_end();
    let base_chars = base_trim.chars().count();
    // The prompt supplies read-only surrounding context. A model that repeats
    // that context as part of the answer can produce a replacement much longer
    // than the focused text; reject it rather than turn Tab into a document
    // rewrite.
    let max_offer_chars = base_chars
        .saturating_mul(2)
        .saturating_add(320)
        .clamp(320, MAX_LINE_CHARS + 120);
    if text.chars().count() > max_offer_chars {
        return None;
    }

    let lower_out = text.to_lowercase();
    let lower_base = base_trim.to_lowercase();
    let repeated_base = lower_out.starts_with(&lower_base);
    if repeated_base {
        // The model returned the whole line (possibly corrected) followed by
        // the continuation. Keep its casing and punctuation as-is, but reject a
        // response that adds nothing.
        if lower_out.trim() == lower_base {
            return None;
        }
        return Some(text);
    }
    // Avoid a duplicated boundary word ("... report is" + "is ready").
    let mut continuation = text.as_str();
    let last_word = base_trim.split_whitespace().last().unwrap_or("");
    if !last_word.is_empty() {
        if let Some((first, rest)) = continuation.split_once(char::is_whitespace) {
            if first.eq_ignore_ascii_case(last_word) {
                continuation = rest.trim_start();
            }
        } else if continuation.eq_ignore_ascii_case(last_word) {
            continuation = "";
        }
    }
    if continuation.is_empty() {
        return None;
    }

    // If the model replaced the writer's line with a correction instead of
    // continuing it, reject it. A pure continuation shares few words and is
    // appended below.
    let base_words: Vec<String> = base_trim
        .split_whitespace()
        .map(|word| word.to_lowercase())
        .collect();
    if base_words.len() >= 4 {
        let out_words: Vec<String> = continuation
            .split_whitespace()
            .map(|word| word.to_lowercase())
            .collect();
        let shared = out_words
            .iter()
            .filter(|word| base_words.contains(word))
            .count();
        if shared * 2 >= base_words.len() {
            trace("AI continuation rejected: looks like a rewrite");
            return None;
        }
    }

    let starts_punctuation = starts_with_attached_punctuation(continuation);
    let separator = if base_trim.is_empty() || starts_punctuation {
        ""
    } else {
        " "
    };
    let merged = format!("{base_trim}{separator}{continuation}");
    if continuation.split_whitespace().count() >= 2 {
        return Some(ensure_sentence_punctuation(merged, continuation));
    }
    Some(merged)
}

/// Interpreted `AiAction::Assist` answer against the typed line.
pub(crate) struct AssistAnalysis {
    /// The typed line with only the accepted single-token corrections applied.
    pub(crate) corrected_base: String,
    /// Single-token, same-script corrections relative to the typed line.
    edits: Vec<ProofEdit>,
    /// Full replacement for `corrected_base` (corrections + continuation), or
    /// `None` when the answer only corrected the text.
    merged: Option<String>,
    /// Display suffix after `corrected_base.trim_end()`; empty without a
    /// continuation.
    pub(crate) continuation: String,
}

fn merge_continuation(corrected_base: &str, continuation: &str) -> String {
    let base_trim = corrected_base.trim_end();
    let continuation = continuation.trim();
    if continuation.is_empty() {
        return base_trim.to_string();
    }
    let starts_punctuation = starts_with_attached_punctuation(continuation);
    let separator = if base_trim.is_empty() || starts_punctuation {
        ""
    } else {
        " "
    };
    let merged = format!("{base_trim}{separator}{continuation}");
    if continuation.split_whitespace().count() >= 2 {
        ensure_sentence_punctuation(merged, continuation)
    } else {
        merged
    }
}

/// Turn one `AiAction::Assist` answer into explicit span corrections plus a
/// continuation for the corrected text. Fail closed: an answer that cannot be
/// aligned to single-token same-script edits is rejected (or, when it is a
/// bare continuation from a model that ignored the echo instruction, handled
/// by the legacy continuation merge).
pub(crate) fn analyze_assist(base: &str, raw: &str) -> Option<AssistAnalysis> {
    let text = raw.trim().trim_matches('"').trim();
    if text.is_empty() {
        return None;
    }
    if let Some(split) = lekhok_core::ai::split_assist(base, text) {
        let corrected_trim = split.corrected_base.trim_end();
        let merged_full = merge_continuation(&split.corrected_base, &split.continuation);
        let merged = (merged_full != corrected_trim).then_some(merged_full.clone());
        let continuation = merged_full
            .strip_prefix(corrected_trim)
            .map(str::to_string)
            .unwrap_or_default();
        let edits: Vec<ProofEdit> = split
            .edits
            .into_iter()
            .map(|edit| ProofEdit {
                start: edit.start,
                end: edit.end,
                replacement: edit.replacement,
            })
            .collect();
        if edits.is_empty() && merged.is_none() {
            return None;
        }
        return Some(AssistAnalysis {
            corrected_base: split.corrected_base,
            edits,
            merged,
            continuation,
        });
    }
    // Backward-compatible fallback for models (especially small local packs)
    // that ignore the echo instruction and return only the next words.
    let merged = merge_ai(base, text)?;
    // A reply that reuses the base vocabulary without matching the base token
    // layout is an attempted correction/rewrite, not a bare continuation.
    let word_key = |word: &str| -> String {
        word.trim_matches(|ch: char| !ch.is_alphanumeric())
            .to_lowercase()
    };
    let base_words: Vec<String> = base.split_whitespace().map(word_key).collect();
    if text.split_whitespace().any(|word| {
        base_words
            .iter()
            .any(|base_word| *base_word == word_key(word))
    }) {
        return None;
    }
    let prefix_chars = base.trim_end().chars().count();
    let continuation: String = merged.chars().skip(prefix_chars).collect();
    Some(AssistAnalysis {
        corrected_base: base.to_string(),
        edits: Vec::new(),
        merged: Some(merged),
        continuation,
    })
}

/// Merge a continuation returned for the action popup's whole-field or
/// selection scope. Unlike the inline ghost's `merge_ai`, the result may be a
/// multi-sentence field and up to `MENU_RESULT_MAX_CHARS`, so the short ghost
/// cap does not apply. The output either already carries the base text or is a
/// bare continuation appended at the end.
fn merge_field_extension(base: &str, output: &str) -> Option<String> {
    let text = output.trim().trim_matches('"').trim();
    if text.is_empty() || text.chars().count() > MENU_RESULT_MAX_CHARS {
        return None;
    }
    let base_trim = base.trim_end();
    if base_trim.trim().is_empty() {
        return Some(text.to_string());
    }
    if text.eq_ignore_ascii_case(base_trim) || text.trim() == base.trim() {
        return None;
    }
    let lower_out = text.to_lowercase();
    let lower_base = base_trim.to_lowercase();
    if lower_out.starts_with(&lower_base) {
        return Some(text.to_string());
    }
    // Reject a rewrite masquerading as a continuation when it repeats much of
    // a multi-word base, matching the inline ghost's guard.
    let base_words: Vec<String> = base_trim
        .split_whitespace()
        .map(|word| word.to_lowercase())
        .collect();
    if base_words.len() >= 4 {
        let out_words: Vec<String> = text
            .split_whitespace()
            .map(|word| word.to_lowercase())
            .collect();
        let shared = out_words
            .iter()
            .filter(|word| base_words.contains(word))
            .count();
        if shared * 2 >= base_words.len() {
            return None;
        }
    }
    let mut continuation = text;
    let last_word = base_trim.split_whitespace().last().unwrap_or("");
    if !last_word.is_empty() {
        if let Some((first, rest)) = continuation.split_once(char::is_whitespace) {
            if first.eq_ignore_ascii_case(last_word) {
                continuation = rest.trim_start();
            }
        } else if continuation.eq_ignore_ascii_case(last_word) {
            continuation = "";
        }
    }
    if continuation.trim().is_empty() {
        return None;
    }
    let starts_punctuation = continuation
        .chars()
        .next()
        .is_some_and(|ch| matches!(ch, ',' | '.' | '!' | '?' | ';' | ':'));
    let separator = if starts_punctuation { "" } else { " " };
    let merged = format!("{base_trim}{separator}{continuation}");
    if merged.trim() == base.trim() || merged.chars().count() > MENU_RESULT_MAX_CHARS {
        return None;
    }
    Some(merged)
}

// --- UI Automation ---------------------------------------------------------

/// Evidence used to decide whether a surface is writable. `Some(true)` means
/// the source explicitly reported read-only; `Some(false)` means it positively
/// reported writable. Unknown evidence never grants writability.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct WritableEvidence {
    password: bool,
    native_read_only: Option<bool>,
    value_read_only: Option<bool>,
    text_read_only: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SurfaceAccess {
    writable: bool,
    reason: &'static str,
}

fn resolve_writable(evidence: WritableEvidence) -> SurfaceAccess {
    if evidence.password {
        return SurfaceAccess {
            writable: false,
            reason: "password-field",
        };
    }
    let signals = [
        evidence.native_read_only,
        evidence.value_read_only,
        evidence.text_read_only,
    ];
    if signals.into_iter().flatten().any(|read_only| read_only) {
        return SurfaceAccess {
            writable: false,
            reason: "read-only-field",
        };
    }
    if signals.into_iter().flatten().any(|read_only| !read_only) {
        return SurfaceAccess {
            writable: true,
            reason: "writable",
        };
    }
    SurfaceAccess {
        writable: false,
        reason: "writable-unknown",
    }
}

/// Combine explicit writable evidence with a positive fallback for an
/// actively focused, enabled, edit-like control whose provider omits
/// IsReadOnly. Explicit read-only evidence always wins, and a password field
/// is never writable.
fn resolve_writable_with_active_edit(
    evidence: WritableEvidence,
    active_edit: bool,
) -> SurfaceAccess {
    let resolved = resolve_writable(evidence);
    if resolved.writable || evidence.password {
        return resolved;
    }
    let explicit_read_only = [
        evidence.native_read_only,
        evidence.value_read_only,
        evidence.text_read_only,
    ]
    .into_iter()
    .flatten()
    .any(|read_only| read_only);
    if explicit_read_only {
        return resolved;
    }
    if active_edit {
        return SurfaceAccess {
            writable: true,
            reason: "editable-control",
        };
    }
    resolved
}

#[derive(Debug, Clone)]
struct CaretSurface {
    caret: RECT,
    app_id: String,
    field_kind: FieldKind,
    dark: bool,
    /// Selected text when the caller asked for it (menu open/click), else None.
    /// A non-collapsed selection still reports its bounds as `caret` even when
    /// the text is not requested (background icon placement).
    selection: Option<String>,
    target: isize,
    /// True only when the shared writable probe found positive writable
    /// evidence with no read-only signal. Unknown/static text is not writable.
    writable: bool,
}

#[derive(Clone)]
enum PendingMenuAction {
    Selection {
        selected: String,
        replacement: String,
    },
    /// The whole focused field was sent to the model and the preview is the
    /// complete replacement text. Apply validates the field text one last time
    /// and replaces the field only through an explicit, scoped edit.
    WholeField {
        original: String,
        replacement: String,
    },
    Insert {
        replacement: String,
    },
    /// Reply draft: always Copy-only; it must never overwrite the received
    /// email or chat message it was generated from.
    Reply {
        replacement: String,
    },
}

#[derive(Clone)]
struct PendingMenuResult {
    field: FocusedField,
    action: PendingMenuAction,
    preview: String,
}

fn menu_field_from_surface(surface: &CaretSurface) -> FocusedField {
    let apply_path = surface_apply_path(target_is_scintilla(surface.target), surface.target);
    FocusedField {
        line: String::new(),
        selection: surface.selection.clone(),
        context: String::new(),
        window_context: String::new(),
        suffix: String::new(),
        whole_text: None,
        whole_text_too_long: false,
        caret: Some(surface.caret),
        target: surface.target,
        app_id: surface.app_id.clone(),
        window_title: String::new(),
        field_kind: surface.field_kind,
        font_px: 15.0,
        font_style: FontStyle::default(),
        dark: surface.dark,
        exact: surface_exact_flag(surface.selection.is_some(), apply_path),
        writable: surface.writable,
        apply_path,
    }
}

/// Minimal field for the caret menu. Unlike `read_focused_field`, it does not
/// require text: clicking the icon in an empty editor or with a text selection
/// must still open the panel. This is the only path that reads the selected
/// text; the icon loop uses a metadata-only surface. When no selection exists
/// it also reads the bounded whole-field text and reports `too_long` rather
/// than silently truncating.
#[cfg(windows)]
fn read_menu_field() -> Option<FocusedField> {
    if let Some(field) = read_focused_field_whole() {
        return Some(field);
    }
    // A selected range may be the only readable state (legacy Word 2007 has no
    // UIA TextPattern for selections, and a read-only selection is menu-copy
    // only). Capture it before the caret-surface path.
    if let Some(field) = read_selection_field() {
        return Some(field);
    }
    let surface = read_caret_surface(true)?;
    let mut field = menu_field_from_surface(&surface);
    if field
        .selection
        .as_deref()
        .is_some_and(|text| !text.trim().is_empty())
    {
        return Some(field);
    }
    // Read-only surfaces are selection-only; never build whole-field scope for
    // them. The caller handles the polite "select text" hint when needed.
    if !field.writable || !surface.writable {
        return None;
    }
    let (whole_text, whole_text_too_long) = read_whole_text_for_surface(&surface);
    field.whole_text = whole_text;
    field.whole_text_too_long = whole_text_too_long;
    Some(field)
}

#[cfg(windows)]
fn read_selection_field() -> Option<FocusedField> {
    use windows::Win32::UI::Accessibility::{IUIAutomationTextPattern, UIA_TextPatternId};
    let automation = automation()?;
    let element = unsafe { automation.GetFocusedElement().ok() }?;
    let pid = unsafe { element.CurrentProcessId().ok() }? as u32;
    if pid == std::process::id() {
        return None;
    }
    let app_id = process_name(pid).unwrap_or_else(|| format!("pid:{pid}"));
    if PrivacyPolicy::default().app_blocked(Some(&app_id)) {
        return None;
    }
    let name = unsafe { element.CurrentName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let automation_id = unsafe { element.CurrentAutomationId() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let class_name = unsafe { element.CurrentClassName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let field_kind = classify_field_text(&app_id, &name, &automation_id, &class_name);
    if field_kind.is_sensitive()
        || unsafe { element.CurrentIsPassword().ok() }
            .map(|value| value.as_bool())
            .unwrap_or(true)
    {
        return None;
    }
    let native_hwnd =
        unsafe { element.CurrentNativeWindowHandle().ok() }.filter(|hwnd| !hwnd.0.is_null());
    let writable = !is_terminal_surface(&app_id, &class_name)
        && probe_writable_element(&element, native_hwnd).writable;
    let target = native_hwnd
        .map(|hwnd| hwnd.0 as isize)
        .filter(|hwnd| *hwnd != 0)
        .unwrap_or(pid as isize);
    let title = window_title(target);
    if crate::site_rules::classify(&app_id, &title, &name, field_kind).blocked {
        return None;
    }
    let pattern = unsafe {
        element
            .GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
            .ok()
    };
    if let Some(pattern) = pattern {
        let selection = unsafe { pattern.GetSelection().ok()? };
        if unsafe { selection.Length().ok()? } < 1 {
            return None;
        }
        let range = unsafe { selection.GetElement(0).ok()? };
        let order = unsafe {
            range.CompareEndpoints(
                windows::Win32::UI::Accessibility::TextPatternRangeEndpoint_Start,
                &range,
                windows::Win32::UI::Accessibility::TextPatternRangeEndpoint_End,
            )
        }
        .ok()?;
        if order == 0 {
            return None;
        }
        let rect = unsafe { range_rect(&range) }?;
        let text = unsafe { range.GetText(ai::MAX_INPUT_CHARS as i32 + 1).ok()? }.to_string();
        if text.trim().is_empty() {
            return None;
        }
        let (_, dark) = text_metrics(rect);
        return Some(FocusedField {
            line: String::new(),
            selection: Some(text),
            context: String::new(),
            window_context: String::new(),
            suffix: String::new(),
            whole_text: None,
            whole_text_too_long: false,
            caret: Some(rect),
            target,
            app_id,
            window_title: title,
            field_kind,
            font_px: 15.0,
            font_style: FontStyle::default(),
            dark,
            writable,
            exact: false,
            apply_path: ApplyPath::UiaText,
        });
    }
    if app_id.eq_ignore_ascii_case("winword") && class_name.eq_ignore_ascii_case("_WwG") {
        if let Ok(selection) = crate::legacy_word::read_selection(pid) {
            let legacy_kind = classify_field_text("winword", "", "", "_WwG");
            if legacy_kind.is_sensitive()
                || PrivacyPolicy::default().app_blocked(Some("winword"))
                || crate::site_rules::classify("winword", &selection.title, "", legacy_kind).blocked
            {
                return None;
            }
            let (_, dark) = text_metrics(selection.caret);
            return Some(FocusedField {
                line: String::new(),
                selection: Some(selection.text),
                context: String::new(),
                window_context: String::new(),
                suffix: String::new(),
                whole_text: None,
                whole_text_too_long: false,
                caret: Some(selection.caret),
                target: selection.target,
                app_id,
                window_title: selection.title,
                field_kind: legacy_kind,
                font_px: 15.0,
                font_style: FontStyle::default(),
                dark,
                writable: selection.writable,
                exact: false,
                apply_path: ApplyPath::LegacyWord,
            });
        }
    }
    None
}

#[cfg(not(windows))]
fn read_selection_field() -> Option<FocusedField> {
    None
}

/// Selected text and bounds in another application for the global meaning
/// shortcut. Text is read only on that explicit action, never on the typing
/// path; the caller still runs the privacy/app gates before lookup or display.
#[derive(Debug, Clone)]
pub(crate) struct MeaningSurface {
    pub query: String,
    pub field_kind: FieldKind,
    pub app_id: String,
    /// Physical screen rectangle of the selection/caret: left, top, right, bottom.
    pub anchor: Option<(i32, i32, i32, i32)>,
}

fn is_meaning_word_char(ch: char) -> bool {
    ch.is_alphanumeric()
        || ('\u{0980}'..='\u{09FF}').contains(&ch)
        || ch == '\''
        || ch == '\u{2019}'
}

fn caret_word_from_line(line: &str) -> String {
    let line = line.trim_end();
    let start = line
        .char_indices()
        .rev()
        .take_while(|(_, ch)| is_meaning_word_char(*ch))
        .last()
        .map(|(index, _)| index);
    match start {
        Some(start) => line[start..].trim().to_string(),
        None => String::new(),
    }
}

/// Metadata-only privacy gate for explicit meaning lookup. Unlike the
/// automatic caret/icon surface this accepts read-only and unproven-readable
/// surfaces; it still rejects own windows, passwords, sensitive field roles
/// and blocked site rules before any text is read.
#[derive(Debug, Clone)]
struct MeaningMetadata {
    app_id: String,
    pid: u32,
    field_kind: FieldKind,
    anchor: Option<(i32, i32, i32, i32)>,
}

#[cfg(windows)]
fn read_meaning_metadata() -> Option<MeaningMetadata> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Accessibility::{IUIAutomationTextPattern, UIA_TextPatternId};
    let automation = automation()?;
    let foreground_root = || -> Option<windows::Win32::UI::Accessibility::IUIAutomationElement> {
        let hwnd = foreground_hwnd()?;
        unsafe { automation.ElementFromHandle(HWND(hwnd as *mut core::ffi::c_void)) }.ok()
    };
    let mut element = match unsafe { automation.GetFocusedElement() } {
        Ok(element) => element,
        Err(_) => foreground_root()?,
    };
    let mut pid = unsafe { element.CurrentProcessId().ok() }? as u32;
    if pid == std::process::id() {
        element = foreground_root()?;
        pid = unsafe { element.CurrentProcessId().ok() }? as u32;
        if pid == std::process::id() {
            return None;
        }
    }
    let app_id = process_name(pid).unwrap_or_else(|| format!("pid:{pid}"));
    let name = unsafe { element.CurrentName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let automation_id = unsafe { element.CurrentAutomationId() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let class_name = unsafe { element.CurrentClassName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let field_kind = classify_field_text(&app_id, &name, &automation_id, &class_name);
    if field_kind.is_sensitive() {
        return None;
    }
    // Optional UIA property reads can fail transiently while an Electron app
    // updates its accessibility tree. Retry briefly; fail closed if unknown.
    let mut is_password = None;
    for attempt in 0..3 {
        match unsafe { element.CurrentIsPassword() } {
            Ok(value) => {
                is_password = Some(value.as_bool());
                break;
            }
            Err(_) if attempt < 2 => std::thread::sleep(Duration::from_millis(10)),
            Err(_) => return None,
        }
    }
    if is_password.unwrap_or(true) {
        return None;
    }
    let native_hwnd =
        unsafe { element.CurrentNativeWindowHandle().ok() }.filter(|hwnd| !hwnd.0.is_null());
    let target = native_hwnd
        .map(|hwnd| hwnd.0 as isize)
        .filter(|target| *target != 0)
        .unwrap_or(pid as isize);
    let title = window_title(target);
    if crate::site_rules::classify(&app_id, &title, &name, field_kind).blocked {
        return None;
    }
    let anchor = unsafe {
        element
            .GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
            .ok()
    }
    .and_then(|pattern| selection_from_pattern(&pattern, false))
    .map(|(_, rect)| (rect.left, rect.top, rect.right, rect.bottom))
    .or_else(|| {
        text_pattern_caret_rect(&element).map(|rect| (rect.left, rect.top, rect.right, rect.bottom))
    });
    Some(MeaningMetadata {
        app_id,
        pid,
        field_kind,
        anchor,
    })
}

#[cfg(not(windows))]
fn read_meaning_metadata() -> Option<MeaningMetadata> {
    None
}

#[cfg(windows)]
fn read_scintilla_selection_text(hwnd: windows::Win32::Foundation::HWND) -> Option<String> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::SendMessageW;

    const SCI_GETCHARAT: u32 = 2007;
    const SCI_GETSELECTIONSTART: u32 = 2143;
    const SCI_GETSELECTIONEND: u32 = 2145;
    const MAX_CHARS: usize = lekhok_core::lexicon::MAX_LOOKUP_CHARS;
    unsafe {
        let start = SendMessageW(
            hwnd,
            SCI_GETSELECTIONSTART,
            Some(WPARAM(0)),
            Some(LPARAM(0)),
        )
        .0 as isize;
        let end =
            SendMessageW(hwnd, SCI_GETSELECTIONEND, Some(WPARAM(0)), Some(LPARAM(0))).0 as isize;
        if start < 0 || end <= start {
            return None;
        }
        // Byte positions; bound reads conservatively for UTF-8 (max 4 bytes
        // per character) and read one byte at a time across processes.
        let max_end = start.saturating_add((MAX_CHARS * 4 + 4) as isize);
        let end = end.min(max_end);
        let mut bytes = Vec::with_capacity((end - start) as usize);
        let mut at = start;
        while at < end {
            let byte = SendMessageW(
                hwnd,
                SCI_GETCHARAT,
                Some(WPARAM(at as usize)),
                Some(LPARAM(0)),
            )
            .0;
            bytes.push(byte as u32 as u8);
            at += 1;
        }
        let text = String::from_utf8_lossy(&bytes);
        let trimmed = text.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.chars().take(MAX_CHARS + 1).collect())
        }
    }
}

#[cfg(windows)]
fn foreground_scintilla_selection(metadata: &MeaningMetadata) -> Option<String> {
    if !(metadata.app_id.eq_ignore_ascii_case("notepad++")
        || metadata.app_id.eq_ignore_ascii_case("scite"))
        || metadata.field_kind.is_sensitive()
        || PrivacyPolicy::default().app_blocked(Some(&metadata.app_id))
        || foreground_process_id() != Some(metadata.pid)
    {
        return None;
    }
    let hwnd = foreground_hwnd()?;
    let parent = windows::Win32::Foundation::HWND(hwnd as *mut core::ffi::c_void);
    let child = find_scintilla_child_deep(parent)?;
    read_scintilla_selection_text(child)
}

#[cfg(not(windows))]
fn foreground_scintilla_selection(_metadata: &MeaningMetadata) -> Option<String> {
    None
}

/// Explicit-shortcut selection capture. Privacy metadata is checked before
/// any text is read. Order: direct Scintilla selection (Notepad++/SciTE), UIA
/// selection, then a bounded clipboard copy with the previous clipboard
/// restored, then the caret word as a last fallback.
/// Read-only/static readable surfaces are allowed here because this path only
/// runs on the explicit shortcut; automatic ghost/icon paths keep requiring
/// positive writable evidence. Never runs on the typing path or in the
/// background.
pub(crate) fn read_meaning_surface() -> Option<MeaningSurface> {
    // Privacy gates first (metadata-only; accepts readable non-writable views).
    let metadata = read_meaning_metadata()?;
    if metadata.field_kind.is_sensitive()
        || PrivacyPolicy::default().app_blocked(Some(&metadata.app_id))
    {
        return None;
    }
    let anchor = metadata.anchor;

    // 0. Scintilla editors (Notepad++/SciTE) expose their selection through
    // their own messages, independent of clipboard/focus timing.
    if let Some(selection) = foreground_scintilla_selection(&metadata) {
        trace_meaning("capture=scintilla-selection");
        return Some(MeaningSurface {
            query: selection,
            field_kind: metadata.field_kind,
            app_id: metadata.app_id,
            anchor,
        });
    }

    // 1. Native UIA selection (may be a read-only document/text view).
    if foreground_process_id() == Some(metadata.pid) {
        if let Some(field) = read_selection_field() {
            if field.field_kind.is_sensitive()
                || PrivacyPolicy::default().app_blocked(Some(&field.app_id))
            {
                return None;
            }
            if let Some(selection) = field
                .selection
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty())
            {
                trace_meaning("capture=uia-selection");
                return Some(MeaningSurface {
                    query: selection.to_string(),
                    field_kind: field.field_kind,
                    app_id: field.app_id,
                    anchor: field
                        .caret
                        .map(|rect| (rect.left, rect.top, rect.right, rect.bottom))
                        .or(anchor),
                });
            }
        }
    } else {
        trace_meaning("capture=selection-wrong-foreground");
    }

    // 2. Explicit-shortcut clipboard copy fallback, bounded and restored.
    if let Some(copied) = clipboard_copy_selection_bounded(metadata.pid) {
        if !copied.trim().is_empty() {
            trace_meaning("capture=clipboard");
            return Some(MeaningSurface {
                query: copied,
                field_kind: metadata.field_kind,
                app_id: metadata.app_id,
                anchor,
            });
        }
        trace_meaning("capture=clipboard-empty");
    } else {
        trace_meaning("capture=clipboard-failed");
    }

    // 3. Optional caret word from the focused readable field (read-only views
    // allowed for this explicit action; automatic callers stay writable-only).
    if foreground_process_id() != Some(metadata.pid) {
        trace_meaning("capture=caret-word-wrong-foreground");
        return None;
    }
    let field = match read_focused_field_for_meaning() {
        Some(field) => field,
        None => {
            trace_meaning("capture=none");
            return None;
        }
    };
    if field.field_kind.is_sensitive() || PrivacyPolicy::default().app_blocked(Some(&field.app_id))
    {
        trace_meaning("capture=blocked");
        return None;
    }
    let query = caret_word_from_line(&field.line);
    if query.is_empty() {
        trace_meaning("capture=caret-word-empty");
        return None;
    }
    trace_meaning("capture=caret-word");
    Some(MeaningSurface {
        query,
        field_kind: field.field_kind,
        app_id: field.app_id,
        anchor: field
            .caret
            .map(|rect| (rect.left, rect.top, rect.right, rect.bottom))
            .or(anchor),
    })
}

#[cfg(windows)]
fn send_ctrl_c() -> Result<(), String> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL,
    };
    const VK_C: u16 = 0x43;
    let mut events: [INPUT; 4] = unsafe { std::mem::zeroed() };
    for (index, (vk, up)) in [
        (VK_CONTROL, false),
        (VK_C, false),
        (VK_C, true),
        (VK_CONTROL, true),
    ]
    .into_iter()
    .enumerate()
    {
        events[index].r#type = INPUT_KEYBOARD;
        events[index].Anonymous.ki = KEYBDINPUT {
            wVk: vk,
            wScan: 0,
            dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
            time: 0,
            dwExtraInfo: 0,
        };
    }
    let sent = unsafe {
        SendInput(
            events.len() as u32,
            events.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    } as usize;
    if sent == 0 {
        return Err("Windows refused the copy chord.".to_string());
    }
    Ok(())
}

#[cfg(windows)]
fn wait_for_shortcut_key_release() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    let deadline = Instant::now() + Duration::from_millis(900);
    loop {
        let down = [0x10, 0x11, 0x12].into_iter().any(|vk| {
            let state = unsafe { GetAsyncKeyState(vk) } as u16;
            state & 0x8000 != 0
        });
        if !down || Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
}

/// Copy the current selection through the clipboard, wait a bounded time, keep
/// at most MAX_LOOKUP_CHARS + 1 characters, then restore the previous clipboard
/// formats exactly. Only runs after privacy metadata allowed the explicit
/// meaning shortcut. Nothing is logged or persisted.
#[cfg(windows)]
fn clipboard_copy_selection_bounded(expected_pid: u32) -> Option<String> {
    // The global shortcut fires on key-down while Ctrl/Shift are still held;
    // sending Ctrl+C then would become Ctrl+Shift+C and copy nothing. Wait for
    // the user's modifiers to release (bounded) before touching the clipboard.
    wait_for_shortcut_key_release();
    // Give the foreground app a brief moment after key-up before sending the
    // copy chord; the global shortcut fires on key-down while modifiers are
    // still physically held.
    std::thread::sleep(Duration::from_millis(120));
    if foreground_process_id() != Some(expected_pid) {
        trace_meaning("capture=clipboard-wrong-foreground");
        return None;
    }
    let previous = unsafe { capture_clipboard() };
    let _ = write_clipboard_text("");
    if foreground_process_id() != Some(expected_pid) {
        if let Some(snapshot) = previous {
            unsafe { restore_clipboard(&snapshot) };
        }
        trace_meaning("capture=clipboard-wrong-foreground");
        return None;
    }
    let sent = send_ctrl_c().is_ok();
    let mut copied = None;
    if sent {
        // Electron/Chromium hosts can take a little longer than 280 ms to
        // service the synthetic copy; poll for up to ~720 ms before restoring.
        for _ in 0..24 {
            std::thread::sleep(Duration::from_millis(30));
            if let Some(text) = read_clipboard_text() {
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    copied = Some(
                        trimmed
                            .chars()
                            .take(lekhok_core::lexicon::MAX_LOOKUP_CHARS + 1)
                            .collect(),
                    );
                    break;
                }
            }
        }
    }
    match previous {
        Some(snapshot) => unsafe { restore_clipboard(&snapshot) },
        None => {
            let _ = write_clipboard_text("");
        }
    }
    copied
}

#[cfg(not(windows))]
fn clipboard_copy_selection_bounded(_expected_pid: u32) -> Option<String> {
    None
}

pub(crate) fn foreground_process_id() -> Option<u32> {
    foreground_pid()
}

#[cfg(not(windows))]
fn read_menu_field() -> Option<FocusedField> {
    None
}

fn last_surface_field() -> Option<FocusedField> {
    let surface = LAST_SURFACE.lock().ok().and_then(|slot| slot.clone())?;
    if !surface.writable && surface.selection.is_none() {
        return None;
    }
    if !current_focus_matches_surface(&surface) {
        return None;
    }
    let mut field = menu_field_from_surface(&surface);
    if !field.writable {
        return (field
            .selection
            .as_deref()
            .is_some_and(|text| !text.trim().is_empty()))
        .then_some(field);
    }
    let (whole_text, whole_text_too_long) = read_whole_text_for_surface(&surface);
    field.whole_text = whole_text;
    field.whole_text_too_long = whole_text_too_long;
    Some(field)
}

/// Validate a cached background surface against the current focused element so
/// a read-only view (or another field) never inherits stale writability.
#[cfg(windows)]
fn current_focus_matches_surface(surface: &CaretSurface) -> bool {
    let Some(automation) = automation() else {
        return false;
    };
    let Ok(element) = (unsafe { automation.GetFocusedElement() }) else {
        return false;
    };
    let Ok(pid) = (unsafe { element.CurrentProcessId() }) else {
        return false;
    };
    if pid as u32 == std::process::id() {
        return false;
    }
    let app_id = process_name(pid as u32).unwrap_or_default();
    if !app_id.eq_ignore_ascii_case(&surface.app_id) {
        return false;
    }
    if unsafe { element.CurrentIsPassword().ok() }
        .map(|value| value.as_bool())
        .unwrap_or(true)
    {
        return false;
    }
    let hwnd = unsafe { element.CurrentNativeWindowHandle().ok() }.filter(|hwnd| !hwnd.0.is_null());
    let target = hwnd
        .map(|hwnd| hwnd.0 as isize)
        .filter(|target| *target != 0)
        .unwrap_or(pid as isize);
    if target != surface.target {
        return false;
    }
    probe_writable_element(&element, hwnd).writable == surface.writable
}

#[cfg(not(windows))]
fn current_focus_matches_surface(_surface: &CaretSurface) -> bool {
    false
}

#[cfg(windows)]
fn read_whole_text_for_surface(surface: &CaretSurface) -> (Option<String>, bool) {
    use windows::Win32::UI::Accessibility::{
        IUIAutomationElement, IUIAutomationTextPattern, IUIAutomationValuePattern,
        UIA_TextPatternId, UIA_ValuePatternId,
    };
    if !surface.writable {
        return (None, false);
    }
    let read_element = |candidate: &IUIAutomationElement| -> Option<(Option<String>, bool)> {
        if let Ok(pattern) =
            unsafe { candidate.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) }
        {
            return Some(read_whole_text_from_pattern(&pattern));
        }
        if let Ok(pattern) = unsafe {
            candidate.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
        } {
            if unsafe { pattern.CurrentIsReadOnly().ok() }
                .map(|value| value.as_bool())
                .unwrap_or(true)
            {
                return Some((None, false));
            }
            return Some(match unsafe { pattern.CurrentValue() } {
                Ok(value) => bound_menu_text(&value.to_string()),
                Err(_) => (None, false),
            });
        }
        None
    };
    let Some(automation) = automation() else {
        return (None, false);
    };
    let Ok(element) = (unsafe { automation.GetFocusedElement() }) else {
        return (None, false);
    };
    let Ok(pid) = (unsafe { element.CurrentProcessId() }) else {
        return (None, false);
    };
    let app_id = process_name(pid as u32).unwrap_or_default();
    if !app_id.eq_ignore_ascii_case(&surface.app_id) {
        return (None, false);
    }
    if unsafe { element.CurrentIsPassword().ok() }
        .map(|value| value.as_bool())
        .unwrap_or(true)
    {
        return (None, false);
    }
    let name = unsafe { element.CurrentName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let automation_id = unsafe { element.CurrentAutomationId() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let class_name = unsafe { element.CurrentClassName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let field_kind = classify_field_text(&app_id, &name, &automation_id, &class_name);
    if field_kind.is_sensitive() {
        return (None, false);
    }
    let title = window_title(surface.target);
    if crate::site_rules::classify(&app_id, &title, &name, field_kind).blocked {
        return (None, false);
    }
    if let Some(result) = read_element(&element) {
        return result;
    }
    // WinUI WebView2 hosts report only the composition Pane on the focused
    // element; resolve the focused child Edit inside the foreground app's
    // direct msedgewebview2.exe process before walking the host's own tree.
    // The host subtree walk is bounded but can still be slow over a WebView2
    // page, so the process-owned child lookup goes first.
    if pid as u32 == foreground_pid().unwrap_or(0) {
        if let Some(child) = focused_webview_child(&automation) {
            if !unsafe { child.CurrentIsPassword().ok() }
                .map(|value| value.as_bool())
                .unwrap_or(true)
            {
                let child_name = unsafe { child.CurrentName() }
                    .map(|value| value.to_string())
                    .unwrap_or_default();
                let child_automation_id = unsafe { child.CurrentAutomationId() }
                    .map(|value| value.to_string())
                    .unwrap_or_default();
                let child_class = unsafe { child.CurrentClassName() }
                    .map(|value| value.to_string())
                    .unwrap_or_default();
                let child_kind =
                    classify_field_text(&app_id, &child_name, &child_automation_id, &child_class);
                if !child_kind.is_sensitive()
                    && !crate::site_rules::classify(&app_id, &title, &child_name, child_kind)
                        .blocked
                {
                    if let Some(result) = read_element(&child) {
                        return result;
                    }
                }
            }
        }
    }
    if let Some(child) = editable_descendant(&automation, &element)
        .or_else(|| editable_descendant_raw(&automation, &element))
    {
        if unsafe { child.CurrentIsPassword().ok() }
            .map(|value| value.as_bool())
            .unwrap_or(true)
        {
            return (None, false);
        }
        let child_name = unsafe { child.CurrentName() }
            .map(|value| value.to_string())
            .unwrap_or_default();
        let child_automation_id = unsafe { child.CurrentAutomationId() }
            .map(|value| value.to_string())
            .unwrap_or_default();
        let child_class = unsafe { child.CurrentClassName() }
            .map(|value| value.to_string())
            .unwrap_or_default();
        let child_kind =
            classify_field_text(&app_id, &child_name, &child_automation_id, &child_class);
        if child_kind.is_sensitive()
            || crate::site_rules::classify(&app_id, &title, &child_name, child_kind).blocked
        {
            return (None, false);
        }
        if let Some(result) = read_element(&child) {
            return result;
        }
    }
    if target_is_scintilla(surface.target) {
        return read_scintilla_whole_text(windows::Win32::Foundation::HWND(
            surface.target as *mut core::ffi::c_void,
        ));
    }
    (None, false)
}

/// Bound the whole-field snapshot without ever truncating the input. A field
/// over the budget is marked too long so the popup can refuse it explicitly.
fn bound_menu_text(text: &str) -> (Option<String>, bool) {
    if text.chars().count() > MENU_FIELD_MAX_CHARS {
        (None, true)
    } else {
        (Some(text.to_string()), false)
    }
}

/// Lightweight refusal check for an open panel. A password, payment, secret or
/// blocked surface must close the popup even when UIA's next focused-element
/// read transiently misses; ordinary unsupported/own windows keep it pinned.
#[cfg(windows)]
fn focused_field_refused() -> bool {
    use windows::Win32::UI::Accessibility::{
        IUIAutomationTextPattern, IUIAutomationValuePattern, UIA_TextPatternId, UIA_ValuePatternId,
    };
    let Some(automation) = automation() else {
        return false;
    };
    let Ok(element) = (unsafe { automation.GetFocusedElement() }) else {
        return false;
    };
    let Ok(pid) = (unsafe { element.CurrentProcessId() }) else {
        return false;
    };
    if pid as u32 == std::process::id() {
        return false;
    }
    let app_id = process_name(pid as u32).unwrap_or_default();
    let name = unsafe { element.CurrentName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let automation_id = unsafe { element.CurrentAutomationId() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let class_name = unsafe { element.CurrentClassName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let mut field_kind = classify_field_text(&app_id, &name, &automation_id, &class_name);
    if field_kind.is_sensitive()
        || unsafe { element.CurrentIsPassword().ok() }
            .map(|value| value.as_bool())
            .unwrap_or(false)
    {
        return true;
    }
    let target = unsafe { element.CurrentNativeWindowHandle().ok() }
        .map(|hwnd| hwnd.0 as isize)
        .filter(|value| *value != 0)
        .unwrap_or(pid as isize);
    let title = window_title(target);
    if crate::site_rules::classify(&app_id, &title, &name, field_kind).blocked {
        return true;
    }
    if has_editable_pattern(&element) {
        return false;
    }
    // A read-only text surface is selection-only, not a refused/blocked field:
    // the explicit caret menu may still read a selection for Copy.
    if has_text_or_value_pattern(&element) {
        return false;
    }
    let Some(child) = editable_descendant(&automation, &element)
        .or_else(|| editable_descendant_raw(&automation, &element))
    else {
        return false;
    };
    let child_name = unsafe { child.CurrentName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let child_automation_id = unsafe { child.CurrentAutomationId() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let child_class = unsafe { child.CurrentClassName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    field_kind = classify_field_text(&app_id, &child_name, &child_automation_id, &child_class);
    field_kind.is_sensitive()
        || unsafe { child.CurrentIsPassword().ok() }
            .map(|value| value.as_bool())
            .unwrap_or(false)
        || crate::site_rules::classify(&app_id, &title, &child_name, field_kind).blocked
        || (unsafe {
            child
                .GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
                .is_err()
        } && unsafe {
            child
                .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                .is_err()
        })
}

#[cfg(windows)]
fn monitor_geometry(caret: RECT) -> Option<(IconRect, Dpi)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

    unsafe {
        let monitor = MonitorFromPoint(
            POINT {
                x: caret.left,
                y: caret.top,
            },
            MONITOR_DEFAULTTONEAREST,
        );
        if monitor.is_invalid() {
            return None;
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return None;
        }
        let mut dpi = 96u32;
        let mut dpi_y = 96u32;
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y).ok()?;
        let work = info.rcWork;
        Some((
            IconRect::new(
                work.left,
                work.top,
                work.right - work.left,
                work.bottom - work.top,
            ),
            Dpi::new(dpi).ok()?,
        ))
    }
}

#[cfg(not(windows))]
fn monitor_geometry(_caret: RECT) -> Option<(IconRect, Dpi)> {
    None
}

#[cfg(windows)]
fn text_range_is_read_only(
    range: &windows::Win32::UI::Accessibility::IUIAutomationTextRange,
) -> Option<bool> {
    use windows::Win32::UI::Accessibility::UIA_IsReadOnlyAttributeId;
    let value = unsafe { range.GetAttributeValue(UIA_IsReadOnlyAttributeId) }.ok()?;
    unsafe { variant_bool(&value) }
}

#[cfg(windows)]
fn text_pattern_is_read_only(
    pattern: &windows::Win32::UI::Accessibility::IUIAutomationTextPattern,
) -> Option<bool> {
    // Prefer the active selection/focused range: it reflects the exact
    // editable region around the caret. Explicit read-only always wins.
    if let Ok(selection) = unsafe { pattern.GetSelection() } {
        if unsafe { selection.Length().ok() }.unwrap_or(0) >= 1 {
            if let Ok(range) = unsafe { selection.GetElement(0) } {
                if let Some(read_only) = text_range_is_read_only(&range) {
                    return Some(read_only);
                }
            }
        }
    }
    let document = unsafe { pattern.DocumentRange() }.ok()?;
    text_range_is_read_only(&document)
}

#[cfg(windows)]
fn native_control_read_only(hwnd: windows::Win32::Foundation::HWND) -> Option<bool> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetWindowLongPtrW, SendMessageW, GWL_STYLE,
    };
    if hwnd.0.is_null() {
        return None;
    }
    let mut class = [0u16; 96];
    let len = unsafe { GetClassNameW(hwnd, &mut class) };
    if len <= 0 {
        return None;
    }
    let class = String::from_utf16_lossy(&class[..len as usize]).to_ascii_lowercase();
    if class.contains("scintilla") {
        // Scintilla.iface: SCI_GETREADONLY (2172) returns non-zero when the
        // document is read-only.
        const SCI_GETREADONLY: u32 = 2172;
        let value =
            unsafe { SendMessageW(hwnd, SCI_GETREADONLY, Some(WPARAM(0)), Some(LPARAM(0))).0 }
                as isize;
        return Some(value != 0);
    }
    if class == "edit" || class.starts_with("richedit") {
        // Win32 Edit/RichEdit read-only state is reflected in ES_READONLY.
        const ES_READONLY: isize = 0x0800;
        let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) };
        return Some((style & ES_READONLY) != 0);
    }
    None
}

/// Terminal emulators render their own buffer and are not plain editable
/// fields, even when their UI Automation provider exposes a TextPattern whose
/// range claims to be writable (Windows Terminal's `TermControl` does).
/// Keystrokes sent to a terminal go to its shell, so terminals stay read-only:
/// no whole-field scope, no Apply, and ghost/AI auto loops skip them.
fn is_terminal_app(app_id: &str) -> bool {
    const TERMINAL_APPS: &[&str] = &[
        "windowsterminal",
        "openconsole",
        "conhost",
        "wezterm-gui",
        "mintty",
        "alacritty",
        "kitty",
        "putty",
        "termius",
        "fluentterminal",
        "tabby",
    ];
    let id = app_id.trim().to_ascii_lowercase();
    let id = id.strip_suffix(".exe").unwrap_or(&id);
    TERMINAL_APPS.iter().any(|candidate| *candidate == id)
}

fn is_terminal_surface_class(class_name: &str) -> bool {
    const TERMINAL_CLASSES: &[&str] = &[
        "TermControl",
        "ConsoleWindowClass",
        "CASCADIA_HOSTING_WINDOW_CLASS",
        "mintty",
        "org.wezfurlong.wezterm",
        "Alacritty",
        "PuTTY",
        "kitty",
    ];
    TERMINAL_CLASSES
        .iter()
        .any(|class| class.eq_ignore_ascii_case(class_name.trim()))
}

fn is_terminal_surface(app_id: &str, class_name: &str) -> bool {
    is_terminal_app(app_id) || is_terminal_surface_class(class_name)
}

#[cfg(windows)]
fn probe_writable_element(
    element: &windows::Win32::UI::Accessibility::IUIAutomationElement,
    native_hwnd: Option<windows::Win32::Foundation::HWND>,
) -> SurfaceAccess {
    use windows::Win32::UI::Accessibility::{
        IUIAutomationTextPattern, IUIAutomationValuePattern, UIA_TextPatternId, UIA_ValuePatternId,
    };
    let class_name = unsafe { element.CurrentClassName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    if is_terminal_surface_class(&class_name) {
        return SurfaceAccess {
            writable: false,
            reason: "read-only-field",
        };
    }
    let password = unsafe { element.CurrentIsPassword().ok() }
        .map(|value| value.as_bool())
        .unwrap_or(false);
    let native_hwnd = native_hwnd.or_else(|| unsafe { element.CurrentNativeWindowHandle().ok() });
    let native_read_only = native_hwnd
        .filter(|hwnd| !hwnd.0.is_null())
        .and_then(native_control_read_only);
    let value_pattern =
        unsafe { element.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId) }
            .ok();
    let value_read_only = value_pattern
        .as_ref()
        .and_then(|pattern| unsafe { pattern.CurrentIsReadOnly().ok() })
        .map(|value| value.as_bool());
    let text_pattern =
        unsafe { element.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) }.ok();
    let text_read_only = text_pattern
        .as_ref()
        .and_then(|pattern| text_pattern_is_read_only(pattern));
    let evidence = WritableEvidence {
        password,
        native_read_only,
        value_read_only,
        text_read_only,
    };
    let resolved = resolve_writable(evidence);
    if resolved.writable
        || password
        || [native_read_only, value_read_only, text_read_only]
            .into_iter()
            .flatten()
            .any(|read_only| read_only)
    {
        return resolved;
    }
    // Some browser/Electron contenteditables expose an active Edit/ComboBox
    // with TextPattern or ValuePattern but no usable IsReadOnly signal.
    // Grant writable only for a focused, enabled, edit-like control; explicit
    // read-only and static/document surfaces never qualify.
    let active_edit = (value_pattern.is_some() || text_pattern.is_some()) && {
        use windows::Win32::UI::Accessibility::{UIA_ComboBoxControlTypeId, UIA_EditControlTypeId};
        let control_type = unsafe { element.CurrentControlType().ok() }
            .map(|value| value.0)
            .unwrap_or(0);
        let edit_like =
            control_type == UIA_EditControlTypeId.0 || control_type == UIA_ComboBoxControlTypeId.0;
        edit_like
            && unsafe { element.CurrentHasKeyboardFocus().ok() }
                .map(|value| value.as_bool())
                .unwrap_or(false)
            && unsafe { element.CurrentIsEnabled().ok() }
                .map(|value| value.as_bool())
                .unwrap_or(false)
            && unsafe { element.CurrentIsKeyboardFocusable().ok() }
                .map(|value| value.as_bool())
                .unwrap_or(false)
    };
    resolve_writable_with_active_edit(evidence, active_edit)
}

#[cfg(windows)]
fn has_editable_pattern(element: &windows::Win32::UI::Accessibility::IUIAutomationElement) -> bool {
    probe_writable_element(element, None).writable
}

#[cfg(windows)]
fn has_text_or_value_pattern(
    element: &windows::Win32::UI::Accessibility::IUIAutomationElement,
) -> bool {
    use windows::Win32::UI::Accessibility::{
        IUIAutomationTextPattern, IUIAutomationValuePattern, UIA_TextPatternId, UIA_ValuePatternId,
    };
    unsafe {
        element
            .GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
            .is_ok()
            || element
                .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                .is_ok()
    }
}

#[cfg(windows)]
fn editable_descendant(
    automation: &windows::Win32::UI::Accessibility::IUIAutomation,
    element: &windows::Win32::UI::Accessibility::IUIAutomationElement,
) -> Option<windows::Win32::UI::Accessibility::IUIAutomationElement> {
    // New Windows 11 Notepad exposes a Pane wrapper around the real RichEdit
    // document; some Qt shells expose a Group. Walk only that surface's
    // subtree, with a hard bound, instead of materialising a whole web page.
    unsafe {
        let walker = automation.ControlViewWalker().ok()?;
        let mut pending = vec![element.clone()];
        let mut visited = 0usize;
        while let Some(parent) = pending.pop() {
            let mut child = walker.GetFirstChildElement(&parent).ok();
            while let Some(node) = child {
                visited = visited.saturating_add(1);
                if has_editable_pattern(&node) {
                    return Some(node);
                }
                if visited < 128 {
                    pending.push(node.clone());
                } else {
                    return None;
                }
                child = walker.GetNextSiblingElement(&node).ok();
            }
        }
    }
    None
}

/// Chromium contenteditables (WhatsApp Web, chat composers) sometimes hide the
/// real editable node in the raw view behind a Group/Pane with no control-view
/// children. Walk a small bounded raw subtree as a fallback; every returned
/// node still goes through password, field-kind and site gates.
#[cfg(windows)]
fn editable_descendant_raw(
    automation: &windows::Win32::UI::Accessibility::IUIAutomation,
    element: &windows::Win32::UI::Accessibility::IUIAutomationElement,
) -> Option<windows::Win32::UI::Accessibility::IUIAutomationElement> {
    unsafe {
        let walker = automation.RawViewWalker().ok()?;
        let mut pending = vec![element.clone()];
        let mut visited = 0usize;
        while let Some(parent) = pending.pop() {
            let mut child = walker.GetFirstChildElement(&parent).ok();
            while let Some(node) = child {
                visited = visited.saturating_add(1);
                if has_editable_pattern(&node) {
                    return Some(node);
                }
                if visited < 48 {
                    pending.push(node.clone());
                } else {
                    return None;
                }
                child = walker.GetNextSiblingElement(&node).ok();
            }
        }
    }
    None
}

/// Collect the browser processes of a WebView2 embedded by the foreground app.
/// WinUI hosts (WhatsApp desktop) put keyboard focus on a composition Pane in
/// the host process, while the actual editable UIA tree lives in a sibling
/// WebView2 top-level window owned by a child `msedgewebview2.exe`. Only direct
/// child processes of the foreground app are considered so another app's
/// WebView2 content can never be read.
#[cfg(windows)]
fn foreground_child_webview_pids(host_pid: u32) -> Vec<u32> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut pids = Vec::new();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE || snapshot.is_null() {
            return pids;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                if entry.th32ParentProcessID == host_pid {
                    let end = entry
                        .szExeFile
                        .iter()
                        .position(|&unit| unit == 0)
                        .unwrap_or(entry.szExeFile.len());
                    let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
                    if name.eq_ignore_ascii_case("msedgewebview2.exe") {
                        pids.push(entry.th32ProcessID);
                    }
                }
                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }
        let _ = CloseHandle(snapshot);
    }
    pids
}

#[cfg(windows)]
struct WebviewWindowSearch {
    pids: Vec<u32>,
    windows: Vec<windows_sys::Win32::Foundation::HWND>,
}

#[cfg(windows)]
unsafe extern "system" fn collect_webview_windows(
    hwnd: windows_sys::Win32::Foundation::HWND,
    lparam: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::BOOL {
    let search = &mut *(lparam as *mut WebviewWindowSearch);
    let mut pid = 0u32;
    windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(hwnd, &mut pid);
    if search.pids.contains(&pid) {
        search.windows.push(hwnd);
    }
    1
}

#[cfg(windows)]
struct FocusedWebviewCache {
    host_pid: u32,
    fg_hwnd: isize,
    at: Instant,
    element: windows::Win32::UI::Accessibility::IUIAutomationElement,
}

thread_local! {
    static FOCUSED_WEBVIEW_CACHE: std::cell::RefCell<Option<FocusedWebviewCache>> =
        std::cell::RefCell::new(None);
}

/// Resolve the focused editable element inside a WebView2 owned by the
/// foreground app when UIA only reports the WinUI composition Pane.
#[cfg(windows)]
fn focused_webview_child(
    automation: &windows::Win32::UI::Accessibility::IUIAutomation,
) -> Option<windows::Win32::UI::Accessibility::IUIAutomationElement> {
    use windows::Win32::Foundation::{HWND, VARIANT_TRUE};
    use windows::Win32::System::Variant::{VARIANT, VT_BOOL};
    use windows::Win32::UI::Accessibility::{
        TreeScope_Descendants, UIA_HasKeyboardFocusPropertyId,
    };

    let host_pid = foreground_pid()?;
    let fg_hwnd = foreground_hwnd().unwrap_or(0);
    // Repeated reads during a single menu run/apply would otherwise traverse
    // the WebView2 page's full UIA tree each time. Reuse a recently resolved
    // child only while the same foreground window still owns it and the child
    // still reports keyboard focus.
    let cached = FOCUSED_WEBVIEW_CACHE.with(|cell| {
        cell.borrow().as_ref().and_then(|entry| {
            if entry.host_pid == host_pid
                && entry.fg_hwnd == fg_hwnd
                && entry.at.elapsed() < Duration::from_millis(2_000)
                && unsafe { entry.element.CurrentHasKeyboardFocus() }
                    .map(|value| value.as_bool())
                    .unwrap_or(false)
            {
                Some(entry.element.clone())
            } else {
                None
            }
        })
    });
    if let Some(element) = cached {
        return Some(element);
    }
    let pids = foreground_child_webview_pids(host_pid);
    if pids.is_empty() {
        return None;
    }
    let mut search = WebviewWindowSearch {
        pids,
        windows: Vec::new(),
    };
    unsafe {
        let _ = windows_sys::Win32::UI::WindowsAndMessaging::EnumWindows(
            Some(collect_webview_windows),
            &mut search as *mut WebviewWindowSearch as isize,
        );
    }
    if search.windows.is_empty() {
        return None;
    }
    let mut focus_value = VARIANT::default();
    unsafe {
        let body = &mut *focus_value.Anonymous.Anonymous;
        body.vt = VT_BOOL;
        body.Anonymous.boolVal = VARIANT_TRUE;
    }
    let condition =
        unsafe { automation.CreatePropertyCondition(UIA_HasKeyboardFocusPropertyId, &focus_value) }
            .ok()?;
    for raw in search.windows {
        let hwnd = HWND(raw as *mut core::ffi::c_void);
        let Ok(root) = (unsafe { automation.ElementFromHandle(hwnd) }) else {
            continue;
        };
        let Ok(focused) = (unsafe { root.FindFirst(TreeScope_Descendants, &condition) }) else {
            continue;
        };
        if !has_editable_pattern(&focused) {
            continue;
        }
        let Ok(pid) = (unsafe { focused.CurrentProcessId() }) else {
            continue;
        };
        if search.pids.contains(&(pid as u32)) {
            FOCUSED_WEBVIEW_CACHE.with(|cell| {
                *cell.borrow_mut() = Some(FocusedWebviewCache {
                    host_pid,
                    fg_hwnd,
                    at: Instant::now(),
                    element: focused.clone(),
                });
            });
            return Some(focused);
        }
    }
    None
}

/// Resolve the Scintilla child that owns the caret when UIA only exposes a
/// Group/Pane for the editor. Returns no surface for non-Scintilla apps.
#[cfg(windows)]
fn find_scintilla_child_deep(
    parent: windows::Win32::Foundation::HWND,
) -> Option<windows::Win32::Foundation::HWND> {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetWindow, GW_CHILD, GW_HWNDNEXT,
    };

    unsafe {
        let mut child = match GetWindow(parent, GW_CHILD) {
            Ok(child) => child,
            Err(_) => return None,
        };
        while !child.is_invalid() {
            let mut class = [0u16; 96];
            let len = GetClassNameW(child, &mut class);
            if len > 0
                && String::from_utf16_lossy(&class[..len as usize])
                    .to_ascii_lowercase()
                    .contains("scintilla")
            {
                return Some(child);
            }
            if let Some(found) = find_scintilla_child_deep(child) {
                return Some(found);
            }
            child = match GetWindow(child, GW_HWNDNEXT) {
                Ok(next) => next,
                Err(_) => break,
            };
        }
    }
    None
}

#[cfg(windows)]
fn scintilla_caret_surface(target: isize, app_id: &str) -> Option<CaretSurface> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsWindow};

    let mut parent = if target != 0 {
        HWND(target as *mut core::ffi::c_void)
    } else {
        unsafe { GetForegroundWindow() }
    };
    if !unsafe { IsWindow(Some(parent)).as_bool() } {
        parent = unsafe { GetForegroundWindow() };
    }

    let direct = if target != 0 {
        read_scintilla_field(
            HWND(target as *mut core::ffi::c_void),
            target,
            app_id,
            false,
        )
    } else {
        None
    };
    let field = if let Some(field) = direct {
        field
    } else {
        let child = find_scintilla_child_deep(parent)?;
        read_scintilla_field(child, child.0 as isize, app_id, false)?
    };
    if field.field_kind.is_sensitive() {
        return None;
    }
    let caret = field.caret?;
    Some(CaretSurface {
        caret,
        app_id: app_id.to_string(),
        field_kind: field.field_kind,
        dark: field.dark,
        selection: field.selection,
        target: field.target,
        writable: field.writable,
    })
}

/// Metadata-only Word 2007 surface for the caret icon. The COM worker validates
/// the foreground OpusApp window, version 12.0, and editable unprotected main
/// text, then returns only caret geometry; it never reads document text.
#[cfg(windows)]
fn legacy_word_caret_surface(pid: u32) -> Option<CaretSurface> {
    let metadata = match crate::legacy_word::read_metadata(pid) {
        Ok(metadata) => metadata,
        Err(issue) => {
            note_icon_reason(issue.label());
            return None;
        }
    };
    let field_kind = classify_field_text("winword", "", "", "_WwG");
    if field_kind.is_sensitive() || PrivacyPolicy::default().app_blocked(Some("winword")) {
        return None;
    }
    if crate::site_rules::classify("winword", &metadata.title, "", field_kind).blocked {
        return None;
    }
    let (_, dark) = text_metrics(metadata.caret);
    Some(CaretSurface {
        caret: metadata.caret,
        app_id: "winword".to_string(),
        field_kind,
        dark,
        selection: None,
        target: metadata.target,
        writable: metadata.writable,
    })
}

/// Read focused-surface metadata needed to place the AI icon. Selection text
/// is read only when `read_selection_text` is true (menu open/click); the
/// background icon loop stays metadata-only.
/// The process image stem of the foreground window, used to keep the caret
/// panel open while its own non-activating window has focus.
#[cfg(windows)]
fn foreground_app_id() -> Option<String> {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        return None;
    }
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    process_name(pid)
}

#[cfg(not(windows))]
fn foreground_app_id() -> Option<String> {
    None
}

#[cfg(windows)]
fn foreground_pid() -> Option<u32> {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        return None;
    }
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    (pid != 0).then_some(pid)
}

#[cfg(not(windows))]
fn foreground_pid() -> Option<u32> {
    None
}

/// True when an open panel must close because the foreground moved to another
/// app. Our own process and an unknown target keep it open.
fn menu_target_lost(target_pid: u32, foreground_pid: Option<u32>) -> bool {
    match foreground_pid {
        Some(pid) => target_pid != 0 && pid != target_pid && pid != std::process::id(),
        None => false,
    }
}

#[cfg(windows)]
fn foreground_hwnd() -> Option<isize> {
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    let hwnd = unsafe { GetForegroundWindow() };
    (!hwnd.0.is_null()).then_some(hwnd.0 as isize)
}

#[cfg(not(windows))]
fn foreground_hwnd() -> Option<isize> {
    None
}

#[cfg(windows)]
/// Geometry/font metadata for the caret-anchored physical-key compose preview.
/// This intentionally reads no field text; it only queries the focused caret
/// rectangle and host font attributes under the shared UIA lock.
#[derive(Clone, Debug)]
pub(crate) struct ComposeCaretGeometry {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub font_px: f64,
    pub font_family: String,
    pub font_weight: u32,
    pub italic: bool,
    pub scale: f64,
}

pub(crate) fn compose_work_area(
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) -> Option<(i32, i32, i32, i32)> {
    display_work_area((left + right) / 2, (top + bottom) / 2)
}

#[cfg(windows)]
pub(crate) fn compose_caret_geometry(app: &AppHandle) -> Option<ComposeCaretGeometry> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::Accessibility::{
        IUIAutomationTextPattern, TextPatternRangeEndpoint_End, TextPatternRangeEndpoint_Start,
        UIA_TextPatternId,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId, GUITHREADINFO,
    };

    let foreground = unsafe { GetForegroundWindow() };
    if foreground.0.is_null() {
        return None;
    }
    let mut foreground_pid_value = 0u32;
    unsafe {
        GetWindowThreadProcessId(foreground, Some(&mut foreground_pid_value));
    }
    if foreground_pid_value == 0 || foreground_pid_value == std::process::id() {
        return None;
    }
    let app_id = process_name(foreground_pid_value).unwrap_or_default();
    if app_id.is_empty()
        || app_disabled(app, &app_id)
        || PrivacyPolicy::default().app_blocked(Some(&app_id))
    {
        return None;
    }

    let _guard = lock_uia_access();
    let automation = automation()?;
    let element = unsafe { automation.GetFocusedElement() }.ok()?;
    let pid = unsafe { element.CurrentProcessId().ok()? } as u32;
    if pid == std::process::id() {
        return None;
    }
    if unsafe { element.CurrentIsPassword().ok() }
        .map(|value| value.as_bool())
        .unwrap_or(false)
    {
        return None;
    }
    let class_name = unsafe {
        element
            .CurrentClassName()
            .map(|value| value.to_string())
            .unwrap_or_default()
    };
    let mut rect_value: Option<RECT> = None;
    let mut font_style = FontStyle {
        family: String::new(),
        weight: 400,
        italic: false,
        underline: false,
        line_height_px: 0.0,
    };
    let mut font_px_hint = None;
    if let Ok(pattern) =
        unsafe { element.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) }
    {
        if let Ok(selection) = unsafe { pattern.GetSelection() } {
            if unsafe { selection.Length() }.ok().unwrap_or(0) >= 1 {
                if let Ok(caret) = unsafe { selection.GetElement(0) } {
                    let collapsed = unsafe {
                        caret.CompareEndpoints(
                            TextPatternRangeEndpoint_Start,
                            &caret,
                            TextPatternRangeEndpoint_End,
                        )
                    }
                    .ok()
                    .unwrap_or(1)
                        == 0;
                    if collapsed {
                        rect_value = unsafe { caret_range_rect(&caret) };
                        let (style, px) = caret_font_style(&caret, &app_id, &class_name);
                        font_style = style;
                        font_px_hint = px;
                    }
                }
            }
        }
    }
    let rect = rect_value.or_else(|| unsafe {
        let thread = GetWindowThreadProcessId(foreground, None);
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(thread, &mut info).is_err() || info.hwndCaret.0.is_null() {
            return None;
        }
        let caret_height = (info.rcCaret.bottom - info.rcCaret.top).max(12);
        let mut point = POINT {
            x: info.rcCaret.left,
            y: info.rcCaret.bottom,
        };
        if !ClientToScreen(info.hwndCaret, &mut point).as_bool() {
            return None;
        }
        Some(RECT {
            left: point.x,
            top: point.y - caret_height,
            right: point.x,
            bottom: point.y,
        })
    })?;
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    if !(4..=80).contains(&height) || width > 80 {
        return None;
    }
    let (fallback_px, _) = text_metrics(rect);
    Some(ComposeCaretGeometry {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
        font_px: font_px_hint.unwrap_or(fallback_px).clamp(10.0, 48.0),
        font_family: sanitize_font_family(&font_style.family),
        font_weight: font_style.weight,
        italic: font_style.italic,
        scale: rect_scale(Some(rect)),
    })
}

#[cfg(not(windows))]
pub(crate) fn compose_caret_geometry(_app: &AppHandle) -> Option<ComposeCaretGeometry> {
    None
}

/// Bounded focused-field context reused by the compose suggestion workers for
/// ranking completions/continuations. It comes from the same privacy-gated
/// `read_focused_field` path as the focus-point ghost (no extra field read) and
/// is held in memory only for the active composition.
#[derive(Clone, Debug)]
pub(crate) struct ComposeFieldContext {
    pub app_id: String,
    pub field_kind: FieldKind,
    pub line: String,
    pub context: String,
    pub suffix: String,
    pub writable: bool,
    target_fg: isize,
    target_focus: isize,
}

pub(crate) fn compose_chips_enabled(app: &AppHandle) -> bool {
    assist_enabled(app)
}

/// AI compose chips require the existing Write-anywhere + AI opt-ins and are
/// withheld in incognito or while an explicit AI action owns the model.
pub(crate) fn compose_ai_enabled(app: &AppHandle) -> bool {
    let (enabled, ai_on, _) = settings_snapshot(app);
    if !enabled || !ai_on {
        return false;
    }
    if prefs(app).incognito || EXPLICIT_AI_ACTIVE.load(Ordering::SeqCst) > 0 {
        return false;
    }
    if assist_ai_source_is_local(app) {
        app.try_state::<std::sync::Arc<crate::local_model::LocalModelRuntime>>()
            .map(|runtime| runtime.has_active_pack())
            .unwrap_or(false)
    } else {
        let config = crate::load_ai_config(app);
        config.enabled && !config.active_model().trim().is_empty()
    }
}

/// Minimum gap between distinct AI compose requests, matching the automatic
/// ghost pacing so slow typing pauses cannot call the model on every key.
pub(crate) fn compose_ai_min_interval(app: &AppHandle) -> Duration {
    ai_min_interval(&prefs(app).delay)
}

/// Quiet-pause delay for the optional AI compose continuation. Mirrors the
/// automatic ghost gate: cloud uses the configured pause, while a local pack
/// waits longer when it is cold and would need loading.
pub(crate) fn compose_ai_delay(app: &AppHandle) -> Duration {
    let delay = prefs(app).delay;
    if assist_ai_source_is_local(app) {
        let loaded = app
            .try_state::<std::sync::Arc<crate::local_model::LocalModelRuntime>>()
            .map(|runtime| runtime.is_loaded())
            .unwrap_or(false);
        let base = local_ai_delay(&delay);
        if loaded {
            base
        } else {
            base.max(LOCAL_AI_COLD_IDLE)
        }
    } else {
        ai_delay(&delay)
    }
}

#[cfg(windows)]
pub(crate) fn compose_field_context(app: &AppHandle) -> Option<ComposeFieldContext> {
    let gate = crate::keyboard_input::gate_snapshot()?;
    let field = read_focused_field()?;
    if !field.writable || field.field_kind.is_sensitive() {
        return None;
    }
    if PrivacyPolicy::default().app_blocked(Some(&field.app_id)) || app_disabled(app, &field.app_id)
    {
        return None;
    }
    let current_app = foreground_app_id()?;
    if !current_app.eq_ignore_ascii_case(&field.app_id) {
        return None;
    }
    if crate::keyboard_input::gate_snapshot() != Some(gate) {
        return None;
    }
    Some(ComposeFieldContext {
        app_id: field.app_id,
        field_kind: field.field_kind,
        line: field.line,
        context: field.context,
        suffix: field.suffix,
        writable: field.writable,
        target_fg: gate.0,
        target_focus: gate.1,
    })
}

#[cfg(not(windows))]
pub(crate) fn compose_field_context(_app: &AppHandle) -> Option<ComposeFieldContext> {
    None
}

/// Re-check the same privacy/app/foreground gate for cached compose context
/// before local ranking or an AI continuation is applied.
pub(crate) fn compose_target_allowed(app: &AppHandle, context: &ComposeFieldContext) -> bool {
    if !context.writable || context.field_kind.is_sensitive() {
        return false;
    }
    if PrivacyPolicy::default().app_blocked(Some(&context.app_id))
        || app_disabled(app, &context.app_id)
    {
        return false;
    }
    #[cfg(windows)]
    {
        if crate::keyboard_input::gate_snapshot() != Some((context.target_fg, context.target_focus))
        {
            return false;
        }
        foreground_app_id().is_some_and(|current| current.eq_ignore_ascii_case(&context.app_id))
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        false
    }
}

/// Turn an `AiAction::Assist` answer into a compose chip replacement for the
/// in-memory preview. Only a pure continuation of the exact typed text is
/// accepted; any correction/rewrite of the base is rejected so the overlay
/// never silently rewrites text.
fn compose_ai_chip_from_answer(line_before: &str, preview: &str, raw: &str) -> Option<String> {
    let base = format!("{line_before}{preview}");
    let analysis = analyze_assist(&base, raw)?;
    if !analysis.edits.is_empty() || analysis.corrected_base != base {
        return None;
    }
    let merged = analysis.merged?;
    let suffix = merged.strip_prefix(&base)?;
    let chip = format!("{preview}{suffix}");
    if chip.trim().is_empty() || chip.trim_end() == preview.trim_end() {
        return None;
    }
    Some(chip)
}

/// Ask the already-opted-in AI path for one continuation after the quiet
/// pause, on the compose AI worker thread (never the keyboard hook). The same
/// privacy, app, incognito and cancellation gates run before and after the
/// request; the returned full chip text replaces only the in-memory preview.
pub(crate) fn compose_ai_suggestion(
    app: &AppHandle,
    preview: &str,
    context: Option<&ComposeFieldContext>,
    cancel: &AtomicBool,
) -> Option<String> {
    let preview = preview.trim();
    if preview.is_empty() || !compose_ai_enabled(app) || cancel.load(Ordering::SeqCst) {
        return None;
    }
    let (line_before, reference, field_kind, app_id) = match context {
        Some(current) => {
            if !compose_target_allowed(app, current) {
                return None;
            }
            let mut reference = current.context.clone();
            if !current.suffix.trim().is_empty() {
                if !reference.is_empty() {
                    reference.push_str("\n\n");
                }
                reference.push_str("Text after the caret (read-only; do not repeat):\n");
                reference.push_str(current.suffix.trim_start());
            }
            (
                current.line.clone(),
                reference,
                current.field_kind,
                Some(current.app_id.clone()),
            )
        }
        None => {
            if crate::keyboard_input::gate_snapshot().is_none() {
                return None;
            }
            (String::new(), String::new(), FieldKind::Normal, None)
        }
    };
    let effective_app_id = app_id.or_else(foreground_app_id);
    if let Some(id) = effective_app_id.as_deref() {
        if app_disabled(app, id) || PrivacyPolicy::default().app_blocked(Some(id)) {
            return None;
        }
    }
    let base = format!("{line_before}{preview}");
    let reference_tail = tail_chars(&reference, GHOST_CONTEXT_CHARS);
    let privacy_text = if reference_tail.trim().is_empty() {
        base.clone()
    } else {
        format!("{reference_tail}\n{base}")
    };
    if PrivacyPolicy::default()
        .check(field_kind, effective_app_id.as_deref(), &privacy_text, true)
        .is_some()
        || prose_has_sensitive_data(&privacy_text)
    {
        return None;
    }
    let assist = prefs(app);
    if assist.incognito || cancel.load(Ordering::SeqCst) {
        return None;
    }
    let local = assist.ai_source == "local";
    let style = effective_app_id
        .as_deref()
        .map(|id| app_style(app, id))
        .unwrap_or_else(|| "neutral".to_string());
    let raw = run_ai(
        app,
        &base,
        &reference_tail,
        local,
        &assist.length,
        &style,
        0,
        false,
        &mut |_| {},
        cancel,
    )?;
    if cancel.load(Ordering::SeqCst) {
        return None;
    }
    match context {
        Some(current) => {
            if !compose_target_allowed(app, current) {
                return None;
            }
        }
        None => {
            if crate::keyboard_input::gate_snapshot().is_none() {
                return None;
            }
        }
    }
    compose_ai_chip_from_answer(&line_before, preview, &raw)
}

fn text_pattern_caret_rect(
    element: &windows::Win32::UI::Accessibility::IUIAutomationElement,
) -> Option<RECT> {
    use windows::Win32::UI::Accessibility::{
        IUIAutomationTextPattern, TextPatternRangeEndpoint_End, TextPatternRangeEndpoint_Start,
        UIA_TextPatternId,
    };
    let pattern =
        unsafe { element.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) }
            .ok()?;
    let selection = unsafe { pattern.GetSelection() }.ok()?;
    if unsafe { selection.Length() }.ok()? < 1 {
        return None;
    }
    let caret = unsafe { selection.GetElement(0) }.ok()?;
    if unsafe {
        caret.CompareEndpoints(
            TextPatternRangeEndpoint_Start,
            &caret,
            TextPatternRangeEndpoint_End,
        )
    }
    .ok()?
        != 0
    {
        return None;
    }
    unsafe { caret_range_rect(&caret) }
}

#[cfg(windows)]
fn read_caret_surface(read_selection_text: bool) -> Option<CaretSurface> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Accessibility::{IUIAutomationTextPattern, UIA_TextPatternId};
    let _uia_guard = lock_uia_access();
    let automation = automation().or_else(|| {
        trace("caret surface: UIA unavailable");
        note_icon_reason("uia-unavailable");
        None
    })?;
    let foreground_root = || -> Option<windows::Win32::UI::Accessibility::IUIAutomationElement> {
        let hwnd = foreground_hwnd()?;
        unsafe { automation.ElementFromHandle(HWND(hwnd as *mut core::ffi::c_void)) }.ok()
    };
    let mut element = match unsafe { automation.GetFocusedElement() } {
        Ok(element) => element,
        Err(_) => {
            trace("caret surface: no focused element; using foreground root");
            note_icon_reason("no-focused-element");
            foreground_root()?
        }
    };
    let mut pid = unsafe { element.CurrentProcessId().ok() }? as u32;
    if pid == std::process::id() {
        if foreground_pid() == Some(std::process::id()) {
            trace("caret surface: own window");
            note_icon_reason("own-window");
            return None;
        }
        // A transient own-overlay focus report must not blank the icon while
        // the writer is still in another app; resolve the foreground root.
        element = foreground_root()?;
        pid = unsafe { element.CurrentProcessId().ok() }? as u32;
        if pid == std::process::id() {
            note_icon_reason("own-window");
            return None;
        }
    }
    let app_id = process_name(pid).unwrap_or_else(|| format!("pid:{pid}"));
    // UIA can report a stale Text/Pane child (or the console that launched the
    // app) while Notepad++ is the real foreground. Its Scintilla child is a
    // reliable fallback and keeps the caret icon visible without waiting for a
    // keystroke to refresh UIA focus.
    if let Some(hwnd) = foreground_hwnd() {
        if let Some(foreground) = foreground_app_id() {
            if foreground.eq_ignore_ascii_case("notepad++")
                || foreground.eq_ignore_ascii_case("scite")
            {
                if let Some(surface) = scintilla_caret_surface(hwnd, &foreground) {
                    return Some(surface);
                }
            }
        }
    }
    let name = unsafe { element.CurrentName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let automation_id = unsafe { element.CurrentAutomationId() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let class_name = unsafe { element.CurrentClassName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    if is_terminal_surface(&app_id, &class_name) {
        trace("caret surface: terminal read-only");
        note_icon_reason("read-only-surface");
        return None;
    }
    let mut field_kind = classify_field_text(&app_id, &name, &automation_id, &class_name);
    if field_kind.is_sensitive() {
        trace("caret surface: sensitive field");
        return None;
    }
    if unsafe { element.CurrentIsPassword().ok() }?.as_bool() {
        trace("caret surface: password field");
        return None;
    }
    let native_hwnd = unsafe { element.CurrentNativeWindowHandle().ok() };
    let target = native_hwnd
        .map(|hwnd| hwnd.0 as isize)
        .filter(|target| *target != 0)
        .unwrap_or(pid as isize);
    let title = window_title(target);
    let site = crate::site_rules::classify(&app_id, &title, &name, field_kind);
    if site.blocked {
        trace("caret surface: site rule blocked");
        return None;
    }

    // Scintilla exposes no text pattern; its focused element arrives as a
    // Group/Pane. Fall back to its own messages so the AI icon and menu work in
    // Notepad++/SciTE as well as in UIA editors. Keep this app-scoped: walking
    // Chrome's child tree every 120 ms would be wasteful.
    if app_id.eq_ignore_ascii_case("notepad++") || app_id.eq_ignore_ascii_case("scite") {
        if let Some(surface) = scintilla_caret_surface(target, &app_id) {
            return Some(surface);
        }
    }

    let mut surface_hwnd = native_hwnd;
    if !has_editable_pattern(&element) {
        if has_text_or_value_pattern(&element) {
            trace("caret surface: read-only surface");
            note_icon_reason("read-only-surface");
            return None;
        }
        match editable_descendant(&automation, &element)
            .or_else(|| editable_descendant_raw(&automation, &element))
            .or_else(|| {
                (pid == foreground_pid().unwrap_or(0))
                    .then(|| focused_webview_child(&automation))
                    .flatten()
            }) {
            Some(child) => {
                element = child;
                surface_hwnd = unsafe { element.CurrentNativeWindowHandle().ok() }
                    .filter(|hwnd| !hwnd.0.is_null())
                    .or(surface_hwnd);
                let child_name = unsafe { element.CurrentName() }
                    .map(|value| value.to_string())
                    .unwrap_or_default();
                let child_automation_id = unsafe { element.CurrentAutomationId() }
                    .map(|value| value.to_string())
                    .unwrap_or_default();
                let child_class = unsafe { element.CurrentClassName() }
                    .map(|value| value.to_string())
                    .unwrap_or_default();
                field_kind =
                    classify_field_text(&app_id, &child_name, &child_automation_id, &child_class);
                if field_kind.is_sensitive() {
                    trace("caret surface: sensitive editable descendant");
                    return None;
                }
                if unsafe { element.CurrentIsPassword().ok()?.as_bool() } {
                    trace("caret surface: password editable descendant");
                    return None;
                }
                let site = crate::site_rules::classify(&app_id, &title, &child_name, field_kind);
                if site.blocked {
                    trace("caret surface: site rule blocked");
                    return None;
                }
            }
            None => {
                if app_id.eq_ignore_ascii_case("winword") && class_name.eq_ignore_ascii_case("_WwG")
                {
                    if let Some(surface) = legacy_word_caret_surface(pid) {
                        return Some(surface);
                    }
                }
                let control = unsafe { element.CurrentControlType().ok() }
                    .map(|value| value.0)
                    .unwrap_or(0);
                trace(format!(
                    "caret surface: no editable pattern (control type {control})"
                ));
                return None;
            }
        }
    }
    // A real text selection is an actionable surface (Copy / Summarize /
    // Expand / Rephrase), not a missing caret. Capture the selected text and
    // its bounds before falling back to the caret-only path.
    let surface_writable = probe_writable_element(&element, surface_hwnd).writable;
    if !surface_writable {
        return None;
    }
    if let Ok(pattern) =
        unsafe { element.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) }
    {
        if let Some((selection, rect)) = selection_from_pattern(&pattern, read_selection_text) {
            let (_, dark) = text_metrics(rect);
            return Some(CaretSurface {
                caret: rect,
                app_id,
                field_kind,
                dark,
                selection,
                target,
                writable: surface_writable,
            });
        }
    }
    let caret = text_pattern_caret_rect(&element)
        .or_else(|| caret_rect(&element))
        .or_else(|| {
            trace("caret surface: no caret rectangle");
            None
        })?;
    let (_, dark) = text_metrics(caret);
    Some(CaretSurface {
        caret,
        app_id,
        field_kind,
        dark,
        selection: None,
        target,
        writable: surface_writable,
    })
}

/// Selection bounds (and, only when requested, selected text) from a
/// TextPattern. Returns `None` when the selection is collapsed (just a caret).
#[cfg(windows)]
fn selection_from_pattern(
    pattern: &windows::Win32::UI::Accessibility::IUIAutomationTextPattern,
    read_text: bool,
) -> Option<(Option<String>, RECT)> {
    use windows::Win32::UI::Accessibility::{
        TextPatternRangeEndpoint_End, TextPatternRangeEndpoint_Start,
    };
    let selection = unsafe { pattern.GetSelection().ok() }?;
    if unsafe { selection.Length().ok()? } < 1 {
        return None;
    }
    let range = unsafe { selection.GetElement(0).ok() }?;
    let order = unsafe {
        range.CompareEndpoints(
            TextPatternRangeEndpoint_Start,
            &range,
            TextPatternRangeEndpoint_End,
        )
    }
    .ok()?;
    if order == 0 {
        return None;
    }
    let rect = unsafe { range_rect(&range) }?;
    if !read_text {
        return Some((None, rect));
    }
    let text = unsafe { range.GetText(-1).ok()?.to_string() };
    if text.trim().is_empty() || text.chars().count() > 8000 {
        return None;
    }
    Some((Some(text), rect))
}

#[cfg(not(windows))]
fn read_caret_surface(_read_selection_text: bool) -> Option<CaretSurface> {
    None
}

/// Host type, read from the caret's text range. Values are sanitised before
/// they reach the overlay: a provider can return anything, including empty
/// strings and weights outside the CSS range.
#[derive(Debug, Clone, Default, PartialEq)]
struct FontStyle {
    family: String,
    weight: u32,
    italic: bool,
    underline: bool,
    /// Host line box height in CSS logical pixels. Zero means the provider did
    /// not expose a usable line rectangle; the overlay then falls back to a
    /// ratio of the measured font size.
    line_height_px: f64,
}

/// Keep a recognised face name, drop anything that is not a plain family.
fn sanitize_font_family(raw: &str) -> String {
    let family = raw.trim();
    if family.is_empty() || family.chars().count() > 64 {
        return String::new();
    }
    if family
        .chars()
        .any(|ch| ch.is_control() || "\"',;{}".contains(ch))
    {
        return String::new();
    }
    family.to_string()
}

/// UIA reports CSS-like weights; anything else falls back to regular.
fn sanitize_font_weight(raw: f64) -> u32 {
    if (100.0..=900.0).contains(&raw) {
        let rounded = (raw / 100.0).round() * 100.0;
        (rounded as u32).clamp(100, 900)
    } else {
        400
    }
}

/// UI Automation sizes are points; 1pt = 4/3 CSS logical pixels. Live Chrome
/// probing confirmed Chromium follows the spec (16 CSS px text reports 12pt).
fn font_px_from_points(points: f64) -> Option<f64> {
    if (6.0..=72.0).contains(&points) {
        Some((points * 4.0 / 3.0).clamp(8.0, 96.0))
    } else {
        None
    }
}

/// Convert a raw UIA FontSize value (points) into CSS logical pixels.
fn uia_font_size_px(_app_id: &str, _class_name: &str, raw: f64) -> Option<f64> {
    if !(6.0..=96.0).contains(&raw) {
        return None;
    }
    font_px_from_points(raw)
}

/// Effective logical scale (physical pixels per CSS pixel) for the monitor
/// containing `rect`. Used so host geometry in physical pixels and overlay CSS
/// pixels stay consistent on 125%/150% and mixed-DPI setups.
fn rect_scale(rect: Option<RECT>) -> f64 {
    let Some(rect) = rect else {
        return 1.0;
    };
    monitor_geometry(rect)
        .and_then(|(_, dpi)| dpi.scale(96).ok())
        .map(|scaled| scaled as f64 / 96.0)
        .filter(|scale| (0.5..=4.0).contains(scale))
        .unwrap_or(1.0)
}

fn line_height_css(rect: Option<RECT>, font_px: f64) -> f64 {
    let from_rect = rect
        .map(|rect| {
            let physical = (rect.bottom - rect.top).max(1) as f64;
            physical / rect_scale(Some(rect))
        })
        .filter(|height| (6.0..=160.0).contains(height));
    from_rect.unwrap_or_else(|| (font_px * 1.35).clamp(12.0, 160.0))
}

/// How the caret menu can safely replace a field (or a selection). Captured by
/// the reader that actually read the field and carried through the menu
/// snapshot to Apply so the strategy is never re-guessed from `exact` alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ApplyPath {
    /// UIA TextPattern document range select + verified insert.
    UiaText,
    /// UIA ValuePattern SetValue + read-back verification.
    ValuePattern,
    /// Scintilla editor (Notepad++/SciTE): own messages on this child HWND.
    Scintilla { hwnd: isize },
    /// Legacy Word 2007 COM reader path.
    LegacyWord,
    /// Readable for preview/copy only; no safe replacement path.
    Unknown,
}

impl ApplyPath {
    fn label(self) -> &'static str {
        match self {
            ApplyPath::UiaText => "uia-text",
            ApplyPath::ValuePattern => "value-pattern",
            ApplyPath::Scintilla { .. } => "scintilla",
            ApplyPath::LegacyWord => "legacy-word",
            ApplyPath::Unknown => "unknown",
        }
    }
}

fn surface_apply_path(is_scintilla: bool, target: isize) -> ApplyPath {
    if is_scintilla {
        ApplyPath::Scintilla { hwnd: target }
    } else {
        ApplyPath::Unknown
    }
}

fn surface_exact_flag(has_selection: bool, apply_path: ApplyPath) -> bool {
    has_selection || matches!(apply_path, ApplyPath::Scintilla { .. })
}

#[derive(Debug, Clone)]
struct FocusedField {
    /// Text from the start of the line to the caret, trailing spaces kept.
    line: String,
    /// Currently selected text in the focused field, if any.
    selection: Option<String>,
    /// Earlier text in the same field (previous lines / paragraphs), bounded
    /// by `MAX_CONTEXT_CHARS`. Used only to rank suggestions and spelling.
    context: String,
    /// Visible text of the focused text control when the writer opted in. Read
    /// only through UIA text ranges; never stored, never sent in incognito.
    window_context: String,
    /// Text after the caret to the end of the line. Empty when the caret is at
    /// the end, or when the surface exposes only a value.
    suffix: String,
    /// Complete text of the focused field, read only when opening/validating
    /// the action popup. Background ghost polling leaves this `None`.
    whole_text: Option<String>,
    /// True when the field text was readable but exceeds the bounded popup
    /// action limit; whole-field actions are refused instead of truncated.
    whole_text_too_long: bool,
    caret: Option<RECT>,
    target: isize,
    /// Lowercase process image stem, e.g. "notepad", "winword", "chrome".
    app_id: String,
    /// Top-level window title, used only for per-site rules. Never logged.
    window_title: String,
    /// Semantic role inferred from the surface, not merely "password or not".
    field_kind: FieldKind,
    /// Approximate text size of the focused field, taken from the caret box.
    font_px: f64,
    /// Face, weight and style of the text at the caret, when UIA exposes them.
    font_style: FontStyle,
    /// True when the surface behind the caret is dark, so the ghost is light.
    dark: bool,
    /// True when the surface is an editable field. A selection captured from a
    /// read-only view can be checked/copied, but Apply is refused.
    writable: bool,
    /// Text pattern gives an exact caret index; Value pattern does not.
    exact: bool,
    /// Safe replacement strategy for the caret menu, decided by the reader
    /// that read this field. `Unknown` means Copy-only (no whole-field Apply).
    apply_path: ApplyPath,
}

#[cfg(windows)]
type RECT = windows::Win32::Foundation::RECT;

#[cfg(not(windows))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

thread_local! {
    #[cfg(windows)]
    static AUTOMATION: std::cell::RefCell<Option<windows::Win32::UI::Accessibility::IUIAutomation>> =
        const { std::cell::RefCell::new(None) };
}

/// Serialize cross-process UIA calls from the ghost reader, caret icon and
/// explicit shortcuts. Driving two COM trees at once makes Chromium/Office
/// providers contend on their UI thread and is a major source of typing jank.
#[cfg(windows)]
static UIA_ACCESS: Mutex<()> = Mutex::new(());

#[cfg(windows)]
fn lock_uia_access() -> std::sync::MutexGuard<'static, ()> {
    UIA_ACCESS.lock().unwrap_or_else(|error| error.into_inner())
}

#[cfg(windows)]
fn automation() -> Option<windows::Win32::UI::Accessibility::IUIAutomation> {
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
    };
    use windows::Win32::UI::Accessibility::CUIAutomation;

    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    AUTOMATION.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            *slot = unsafe {
                CoCreateInstance(
                    &CUIAutomation,
                    None::<&windows::core::IUnknown>,
                    CLSCTX_INPROC_SERVER,
                )
                .ok()
            };
        }
        slot.clone()
    })
}

/// Lowercase image stem for a process id. Privacy patterns and per-app
/// preferences both match against this, so an inaccessible process gets the
/// synthetic id `pid:<n>` and is still treated as an unknown surface.
#[cfg(windows)]
#[cfg(windows)]
fn window_title(hwnd: isize) -> String {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowTextLengthW, GetWindowTextW};
    if hwnd == 0 {
        return String::new();
    }
    let hwnd = HWND(hwnd as *mut core::ffi::c_void);
    let length = unsafe { GetWindowTextLengthW(hwnd) };
    if length <= 0 {
        return String::new();
    }
    let mut buffer = vec![0u16; length as usize + 1];
    let copied = unsafe { GetWindowTextW(hwnd, &mut buffer) };
    String::from_utf16_lossy(&buffer[..copied.max(0) as usize])
}

#[cfg(not(windows))]
fn window_title(_hwnd: isize) -> String {
    String::new()
}

fn process_name(pid: u32) -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut buffer = [0u16; 1024];
        let mut size = buffer.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut size);
        let _ = CloseHandle(handle);
        if ok == 0 || size == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buffer[..size as usize]);
        std::path::Path::new(&path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .map(|stem| stem.to_ascii_lowercase())
    }
}

#[cfg(not(windows))]
fn process_name(_pid: u32) -> Option<String> {
    None
}

/// Classify the focused surface from metadata that Windows already exposes.
/// Policy-mandated private/financial roles (password/PIN/passcode/passphrase,
/// OTP/verification, card/CVV/CVC/security code, bank/account/payment/tax and
/// secret-key labels) stay blocked. Every other writable text field — search,
/// email, URL, code, chat, AI prompts — uses the universal writable path, with
/// browser address bars classified as ordinary text. Password fields are also
/// rejected independently from UIA's IsPassword flag.
fn classify_field_text(
    app_id: &str,
    name: &str,
    automation_id: &str,
    class_name: &str,
) -> FieldKind {
    let app = app_id.trim().to_ascii_lowercase();
    let labels = format!(" {name} {automation_id} {class_name} ")
        .to_ascii_lowercase()
        .replace('_', " ")
        .replace('-', " ");
    let has = |needle: &str| labels.contains(needle);

    if has(" password")
        || has(" passwd")
        || has(" pass word")
        || has(" passcode")
        || has(" passphrase")
        || has(" pincode")
        || has(" pin ")
    {
        return FieldKind::Password;
    }
    if has(" card number")
        || has(" credit card")
        || has(" debit card")
        || has(" cardholder")
        || has(" cvv")
        || has(" cvc")
        || has(" csc")
        || has(" security code")
        || has(" expiry")
        || has(" expiration")
        || has(" bank")
        || has(" banking")
        || has(" finance")
        || has(" financial")
        || has(" payment")
        || has(" billing")
        || has(" account")
        || has(" routing number")
        || has(" sort code")
        || has(" iban")
        || has(" swift")
        || has(" ifsc")
        || has(" upi")
        || has(" otp")
        || has(" one time")
        || has(" verification code")
        || has(" verify code")
        || has(" 2fa")
        || has(" mfa")
        || has(" two factor")
        || has(" authenticator")
        || has(" recovery code")
        || has(" recovery phrase")
        || has(" seed phrase")
        || has(" social security")
        || has(" ssn")
        || has(" tax id")
        || has(" api key")
        || has(" access token")
        || has(" secret key")
        || has(" private key")
    {
        return FieldKind::Number;
    }
    // The browser's own address bar is an editable omnibox; ordinary web
    // fields (search, email, URL, code, chat, AI prompt, etc.) use the
    // universal writable path below.
    if crate::site_rules::is_browser_omnibox(&app, &labels) {
        return FieldKind::Normal;
    }
    if has(" chat") || has(" message") || has(" composer") || has(" prompt") {
        return FieldKind::Chat;
    }
    FieldKind::Normal
}

#[cfg(windows)]
fn visible_text(
    pattern: &windows::Win32::UI::Accessibility::IUIAutomationTextPattern,
    max_chars: usize,
) -> String {
    let Ok(ranges) = (unsafe { pattern.GetVisibleRanges() }) else {
        return String::new();
    };
    let Ok(count) = (unsafe { ranges.Length() }) else {
        return String::new();
    };
    let mut out = String::new();
    for index in 0..count {
        let Ok(range) = (unsafe { ranges.GetElement(index) }) else {
            continue;
        };
        let Ok(text) = (unsafe { range.GetText(max_chars as i32) }) else {
            continue;
        };
        let text = text.to_string();
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(text);
        if out.chars().count() >= max_chars {
            break;
        }
    }
    out.chars().take(max_chars).collect()
}

#[cfg(windows)]
#[allow(dead_code)] // kept for future selection-only actions; the caret menu no longer requires a selection
fn current_selection() -> Option<String> {
    use windows::Win32::UI::Accessibility::{IUIAutomationTextPattern, UIA_TextPatternId};
    let automation = automation()?;
    let element = unsafe { automation.GetFocusedElement().ok() }?;
    let pattern = unsafe {
        element
            .GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
            .ok()?
    };
    let selection = unsafe { pattern.GetSelection().ok() }?;
    let count = unsafe { selection.Length().ok()? };
    if count < 1 {
        return None;
    }
    let range = unsafe { selection.GetElement(0).ok() }?;
    // Only treat it as a real selection when the endpoints differ.
    let start = unsafe {
        range
            .CompareEndpoints(
                windows::Win32::UI::Accessibility::TextPatternRangeEndpoint_Start,
                &range,
                windows::Win32::UI::Accessibility::TextPatternRangeEndpoint_End,
            )
            .ok()?
    };
    if start == 0 {
        // caret, not a selection
        let end_check = unsafe {
            range
                .CompareEndpoints(
                    windows::Win32::UI::Accessibility::TextPatternRangeEndpoint_End,
                    &range,
                    windows::Win32::UI::Accessibility::TextPatternRangeEndpoint_Start,
                )
                .ok()?
        };
        if end_check == 0 {
            return None;
        }
    }
    unsafe { range.GetText(-1).ok().map(|v| v.to_string()) }
}

#[cfg(not(windows))]
fn read_whole_text_for_surface(_surface: &CaretSurface) -> (Option<String>, bool) {
    (None, false)
}

#[cfg(windows)]
fn focused_selection_text() -> Option<String> {
    use windows::Win32::UI::Accessibility::{IUIAutomationTextPattern, UIA_TextPatternId};
    let automation = automation()?;
    let element = unsafe { automation.GetFocusedElement().ok() }?;
    let pid = unsafe { element.CurrentProcessId().ok() }? as u32;
    if pid == std::process::id() {
        return None;
    }
    let pattern = unsafe {
        element
            .GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
            .ok()?
    };
    selection_from_pattern(&pattern, true).and_then(|(text, _)| text)
}

#[cfg(windows)]
fn read_focused_field() -> Option<FocusedField> {
    let field = read_focused_field_inner(false, true, true)?;
    if !field.writable {
        note_read_issue("read-only-field");
        return None;
    }
    Some(field)
}

/// Background polling variant: only the legacy Word 2007 COM reader may serve
/// a short-lived cached snapshot between polls. Explicit actions and accept
/// validation still call `read_focused_field` for a fresh read.
#[cfg(windows)]
fn read_focused_field_poll() -> Option<FocusedField> {
    let field = read_focused_field_inner(false, true, false)?;
    if !field.writable {
        note_read_issue("read-only-field");
        return None;
    }
    Some(field)
}

/// Notepad++/SciTE may expose a Pane or top-level window without the Scintilla
/// child as the UIA focused element. Resolve the editor child and read it with
/// its own messages so the menu and meaning readers use the same Scintilla path
/// and carry `ApplyPath::Scintilla`.
#[cfg(windows)]
fn foreground_scintilla_field(with_whole: bool, require_writable: bool) -> Option<FocusedField> {
    let hwnd = foreground_hwnd()?;
    let app_id = foreground_app_id()?;
    if !(app_id.eq_ignore_ascii_case("notepad++") || app_id.eq_ignore_ascii_case("scite")) {
        return None;
    }
    let parent = windows::Win32::Foundation::HWND(hwnd as *mut core::ffi::c_void);
    let child = find_scintilla_child_deep(parent)?;
    let field = read_scintilla_field(child, child.0 as isize, &app_id, with_whole)?;
    if field.field_kind.is_sensitive() || PrivacyPolicy::default().app_blocked(Some(&field.app_id))
    {
        return None;
    }
    if require_writable && !field.writable {
        note_read_issue("read-only-field");
        return None;
    }
    let title = window_title(child.0 as isize);
    if crate::site_rules::classify(&field.app_id, &title, "", field.field_kind).blocked {
        return None;
    }
    Some(field)
}

#[cfg(not(windows))]
fn foreground_scintilla_field(_with_whole: bool, _require_writable: bool) -> Option<FocusedField> {
    None
}

/// Explicit meaning caret-word fallback. Readable read-only surfaces are
/// allowed here; automatic ghost/icon/menu readers remain writable-only.
#[cfg(windows)]
fn read_focused_field_for_meaning() -> Option<FocusedField> {
    if let Some(field) = read_focused_field_inner(false, false, true) {
        return Some(field);
    }
    // Notepad++/SciTE may expose a Pane wrapper without the Scintilla child as
    // the focused element. Resolve the editor child for the explicit shortcut.
    foreground_scintilla_field(false, false)
}

#[cfg(not(windows))]
fn read_focused_field_for_meaning() -> Option<FocusedField> {
    None
}

/// Menu-only read that also captures the complete focused field text up to
/// `MENU_FIELD_MAX_CHARS`. The background ghost loop never calls this.
#[cfg(windows)]
fn read_focused_field_whole() -> Option<FocusedField> {
    if let Some(mut field) = read_focused_field_inner(true, true, true) {
        if field.writable {
            if let Some(selection) = focused_selection_text() {
                field.selection = Some(selection);
            }
            return Some(field);
        }
        note_read_issue("read-only-field");
    }
    // UIA can report a Pane/top-level window while Notepad++/SciTE is the real
    // foreground. Resolve the Scintilla child so the menu snapshot carries the
    // Scintilla apply path (exact=true) instead of the stale surface fallback.
    if let Some(mut field) = foreground_scintilla_field(true, true) {
        if let Some(selection) = focused_selection_text() {
            field.selection = Some(selection);
        }
        return Some(field);
    }
    None
}

#[cfg(windows)]
fn read_whole_text_from_pattern(
    pattern: &windows::Win32::UI::Accessibility::IUIAutomationTextPattern,
) -> (Option<String>, bool) {
    let Ok(range) = (unsafe { pattern.DocumentRange() }) else {
        return (None, false);
    };
    let Ok(text) = (unsafe { range.GetText(MENU_FIELD_MAX_CHARS as i32 + 1) }) else {
        return (None, false);
    };
    let text = text.to_string();
    if text.chars().count() > MENU_FIELD_MAX_CHARS {
        (None, true)
    } else {
        (Some(text), false)
    }
}

#[cfg(windows)]
fn read_whole_text_from_value(
    element: &windows::Win32::UI::Accessibility::IUIAutomationElement,
) -> (Option<String>, bool) {
    use windows::Win32::UI::Accessibility::{IUIAutomationValuePattern, UIA_ValuePatternId};
    let Ok(pattern) =
        (unsafe { element.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId) })
    else {
        return (None, false);
    };
    let Ok(value) = (unsafe { pattern.CurrentValue() }) else {
        return (None, false);
    };
    bound_menu_text(&value.to_string())
}

#[cfg(windows)]
fn read_focused_field_inner(
    with_whole: bool,
    require_writable: bool,
    fresh_legacy_word: bool,
) -> Option<FocusedField> {
    use windows::Win32::UI::Accessibility::{
        IUIAutomationTextPattern, IUIAutomationValuePattern, UIA_TextPatternId, UIA_ValuePatternId,
    };
    let _uia_guard = lock_uia_access();

    let automation = automation().or_else(|| {
        trace("uia unavailable");
        note_read_issue("uia-unavailable");
        None
    })?;
    // Fast own-process check before the expensive UIA element fetch. This
    // loop is only a fallback for the editor's own input path.
    if foreground_pid() == Some(std::process::id()) {
        trace("own window");
        note_read_issue("own-window");
        return None;
    }
    let mut element = unsafe { automation.GetFocusedElement().ok() }.or_else(|| {
        trace("no focused element");
        note_read_issue("no-focused-element");
        None
    })?;
    let pid = match unsafe { element.CurrentProcessId() } {
        Ok(pid) => pid as u32,
        Err(error) => {
            trace(format!("no process id: {error}"));
            note_read_issue("no-process-id");
            return None;
        }
    };
    if pid == std::process::id() {
        trace("own window");
        note_read_issue("own-window");
        return None;
    }
    let app_id = process_name(pid).unwrap_or_else(|| format!("pid:{pid}"));
    let name = unsafe { element.CurrentName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let automation_id = unsafe { element.CurrentAutomationId() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    let class_name = unsafe { element.CurrentClassName() }
        .map(|value| value.to_string())
        .unwrap_or_default();
    if is_terminal_surface(&app_id, &class_name) {
        trace("terminal surface: read-only");
        note_read_issue("read-only-field");
        return None;
    }
    let mut field_kind = classify_field_text(&app_id, &name, &automation_id, &class_name);
    if field_kind.is_sensitive() {
        trace("sensitive field");
        note_read_issue("sensitive-field");
        return None;
    }
    match unsafe { element.CurrentIsPassword() } {
        Ok(password) if password.as_bool() => {
            trace("password field");
            note_read_issue("password-field");
            return None;
        }
        Ok(_) => {}
        Err(error) => {
            trace(format!("password check failed: {error}"));
            note_read_issue("password-check-failed");
            return None;
        }
    }
    let native_hwnd = unsafe { element.CurrentNativeWindowHandle().ok() };
    let target = native_hwnd.map(|hwnd| hwnd.0 as isize).unwrap_or(0);
    // Browser and Electron editables live in a renderer without their own
    // window handle. The process id still identifies the surface well enough
    // to notice when focus moved to another application or field.
    let target = if target == 0 { pid as isize } else { target };
    let title = window_title(target);
    let site = crate::site_rules::classify(&app_id, &title, &name, field_kind);
    if site.blocked {
        trace(format!("site rule blocked: {}", site.label));
        note_read_issue("site-blocked");
        return None;
    }
    // Scintilla (Notepad++, SciTE) exposes no TextPattern and surfaces as a
    // Pane, not an Edit; read it through its own window messages before the
    // control-type filter would discard it.
    if let Some(field) =
        native_hwnd.and_then(|hwnd| read_scintilla_field(hwnd, target, &app_id, with_whole))
    {
        if !field.writable && require_writable {
            note_read_issue("read-only-field");
            return None;
        }
        clear_read_issue();
        return Some(field);
    }
    // Any control type is eligible when it exposes an editable text/value
    // pattern. Pane/Group wrappers are searched for the real editable child.
    let mut access_hwnd = native_hwnd;
    let mut used_webview = false;
    if !has_editable_pattern(&element) {
        if has_text_or_value_pattern(&element) {
            if require_writable {
                note_read_issue("read-only-field");
                return None;
            }
        } else {
            if !require_writable {
                return None;
            }
            let foreground_host = pid == foreground_pid().unwrap_or(0);
            let mut descendant = None;
            if foreground_host {
                descendant = focused_webview_child(&automation);
                used_webview = descendant.is_some();
            }
            if descendant.is_none() {
                descendant = editable_descendant(&automation, &element)
                    .or_else(|| editable_descendant_raw(&automation, &element));
            }
            let child = descendant;
            match child {
                Some(child) => {
                    element = child;
                    access_hwnd = unsafe { element.CurrentNativeWindowHandle().ok() }
                        .filter(|hwnd| !hwnd.0.is_null())
                        .or(access_hwnd);
                    // The editable child carries the real label and role. Recheck
                    // password/search/site rules on it before reading any text.
                    let child_name = unsafe { element.CurrentName() }
                        .map(|value| value.to_string())
                        .unwrap_or_default();
                    let child_automation_id = unsafe { element.CurrentAutomationId() }
                        .map(|value| value.to_string())
                        .unwrap_or_default();
                    let child_class = unsafe { element.CurrentClassName() }
                        .map(|value| value.to_string())
                        .unwrap_or_default();
                    field_kind = classify_field_text(
                        &app_id,
                        &child_name,
                        &child_automation_id,
                        &child_class,
                    );
                    if field_kind.is_sensitive() {
                        trace("sensitive editable descendant");
                        note_read_issue("sensitive-descendant");
                        return None;
                    }
                    if unsafe { element.CurrentIsPassword().ok()?.as_bool() } {
                        trace("password editable descendant");
                        note_read_issue("password-descendant");
                        return None;
                    }
                    let site =
                        crate::site_rules::classify(&app_id, &title, &child_name, field_kind);
                    if site.blocked {
                        trace(format!("site rule blocked: {}", site.label));
                        note_read_issue("site-blocked");
                        return None;
                    }
                }
                None => {
                    if app_id.eq_ignore_ascii_case("winword")
                        && class_name.eq_ignore_ascii_case("_WwG")
                    {
                        match crate::legacy_word::read_focused(pid, with_whole, fresh_legacy_word) {
                            Ok(field) => {
                                let legacy_kind = classify_field_text("winword", "", "", "_WwG");
                                if legacy_kind.is_sensitive() {
                                    trace("sensitive legacy word field");
                                    note_read_issue("sensitive-field");
                                    return None;
                                }
                                let site = crate::site_rules::classify(
                                    &app_id,
                                    &field.title,
                                    "",
                                    legacy_kind,
                                );
                                if site.blocked {
                                    trace(format!("site rule blocked: {}", site.label));
                                    note_read_issue("site-blocked");
                                    return None;
                                }
                                let caret = field.caret;
                                let (font_px, dark) = text_metrics(caret);
                                let mut font_style = FontStyle::default();
                                font_style.line_height_px = line_height_css(Some(caret), font_px);
                                clear_read_issue();
                                return Some(FocusedField {
                                    line: field.line,
                                    selection: None,
                                    context: field.context,
                                    window_context: String::new(),
                                    suffix: field.suffix,
                                    whole_text: field.whole_text,
                                    whole_text_too_long: field.whole_text_too_long,
                                    caret: Some(caret),
                                    target: field.target,
                                    app_id,
                                    window_title: field.title,
                                    field_kind: legacy_kind,
                                    font_px,
                                    font_style,
                                    dark,
                                    writable: field.writable,
                                    exact: field.exact,
                                    apply_path: ApplyPath::LegacyWord,
                                });
                            }
                            Err(issue) => {
                                note_read_issue(issue.label());
                            }
                        }
                    } else {
                        note_read_issue("no-editable-pattern");
                    }
                    let control = unsafe { element.CurrentControlType().ok() }
                        .map(|value| value.0)
                        .unwrap_or(0);
                    trace(format!("no editable pattern (control type {control})"));
                    return None;
                }
            }
        }
    }

    let access = probe_writable_element(&element, access_hwnd);
    if require_writable && !access.writable {
        note_read_issue(access.reason);
        return None;
    }

    let (
        line,
        suffix,
        context,
        exact,
        text_caret,
        mut font_style,
        font_px_hint,
        window_context,
        whole_text,
        whole_text_too_long,
    ) = if let Ok(pattern) =
        unsafe { element.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) }
    {
        match line_from_text_pattern(&pattern, &app_id, &class_name, !used_webview) {
            Some((line, suffix, context, rect, style, px)) => {
                // WinUI's embedded WebView2 TextPattern exposes the whole page
                // as the context window while the focused Edit represents only
                // the composer. Keep the composer line/whole value; never pull
                // surrounding conversation text into context or AI reference.
                let context = if used_webview { String::new() } else { context };
                let window_context = if !used_webview
                    && WINDOW_CONTEXT_ENABLED.load(Ordering::SeqCst)
                    && !field_kind.is_sensitive()
                {
                    window_context_text(&pattern)
                } else {
                    String::new()
                };
                let (whole_text, whole_text_too_long) = if with_whole {
                    if used_webview {
                        read_whole_text_from_value(&element)
                    } else {
                        read_whole_text_from_pattern(&pattern)
                    }
                } else {
                    (None, false)
                };
                (
                    line,
                    suffix,
                    context,
                    true,
                    rect,
                    style,
                    px,
                    window_context,
                    whole_text,
                    whole_text_too_long,
                )
            }
            None => {
                trace("text pattern gave no line");
                note_read_issue("text-pattern-unreadable");
                return None;
            }
        }
    } else if let Ok(pattern) =
        unsafe { element.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId) }
    {
        if unsafe { pattern.CurrentIsReadOnly().ok()?.as_bool() } {
            note_read_issue("value-read-only");
            return None;
        }
        let value = unsafe { pattern.CurrentValue().ok()?.to_string() };
        let (whole_text, whole_text_too_long) = if with_whole {
            bound_menu_text(&value)
        } else {
            (None, false)
        };
        match last_line(&value) {
            // A value pattern exposes no caret, so only append-only offers are
            // safe, but it can still yield useful earlier context.
            Some(line) => {
                let context = preceding_value_context(&value, &line);
                (
                    line,
                    String::new(),
                    context,
                    false,
                    None,
                    FontStyle::default(),
                    None,
                    String::new(),
                    whole_text,
                    whole_text_too_long,
                )
            }
            None => {
                trace("value pattern gave no line");
                note_read_issue("value-empty");
                return None;
            }
        }
    } else if let Some(field) =
        native_hwnd.and_then(|hwnd| read_scintilla_field(hwnd, target, &app_id, with_whole))
    {
        if !field.writable && require_writable {
            note_read_issue("read-only-field");
            return None;
        }
        clear_read_issue();
        return Some(field);
    } else {
        trace("no text or value pattern");
        note_read_issue("no-text-or-value-pattern");
        return None;
    };
    if line.trim().is_empty() {
        trace("empty line");
        note_read_issue("empty-line");
        return None;
    }
    let caret = text_caret.or_else(|| caret_rect(&element));
    let (caret_px, dark) = caret.map(text_metrics).unwrap_or((15.0, false));
    let font_px = font_px_hint.unwrap_or(caret_px);
    if font_style.line_height_px <= 0.0 {
        font_style.line_height_px = line_height_css(caret, font_px);
    }
    clear_read_issue();
    Some(FocusedField {
        line,
        selection: None,
        context,
        window_context,
        suffix,
        whole_text,
        whole_text_too_long,
        caret,
        target,
        app_id,
        window_title: title,
        field_kind,
        font_px,
        font_style,
        dark,
        writable: access.writable,
        exact,
        apply_path: if used_webview {
            // WinUI WebView2 hosts expose the real composer as a focused child
            // Edit in the app's msedgewebview2.exe process; its TextPattern can
            // span the whole page, so whole-field writes go through the child
            // ValuePattern instead of the host range.
            ApplyPath::ValuePattern
        } else if exact {
            ApplyPath::UiaText
        } else {
            ApplyPath::ValuePattern
        },
    })
}

#[cfg(not(windows))]
fn read_focused_field() -> Option<FocusedField> {
    None
}

/// Read the caret's type attributes so the ghost can copy the writer's face.
/// Providers may report mixed or unsupported values; anything that is not a
/// plain string, number or bool is treated as unavailable.
#[cfg(windows)]
fn caret_font_style(
    range: &windows::Win32::UI::Accessibility::IUIAutomationTextRange,
    app_id: &str,
    class_name: &str,
) -> (FontStyle, Option<f64>) {
    use windows::Win32::UI::Accessibility::{
        UIA_FontNameAttributeId, UIA_FontSizeAttributeId, UIA_FontWeightAttributeId,
        UIA_IsItalicAttributeId, UIA_TEXTATTRIBUTE_ID,
    };
    // The crate does not declare this one; 40017 is the documented text
    // attribute id for underline.
    const UIA_IS_UNDERLINE: UIA_TEXTATTRIBUTE_ID = UIA_TEXTATTRIBUTE_ID(40017);
    let mut style = FontStyle::default();
    if let Ok(value) = unsafe { range.GetAttributeValue(UIA_FontNameAttributeId) } {
        style.family = unsafe { variant_text(&value) };
    }
    if let Ok(value) = unsafe { range.GetAttributeValue(UIA_FontWeightAttributeId) } {
        if let Some(weight) = unsafe { variant_number(&value) } {
            style.weight = sanitize_font_weight(weight);
        }
    }
    if let Ok(value) = unsafe { range.GetAttributeValue(UIA_IsItalicAttributeId) } {
        style.italic = unsafe { variant_bool(&value) }.unwrap_or(false);
    }
    if let Ok(value) = unsafe { range.GetAttributeValue(UIA_IS_UNDERLINE) } {
        style.underline = unsafe { variant_bool(&value) }.unwrap_or(false);
    }
    let raw_size = unsafe { range.GetAttributeValue(UIA_FontSizeAttributeId) }
        .ok()
        .and_then(|value| unsafe { variant_number(&value) });
    let px = raw_size.and_then(|raw| uia_font_size_px(app_id, class_name, raw));
    let _ = (app_id, class_name);
    (style, px)
}

#[cfg(windows)]
unsafe fn variant_text(value: &windows::Win32::System::Variant::VARIANT) -> String {
    use windows::Win32::System::Variant::VT_BSTR;
    let body = &*value.Anonymous.Anonymous;
    if body.vt == VT_BSTR {
        return sanitize_font_family(&body.Anonymous.bstrVal.to_string());
    }
    String::new()
}

#[cfg(windows)]
unsafe fn variant_number(value: &windows::Win32::System::Variant::VARIANT) -> Option<f64> {
    use windows::Win32::System::Variant::{VT_I2, VT_I4, VT_R4, VT_R8, VT_UI2, VT_UI4};
    let body = &*value.Anonymous.Anonymous;
    if body.vt == VT_R8 {
        return Some(body.Anonymous.dblVal);
    }
    if body.vt == VT_R4 {
        return Some(body.Anonymous.fltVal as f64);
    }
    if body.vt == VT_I4 {
        return Some(body.Anonymous.lVal as f64);
    }
    if body.vt == VT_I2 {
        return Some(body.Anonymous.iVal as f64);
    }
    if body.vt == VT_UI4 {
        return Some(body.Anonymous.ulVal as f64);
    }
    if body.vt == VT_UI2 {
        return Some(body.Anonymous.uiVal as f64);
    }
    None
}

#[cfg(windows)]
unsafe fn variant_bool(value: &windows::Win32::System::Variant::VARIANT) -> Option<bool> {
    use windows::Win32::System::Variant::VT_BOOL;
    let body = &*value.Anonymous.Anonymous;
    if body.vt == VT_BOOL {
        return Some(body.Anonymous.boolVal.as_bool());
    }
    None
}

#[cfg(windows)]
fn line_from_text_pattern(
    pattern: &windows::Win32::UI::Accessibility::IUIAutomationTextPattern,
    app_id: &str,
    class_name: &str,
    read_context: bool,
) -> Option<(String, String, String, Option<RECT>, FontStyle, Option<f64>)> {
    use windows::Win32::UI::Accessibility::{
        TextPatternRangeEndpoint_End, TextPatternRangeEndpoint_Start, TextUnit_Character,
        TextUnit_Line, TextUnit_Word,
    };
    unsafe {
        let selection = match pattern.GetSelection() {
            Ok(selection) => selection,
            Err(error) => {
                trace(format!("no selection: {error}"));
                return None;
            }
        };
        let count = match selection.Length() {
            Ok(count) => count,
            Err(error) => {
                trace(format!("selection length failed: {error}"));
                return None;
            }
        };
        if count < 1 {
            trace("no caret range");
            return None;
        }
        let caret = selection.GetElement(0).ok()?;
        if caret
            .CompareEndpoints(
                TextPatternRangeEndpoint_Start,
                &caret,
                TextPatternRangeEndpoint_End,
            )
            .ok()?
            != 0
        {
            trace("real selection");
            return None; // a real selection, not a caret
        }
        let caret_rect = caret_range_rect(&caret);
        let (mut font_style, font_px) = caret_font_style(&caret, app_id, class_name);
        let fallback_font = caret_rect
            .map(|rect| text_metrics(rect).0)
            .or(font_px)
            .unwrap_or(15.0);
        font_style.line_height_px = line_height_css(caret_rect, fallback_font);
        let line = caret.Clone().ok()?;
        line.ExpandToEnclosingUnit(TextUnit_Line).ok()?;
        // In Notepad, Word and RichEdit the caret at the end of a line sits
        // just before the line break, so comparing it with the line's end
        // would reject every line. Read the text between the caret and the
        // line end instead: only whitespace means the caret is at the end.
        let tail = caret.Clone().ok()?;
        tail.MoveEndpointByRange(
            TextPatternRangeEndpoint_End,
            &line,
            TextPatternRangeEndpoint_End,
        )
        .ok()?;
        let after = tail.GetText(MAX_LINE_CHARS as i32).ok()?.to_string();
        let text = line.GetText(MAX_LINE_CHARS as i32).ok()?.to_string();
        let before = text.strip_suffix(&after).unwrap_or(&text);
        let before = before.trim_end_matches(['\r', '\n']).to_string();
        let suffix = after.trim_end_matches(['\r', '\n']).to_string();
        if before.trim().is_empty() {
            None
        } else {
            if !suffix.trim().is_empty() {
                trace(format!(
                    "caret mid-line: {} chars before, {} after",
                    before.chars().count(),
                    suffix.chars().count()
                ));
            }
            // Earlier text in the same field. Move back by characters first so
            // the engine always receives at least the useful focus window, even
            // when the current line is short. Fall back to whole words for
            // providers that do not implement character ranges. Embedded
            // WebView2 pages skip this read entirely: their TextPattern window
            // can span unrelated page content outside the composer.
            let mut context = String::new();
            if read_context {
                if let Ok(window) = caret.Clone() {
                    let moved = window
                        .MoveEndpointByUnit(
                            TextPatternRangeEndpoint_Start,
                            TextUnit_Character,
                            -FOCUS_CONTEXT_CHARS,
                        )
                        .is_ok()
                        || window
                            .MoveEndpointByUnit(TextPatternRangeEndpoint_Start, TextUnit_Word, -640)
                            .is_ok();
                    if moved {
                        if let Ok(text) = window.GetText(MAX_CONTEXT_CHARS as i32) {
                            let text = text.to_string();
                            context = match text.strip_suffix(&before) {
                                Some(prefix) => prefix.to_string(),
                                // The window did not line up with the line prefix;
                                // an empty context is safer than duplicated words.
                                None => String::new(),
                            };
                        }
                    }
                }
                context = context.trim_end_matches(['\r', '\n']).to_string();
                if !context.trim().is_empty() {
                    trace(format!(
                        "earlier-field context: {} words, {} chars",
                        context.split_whitespace().count(),
                        context.chars().count()
                    ));
                }
            }
            Some((before, suffix, context, caret_rect, font_style, font_px))
        }
    }
}

/// Union of every rectangle a text range covers (physical screen pixels).
#[cfg(windows)]
unsafe fn range_union_rect(
    range: &windows::Win32::UI::Accessibility::IUIAutomationTextRange,
) -> Option<RECT> {
    let array = range.GetBoundingRectangles().ok()?;
    if array.is_null() {
        return None;
    }
    let values = f64_array(array);
    let mut union: Option<RECT> = None;
    for chunk in values.chunks_exact(4) {
        let (x, y, width, height) = (chunk[0], chunk[1], chunk[2], chunk[3]);
        if !x.is_finite() || !y.is_finite() || width < 0.0 || height <= 0.0 {
            continue;
        }
        let rect = RECT {
            left: x as i32,
            top: y as i32,
            right: (x + width) as i32,
            bottom: (y + height) as i32,
        };
        union = Some(match union {
            Some(previous) => merge_rect(previous, rect),
            None => rect,
        });
    }
    union
}

/// Screen box of one text range. UI Automation reports a flat array of
/// doubles: x, y, width, height for each rectangle the range covers.
#[cfg(windows)]
unsafe fn range_rect(
    range: &windows::Win32::UI::Accessibility::IUIAutomationTextRange,
) -> Option<RECT> {
    let array = range.GetBoundingRectangles().ok()?;
    if array.is_null() {
        return None;
    }
    let values = f64_array(array);
    if values.len() < 4 {
        return None;
    }
    let (x, y, width, height) = (values[0], values[1], values[2], values[3]);
    if !x.is_finite() || !y.is_finite() || width < 0.0 || height <= 0.0 {
        return None;
    }
    Some(RECT {
        left: x as i32,
        top: y as i32,
        right: (x + width) as i32,
        bottom: (y + height) as i32,
    })
}

#[cfg(windows)]
unsafe fn f64_array(array: *mut windows::Win32::System::Com::SAFEARRAY) -> Vec<f64> {
    use windows::Win32::System::Ole::{
        SafeArrayAccessData, SafeArrayGetUBound, SafeArrayUnaccessData,
    };
    let Ok(upper) = SafeArrayGetUBound(array, 1) else {
        return Vec::new();
    };
    if upper < 3 {
        return Vec::new();
    }
    let mut data: *mut core::ffi::c_void = std::ptr::null_mut();
    if SafeArrayAccessData(array, &mut data).is_err() || data.is_null() {
        return Vec::new();
    }
    let count = (upper + 1) as usize;
    let values = std::slice::from_raw_parts(data as *const f64, count).to_vec();
    let _ = SafeArrayUnaccessData(array);
    values
}

/// Caret box for a collapsed range. Chromium and Word report a zero-width
/// caret directly; when they return nothing, the previous character supplies
/// the line box and the caret sits at its right edge.
#[cfg(windows)]
unsafe fn caret_range_rect(
    caret: &windows::Win32::UI::Accessibility::IUIAutomationTextRange,
) -> Option<RECT> {
    use windows::Win32::UI::Accessibility::{TextPatternRangeEndpoint_Start, TextUnit_Character};
    if let Some(rect) = range_rect(caret) {
        if rect.bottom > rect.top {
            return Some(RECT {
                left: rect.left,
                top: rect.top,
                right: rect.left,
                bottom: rect.bottom,
            });
        }
    }
    let previous = caret.Clone().ok()?;
    if previous
        .MoveEndpointByUnit(TextPatternRangeEndpoint_Start, TextUnit_Character, -1)
        .is_err()
    {
        return None;
    }
    let rect = range_rect(&previous)?;
    if rect.bottom <= rect.top {
        return None;
    }
    Some(RECT {
        left: rect.right,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    })
}

/// Read the complete Scintilla document through value messages one byte at a
/// time (custom messages cannot carry pointers across processes safely). This
/// runs only when the action popup opens or validates a whole-field Apply.
#[cfg(windows)]
fn read_scintilla_whole_text(hwnd: windows::Win32::Foundation::HWND) -> (Option<String>, bool) {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::SendMessageW;

    const SCI_GETLENGTH: u32 = 2006;
    const SCI_GETCHARAT: u32 = 2007;
    let length =
        unsafe { SendMessageW(hwnd, SCI_GETLENGTH, Some(WPARAM(0)), Some(LPARAM(0))).0 as isize };
    if length < 0 || length > (MENU_FIELD_MAX_CHARS * 4) as isize {
        return (None, true);
    }
    let mut bytes = Vec::with_capacity(length as usize);
    let mut at = 0isize;
    while at < length {
        let byte = unsafe {
            SendMessageW(
                hwnd,
                SCI_GETCHARAT,
                Some(WPARAM(at as usize)),
                Some(LPARAM(0)),
            )
            .0
        };
        bytes.push(byte as u32 as u8);
        at += 1;
    }
    let text = String::from_utf8_lossy(&bytes).to_string();
    bound_menu_text(&text)
}

/// Split a Scintilla line buffer at the caret byte offset. Scintilla works in
/// UTF-8 byte positions; keep both halves valid and bounded.
fn split_scintilla_line(bytes: &[u8], caret_offset: usize) -> (String, String) {
    let mut cut = caret_offset.min(bytes.len());
    while cut > 0 && std::str::from_utf8(&bytes[..cut]).is_err() {
        cut -= 1;
    }
    let line = String::from_utf8_lossy(&bytes[..cut])
        .trim_end_matches(['\r', '\n'])
        .to_string();
    let suffix = String::from_utf8_lossy(&bytes[cut..])
        .trim_end_matches(['\r', '\n'])
        .to_string();
    (line, suffix)
}

/// Scintilla (Notepad++, SciTE) answers none of the UIA text patterns, so the
/// line, suffix, caret and line height come from its own window messages.
/// Mid-line carets are supported: replacement/fix offers preserve the suffix
/// and append-only ghost painting is refused later by the offer contract.
#[cfg(windows)]
fn read_scintilla_field(
    hwnd: windows::Win32::Foundation::HWND,
    target: isize,
    app_id: &str,
    with_whole: bool,
) -> Option<FocusedField> {
    use windows::Win32::Foundation::{LPARAM, POINT, WPARAM};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, SendMessageW};

    // Scintilla.iface message ids. Arguments follow Scintilla's own convention
    // (single int in wParam), except the point-from-position pair, which
    // Notepad++'s build reads from lParam — verified against a live instance.
    const SCI_GETCHARAT: u32 = 2007;
    const SCI_GETCURRENTPOS: u32 = 2008;
    const SCI_GETLINEENDPOSITION: u32 = 2136;
    const SCI_POSITIONFROMLINE: u32 = 2167;
    const SCI_POINTXFROMPOSITION: u32 = 2164;
    const SCI_POINTYFROMPOSITION: u32 = 2165;
    const SCI_LINEFROMPOSITION: u32 = 2166;
    const SCI_TEXTHEIGHT: u32 = 2279;
    const SCI_GETSTYLEAT: u32 = 2010;
    const SCI_STYLEGETBOLD: u32 = 2483;
    const SCI_STYLEGETITALIC: u32 = 2484;
    const SCI_STYLEGETSIZE: u32 = 2485;
    const SCI_STYLEGETUNDERLINE: u32 = 2488;
    const SCI_STYLEGETSIZEFRACTIONAL: u32 = 2062;

    unsafe {
        let mut class = [0u16; 96];
        let len = GetClassNameW(hwnd, &mut class);
        if len <= 0 {
            return None;
        }
        let class = String::from_utf16_lossy(&class[..len as usize]);
        if !class.to_ascii_lowercase().contains("scintilla") {
            return None;
        }

        let position =
            SendMessageW(hwnd, SCI_GETCURRENTPOS, Some(WPARAM(0)), Some(LPARAM(0))).0 as isize;
        let line_end = SendMessageW(
            hwnd,
            SCI_GETLINEENDPOSITION,
            Some(WPARAM(position as usize)),
            Some(LPARAM(0)),
        )
        .0 as isize;
        let line_index = SendMessageW(
            hwnd,
            SCI_LINEFROMPOSITION,
            Some(WPARAM(position as usize)),
            Some(LPARAM(0)),
        )
        .0 as usize;
        let line_start = SendMessageW(
            hwnd,
            SCI_POSITIONFROMLINE,
            Some(WPARAM(line_index)),
            Some(LPARAM(0)),
        )
        .0 as isize;
        // Custom messages pass by value across processes, so the line is read
        // one byte at a time instead of through SCI_GETLINE's pointer. Read
        // before and after the caret (bounded per side) so mid-line fixes and
        // suffix-safe replacements are possible.
        let from = line_start.max(position - MAX_LINE_CHARS as isize);
        let to = line_end.min(position + MAX_LINE_CHARS as isize);
        let mut bytes = Vec::with_capacity((to - from).max(0) as usize);
        let mut at = from;
        while at < to {
            let byte = SendMessageW(
                hwnd,
                SCI_GETCHARAT,
                Some(WPARAM(at as usize)),
                Some(LPARAM(0)),
            )
            .0;
            bytes.push(byte as u32 as u8);
            at += 1;
        }
        // Keep the trailing space for the same reason as the UIA path: it is
        // what tells the engine the word is finished and a prediction is wanted.
        let (line, suffix) =
            split_scintilla_line(&bytes, position.saturating_sub(from).max(0) as usize);
        if line.trim().is_empty() {
            return None;
        }
        let context_from = line_start.saturating_sub(MAX_CONTEXT_CHARS as isize).max(0);
        let mut context_bytes = Vec::with_capacity((line_start - context_from).max(0) as usize);
        let mut at = context_from;
        while at < line_start {
            let byte = SendMessageW(
                hwnd,
                SCI_GETCHARAT,
                Some(WPARAM(at as usize)),
                Some(LPARAM(0)),
            )
            .0;
            context_bytes.push(byte as u32 as u8);
            at += 1;
        }
        let context = String::from_utf8_lossy(&context_bytes)
            .trim_end_matches(['\r', '\n'])
            .to_string();

        let height = SendMessageW(
            hwnd,
            SCI_TEXTHEIGHT,
            Some(WPARAM(line_index)),
            Some(LPARAM(0)),
        )
        .0 as i32;
        let height = height.clamp(10, 120);
        let style_at = SendMessageW(
            hwnd,
            SCI_GETSTYLEAT,
            Some(WPARAM(position as usize)),
            Some(LPARAM(0)),
        )
        .0 as usize;
        let style_int = |message: u32| -> isize {
            SendMessageW(hwnd, message, Some(WPARAM(style_at)), Some(LPARAM(0))).0 as isize
        };
        let style_bold = style_int(SCI_STYLEGETBOLD) != 0;
        let style_italic = style_int(SCI_STYLEGETITALIC) != 0;
        let style_underline = style_int(SCI_STYLEGETUNDERLINE) != 0;
        let fractional = style_int(SCI_STYLEGETSIZEFRACTIONAL);
        let points = if fractional > 0 {
            fractional as f64 / 100.0
        } else {
            style_int(SCI_STYLEGETSIZE) as f64
        };
        let mut point = POINT {
            x: SendMessageW(
                hwnd,
                SCI_POINTXFROMPOSITION,
                Some(WPARAM(0)),
                Some(LPARAM(position)),
            )
            .0 as i32,
            y: SendMessageW(
                hwnd,
                SCI_POINTYFROMPOSITION,
                Some(WPARAM(0)),
                Some(LPARAM(position)),
            )
            .0 as i32,
        };
        if !ClientToScreen(hwnd, &mut point).as_bool() {
            return None;
        }
        let caret = RECT {
            left: point.x,
            top: point.y,
            right: point.x,
            bottom: point.y + height,
        };
        let (whole_text, whole_text_too_long) = if with_whole {
            read_scintilla_whole_text(hwnd)
        } else {
            (None, false)
        };
        let scale = rect_scale(Some(caret));
        let (fallback_px, dark) = text_metrics(caret);
        // Scintilla style sizes are points (fractional hundredths when
        // available); 1pt = 4/3 CSS px. LINEHEIGHT comes from SCI_TEXTHEIGHT
        // in physical pixels and is converted to CSS logical pixels.
        let font_px = if (6.0..=96.0).contains(&points) {
            (points * 4.0 / 3.0).clamp(8.0, 96.0)
        } else {
            fallback_px
        };
        let font_style = FontStyle {
            // Notepad++/SciTE's default editor style is Consolas; Scintilla's
            // font-name getter needs a target-process buffer, so use the
            // documented default face and exact size/metrics from the control.
            family: "Consolas".to_string(),
            weight: if style_bold { 700 } else { 400 },
            italic: style_italic,
            underline: style_underline,
            line_height_px: (height as f64 / scale).clamp(8.0, 160.0),
        };
        trace(format!(
            "scintilla line {} chars, suffix {} chars",
            line.chars().count(),
            suffix.chars().count()
        ));
        let writable = native_control_read_only(hwnd)
            .map(|read_only| !read_only)
            .unwrap_or(false);
        Some(FocusedField {
            line,
            selection: None,
            context,
            window_context: String::new(),
            suffix,
            whole_text,
            whole_text_too_long,
            caret: Some(caret),
            target,
            app_id: app_id.to_string(),
            window_title: window_title(target),
            field_kind: FieldKind::Normal,
            font_px,
            font_style,
            dark,
            writable,
            exact: true,
            apply_path: ApplyPath::Scintilla {
                hwnd: hwnd.0 as isize,
            },
        })
    }
}

fn last_line(value: &str) -> Option<String> {
    // Keep trailing spaces: they tell the engine a word is finished. Only the
    // line break itself is removed.
    let line = value.rsplit(['\n', '\r']).next().unwrap_or("").to_string();
    if line.trim().is_empty() {
        return None;
    }
    if line.chars().count() > MAX_LINE_CHARS {
        let skip = line.chars().count() - MAX_LINE_CHARS;
        return Some(line.chars().skip(skip).collect());
    }
    Some(line)
}

fn preceding_value_context(value: &str, line: &str) -> String {
    let before = value.strip_suffix(line).unwrap_or("");
    let before = before.trim_end_matches(['\r', '\n']);
    let count = before.chars().count();
    if count > MAX_CONTEXT_CHARS {
        before.chars().skip(count - MAX_CONTEXT_CHARS).collect()
    } else {
        before.to_string()
    }
}

#[cfg(windows)]
fn caret_rect(element: &windows::Win32::UI::Accessibility::IUIAutomationElement) -> Option<RECT> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId, GUITHREADINFO,
    };
    unsafe {
        let foreground = GetForegroundWindow();
        if !foreground.0.is_null() {
            let thread = GetWindowThreadProcessId(foreground, None);
            let mut info = GUITHREADINFO {
                cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
                ..Default::default()
            };
            if GetGUIThreadInfo(thread, &mut info).is_ok() && !info.hwndCaret.0.is_null() {
                let caret_height = (info.rcCaret.bottom - info.rcCaret.top).max(12);
                let mut point = POINT {
                    x: info.rcCaret.left,
                    y: info.rcCaret.bottom,
                };
                if ClientToScreen(info.hwndCaret, &mut point).as_bool() {
                    return Some(RECT {
                        left: point.x,
                        top: point.y - caret_height,
                        right: point.x,
                        bottom: point.y,
                    });
                }
            }
        }
        let bounds = element.CurrentBoundingRectangle().ok()?;
        if bounds.right > bounds.left || bounds.bottom > bounds.top {
            Some(RECT {
                left: bounds.left,
                top: bounds.bottom - 22,
                right: bounds.right,
                bottom: bounds.bottom,
            })
        } else {
            None
        }
    }
}

/// Fallback text size when the host exposes no font-size attribute. All font
/// sizes in FocusedField and AssistPayload are CSS logical pixels; host rects
/// are physical screen pixels and are divided by the caret monitor scale.
fn text_metrics(caret: RECT) -> (f64, bool) {
    let height = (caret.bottom - caret.top) as f64;
    let scale = rect_scale(Some(caret));
    let css_height = height / scale;
    let font_px = if (8.0..=80.0).contains(&css_height) {
        (css_height * 0.85).clamp(10.0, 42.0)
    } else {
        15.0
    };
    (font_px, behind_is_dark(caret))
}

#[cfg(windows)]
fn behind_is_dark(caret: RECT) -> bool {
    use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
    unsafe {
        let dc = GetDC(None);
        if dc.is_invalid() {
            return false;
        }
        // A few pixels above the caret sit on the line's background, not glyphs.
        let color = GetPixel(dc, caret.left - 4, caret.top + 4);
        let _ = ReleaseDC(None, dc);
        if color.0 == u32::MAX {
            return false;
        }
        let r = (color.0 & 0xFF) as f64;
        let g = ((color.0 >> 8) & 0xFF) as f64;
        let b = ((color.0 >> 16) & 0xFF) as f64;
        0.2126 * r + 0.7152 * g + 0.0722 * b < 120.0
    }
}

#[cfg(not(windows))]
fn behind_is_dark(_caret: RECT) -> bool {
    false
}

fn place_window(window: &tauri::WebviewWindow, _caret: RECT, payload: &AssistPayload) {
    let Some(rect) = payload.window_rect else {
        return;
    };
    let width = (rect.right - rect.left).max(1);
    let height = (rect.bottom - rect.top).max(1);
    #[cfg(windows)]
    if let Ok(hwnd) = window.hwnd() {
        use windows::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, SWP_NOACTIVATE, SWP_NOOWNERZORDER, SWP_NOZORDER,
        };
        if unsafe {
            SetWindowPos(
                hwnd,
                None,
                rect.left,
                rect.top,
                width,
                height,
                SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOZORDER,
            )
        }
        .is_ok()
        {
            return;
        }
    }
    let _ = window.set_size(tauri::PhysicalSize::new(width as u32, height as u32));
    let _ = window.set_position(tauri::PhysicalPosition::new(rect.left, rect.top));
}

#[cfg(windows)]
fn assist_window_is_visible(window: &tauri::WebviewWindow) -> bool {
    if let Ok(hwnd) = window.hwnd() {
        return unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(hwnd).as_bool() };
    }
    window.is_visible().unwrap_or(false)
}

#[cfg(not(windows))]
fn assist_window_is_visible(window: &tauri::WebviewWindow) -> bool {
    window.is_visible().unwrap_or(false)
}

#[cfg(windows)]
fn show_assist_window(window: &tauri::WebviewWindow) {
    if assist_window_is_visible(window) {
        return;
    }
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::ShowWindow(
                hwnd,
                windows::Win32::UI::WindowsAndMessaging::SW_SHOWNOACTIVATE,
            );
        }
    } else {
        let _ = window.show();
    }
}

#[cfg(not(windows))]
fn show_assist_window(window: &tauri::WebviewWindow) {
    let _ = window.show();
}

#[cfg(windows)]
fn hide_assist_window(window: &tauri::WebviewWindow) {
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::ShowWindow(
                hwnd,
                windows::Win32::UI::WindowsAndMessaging::SW_HIDE,
            );
        }
    } else {
        let _ = window.hide();
    }
}

#[cfg(not(windows))]
fn hide_assist_window(window: &tauri::WebviewWindow) {
    let _ = window.hide();
}

// --- Keyboard: installed only while a suggestion is visible ----------------

#[cfg(windows)]
static HOOK: AtomicIsize = AtomicIsize::new(0);
#[cfg(windows)]
static HOOK_THREAD: AtomicU32 = AtomicU32::new(0);
#[cfg(windows)]
static HOOK_REQUESTED: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static HOOK_UNHOOK_POSTED: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
enum HookCommand {
    Install,
}
#[cfg(windows)]
static HOOK_MANAGER_TX: OnceLock<SyncSender<HookCommand>> = OnceLock::new();
#[cfg(windows)]
const WM_APP_UNHOOK: u32 = 0x8000 + 0x4C;

/// Wait for the asynchronous hook install to become live. Showing the ghost
/// only after this returns means the first accept key after a forced paint
/// cannot race hook setup.
#[cfg(windows)]
fn hook_ready(timeout: Duration) -> bool {
    let started = Instant::now();
    while HOOK.load(Ordering::SeqCst) == 0 {
        if started.elapsed() >= timeout {
            return false;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    true
}

#[cfg(not(windows))]
fn hook_ready(_timeout: Duration) -> bool {
    true
}

#[cfg(windows)]
fn ensure_hook_manager() -> bool {
    if HOOK_MANAGER_TX.get().is_some() {
        return true;
    }
    static INIT: Mutex<()> = Mutex::new(());
    let Ok(_guard) = INIT.lock() else {
        return HOOK_MANAGER_TX.get().is_some();
    };
    if HOOK_MANAGER_TX.get().is_some() {
        return true;
    }
    let (sender, receiver) = mpsc::sync_channel::<HookCommand>(4);
    let spawned = std::thread::Builder::new()
        .name("lekhok-assist-hook".into())
        .spawn(move || unsafe {
            use windows::Win32::System::Threading::GetCurrentThreadId;
            use windows::Win32::UI::WindowsAndMessaging::{
                DispatchMessageW, GetMessageW, PeekMessageW, SetWindowsHookExW, TranslateMessage,
                UnhookWindowsHookEx, MSG, PM_NOREMOVE, WH_KEYBOARD_LL,
            };
            // Create the thread message queue before reporting the thread id;
            // PostThreadMessageW requires a queue even while no hook is live.
            let mut init_message = MSG::default();
            let _ = PeekMessageW(&mut init_message, None, 0, 0, PM_NOREMOVE);
            let thread_id = GetCurrentThreadId();
            HOOK_THREAD.store(thread_id, Ordering::SeqCst);
            while let Ok(HookCommand::Install) = receiver.recv() {
                if !HOOK_REQUESTED.load(Ordering::SeqCst) {
                    continue;
                }
                let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), None, 0) {
                    Ok(hook) => hook,
                    Err(_) => {
                        HOOK_REQUESTED.store(false, Ordering::SeqCst);
                        continue;
                    }
                };
                HOOK.store(hook.0 as isize, Ordering::SeqCst);
                if !HOOK_REQUESTED.load(Ordering::SeqCst) || current_offer().is_none() {
                    let _ = UnhookWindowsHookEx(hook);
                    HOOK.store(0, Ordering::SeqCst);
                    HOOK_UNHOOK_POSTED.store(false, Ordering::SeqCst);
                    continue;
                }
                HOOK_UNHOOK_POSTED.store(false, Ordering::SeqCst);
                let mut message = MSG::default();
                loop {
                    let result = GetMessageW(&mut message, None, 0, 0);
                    if result.0 <= 0 {
                        break;
                    }
                    if message.message == WM_APP_UNHOOK {
                        break;
                    }
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
                let _ = UnhookWindowsHookEx(hook);
                HOOK.store(0, Ordering::SeqCst);
                HOOK_UNHOOK_POSTED.store(false, Ordering::SeqCst);
            }
            HOOK_THREAD.store(0, Ordering::SeqCst);
        });
    if spawned.is_err() {
        return false;
    }
    let _ = HOOK_MANAGER_TX.set(sender);
    true
}

#[cfg(windows)]
fn install_hook(_app: AppHandle) {
    if HOOK_REQUESTED.swap(true, Ordering::SeqCst) {
        return;
    }
    if !ensure_hook_manager() {
        HOOK_REQUESTED.store(false, Ordering::SeqCst);
        return;
    }
    let sent = HOOK_MANAGER_TX
        .get()
        .is_some_and(|sender| sender.try_send(HookCommand::Install).is_ok());
    if !sent {
        HOOK_REQUESTED.store(false, Ordering::SeqCst);
    }
}

#[cfg(not(windows))]
fn install_hook(_app: AppHandle) {}

/// Remove the OS hook immediately on hide/dismiss/pause/app switch. The manager
/// thread stays parked without a hook so future shows do not spawn threads.
#[cfg(windows)]
fn uninstall_hook() {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::PostThreadMessageW;
    let was_requested = HOOK_REQUESTED.swap(false, Ordering::SeqCst);
    let installed = HOOK.load(Ordering::SeqCst) != 0;
    let thread = HOOK_THREAD.load(Ordering::SeqCst);
    if was_requested && installed && thread != 0 && !HOOK_UNHOOK_POSTED.swap(true, Ordering::SeqCst)
    {
        unsafe {
            let _ = PostThreadMessageW(thread, WM_APP_UNHOOK, WPARAM(0), LPARAM(0));
        }
    }
}

#[cfg(not(windows))]
fn uninstall_hook() {}

// --- Caret menu keys: installed only while the menu is on screen ----------

#[cfg(windows)]
static MENU_HOOK: AtomicIsize = AtomicIsize::new(0);
#[cfg(windows)]
static MENU_HOOK_THREAD: AtomicU32 = AtomicU32::new(0);
static MENU_HOOK_STARTING: AtomicBool = AtomicBool::new(false);
/// Bit per virtual key currently held while the popup is visible. Low-level
/// key-down repeats are swallowed so Enter cannot run twice and a held action
/// key cannot skip several options.
static MENU_KEYS_DOWN: AtomicU64 = AtomicU64::new(0);
/// Modifier state tracked from hook events (Shift=1, Ctrl=2, Alt=4) so
/// shortcuts such as Ctrl+C work even when the async key state lags or the
/// input is synthetic.
static MENU_MODIFIERS: AtomicU8 = AtomicU8::new(0);
const MENU_MOD_SHIFT: u8 = 1;
const MENU_MOD_CTRL: u8 = 2;
const MENU_MOD_ALT: u8 = 4;

fn menu_modifier_bit(vk: u32) -> Option<u8> {
    match vk {
        0x10 | 0xA0 | 0xA1 => Some(MENU_MOD_SHIFT),
        0x11 | 0xA2 | 0xA3 => Some(MENU_MOD_CTRL),
        0x12 | 0xA4 | 0xA5 => Some(MENU_MOD_ALT),
        _ => None,
    }
}

#[cfg(windows)]
fn install_menu_hook(app: AppHandle) {
    if MENU_HOOK.load(Ordering::SeqCst) != 0 {
        return;
    }
    if MENU_HOOK_STARTING.swap(true, Ordering::SeqCst) {
        return;
    }
    let _ = APP.set(app);
    std::thread::spawn(|| {
        use windows::Win32::System::Threading::GetCurrentThreadId;
        use windows::Win32::UI::WindowsAndMessaging::{
            DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage, MSG, WH_KEYBOARD_LL,
        };
        unsafe {
            let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(caret_menu_hook), None, 0) {
                Ok(hook) => hook,
                Err(_) => {
                    MENU_HOOK_STARTING.store(false, Ordering::SeqCst);
                    return;
                }
            };
            MENU_HOOK.store(hook.0 as isize, Ordering::SeqCst);
            MENU_HOOK_THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
            MENU_HOOK_STARTING.store(false, Ordering::SeqCst);
            if !CARET_MENU_VISIBLE.load(Ordering::SeqCst) {
                uninstall_menu_hook();
            }
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            let _ = windows::Win32::UI::WindowsAndMessaging::UnhookWindowsHookEx(hook);
            MENU_HOOK.store(0, Ordering::SeqCst);
            MENU_HOOK_THREAD.store(0, Ordering::SeqCst);
        }
    });
}

#[cfg(not(windows))]
fn install_menu_hook(_app: AppHandle) {}

#[cfg(windows)]
fn uninstall_menu_hook() {
    use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
    let hook = MENU_HOOK.swap(0, Ordering::SeqCst);
    let thread = MENU_HOOK_THREAD.swap(0, Ordering::SeqCst);
    if hook != 0 && thread != 0 {
        unsafe {
            use windows::Win32::Foundation::{LPARAM, WPARAM};
            let _ = PostThreadMessageW(thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

#[cfg(not(windows))]
fn uninstall_menu_hook() {}

#[cfg(windows)]
unsafe extern "system" fn caret_menu_hook(
    code: i32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, KBDLLHOOKSTRUCT, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    };
    if code < 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    let event = wparam.0 as u32;
    let is_down = event == WM_KEYDOWN || event == WM_SYSKEYDOWN;
    let is_up = event == WM_KEYUP || event == WM_SYSKEYUP;
    if !is_down && !is_up {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
    let vk = info.vkCode;
    let modifier_bit = menu_modifier_bit(vk);
    if is_up {
        if let Some(bit) = modifier_bit {
            MENU_MODIFIERS.fetch_and(!bit, Ordering::SeqCst);
        }
        if vk < 64 {
            MENU_KEYS_DOWN.fetch_and(!(1u64 << vk), Ordering::SeqCst);
        }
        return CallNextHookEx(None, code, wparam, lparam);
    }
    if let Some(bit) = modifier_bit {
        MENU_MODIFIERS.fetch_or(bit, Ordering::SeqCst);
    }
    if MENU_PROMPT_EDITING.load(Ordering::SeqCst) {
        // The New prompt input owns the keyboard while it is focused; never
        // interpret its keys as menu shortcuts or swallow them.
        return CallNextHookEx(None, code, wparam, lparam);
    }
    if !CARET_MENU_VISIBLE.load(Ordering::SeqCst) {
        uninstall_menu_hook();
        return CallNextHookEx(None, code, wparam, lparam);
    }
    // Modifier-only key-downs must not close the menu.
    if modifier_bit.is_some() || matches!(vk, 0x5B | 0x5C) {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    let app = APP.get().cloned();
    let tracked = MENU_MODIFIERS.load(Ordering::SeqCst);
    let ctrl = (tracked & MENU_MOD_CTRL) != 0 || (GetAsyncKeyState(0x11) as u16 & 0x8000) != 0;
    let shift = (tracked & MENU_MOD_SHIFT) != 0 || (GetAsyncKeyState(0x10) as u16 & 0x8000) != 0;
    let alt = (tracked & MENU_MOD_ALT) != 0 || (GetAsyncKeyState(0x12) as u16 & 0x8000) != 0;
    let handled = matches!(
        vk,
        0x0D | 0x1B | 0x23 | 0x24 | 0x25 | 0x26 | 0x27 | 0x28 | 0x73 | 0x30..=0x39 | 0x43 | 0x20
    );
    if is_down && handled && vk < 64 {
        let bit = 1u64 << vk;
        if MENU_KEYS_DOWN.fetch_or(bit, Ordering::SeqCst) & bit != 0 {
            return windows::Win32::Foundation::LRESULT(1);
        }
    }
    let emit_key = |key: &str| {
        if let Some(app) = app.as_ref() {
            if let Some(window) = app.get_webview_window("caret-menu") {
                let _ = window.emit("lekhok-caret-menu-key", serde_json::json!({ "key": key }));
            }
        }
    };
    if vk == 0x20 && ctrl && shift {
        if !MENU_CHORD_ARMED.load(Ordering::SeqCst) {
            // The opening chord auto-repeated while the panel was still
            // coming up (or the keys are still held). Swallow the repeat
            // without closing the popup or reaching the global shortcut.
            return windows::Win32::Foundation::LRESULT(1);
        }
        // The panel toggle must close here and swallow the key; otherwise
        // the global shortcut would immediately reopen the panel.
        if let Some(app) = app.as_ref() {
            close_caret_menu(app);
        }
        return windows::Win32::Foundation::LRESULT(1);
    }
    match vk {
        0x0D => {
            // Enter: select the highlighted action when the list is open, else
            // run the selected action or apply a preview.
            emit_key("enter");
            windows::Win32::Foundation::LRESULT(1)
        }
        0x1B => {
            if CARET_MENU_LIST_OPEN.load(Ordering::SeqCst) {
                emit_key("escape");
            } else if let Some(app) = app.as_ref() {
                close_caret_menu(app);
            }
            windows::Win32::Foundation::LRESULT(1)
        }
        0x25 | 0x27 => {
            emit_key(if vk == 0x25 { "prev" } else { "next" });
            windows::Win32::Foundation::LRESULT(1)
        }
        0x26 => {
            emit_key("up");
            windows::Win32::Foundation::LRESULT(1)
        }
        0x24 => {
            emit_key("home");
            windows::Win32::Foundation::LRESULT(1)
        }
        0x23 => {
            emit_key("end");
            windows::Win32::Foundation::LRESULT(1)
        }
        0x28 => {
            if alt {
                emit_key("menu");
            } else {
                emit_key("down");
            }
            windows::Win32::Foundation::LRESULT(1)
        }
        0x73 => {
            emit_key("menu");
            windows::Win32::Foundation::LRESULT(1)
        }
        0x30..=0x39 => {
            if CARET_MENU_LIST_OPEN.load(Ordering::SeqCst) {
                let digit = if vk == 0x30 { 10 } else { vk - 0x30 };
                emit_key(&format!("digit:{}", digit));
                windows::Win32::Foundation::LRESULT(1)
            } else {
                if let Some(app) = app.as_ref() {
                    close_caret_menu(app);
                }
                CallNextHookEx(None, code, wparam, lparam)
            }
        }
        0x43 if ctrl => {
            emit_key("copy");
            windows::Win32::Foundation::LRESULT(1)
        }
        _ => {
            // Any other key continues into the target app and dismisses the
            // menu so an old mode cannot act on a caret that moved.
            if let Some(app) = app.as_ref() {
                close_caret_menu(app);
            }
            CallNextHookEx(None, code, wparam, lparam)
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn keyboard_hook(
    code: i32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, KBDLLHOOKSTRUCT, WM_KEYDOWN, WM_SYSKEYDOWN,
    };
    if code >= 0 && (wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN) {
        use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        // A modifier arriving on its own must not dismiss the ghost while the
        // writer is halfway through a chord such as Alt+→ or Shift+Tab.
        if matches!(info.vkCode, 0x10 | 0x11 | 0x12 | 0x5B | 0x5C) {
            return CallNextHookEx(None, code, wparam, lparam);
        }
        let ctrl = (GetAsyncKeyState(0x11) as u16 & 0x8000) != 0;
        let alt = (GetAsyncKeyState(0x12) as u16 & 0x8000) != 0;
        let shift = (GetAsyncKeyState(0x10) as u16 & 0x8000) != 0;
        let accept_key = KeyBinding::decode(ACCEPT_KEY.load(Ordering::SeqCst));
        let word_key = KeyBinding::decode(WORD_KEY.load(Ordering::SeqCst));
        let dismiss_key = KeyBinding::decode(DISMISS_KEY.load(Ordering::SeqCst));
        let cycle_key = KeyBinding::decode(CYCLE_KEY.load(Ordering::SeqCst));
        let force_key = KeyBinding::decode(FORCE_KEY.load(Ordering::SeqCst));
        if is_registered_global_key(info.vkCode, ctrl, alt, shift) {
            return CallNextHookEx(None, code, wparam, lparam);
        }
        // Synthetic keys are not the writer. The app's own injected text must
        // never re-enter the hook, and a stuck test key must not accept by
        // itself. Tests may opt in for the accept/dismiss keys only via
        // LEKHOK_ALLOW_INJECTED_ACCEPT; LEKHOK_ALLOW_INJECTED allows everything.
        if info.flags.0 & 0x10 != 0 {
            let allow_all = std::env::var_os("LEKHOK_ALLOW_INJECTED").is_some();
            let allow_accept = std::env::var_os("LEKHOK_ALLOW_INJECTED_ACCEPT").is_some();
            let action = accept_key.matches(info.vkCode, ctrl, alt, shift)
                || word_key.matches(info.vkCode, ctrl, alt, shift)
                || dismiss_key.matches(info.vkCode, ctrl, alt, shift)
                || cycle_key.matches(info.vkCode, ctrl, alt, shift);
            if !allow_all && !(allow_accept && action) {
                return CallNextHookEx(None, code, wparam, lparam);
            }
        }
        if accept_key.matches(info.vkCode, ctrl, alt, shift) {
            trace(format!(
                "hook accept vk={} ctrl={} alt={} shift={} flags={:?}",
                info.vkCode, ctrl, alt, shift, info.flags
            ));
            freeze_accept();
            send_hook_command(GhostCommand::Accept);
            return windows::Win32::Foundation::LRESULT(1);
        }
        // The next-word key takes only the next word, the way Typeahead does.
        // It is swallowed only while a suggestion is on screen, so it never
        // steals the normal caret movement at other times.
        if word_key.matches(info.vkCode, ctrl, alt, shift) {
            freeze_accept();
            send_hook_command(GhostCommand::AcceptWord);
            return windows::Win32::Foundation::LRESULT(1);
        }
        if dismiss_key.matches(info.vkCode, ctrl, alt, shift) {
            send_hook_command(GhostCommand::Dismiss);
            return windows::Win32::Foundation::LRESULT(1);
        }
        if cycle_key.matches(info.vkCode, ctrl, alt, shift) {
            send_hook_command(GhostCommand::Cycle);
            return windows::Win32::Foundation::LRESULT(1);
        }
        // The global "Suggest now" chord is handled by the OS hotkey. Ignore
        // it here so the fallback below does not hide the offer it just asked
        // for while the previous hook is still unwinding.
        if force_key.matches(info.vkCode, ctrl, alt, shift) {
            return CallNextHookEx(None, code, wparam, lparam);
        }
        send_hook_command(GhostCommand::Hide);
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// The accept chord is still physically down when the hook fires. Sending the
/// replacement then lets the host interpret the first character as part of the
/// chord (Ctrl+A, or a held Tab), which drops or corrupts it. Wait briefly for
/// the key and every modifier to be released before typing.
#[cfg(windows)]
fn wait_for_accept_release() {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    let accept = KeyBinding::decode(ACCEPT_KEY.load(Ordering::SeqCst));
    let word = KeyBinding::decode(WORD_KEY.load(Ordering::SeqCst));
    let down = |vk: u32| vk != 0 && unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8000 != 0;
    let started = Instant::now();
    while started.elapsed() < Duration::from_millis(500) {
        let held = down(0x11)
            || down(0x12)
            || down(0x10)
            || down(0x5B)
            || down(0x5C)
            || down(accept.vk)
            || down(word.vk);
        if !held {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    // The host may still be dispatching the accept key's `key up` when the
    // first synthetic character arrives; give it a moment to settle.
    std::thread::sleep(Duration::from_millis(20));
}

#[cfg(not(windows))]
fn wait_for_accept_release() {}

/// Accept the visible suggestion. Runs on a worker thread: the overlay never
/// takes focus, so the caret is still in the original application.
fn accept(app: &AppHandle) {
    trace("accept start");
    let offer = match take_frozen_accept() {
        Some(frozen) => frozen.0,
        None => take_offer(),
    };
    let Some(offer) = offer else {
        hide(app);
        return;
    };
    hide(app);
    wait_for_accept_release();
    let applied = apply_offer(app, &offer);
    if applied {
        record_local_accept(app, &offer);
        if let Ok(mut metrics) = state().metrics.lock() {
            metrics.record_accepted(&offer.app_id);
        }
        set_ghost_phase(GhostPhase::Accepted);
    }
}

/// Accept only the next word of the ghost line (right arrow). A fix has no
/// ghost to split, so it is accepted whole.
fn accept_word(app: &AppHandle) {
    trace("accept word start");
    let offer = match take_frozen_accept() {
        Some(frozen) => frozen.0,
        None => take_offer(),
    };
    let Some(offer) = offer else {
        hide(app);
        return;
    };
    let offer = first_word_offer(&offer).unwrap_or(offer);
    hide(app);
    wait_for_accept_release();
    let applied = apply_offer(app, &offer);
    if applied {
        record_local_accept(app, &offer);
        if let Ok(mut metrics) = state().metrics.lock() {
            metrics.record_accepted(&offer.app_id);
            metrics.record_word_accepted();
        }
        set_ghost_phase(GhostPhase::Accepted);
    }
}

/// The offer cut down to the first word of its ghost tail, so `I will ` becomes
/// `I will get ` and the writer can keep accepting word by word.
fn first_word_offer(offer: &Offer) -> Option<Offer> {
    let (tail, fix) = ghost_text(offer);
    if fix || tail.trim().is_empty() {
        return None;
    }
    let base = offer.base.trim_end();
    let base_chars = base.chars().count();
    let replacement: Vec<char> = offer.replacement.chars().collect();
    if replacement.len() < base_chars {
        return None;
    }
    let head: String = replacement[..base_chars].iter().collect();
    if !(head == base || head.eq_ignore_ascii_case(base)) {
        return None;
    }
    let rest: Vec<char> = replacement[base_chars..].to_vec();
    let mut out = String::new();
    let mut index = 0;
    // Keep any space that already separates the base from the tail.
    while index < rest.len() && rest[index].is_whitespace() {
        out.push(rest[index]);
        index += 1;
    }
    while index < rest.len() && !rest[index].is_whitespace() {
        out.push(rest[index]);
        index += 1;
    }
    if out.trim().is_empty() {
        return None;
    }
    if index < rest.len() {
        out.push(' ');
    }
    let mut replacement = head;
    replacement.push_str(&out);
    Some(Offer {
        base: offer.base.clone(),
        replacement,
        suffix: offer.suffix.clone(),
        allow_replace: offer.allow_replace,
        app_id: offer.app_id.clone(),
        target: offer.target,
        origin: offer.origin,
    })
}

fn apply_offer(app: &AppHandle, offer: &Offer) -> bool {
    let Some(field) = read_focused_field() else {
        return false;
    };
    if !offer.app_id.is_empty() && field.app_id != offer.app_id {
        return false; // focus moved to another application
    }
    if offer.target != 0 && field.target != offer.target {
        return false; // focus moved to another field
    }
    if !same_offer_line(&field.line, &offer.base) {
        return false; // the user typed more; a stale suggestion must not delete it
    }
    if line_without_linebreaks(&field.suffix) != line_without_linebreaks(&offer.suffix) {
        return false; // the text after the caret moved; keep what the writer has
    }
    if !offer.allow_replace && !offer.replacement.starts_with(&offer.base) {
        return false;
    }
    // Re-run the app/privacy gate at accept time. Disabling an app or typing
    // secret-looking content between preview and Tab must cancel the insert.
    let allowed = app
        .try_state::<AppState>()
        .and_then(|state| {
            state.engine.lock().ok().map(|engine| {
                engine
                    .gate(field.field_kind, Some(&field.app_id), &field.line)
                    .is_none()
            })
        })
        .unwrap_or(false);
    if !allowed {
        return false;
    }
    let (backspaces, insert) = replacement_plan(&offer.base, &offer.replacement);
    trace(format!(
        "accept rewrites base_chars={} replacement_chars={}: {backspaces} backspaces, insert_chars={}",
        offer.base.chars().count(),
        offer.replacement.chars().count(),
        insert.chars().count()
    ));
    // Remember this transition before typing it. The assist poll can run while
    // a long continuation is still being injected; it must not learn the model's
    // words as the writer's own.
    if let Ok(mut slot) = LAST_ACCEPTED.lock() {
        *slot = Some(AcceptedText {
            app_id: field.app_id.clone(),
            replacement: offer.replacement.clone(),
            at: Instant::now(),
            whole_field: false,
        });
    }
    // Freeze offer/AI polling on the intermediate field text while the
    // delete-and-insert sequence runs; the guard clears on every exit path.
    let _accepting = AcceptingGuard::begin();
    if backspaces > 0 {
        if let Err(error) = delete_for_accept(backspaces, offer) {
            // Inserting now would leave the old and the new spelling side by
            // side. Keep the line as it was; the next Tab can try again.
            trace(format!("backspaces failed: {error}"));
            if let Ok(mut slot) = LAST_ACCEPTED.lock() {
                *slot = None;
            }
            return false;
        }
    }
    if !insert.is_empty() {
        let prefer_unicode = target_is_scintilla(offer.target);
        if let Err(error) = insert_accepted_text(&insert, prefer_unicode) {
            trace(format!("insert failed: {error}"));
            if let Ok(mut slot) = LAST_ACCEPTED.lock() {
                *slot = None;
            }
            return false;
        }
        if offer.allow_replace && field.exact && offer.suffix.trim().is_empty() {
            settle_caret_after_insert(
                &offer.app_id,
                offer.target,
                &offer.base,
                &offer.replacement,
                &offer.suffix,
                &insert,
            );
        }
    }
    true
}

/// True when the accepted text is present after the caret, but the caret
/// itself is still at the old end of `base` (some hosts insert synthetic
/// Unicode text without advancing the selection). Used only to place the
/// caret at the end of the line after a verified line-end accept.
fn caret_stuck_before_insert(field: &FocusedField, base: &str, inserted: &str) -> bool {
    if !field.exact || inserted.trim().is_empty() {
        return false;
    }
    if !same_offer_line(&field.line, base) {
        return false;
    }
    let suffix = field.suffix.trim_end_matches(['\r', '\n']);
    let inserted = inserted.trim_end_matches(['\r', '\n']);
    !inserted.is_empty() && !inserted.trim().is_empty() && suffix.starts_with(inserted)
}

/// After a line-end accept, verify through UIA that the caret advanced with
/// the inserted text. If the host left the caret before the inserted text,
/// send End once so the focus point sits at the end of the line. This only
/// moves the caret; it never changes text or learns anything.
fn settle_caret_after_insert(
    app_id: &str,
    target: isize,
    base: &str,
    replacement: &str,
    expected_suffix: &str,
    inserted: &str,
) {
    if inserted.trim().is_empty()
        || inserted.contains(['\r', '\n'])
        || !expected_suffix.trim().is_empty()
    {
        return;
    }
    for attempt in 0..6 {
        std::thread::sleep(Duration::from_millis(if attempt == 0 { 25 } else { 30 }));
        let Some(fresh) = read_focused_field() else {
            continue;
        };
        if !fresh.app_id.eq_ignore_ascii_case(app_id) {
            return;
        }
        if target != 0 && fresh.target != 0 && fresh.target != target {
            return;
        }
        if fresh.line.trim_end() == replacement.trim_end()
            && fresh.suffix.trim_end_matches(['\r', '\n'])
                == expected_suffix.trim_end_matches(['\r', '\n'])
        {
            return;
        }
        if caret_stuck_before_insert(&fresh, base, inserted) {
            match send_line_end() {
                Ok(()) => trace("caret moved to end of line after accept"),
                Err(error) => trace(format!("caret line-end key failed: {error}")),
            }
            return;
        }
    }
}

fn replacement_plan(base: &str, replacement: &str) -> (usize, String) {
    let mut prefix_chars = 0usize;
    for (left, right) in base.chars().zip(replacement.chars()) {
        if left != right {
            break;
        }
        prefix_chars += 1;
    }
    let delete: usize = base.chars().skip(prefix_chars).map(|c| c.len_utf16()).sum();
    let insert: String = replacement.chars().skip(prefix_chars).collect();
    (delete, insert)
}

/// Newly completed text represented by accepting a local continuation. A
/// correction (fix chip) is not new vocabulary and returns `None`.
fn local_accept_learning_text(offer: &Offer) -> Option<String> {
    if offer.origin != OfferOrigin::Local {
        return None;
    }
    let (_, fix) = ghost_text(offer);
    if fix {
        return None;
    }
    let prefix_bytes: usize = offer
        .base
        .chars()
        .zip(offer.replacement.chars())
        .take_while(|(left, right)| left == right)
        .map(|(ch, _)| ch.len_utf8())
        .sum();
    let added = offer.replacement.get(prefix_bytes..)?;
    let candidate = if added.chars().next().is_some_and(char::is_whitespace) {
        added.trim().to_string()
    } else if !offer.base.is_empty() && !offer.base.ends_with(char::is_whitespace) {
        let tail = offer.base.split_whitespace().last().unwrap_or("");
        format!("{tail}{added}")
    } else {
        added.trim().to_string()
    };
    let candidate = candidate.trim();
    if candidate.is_empty()
        || candidate.chars().count() > 300
        || prose_has_sensitive_data(candidate)
        || PrivacyPolicy::default().contains_secret(candidate)
        || prose_has_sensitive_data(&offer.replacement)
        || PrivacyPolicy::default().contains_secret(&offer.replacement)
    {
        return None;
    }
    Some(candidate.to_string())
}

/// Learn the newly accepted local continuation, never model text. Only the
/// newly completed word/phrase is observed so the writer's own line is not
/// counted again.
fn record_local_accept(app: &AppHandle, offer: &Offer) {
    if offer.origin != OfferOrigin::Local {
        return;
    }
    let assist = prefs(app);
    if !assist.learning_on || assist.incognito || app_disabled(app, &offer.app_id) {
        return;
    }
    let Some(candidate) = local_accept_learning_text(offer) else {
        return;
    };
    crate::learning::submit(candidate);
}

#[cfg(windows)]
fn send_line_end() -> Result<(), String> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_END,
    };
    let mut down: INPUT = unsafe { std::mem::zeroed() };
    down.r#type = INPUT_KEYBOARD;
    down.Anonymous.ki = KEYBDINPUT {
        wVk: VK_END,
        wScan: 0,
        dwFlags: 0,
        time: 0,
        dwExtraInfo: 0,
    };
    let mut up: INPUT = unsafe { std::mem::zeroed() };
    up.r#type = INPUT_KEYBOARD;
    up.Anonymous.ki = KEYBDINPUT {
        wVk: VK_END,
        wScan: 0,
        dwFlags: KEYEVENTF_KEYUP,
        time: 0,
        dwExtraInfo: 0,
    };
    let events = [down, up];
    let sent = unsafe {
        SendInput(
            events.len() as u32,
            events.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    } as usize;
    if sent == 0 {
        return Err("Windows refused the line-end key.".to_string());
    }
    Ok(())
}

#[cfg(not(windows))]
fn send_line_end() -> Result<(), String> {
    Err("OS-wide assist is implemented on Windows only.".to_string())
}

#[cfg(windows)]
fn send_backspaces(count: usize) -> Result<(), String> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_BACK,
    };
    let mut events: Vec<INPUT> = Vec::with_capacity(count * 2);
    for _ in 0..count {
        let mut down: INPUT = unsafe { std::mem::zeroed() };
        down.r#type = INPUT_KEYBOARD;
        down.Anonymous.ki = KEYBDINPUT {
            wVk: VK_BACK,
            wScan: 0,
            dwFlags: 0,
            time: 0,
            dwExtraInfo: 0,
        };
        events.push(down);
        let mut up: INPUT = unsafe { std::mem::zeroed() };
        up.r#type = INPUT_KEYBOARD;
        up.Anonymous.ki = KEYBDINPUT {
            wVk: VK_BACK,
            wScan: 0,
            dwFlags: KEYEVENTF_KEYUP,
            time: 0,
            dwExtraInfo: 0,
        };
        events.push(up);
    }
    // A partial accept (desktop switching, another window taking focus) leaves
    // the earlier backspaces applied, so keep sending from the first refused
    // event rather than leaving the word half deleted.
    let mut offset = 0usize;
    while offset < events.len() {
        let remaining = &events[offset..];
        let sent = unsafe {
            SendInput(
                remaining.len() as u32,
                remaining.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            )
        } as usize;
        if sent == 0 {
            return Err("Windows refused the synthetic backspaces.".to_string());
        }
        offset += sent;
    }
    Ok(())
}

#[cfg(not(windows))]
fn send_backspaces(_count: usize) -> Result<(), String> {
    Err("OS-wide assist is implemented on Windows only.".to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DeleteProgress {
    Applied,
    Pending,
    OverDeleted,
    Stalled,
}

fn delete_progress(current: usize, want: usize, timed_out: bool) -> DeleteProgress {
    if current == want {
        DeleteProgress::Applied
    } else if current < want {
        DeleteProgress::OverDeleted
    } else if timed_out {
        DeleteProgress::Stalled
    } else {
        DeleteProgress::Pending
    }
}

/// Delete `backspaces` characters before typing the replacement. Some hosts
/// (Windows 11 Notepad) apply a rapid burst of synthetic Backspaces slowly
/// and drop part of it when a clipboard paste follows immediately, which left
/// mixed old/new text. Send small chunks and wait for UIA to show each chunk
/// applied before sending the next; nothing is inserted unless the field
/// reaches the expected length.
fn delete_for_accept(backspaces: usize, offer: &Offer) -> Result<(), String> {
    if backspaces == 0 {
        return Ok(());
    }
    let base_chars = offer.base.chars().count();
    let expected = base_chars.saturating_sub(backspaces);
    let mut remaining = backspaces;
    while remaining > 0 {
        let chunk = remaining.min(3);
        send_backspaces(chunk)?;
        remaining -= chunk;
        let want = expected + remaining;
        let deadline = Instant::now() + Duration::from_millis(1_200);
        let mut unreadable = false;
        loop {
            std::thread::sleep(Duration::from_millis(25));
            let Some(field) = read_focused_field() else {
                unreadable = true;
                break;
            };
            if field.app_id != offer.app_id || (offer.target != 0 && field.target != offer.target) {
                return Err("focus moved while deleting".to_string());
            }
            let current = field.line.chars().count();
            let timed_out = Instant::now() >= deadline;
            match delete_progress(current, want, timed_out) {
                DeleteProgress::Applied => break,
                DeleteProgress::OverDeleted => {
                    return Err(format!(
                        "field deleted past the expected length ({current} < {want})"
                    ));
                }
                DeleteProgress::Stalled => {
                    return Err(format!(
                        "delete chunk not applied in time (field_chars={current}, expected={want})"
                    ));
                }
                DeleteProgress::Pending => {}
            }
        }
        if unreadable {
            // No readable pattern: allow a short settle delay per chunk.
            std::thread::sleep(Duration::from_millis(35));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        accepted_chunk_skip, accepted_line_guard, accepted_line_matches, ai_ghost_failure_duration,
        ai_reference, analyze_assist, assist_instruction, automatic_ai_reference, binding_id,
        bound_clipboard_text, bound_menu_prompt, bound_menu_text, caret_icon_anchor,
        caret_instruction, caret_is_continuation, caret_mode_instruction,
        caret_stuck_before_insert, change_label, changed_span_chars, clamp_continuation,
        classify_field_text, clipboard_fallback_allowed, compose_ai_chip_from_answer,
        delete_progress, field_matches_pending, finished_word_offer_with, first_word_offer,
        font_px_from_points, ghost_char_limit, ghost_fingerprint, ghost_mode_label,
        ghost_model_chain, ghost_paint_idle, ghost_text, ghost_token_budget, is_learnable_text,
        is_terminal_surface, language_from_name, last_finished_sentence, layout_chip_boxes,
        learning_candidate, learning_delta, line_without_linebreaks, local_accept_learning_text,
        local_ai_delay, match_completion_case, menu_action_can_apply,
        menu_action_can_apply_with_path, menu_field_from_surface, menu_modifier_bit,
        menu_target_lost, menu_text_is_blank, merge_ai, merge_ai_offer, merge_field_extension,
        normalize_key_choice, normalize_theme, offer_matches_line, phonetic_active_settings,
        preceding_value_context, proofread_token_budget, prose_has_sensitive_data,
        read_only_should_hide, replacement_plan, resolve_writable,
        resolve_writable_with_active_edit, retain_non_overlapping_ai_fixes, same_offer_line,
        sanitize_font_family, sanitize_font_weight, short_completion_probe, should_request_auto_ai,
        should_start_auto_local_ai, should_stop_ai_fallback, shown_matches, style_for_app,
        surface_apply_path, surface_exact_flag, tail_chars, trailing_completion_prefix,
        AiOfferOutcome, ApplyPath, BusyCounter, CaretSurface, DeleteProgress, Dpi, ExplicitAiGuard,
        FocusedField, FontStyle, GhostMetrics, GhostPhase, KeyBinding, Offer, OfferOrigin,
        PendingMenuAction, PendingMenuResult, Point, WritableEvidence, ACCEPT_KEY_CHOICES,
        CLIPBOARD_MAX_CHARS, CYCLE_KEY_CHOICES, DISMISS_KEY_CHOICES, GHOST_GO_MODEL,
        GHOST_MAX_TOKENS, MAX_LINE_CHARS, MENU_FIELD_MAX_CHARS, MENU_NEW_INSTRUCTION,
        MENU_PROMPT_MAX_CHARS, MENU_REPLY_INSTRUCTION, MENU_RESULT_MAX_CHARS, PROOFREAD_MAX_TOKENS,
        RECT, WORD_KEY_CHOICES,
    };
    use lekhok_core::ai;
    use lekhok_core::{FieldKind, Language};
    use std::collections::BTreeMap;
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};

    fn offer(base: &str, replacement: &str) -> Offer {
        Offer {
            base: base.into(),
            replacement: replacement.into(),
            suffix: String::new(),
            allow_replace: true,
            app_id: "notepad".into(),
            target: 1,
            origin: OfferOrigin::Local,
        }
    }

    #[test]
    fn ghost_reference_keeps_the_tail_on_a_utf8_boundary() {
        let text = "alpha beta বাংলা gamma";
        assert_eq!(tail_chars(text, 100), text);
        let tail = tail_chars(text, 5);
        assert_eq!(tail.chars().count(), 5);
        assert!(text.ends_with(tail));
        assert_eq!(tail_chars(text, 0), text);
    }

    #[test]
    fn mid_line_suffix_survives_acceptance() {
        // `hel| world`: completing the half-typed word must leave the text
        // after the caret exactly as it was.
        let mut mid = offer("hel", "hello");
        mid.suffix = " world".into();
        let (ghost, fix) = ghost_text(&mid);
        assert!(ghost.is_empty(), "a ghost would paint over the suffix");
        assert!(fix);
        assert_eq!(change_label("hel", "hello"), "hel → hello");
        let (backspaces, insert) = replacement_plan(&mid.base, &mid.replacement);
        assert_eq!(backspaces, 0);
        assert_eq!(insert, "lo");
        assert_eq!(format!("{}{}{}", "hel", insert, mid.suffix), "hello world");
    }

    #[test]
    fn change_label_names_the_edited_word_only() {
        assert_eq!(
            change_label("he dont know ", "he doesn't know "),
            "dont → doesn't"
        );
        assert_eq!(
            change_label("i went to the markt", "I went to the market."),
            "markt → market."
        );
        assert_eq!(change_label("hello ", "hello there"), "+ there");
        assert_eq!(change_label("same", "same"), "");
    }

    #[test]
    fn ghost_starts_where_the_writer_stopped() {
        // A completion of the half-typed word ghosts only what is missing, so
        // the grey line begins exactly at the caret.
        let (ghost, fix) = ghost_text(&offer("I will get ba", "I will get back to you."));
        assert_eq!(ghost, "ck to you.");
        assert!(!fix);
        let (ghost, fix) = ghost_text(&offer("hello", "hello there"));
        assert_eq!(ghost, " there");
        assert!(!fix);
    }

    #[test]
    fn rewrites_are_offered_as_a_fix_not_a_ghost() {
        // The model changed a word before the caret; appending the corrected
        // tail there would read as gibberish, so only the fix key is shown.
        let (ghost, fix) = ghost_text(&offer("i went to the markt", "I went to the market."));
        assert!(ghost.is_empty());
        assert!(fix);
        let (ghost, fix) = ghost_text(&offer("Thanks for reachng out", "Thanks for reaching out."));
        assert!(ghost.is_empty());
        assert!(fix);
    }

    #[test]
    fn phonetic_overlay_only_runs_for_the_avro_board() {
        let mut settings = crate::DesktopSettings {
            suggestion_language: "bengali".into(),
            bengali_input: "phonetic".into(),
            phonetic_typing: true,
            ..crate::DesktopSettings::default()
        };
        assert!(phonetic_active_settings(&settings));
        settings.bengali_input = "unibijoy".into();
        assert!(!phonetic_active_settings(&settings));
        settings.bengali_input = "unibijoy_old".into();
        assert!(!phonetic_active_settings(&settings));
        settings.bengali_input = "phonetic".into();
        settings.phonetic_typing = false;
        assert!(!phonetic_active_settings(&settings));
        settings.phonetic_typing = true;
        settings.suggestion_language = "english".into();
        assert!(!phonetic_active_settings(&settings));
        settings.suggestion_language = "auto".into();
        assert!(
            !phonetic_active_settings(&settings),
            "Auto must not run the Avro phonetic fix chip"
        );
    }

    #[test]
    fn phonetic_offer_replaces_the_finished_word_only() {
        let offer = finished_word_offer_with("phonetic", "tomar nam ki ", true)
            .expect("the word is finished");
        assert_eq!(offer.base, "tomar nam ki ");
        assert_eq!(offer.replacement, "tomar nam কি ");
        let (ghost, fix) = ghost_text(&offer);
        assert!(
            ghost.is_empty(),
            "no Latin text may be drawn after the caret"
        );
        assert!(fix);
    }

    #[test]
    fn phonetic_offer_waits_for_the_word_to_finish() {
        // A half-written word has no final Bengali spelling; showing anything
        // there would be transliteration at the focus point.
        assert!(finished_word_offer_with("phonetic", "tomar nam ki", true).is_none());
        assert!(finished_word_offer_with("phonetic", "tomar ", true).is_some());
        assert!(finished_word_offer_with("phonetic", "তোমার ", true).is_none());
        // Without the text up to the caret there is nothing safe to rewrite.
        assert!(finished_word_offer_with("phonetic", "tomar nam ki ", false).is_none());
    }

    #[test]
    fn phonetic_offer_treats_browser_nbsp_as_a_finished_word_boundary() {
        let offer = finished_word_offer_with("phonetic", "pore ami\u{00A0}", true)
            .expect("Chrome contenteditables use NBSP for the trailing space");
        assert_ne!(offer.replacement, offer.base);
        assert!(offer.replacement.ends_with('\u{00A0}'));
    }

    #[test]
    fn unibijoy_offer_reads_keys_positionally() {
        // Under the classic Bijoy board `dj` is ি + ক, not the phonetic
        // reading of "jd".
        let offer =
            finished_word_offer_with("unibijoy", "dj ", true).expect("the word is finished");
        assert_eq!(offer.replacement, "কি ");
        // Phonetic reads the same keys as sound, so it cannot give কি.
        let phonetic = finished_word_offer_with("phonetic", "dj ", true);
        assert!(phonetic.is_none_or(|offer| offer.replacement != "কি "));
    }

    #[test]
    fn unibijoy_old_offer_reads_keys_consonant_first() {
        let offer =
            finished_word_offer_with("unibijoy_old", "jd ", true).expect("the word is finished");
        assert_eq!(offer.replacement, "কি ");
    }

    #[test]
    fn right_arrow_keeps_the_app_identity() {
        let mut original = offer("I will send", "I will send the file.");
        original.app_id = "chrome".into();
        original.target = 42;
        let next = first_word_offer(&original).expect("there is a ghost to split");
        assert_eq!(next.app_id, "chrome");
        assert_eq!(next.target, 42);
    }

    #[test]
    fn right_arrow_takes_the_next_word_only() {
        let next = first_word_offer(&offer("I will send", "I will send the file."))
            .expect("there is a ghost to split");
        assert_eq!(next.base, "I will send");
        assert_eq!(next.replacement, "I will send the ");
        // A fix has no ghost tail, so there is nothing to take word by word.
        assert!(first_word_offer(&offer("i went to the markt", "I went to the market.")).is_none());
        // A ghost that is only spaces has no word either.
        assert!(first_word_offer(&offer("hello", "hello  ")).is_none());
    }

    #[test]
    fn rejects_a_full_rewrite_in_the_inline_ghost() {
        // The inline ghost is a continuation. A grammar rewrite belongs to the
        // explicit review action, so the ghost must not silently replace the
        // writer's line (which is what made Tab capture a different word).
        assert!(merge_ai("i went to the markt", "I went to the market.").is_none());
        assert_eq!(
            merge_ai(
                "I have reviewed the document.",
                "Thank you for your patience."
            )
            .unwrap(),
            "I have reviewed the document. Thank you for your patience."
        );
    }

    #[test]
    fn appends_a_bare_continuation() {
        let merged = merge_ai("I will send", "the file tomorrow.").unwrap();
        assert_eq!(merged, "I will send the file tomorrow.");
    }

    #[test]
    fn keeps_model_text_clean() {
        assert_eq!(
            merge_ai("hello", "  \"Hello there.\"  ").unwrap(),
            "Hello there."
        );
        assert!(merge_ai("hello", "   ").is_none());
        assert!(
            merge_ai("I will send", &"Earlier context ".repeat(80)).is_none(),
            "context echoed back as the answer must not become a rewrite"
        );
    }

    #[test]
    fn replacement_keeps_the_common_prefix() {
        let (delete, insert) = super::replacement_plan("I will send", "I will send the file.");
        assert_eq!(delete, 0);
        assert_eq!(insert, " the file.");
        let (delete, insert) =
            super::replacement_plan("I went to the markt", "I went to the market.");
        assert_eq!(delete, 1); // only the wrong "t" is removed
        assert_eq!(insert, "et.");
        let (delete, insert) = super::replacement_plan("i went", "I went");
        assert_eq!(delete, 6);
        assert_eq!(insert, "I went");
    }

    #[test]
    fn ghost_provider_failures_block_and_do_not_repeat_fallbacks() {
        let auth = ai::AiError::Auth("HTTP 401".into());
        let quota = ai::AiError::QuotaExceeded("HTTP 429 quota".into());
        let token_limit = ai::AiError::EmptyResponse {
            reason: ai::EmptyReason::TokenLimit,
            message: "budget".into(),
        };
        let network = ai::AiError::Http("connection reset".into());
        assert!(ai_ghost_failure_duration(&auth).is_some());
        assert!(ai_ghost_failure_duration(&quota).is_some());
        assert!(ai_ghost_failure_duration(&token_limit).is_some());
        assert!(ai_ghost_failure_duration(&network).is_none());
        assert!(should_stop_ai_fallback(&auth));
        assert!(should_stop_ai_fallback(&quota));
        assert!(should_stop_ai_fallback(&token_limit));
        assert!(!should_stop_ai_fallback(&network));
        assert!(!auth.is_reportable_issue());
        assert!(!quota.is_reportable_issue());
        assert!(ai::AiError::Parse("bad json".into()).is_reportable_issue());
        assert_eq!(
            ai_ghost_failure_duration(&token_limit),
            Some(Duration::from_secs(60)),
            "a reasoning/model budget miss cools down briefly, not for 30 minutes"
        );
    }

    #[test]
    fn ghost_model_chain_prefers_configured_model_and_keeps_fallback() {
        let mut config = ai::AiConfig::default();
        config.provider = ai::AiProvider::OpenCode;
        config.opencode_lane = ai::OpenCodeLane::Go;
        config.opencode_go_model = "fast-lane-model".into();
        assert_eq!(
            ghost_model_chain(&config),
            vec!["fast-lane-model".to_string(), GHOST_GO_MODEL.to_string()]
        );
        config.opencode_go_model = GHOST_GO_MODEL.into();
        assert_eq!(ghost_model_chain(&config), vec![GHOST_GO_MODEL.to_string()]);
        config.opencode_go_model.clear();
        assert_eq!(ghost_model_chain(&config), vec![GHOST_GO_MODEL.to_string()]);
        config.opencode_lane = ai::OpenCodeLane::Zen;
        config.opencode_zen_model = "zen-model".into();
        assert_eq!(ghost_model_chain(&config), vec!["zen-model".to_string()]);
    }

    #[test]
    fn missing_key_is_not_reportable() {
        let state = ai::AiError::MissingKey;
        assert!(!state.is_reportable_issue());
        assert_eq!(
            state.to_string(),
            "No API key saved. Add one below, or set LEKHOK_AI_KEY in the environment."
        );
    }

    #[test]
    fn semantic_field_classification_blocks_private_roles() {
        assert_eq!(
            classify_field_text("chrome", "Address and search bar", "", "Edit"),
            FieldKind::Normal
        );
        assert_eq!(
            classify_field_text("chrome", "Address and search bar", "", "OmniboxViewViews"),
            FieldKind::Normal
        );
        assert_eq!(
            classify_field_text("msedge", "Search or type URL", "", "Edit"),
            FieldKind::Normal
        );
        assert_eq!(
            classify_field_text("firefox", "Search or enter address", "", "Edit"),
            FieldKind::Normal
        );
        assert_eq!(
            classify_field_text("notepad", "Address and search bar", "", "Edit"),
            FieldKind::Normal
        );
        // Universal writable scope: ordinary web fields are no longer blocked
        // by broad semantic labels.
        assert_eq!(
            classify_field_text("chrome", "Website URL", "", "Edit"),
            FieldKind::Normal
        );
        assert_eq!(
            classify_field_text("chrome", "To recipients", "", "Edit"),
            FieldKind::Normal
        );
        assert_eq!(
            classify_field_text("chrome", "Subject", "", "Edit"),
            FieldKind::Normal
        );
        assert_eq!(
            classify_field_text("chrome", "Phone number", "", "Edit"),
            FieldKind::Normal
        );
        assert_eq!(
            classify_field_text("chrome", "Search", "ti6dpd", "gLFyf"),
            FieldKind::Normal
        );
        assert_eq!(
            classify_field_text("code", "Editor", "", "Edit"),
            FieldKind::Normal
        );
        assert_eq!(
            classify_field_text("chrome", "Message Body", "", "Edit"),
            FieldKind::Chat
        );
        assert_eq!(
            classify_field_text("chrome", "Message ChatGPT", "", "Edit"),
            FieldKind::Chat
        );
        assert_eq!(
            classify_field_text("chrome", "Write your prompt to Claude", "", "Edit"),
            FieldKind::Chat
        );
        assert_eq!(
            classify_field_text("notepad", "Text editor", "", "Edit"),
            FieldKind::Normal
        );
        // Policy-mandated private/financial fields remain blocked.
        for (name, expected) in [
            ("Password", FieldKind::Password),
            ("Passcode", FieldKind::Password),
            ("Passphrase", FieldKind::Password),
            ("PIN", FieldKind::Password),
            ("Enter PIN", FieldKind::Password),
            ("Card number", FieldKind::Number),
            ("Credit card", FieldKind::Number),
            ("Debit card", FieldKind::Number),
            ("CVV", FieldKind::Number),
            ("CVC", FieldKind::Number),
            ("CSC", FieldKind::Number),
            ("Security code", FieldKind::Number),
            ("One-time code", FieldKind::Number),
            ("Verification code", FieldKind::Number),
            ("OTP", FieldKind::Number),
            ("2FA code", FieldKind::Number),
            ("Recovery code", FieldKind::Number),
            ("Bank account", FieldKind::Number),
            ("Bank name", FieldKind::Number),
            ("Finance account", FieldKind::Number),
            ("Payment card", FieldKind::Number),
            ("Billing address", FieldKind::Number),
            ("Account number", FieldKind::Number),
            ("Routing number", FieldKind::Number),
            ("IBAN", FieldKind::Number),
            ("IFSC", FieldKind::Number),
            ("UPI ID", FieldKind::Number),
            ("Social security", FieldKind::Number),
            ("SSN", FieldKind::Number),
            ("Tax ID", FieldKind::Number),
            ("API key", FieldKind::Number),
            ("Access token", FieldKind::Number),
            ("Secret key", FieldKind::Number),
            ("Private key", FieldKind::Number),
            ("Seed phrase", FieldKind::Number),
        ] {
            let kind = classify_field_text("chrome", name, "", "Edit");
            assert_eq!(kind, expected, "{name} must stay a policy block");
            assert!(kind.is_sensitive(), "{name} must stay sensitive");
        }
    }

    #[test]
    fn value_field_keeps_useful_preceding_context() {
        let earlier = "Thank you for the update. ".repeat(20);
        let line = "I will send the details tomorrow.";
        let value = format!("{earlier}{line}");
        let context = preceding_value_context(&value, line);
        assert!(context.chars().count() >= 100);
        assert!(context.starts_with("Thank you"));
        assert!(!context.contains(line));
    }

    #[test]
    fn ghost_keys_map_to_windows_virtual_codes() {
        assert_eq!(KeyBinding::parse("tab").vk, 0x09);
        assert_eq!(KeyBinding::parse("enter").vk, 0x0D);
        assert_eq!(KeyBinding::parse("right").vk, 0x27);
        assert_eq!(KeyBinding::parse("esc").vk, 0x1B);
        assert_eq!(KeyBinding::parse("backtick").vk, 0xC0);
        // "none" and an unknown name disable the action instead of guessing.
        assert_eq!(KeyBinding::parse("none").encode(), 0);
        assert_eq!(KeyBinding::parse("f13").encode(), 0);
        assert_eq!(KeyBinding::parse("right").label(), "→");
        assert_eq!(KeyBinding::parse("alt+right").label(), "Alt+→");
        assert_eq!(KeyBinding::parse("none").label(), "None");
    }

    #[test]
    fn modifier_chords_are_distinct_and_match_exactly() {
        let cycle = KeyBinding::parse("alt+right");
        assert!(cycle.matches(0x27, false, true, false));
        assert!(!cycle.matches(0x27, false, false, false));
        assert!(!cycle.matches(0x27, true, true, false));
        assert!(!cycle.matches(0x27, false, true, true));
        // A plain Right must not fire the Alt+Right cycle binding.
        assert_ne!(binding_id("right"), binding_id("alt+right"));
        let chord = KeyBinding::parse("ctrl+shift+tab");
        assert_eq!(chord.label(), "Ctrl+Shift+Tab");
        assert_eq!(binding_id(&chord.label()), chord.encode());
    }

    #[test]
    fn key_choices_normalize_and_fall_back() {
        assert_eq!(
            normalize_key_choice("Shift+Tab", ACCEPT_KEY_CHOICES, "tab"),
            "shift+tab"
        );
        assert_eq!(
            normalize_key_choice("f13", ACCEPT_KEY_CHOICES, "tab"),
            "tab"
        );
        assert_eq!(
            normalize_key_choice("ctrl+right", WORD_KEY_CHOICES, "right"),
            "ctrl+right"
        );
        assert_eq!(
            normalize_key_choice("alt+right", CYCLE_KEY_CHOICES, "alt+right"),
            "alt+right"
        );
        assert_eq!(
            normalize_key_choice("shift+esc", DISMISS_KEY_CHOICES, "esc"),
            "shift+esc"
        );
        assert!(KeyBinding::parse("ctrl+alt+g").matches(0x47, true, true, false));
        assert!(KeyBinding::parse("ctrl+alt+f12").matches(0x7B, true, true, false));
    }

    #[test]
    fn window_context_joins_the_model_reference() {
        let field = FocusedField {
            line: "Please review".into(),
            selection: None,
            context: "Earlier paragraph".into(),
            window_context: "Quoted thread text".into(),
            suffix: String::new(),
            whole_text: None,
            whole_text_too_long: false,
            caret: None,
            target: 1,
            app_id: "notepad".into(),
            window_title: String::new(),
            field_kind: FieldKind::Normal,
            font_px: 15.0,
            font_style: FontStyle::default(),
            dark: false,
            writable: true,
            exact: true,
            apply_path: ApplyPath::Unknown,
        };
        let reference = ai_reference(&field);
        assert!(reference.contains("Earlier paragraph"));
        assert!(reference.contains("Quoted thread text"));
        assert!(!reference.contains("Please review"));
    }

    #[test]
    fn automatic_reference_excludes_window_context() {
        let field = FocusedField {
            line: "Please review".into(),
            selection: None,
            context: "Earlier paragraph".into(),
            window_context: "Quoted thread text".into(),
            suffix: String::new(),
            whole_text: None,
            whole_text_too_long: false,
            caret: None,
            target: 1,
            app_id: "notepad".into(),
            window_title: String::new(),
            field_kind: FieldKind::Normal,
            font_px: 15.0,
            font_style: FontStyle::default(),
            dark: false,
            writable: true,
            exact: true,
            apply_path: ApplyPath::Unknown,
        };
        let automatic = automatic_ai_reference(&field);
        assert!(automatic.contains("Earlier paragraph"));
        assert!(!automatic.contains("Quoted thread text"));
        assert!(!automatic.contains("Please review"));
        // Explicit caret-menu actions and the Settings preview keep opt-in
        // window context as reference text.
        assert!(ai_reference(&field).contains("Quoted thread text"));
    }

    #[test]
    fn parallel_proofread_keeps_local_fixes_and_drops_overlapping_ai_only() {
        let local = offer("teh cat sat", "the cat sat");
        let overlapping =
            super::proofread_offers("teh cat sat", "", "the cat sat", true, "notepad", 1);
        let separate =
            super::proofread_offers("teh cat sat", "", "teh cat set", true, "notepad", 1);
        assert_eq!(overlapping.len(), 1);
        assert_eq!(separate.len(), 1);
        assert!(
            retain_non_overlapping_ai_fixes(std::slice::from_ref(&local), overlapping).is_empty()
        );
        let kept = retain_non_overlapping_ai_fixes(&[local], separate);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].replacement, "teh cat set");
    }

    #[test]
    fn busy_starts_at_request_begin_and_window_repaints_do_not_cancel() {
        let source = include_str!("assist.rs").replace("\r\n", "\n");
        let production = &source[..source.rfind("mod tests {").unwrap_or(source.len())];
        // Window-context-only repaint must not cancel in-flight ghost/proofread.
        let window_block = source
            .split("if window_changed {")
            .nth(1)
            .expect("window_changed block");
        let window_block = &window_block[..window_block.len().min(600)];
        assert!(!window_block.contains("ai_cancel"));
        assert!(!window_block.contains("proofread_cancel"));
        assert!(!window_block.contains("clear_offer_keep_window"));
        assert!(!production.contains("fresh.window_context !="));
        assert!(production.contains("window context changed; active suggestion kept"));
        // Busy guard begins before the model call starts in both lanes.
        let ai_stack = source
            .split("fn maybe_ai_with(")
            .nth(1)
            .and_then(|rest| rest.split("fn maybe_proofread(").next())
            .expect("maybe_ai_with body");
        let guard_at = ai_stack
            .find("let _busy = AiBusyGuard::begin();")
            .expect("ghost busy guard");
        let run_at = ai_stack.find("let result = run_ai(").expect("ghost run_ai");
        assert!(guard_at < run_at);
        let proof_stack = source
            .split("fn maybe_proofread(")
            .nth(1)
            .and_then(|rest| rest.split("fn assist_instruction(").next())
            .expect("maybe_proofread body");
        let proof_guard = proof_stack
            .find("let _busy = AiBusyGuard::begin();")
            .expect("proofread busy guard");
        let proof_call = proof_stack
            .find("run_proofread_ai(")
            .expect("proofread fast call");
        assert!(proof_guard < proof_call);
        assert!(proof_stack.contains("ProofreadBusyGuard"));
    }

    #[test]
    fn caret_modes_have_distinct_instructions() {
        assert!(caret_instruction("extend").contains("Continue the text"));
        assert!(caret_instruction("friendly").contains("friendly"));
        assert!(caret_instruction("professional").contains("professional"));
        assert!(caret_instruction("concise").contains("shorter"));
        assert!(caret_instruction("rephrase").contains("Rephrase"));
        assert!(caret_instruction("neutral").contains("neutral"));
        assert!(caret_is_continuation("extend"));
        assert!(!caret_is_continuation("neutral"));
        assert!(!caret_is_continuation("rephrase"));
    }

    #[test]
    fn clipboard_fallback_requires_an_empty_line() {
        assert!(clipboard_fallback_allowed(""));
        assert!(clipboard_fallback_allowed("   \t"));
        assert!(!clipboard_fallback_allowed("hello"));
        assert!(!clipboard_fallback_allowed(" hello "));
    }

    #[test]
    fn clipboard_text_is_trimmed_and_bounded_by_chars() {
        let long = "ক".repeat(CLIPBOARD_MAX_CHARS + 25);
        let bounded = bound_clipboard_text(&format!("  {long}  "));
        assert_eq!(bounded.chars().count(), CLIPBOARD_MAX_CHARS);
        assert!(bounded.chars().all(|character| character == 'ক'));
        assert_eq!(bound_clipboard_text("  hello\nworld  "), "hello\nworld");
    }

    #[test]
    fn ghost_metrics_count_and_compute_percentiles() {
        let mut metrics = GhostMetrics::default();
        metrics.record_shown("notepad");
        metrics.record_shown("notepad");
        metrics.record_accepted("notepad");
        metrics.record_word_accepted();
        metrics.record_dismissed();
        for ms in [10, 20, 30, 40, 50, 60] {
            metrics.record_first_token(ms);
        }
        let snapshot = metrics.snapshot();
        assert_eq!(snapshot.shown, 2);
        assert_eq!(snapshot.accepted, 1);
        assert_eq!(snapshot.word_accepted, 1);
        assert_eq!(snapshot.dismissed, 1);
        assert!((snapshot.acceptance_rate - 0.5).abs() < f64::EPSILON);
        assert_eq!(snapshot.first_token_samples, 6);
        assert_eq!(snapshot.first_token_p50_ms, 40);
        assert_eq!(snapshot.first_token_p95_ms, 60);
        assert_eq!(snapshot.apps.len(), 1);
        assert_eq!(snapshot.apps[0].app_id, "notepad");
        assert_eq!(snapshot.apps[0].shown, 2);
        assert_eq!(snapshot.apps[0].accepted, 1);
    }

    #[test]
    fn app_gate_supports_explicit_and_all_apps_modes() {
        let explicit = crate::DesktopSettings {
            suggest_all_apps: false,
            enabled_apps: vec!["notepad".to_string(), "slack".to_string()],
            ..crate::DesktopSettings::default()
        };
        assert!(crate::app_enabled_in_settings(&explicit, " notepad "));
        assert!(crate::app_enabled_in_settings(&explicit, "SLACK"));
        assert!(!crate::app_enabled_in_settings(&explicit, "winword"));
        assert!(!crate::app_enabled_in_settings(&explicit, ""));

        let all = crate::DesktopSettings {
            suggest_all_apps: true,
            disabled_apps: vec!["winword".to_string()],
            ..crate::DesktopSettings::default()
        };
        assert!(crate::app_enabled_in_settings(&all, "notepad"));
        assert!(!crate::app_enabled_in_settings(&all, "WINWORD"));
        assert!(!crate::app_enabled_in_settings(&all, ""));
    }

    #[test]
    fn continuation_merge_accepts_a_pure_next_phrase() {
        assert_eq!(
            merge_ai("The report is", "ready."),
            Some("The report is ready.".to_string())
        );
        assert_eq!(
            merge_ai("The report is", "The report is ready."),
            Some("The report is ready.".to_string())
        );
        assert_eq!(
            merge_ai("The report is", "is ready."),
            Some("The report is ready.".to_string())
        );
        assert_eq!(merge_ai("The report is", "The report is"), None);
        assert_eq!(merge_ai("This is a test", "This is a corrected test"), None);
    }

    #[test]
    fn panel_closes_only_when_another_app_takes_the_foreground() {
        assert!(!menu_target_lost(123, Some(123)));
        assert!(!menu_target_lost(123, Some(std::process::id())));
        assert!(!menu_target_lost(0, Some(999)));
        assert!(!menu_target_lost(123, None));
        assert!(menu_target_lost(123, Some(999)));
    }

    #[test]
    fn finished_sentences_are_extracted_and_guarded() {
        assert_eq!(
            last_finished_sentence("Thanks. I will send the report tomorrow."),
            Some("I will send the report tomorrow.")
        );
        assert_eq!(
            last_finished_sentence("আমি কাল রিপোর্ট পাঠাব।"),
            Some("আমি কাল রিপোর্ট পাঠাব।")
        );
        assert_eq!(last_finished_sentence("no terminator here"), None);
        assert_eq!(
            learning_candidate(
                "Thanks. I will send the report",
                "Thanks. I will send the report tomorrow."
            )
            .as_deref(),
            Some("I will send the report tomorrow.")
        );
        // Static text on focus, no growth, or a mid-line move must not learn.
        assert_eq!(
            learning_candidate("", "I will send the report tomorrow."),
            None
        );
        assert_eq!(
            learning_candidate(
                "I will send the report tomorrow.",
                "I will send the report tomorrow."
            ),
            None
        );
        assert_eq!(
            learning_candidate("unrelated text", "I will send the report tomorrow."),
            None
        );
        // Too short, a link, an address and a long token are refused.
        assert_eq!(learning_candidate("I", "Hi."), None);
        assert_eq!(
            learning_candidate("See", "See https://example.com for the details."),
            None
        );
        assert_eq!(
            learning_candidate("Mail", "Mail me at person@example.com today."),
            None
        );
        assert_eq!(
            learning_candidate("Card", "Card 4111 1111 1111 1111 is ready."),
            None
        );
    }

    #[test]
    fn learning_candidate_respects_the_length_cap() {
        let long = format!("Start. {} done.", "word ".repeat(70));
        assert_eq!(learning_candidate("Start.", &long), None);
    }

    #[test]
    fn accepted_suggestion_is_not_learned_as_typed_text() {
        let replacement = "I have reviewed the document.";
        assert!(accepted_line_matches(
            "notepad",
            replacement,
            "notepad",
            replacement
        ));
        assert!(accepted_line_matches(
            "notepad",
            "I have reviewed the document. Please",
            "notepad",
            replacement
        ));
        assert!(!accepted_line_matches(
            "chrome",
            replacement,
            "notepad",
            replacement
        ));
        assert!(!accepted_line_matches(
            "notepad",
            "A different sentence.",
            "notepad",
            replacement
        ));
    }

    #[test]
    fn ghost_mode_label_reflects_style_and_length() {
        assert_eq!(ghost_mode_label("professional", "medium"), "formal");
        assert_eq!(ghost_mode_label("friendly", "medium"), "friendly");
        assert_eq!(ghost_mode_label("concise", "short"), "concise");
        assert_eq!(ghost_mode_label("neutral", "long"), "extended");
        assert_eq!(ghost_mode_label("neutral", "medium"), "neutral");
    }

    #[test]
    fn caret_icon_sits_above_the_caret() {
        let caret = RECT {
            left: 100,
            top: 200,
            right: 100,
            bottom: 220,
        };
        assert_eq!(caret_icon_anchor(caret, Dpi::STANDARD), Point::new(68, 184));
        let scaled = Dpi::new(192).unwrap();
        assert_eq!(caret_icon_anchor(caret, scaled), Point::new(36, 168));
    }

    #[test]
    fn language_choice_reaches_the_ghost_request() {
        assert_eq!(language_from_name("english"), Language::English);
        assert_eq!(language_from_name("bengali"), Language::Bengali);
        assert_eq!(language_from_name("auto"), Language::Auto);
        assert_eq!(language_from_name("anything else"), Language::Auto);
    }

    #[test]
    fn length_setting_changes_the_model_instruction() {
        assert!(assist_instruction("short", "neutral").contains("five words"));
        assert!(assist_instruction("medium", "neutral").contains("one short sentence"));
        assert!(assist_instruction("long", "neutral").contains("short paragraph"));
        assert!(assist_instruction("long", "neutral").contains("four sentences"));
        assert_eq!(
            assist_instruction("unknown", "neutral"),
            assist_instruction("medium", "neutral")
        );
        assert!(assist_instruction("medium", "professional").contains("professional"));
        assert!(assist_instruction("medium", "friendly").contains("friendly"));
        assert!(!assist_instruction("medium", "neutral").contains("tone"));
    }

    #[test]
    fn ghost_instruction_is_correction_aware_and_never_forbids_correction() {
        let instruction = assist_instruction("short", "neutral");
        assert!(instruction.contains("Fix only clear spelling, grammar and punctuation errors"));
        assert!(instruction.contains("keeping names, numbers, URLs"));
        assert!(instruction.contains("complete corrected and continued Text"));
        assert!(!instruction.contains("Do not correct"));
        // The automatic ghost uses the correction-aware Assist action.
        let source = include_str!("assist.rs").replace("\r\n", "\n");
        let run_ai = source
            .split("fn run_ai(")
            .nth(1)
            .and_then(|rest| rest.split("fn merge_ai(").next())
            .expect("run_ai body");
        assert!(run_ai.contains("action: AiAction::Assist"));
        assert!(!run_ai.contains("action: AiAction::Continue"));
        assert!(source.contains("let Some(analysis) = analyze_assist(&base, &raw)"));
    }

    #[test]
    fn analyze_assist_returns_span_fixes_and_a_corrected_text_continuation() {
        let analysis = analyze_assist(
            "i went to the markt ",
            "I went to the market. We can meet tomorrow.",
        )
        .expect("analysis");
        assert_eq!(analysis.corrected_base, "I went to the market. ");
        assert_eq!(analysis.edits.len(), 2);
        assert_eq!(analysis.edits[1].replacement, "market.");
        assert_eq!(
            analysis.merged.as_deref(),
            Some("I went to the market. We can meet tomorrow.")
        );
        assert_eq!(analysis.continuation, " We can meet tomorrow.");

        // A continuation without terminal punctuation gets the same sentence
        // punctuation the preview will show and Tab will insert.
        let merged = analyze_assist("I will send", "I will send the file").expect("analysis");
        assert_eq!(merged.merged.as_deref(), Some("I will send the file."));
        assert_eq!(merged.continuation, " the file.");
    }

    #[test]
    fn analyze_assist_accepts_pure_continuation_and_correction_only() {
        let pure = analyze_assist("The report is", "The report is ready.").expect("pure");
        assert!(pure.edits.is_empty());
        assert_eq!(pure.corrected_base, "The report is");
        assert_eq!(pure.merged.as_deref(), Some("The report is ready."));
        assert_eq!(pure.continuation, " ready.");

        // Correction only: no continuation offer, only the fix chip(s).
        let fix_only = analyze_assist("I recieve teh note", "I receive the note").expect("fix");
        assert_eq!(fix_only.edits.len(), 2);
        assert_eq!(fix_only.corrected_base, "I receive the note");
        assert!(fix_only.merged.is_none());
        assert!(fix_only.continuation.is_empty());
    }

    #[test]
    fn analyze_assist_falls_back_to_a_bare_continuation_and_rejects_rewrites() {
        // Models that ignore the echo request still supply a usable continuation.
        let bare = analyze_assist("The report is", "ready by Friday.").expect("bare");
        assert!(bare.edits.is_empty());
        assert_eq!(
            bare.merged.as_deref(),
            Some("The report is ready by Friday.")
        );
        assert_eq!(bare.continuation, " ready by Friday.");

        // A full rewrite is refused; Tier 0 stays in charge.
        assert!(analyze_assist("i went to the markt", "I visited the store today.").is_none());
        // A token split that would misalign span edits is refused.
        assert!(analyze_assist("dont stop", "do not stop now.").is_none());
        assert!(analyze_assist("hello", "hello").is_none());
    }

    #[test]
    fn delete_progress_classifies_partial_chunks_without_resending_blindly() {
        // A chunk is only complete when the field reaches the expected length
        // for the chunk just sent; anything shorter is over-deletion, anything
        // longer is still pending until the per-chunk timeout marks it stalled.
        assert_eq!(delete_progress(20, 20, false), DeleteProgress::Applied);
        assert_eq!(delete_progress(23, 20, false), DeleteProgress::Pending);
        assert_eq!(delete_progress(23, 20, true), DeleteProgress::Stalled);
        assert_eq!(delete_progress(18, 20, false), DeleteProgress::OverDeleted);
        assert_eq!(delete_progress(3, 3, true), DeleteProgress::Applied);
    }

    #[test]
    fn accept_pauses_assist_reads_and_deletes_in_verified_chunks() {
        let source = include_str!("assist.rs").replace("\r\n", "\n");
        assert!(source.contains("if ACCEPTING.load(Ordering::SeqCst) {"));
        assert!(source.contains("let _accepting = AcceptingGuard::begin();"));
        let delete = source
            .split("fn delete_for_accept(")
            .nth(1)
            .and_then(|rest| rest.split("\n#[cfg(test)]").next())
            .expect("delete_for_accept body");
        assert!(delete.contains("let chunk = remaining.min(3);"));
        assert!(delete.contains("delete_progress(current, want, timed_out)"));
    }

    #[test]
    fn assist_token_budgets_are_bounded_and_length_aware() {
        let short = ghost_token_budget("The report is", "short");
        let medium = ghost_token_budget("The report is", "medium");
        let long = ghost_token_budget("The report is", "long");
        assert!(short < medium && medium < long);
        assert!(short >= 32 && long <= GHOST_MAX_TOKENS);
        assert!(ghost_token_budget(&"word ".repeat(200), "long") <= GHOST_MAX_TOKENS);
        assert_eq!(proofread_token_budget("The report is"), 96);
        assert!(proofread_token_budget(&"a ".repeat(600)) <= PROOFREAD_MAX_TOKENS);
        assert_eq!(
            proofread_token_budget(&"a".repeat(4000)),
            PROOFREAD_MAX_TOKENS
        );

        // Cloud requests keep the reasoning-safe ceilings; only local packs
        // use the line-sized budgets.
        let source = include_str!("assist.rs").replace("\r\n", "\n");
        assert!(source.contains(".min(GHOST_MAX_TOKENS)"));
        assert!(source.contains(".min(PROOFREAD_MAX_TOKENS)"));
        assert!(source.contains("let local_tokens = ghost_token_budget(base, length);"));
        assert!(
            source.contains("let token_budget = proofread_token_budget(&request.text) as usize;")
        );
    }

    #[test]
    fn per_app_style_lookup_is_case_insensitive_and_defaults_neutral() {
        let mut styles = BTreeMap::new();
        styles.insert("chrome".to_string(), "concise".to_string());
        assert_eq!(style_for_app(&styles, " CHROME "), "concise");
        assert_eq!(style_for_app(&styles, "notepad"), "neutral");
        assert_eq!(style_for_app(&styles, ""), "neutral");
    }

    #[test]
    fn continuation_clamps_on_a_word_boundary() {
        let base = "I will send";
        let long = format!("{base} {}", "the very long line ".repeat(40));
        let clamped = clamp_continuation(base, &long, 80);
        assert!(clamped.starts_with(base));
        assert!(clamped.chars().count() <= base.chars().count() + 80);
        assert!(!clamped.ends_with(' '));
        // Nothing is cut mid-word: the tail ends with a whole token.
        let tail = clamped.strip_prefix(base).unwrap().trim();
        assert!(tail.split_whitespace().all(|word| !word.is_empty()));
        assert!(long.starts_with(&clamped));
        // A rewrite of earlier text is never truncated into a wrong sentence.
        assert_eq!(
            clamp_continuation("i went", "I went to the market.", 4),
            "I went to the market."
        );
        // Short text is returned unchanged.
        assert_eq!(
            clamp_continuation("hello", "hello there", 80),
            "hello there"
        );
    }

    #[test]
    fn ghost_length_modes_are_ordered() {
        assert!(ghost_char_limit("short") < ghost_char_limit("medium"));
        assert!(ghost_char_limit("medium") < ghost_char_limit("long"));
        assert_eq!(ghost_char_limit("unknown"), ghost_char_limit("medium"));
    }

    #[test]
    fn host_font_values_are_sanitised_for_css() {
        assert_eq!(sanitize_font_family("  Calibri "), "Calibri");
        assert_eq!(sanitize_font_family(""), "");
        assert_eq!(sanitize_font_family("Segoe UI; color: red"), "");
        assert_eq!(sanitize_font_family("a\"b"), "");
        assert_eq!(sanitize_font_weight(700.0), 700);
        assert_eq!(sanitize_font_weight(450.0), 500);
        assert_eq!(sanitize_font_weight(0.0), 400);
        assert_eq!(sanitize_font_weight(1200.0), 400);
        // UIA points become CSS pixels; out-of-range sizes are ignored.
        assert_eq!(font_px_from_points(12.0), Some(16.0));
        assert_eq!(font_px_from_points(4.0), None);
        assert_eq!(font_px_from_points(96.0), None);
    }

    #[test]
    fn host_font_units_are_calibrated_per_provider() {
        let word = super::uia_font_size_px("winword", "Edit", 11.0).unwrap();
        assert!((word - 14.666_666_666_666_666).abs() < 1e-9);
        // Live Chrome probing showed a CSS 16px field reports 12pt over UIA.
        assert_eq!(
            super::uia_font_size_px("chrome", "Chrome_WidgetWin_1", 12.0),
            Some(16.0)
        );
        assert_eq!(
            super::uia_font_size_px("opencode-desktop", "RuneWindow", 12.0),
            Some(16.0)
        );
        let notepad = super::uia_font_size_px("notepad", "Edit", 10.0).unwrap();
        assert!((notepad - 13.333_333_333_333_334).abs() < 1e-9);
        assert_eq!(super::uia_font_size_px("chrome", "", 0.0), None);
        // Unknown hosts stay on the UIA spec (points).
        assert_eq!(
            super::uia_font_size_px("myapp", "TextBox", 12.0),
            Some(16.0)
        );
    }

    #[test]
    fn line_height_fallback_stays_reasonable() {
        let fallback = super::line_height_css(None, 16.0);
        assert!((fallback - 21.6).abs() < 1e-6);
        let rect = RECT {
            left: 0,
            top: 0,
            right: 1,
            bottom: 24,
        };
        let from_rect = super::line_height_css(Some(rect), 16.0);
        assert!((from_rect - 24.0).abs() < 0.01);
    }

    #[test]
    fn prose_guard_blocks_links_addresses_and_identifiers() {
        assert!(prose_has_sensitive_data("see https://example.com/x"));
        assert!(prose_has_sensitive_data("open www.example.com"));
        assert!(prose_has_sensitive_data("mail me at ripon@example.com"));
        assert!(prose_has_sensitive_data("card 4111 1111 1111 1111"));
        assert!(prose_has_sensitive_data(
            "token ghp_0123456789abcdefghijklmnopqrstuvwxyz"
        ));
        assert!(!prose_has_sensitive_data("ami bhalo achhi"));
        assert!(!prose_has_sensitive_data("dont forget the meeting at 5"));
        assert!(!prose_has_sensitive_data("call @someone about the notes"));
    }

    #[test]
    fn phonetic_accept_deletes_the_latin_tail_before_typing_bengali() {
        // The whole Latin token and the space after it are removed, then the
        // Bengali spelling (with the space) is typed. If the backspaces were
        // skipped, Notepad would end up with `kiকি` instead of `কি`.
        let (delete, insert) = super::replacement_plan("tomar nam ki ", "tomar nam কি ");
        assert_eq!(delete, 3);
        assert_eq!(insert, "কি ");
    }

    #[test]
    fn learning_delta_waits_for_a_completed_word_boundary() {
        assert_eq!(learning_delta("", "hel"), None);
        assert_eq!(
            learning_delta("", "hello world"),
            Some(("hello".to_string(), "hello ".to_string()))
        );
        assert_eq!(
            learning_delta("hello ", "hello world."),
            Some(("world.".to_string(), "hello world.".to_string()))
        );
        assert_eq!(learning_delta("hello ", "hello "), None);
        assert_eq!(
            learning_delta("hello ", "hello there "),
            Some(("there".into(), "hello there ".into()))
        );
        assert_eq!(learning_delta("hello ", "hello there"), None);
    }

    #[test]
    fn local_accept_learning_uses_the_completed_word_not_the_model() {
        assert_eq!(
            local_accept_learning_text(&offer("I will get ba", "I will get back")),
            Some("back".to_string())
        );
        assert_eq!(
            local_accept_learning_text(&offer("Hello ", "Hello world")),
            Some("world".to_string())
        );
        assert_eq!(
            local_accept_learning_text(&offer("Hello", "Hello there")),
            Some("there".to_string())
        );
        let mut ai = offer("Hello ", "Hello world");
        ai.origin = OfferOrigin::Ai;
        assert_eq!(local_accept_learning_text(&ai), None);
        // A correction is not new vocabulary.
        assert_eq!(local_accept_learning_text(&offer("teh ", "the ")), None);
    }

    #[test]
    fn writable_evidence_is_conservative_and_readonly_wins() {
        let resolve = |native, value, text, password| {
            resolve_writable(WritableEvidence {
                password,
                native_read_only: native,
                value_read_only: value,
                text_read_only: text,
            })
        };
        // Unknown/static/ambiguous surfaces are not writable.
        let unknown = resolve(None, None, None, false);
        assert!(!unknown.writable);
        assert_eq!(unknown.reason, "writable-unknown");
        // Positive evidence from any source grants writability.
        assert!(resolve(Some(false), None, None, false).writable);
        assert!(resolve(None, Some(false), None, false).writable);
        assert!(resolve(None, None, Some(false), false).writable);
        // An explicit read-only signal from any source always wins.
        assert!(!resolve(Some(true), Some(false), Some(false), false).writable);
        assert!(!resolve(None, Some(true), Some(false), false).writable);
        assert!(!resolve(None, Some(false), Some(true), false).writable);
        // Password fields are never writable even with other positive signals.
        let password = resolve(Some(false), Some(false), Some(false), true);
        assert!(!password.writable);
        assert_eq!(password.reason, "password-field");
        // An actively focused, enabled edit-like control with no IsReadOnly
        // signal gets the fallback, but explicit read-only still always wins.
        let resolve_active = |native, value, text, password, active| {
            resolve_writable_with_active_edit(
                WritableEvidence {
                    password,
                    native_read_only: native,
                    value_read_only: value,
                    text_read_only: text,
                },
                active,
            )
        };
        let fallback = resolve_active(None, None, None, false, true);
        assert!(fallback.writable);
        assert_eq!(fallback.reason, "editable-control");
        assert!(!resolve_active(None, None, None, false, false).writable);
        for (native, value, text) in [
            (Some(true), None, None),
            (None, Some(true), None),
            (None, None, Some(true)),
            (Some(true), Some(false), Some(false)),
        ] {
            let decision = resolve_active(native, value, text, false, true);
            assert!(!decision.writable);
            assert_eq!(decision.reason, "read-only-field");
        }
        let password_fallback = resolve_active(None, None, None, true, true);
        assert!(!password_fallback.writable);
        assert_eq!(password_fallback.reason, "password-field");
    }

    #[test]
    fn explicit_meaning_capture_allows_readable_views_but_automatic_paths_require_writable() {
        let source = include_str!("assist.rs").replace("\r\n", "\n");
        let start = source
            .find("pub(crate) fn read_meaning_surface()")
            .expect("meaning capture");
        let end = source[start..]
            .find("fn send_ctrl_c()")
            .map(|offset| start + offset)
            .expect("meaning capture end");
        let surface = &source[start..end];
        let metadata = surface
            .find("read_meaning_metadata()")
            .expect("metadata gate");
        let selection = surface
            .find("read_selection_field()")
            .expect("UIA selection");
        let clipboard = surface
            .find("clipboard_copy_selection_bounded(metadata.pid)")
            .expect("clipboard fallback");
        let caret = surface
            .find("read_focused_field_for_meaning()")
            .expect("caret fallback");
        assert!(metadata < selection && selection < clipboard && clipboard < caret);
        assert!(surface.contains("foreground_scintilla_selection(&metadata)"));
        assert!(!surface.contains("read_caret_surface("));
        assert!(!surface.contains("read_focused_field()"));
        assert!(surface.contains("PrivacyPolicy::default().app_blocked"));
        assert!(surface.contains("field_kind.is_sensitive()"));
        // Automatic icon/ghost/menu readers keep their writable evidence.
        assert!(source.contains("if !surface_writable {\n        return None;"));
        assert!(source.contains("if require_writable && !access.writable"));
        assert!(source.contains("let field = read_focused_field_inner(false, true, true)?;"));
        assert!(source.contains("let mut field = read_focused_field_inner(true, true, true)?;"));
        assert!(source.contains("fn read_focused_field_poll()"));
        assert!(source.contains("fn wait_for_shortcut_key_release()"));
        assert!(source.contains("std::thread::sleep(Duration::from_millis(120));"));
        assert!(source.contains("if foreground_process_id() != Some(expected_pid)"));
        assert!(source.contains("let sent = send_ctrl_c().is_ok();"));
        assert!(source.contains("fn foreground_scintilla_selection("));
        assert!(source.contains("fn read_scintilla_selection_text("));
    }

    #[test]
    fn menu_field_from_surface_preserves_read_only_selection() {
        let surface = CaretSurface {
            caret: RECT {
                left: 0,
                top: 0,
                right: 10,
                bottom: 10,
            },
            app_id: "chrome".into(),
            field_kind: FieldKind::Normal,
            dark: false,
            selection: Some("selected text".into()),
            target: 5,
            writable: false,
        };
        let field = menu_field_from_surface(&surface);
        assert!(!field.writable);
        assert_eq!(field.selection.as_deref(), Some("selected text"));
    }

    #[test]
    fn pending_result_cannot_apply_after_writable_state_changes() {
        let field = FocusedField {
            line: String::new(),
            selection: Some("read only".into()),
            context: String::new(),
            window_context: String::new(),
            suffix: String::new(),
            whole_text: None,
            whole_text_too_long: false,
            caret: None,
            target: 21,
            app_id: "chrome".into(),
            window_title: String::new(),
            field_kind: FieldKind::Normal,
            font_px: 15.0,
            font_style: FontStyle::default(),
            dark: false,
            writable: true,
            exact: true,
            apply_path: ApplyPath::UiaText,
        };
        let pending = PendingMenuResult {
            field: field.clone(),
            action: PendingMenuAction::Selection {
                selected: "read only".into(),
                replacement: "read-only".into(),
            },
            preview: "read-only".into(),
        };
        assert!(field_matches_pending(&field, &pending));
        let read_only = FocusedField {
            writable: false,
            ..field
        };
        assert!(!field_matches_pending(&read_only, &pending));
    }

    #[test]
    fn pending_result_validation_checks_selection_and_whole_field_identity() {
        let field = FocusedField {
            line: String::new(),
            selection: Some("hello world".into()),
            context: String::new(),
            window_context: String::new(),
            suffix: String::new(),
            whole_text: None,
            whole_text_too_long: false,
            caret: None,
            target: 7,
            app_id: "chrome".into(),
            window_title: String::new(),
            field_kind: FieldKind::Normal,
            font_px: 15.0,
            font_style: FontStyle::default(),
            dark: false,
            writable: true,
            exact: true,
            apply_path: ApplyPath::UiaText,
        };
        let pending = PendingMenuResult {
            field: field.clone(),
            action: PendingMenuAction::Selection {
                selected: "hello world".into(),
                replacement: "hi".into(),
            },
            preview: "hi".into(),
        };
        assert!(field_matches_pending(&field, &pending));
        let mut changed = field.clone();
        changed.selection = Some("hello there".into());
        assert!(!field_matches_pending(&changed, &pending));

        let whole_field = FocusedField {
            line: "Second line".into(),
            selection: None,
            suffix: String::new(),
            whole_text: Some("First line\nSecond line".into()),
            app_id: "notepad".into(),
            target: 9,
            ..field
        };
        let whole_pending = PendingMenuResult {
            field: whole_field.clone(),
            action: PendingMenuAction::WholeField {
                original: "First line\nSecond line".into(),
                replacement: "First line\nSecond line, polished.".into(),
            },
            preview: "First line\nSecond line, polished.".into(),
        };
        assert!(field_matches_pending(&whole_field, &whole_pending));
        let mut changed_line = whole_field.clone();
        changed_line.line = "Second line changed".into();
        assert!(
            field_matches_pending(&changed_line, &whole_pending),
            "line-only edits do not change the validated whole-field snapshot"
        );
        let mut changed_whole = whole_field.clone();
        changed_whole.whole_text = Some("First line\nSecond line changed".into());
        assert!(!field_matches_pending(&changed_whole, &whole_pending));
        let mut selected_whole = whole_field.clone();
        selected_whole.selection = Some("Second".into());
        assert!(!field_matches_pending(&selected_whole, &whole_pending));
        let unreadable = FocusedField {
            whole_text: None,
            ..whole_field
        };
        assert!(!field_matches_pending(&unreadable, &whole_pending));
    }

    #[test]
    fn surface_apply_path_marks_scintilla_and_keeps_unknown_copy_only() {
        assert_eq!(
            surface_apply_path(true, 77),
            ApplyPath::Scintilla { hwnd: 77 }
        );
        assert_eq!(surface_apply_path(false, 77), ApplyPath::Unknown);
        // A Scintilla surface with no selection is exact (whole-field apply is
        // safe through Scintilla messages); an unknown surface is not.
        assert!(surface_exact_flag(false, ApplyPath::Scintilla { hwnd: 77 }));
        assert!(!surface_exact_flag(false, ApplyPath::Unknown));
        assert!(surface_exact_flag(true, ApplyPath::Unknown));
        assert_eq!(ApplyPath::Scintilla { hwnd: 3 }.label(), "scintilla");
        assert_eq!(ApplyPath::Unknown.label(), "unknown");
    }

    #[test]
    fn menu_apply_requires_a_known_path_for_whole_field_only() {
        let mut field = FocusedField {
            line: String::new(),
            selection: None,
            context: String::new(),
            window_context: String::new(),
            suffix: String::new(),
            whole_text: Some("Their going to the park".into()),
            whole_text_too_long: false,
            caret: None,
            target: 1,
            app_id: "notepad++".into(),
            window_title: String::new(),
            field_kind: FieldKind::Normal,
            font_px: 15.0,
            font_style: FontStyle::default(),
            dark: false,
            writable: true,
            exact: true,
            apply_path: ApplyPath::Unknown,
        };
        let whole = PendingMenuAction::WholeField {
            original: "Their going to the park".into(),
            replacement: "They're going to the park".into(),
        };
        assert!(
            !menu_action_can_apply_with_path(&field, &whole),
            "unknown apply paths must stay Copy-only"
        );
        field.apply_path = ApplyPath::Scintilla { hwnd: 11 };
        assert!(menu_action_can_apply_with_path(&field, &whole));
        field.apply_path = ApplyPath::UiaText;
        assert!(menu_action_can_apply_with_path(&field, &whole));
        field.apply_path = ApplyPath::ValuePattern;
        assert!(menu_action_can_apply_with_path(&field, &whole));
        // Selection and empty-field insert still use the existing insert path.
        field.apply_path = ApplyPath::Unknown;
        assert!(menu_action_can_apply_with_path(
            &field,
            &PendingMenuAction::Selection {
                selected: "Their".into(),
                replacement: "They're".into(),
            }
        ));
        assert!(menu_action_can_apply_with_path(
            &field,
            &PendingMenuAction::Insert {
                replacement: "Hello".into(),
            }
        ));
        field.writable = false;
        assert!(!menu_action_can_apply_with_path(
            &field,
            &PendingMenuAction::Insert {
                replacement: "Hello".into(),
            }
        ));
    }

    #[test]
    fn whole_field_pending_rejects_a_different_apply_path() {
        let field = FocusedField {
            line: String::new(),
            selection: None,
            context: String::new(),
            window_context: String::new(),
            suffix: String::new(),
            whole_text: Some("Their going to the park".into()),
            whole_text_too_long: false,
            caret: None,
            target: 11,
            app_id: "notepad++".into(),
            window_title: String::new(),
            field_kind: FieldKind::Normal,
            font_px: 15.0,
            font_style: FontStyle::default(),
            dark: false,
            writable: true,
            exact: true,
            apply_path: ApplyPath::Scintilla { hwnd: 11 },
        };
        let pending = PendingMenuResult {
            field: field.clone(),
            action: PendingMenuAction::WholeField {
                original: "Their going to the park".into(),
                replacement: "They're going to the park".into(),
            },
            preview: "They're going to the park".into(),
        };
        assert!(field_matches_pending(&field, &pending));
        // The surface fallback that lost Scintilla capability must not apply.
        let surface_route = FocusedField {
            apply_path: ApplyPath::Unknown,
            exact: false,
            ..field.clone()
        };
        assert!(!field_matches_pending(&surface_route, &pending));
        let value_route = FocusedField {
            apply_path: ApplyPath::ValuePattern,
            exact: false,
            ..field.clone()
        };
        assert!(!field_matches_pending(&value_route, &pending));
    }

    #[test]
    fn apply_path_dispatch_is_explicit_and_scintilla_verified() {
        let source = include_str!("assist.rs").replace("\r\n", "\n");
        let apply = source
            .split("fn apply_whole_field(")
            .nth(1)
            .and_then(|rest| rest.split("fn apply_scintilla_whole_field(").next())
            .expect("apply_whole_field body");
        assert!(apply.contains("match field.apply_path"));
        assert!(apply.contains("ApplyPath::Scintilla { hwnd }"));
        assert!(apply.contains("apply_scintilla_whole_field(hwnd, original, replacement)"));
        assert!(apply.contains("ApplyPath::ValuePattern => set_value_pattern_field"));
        assert!(apply.contains("ApplyPath::Unknown => {"));
        assert!(
            !apply.contains("if !field.exact"),
            "apply must not fall back to ValuePattern from a lossy exact flag"
        );
        let scintilla = source
            .split("fn apply_scintilla_whole_field(")
            .nth(1)
            .and_then(|rest| rest.split("fn select_all_uia_field(").next())
            .expect("scintilla apply");
        assert!(scintilla.contains("read_scintilla_whole_text(hwnd)"));
        assert!(scintilla.contains("text == original"));
        assert!(scintilla.contains("select_all_scintilla(target)?"));
        assert!(scintilla.contains("insert_accepted_text(replacement, true)?"));
        assert!(scintilla.contains("after.as_deref() == Some(replacement)"));
        // The whole-field menu reader resolves the Notepad++/SciTE Scintilla
        // child itself rather than falling through to a stale surface field.
        let whole = source
            .split("fn read_focused_field_whole()")
            .nth(1)
            .and_then(|rest| rest.split("fn read_whole_text_from_pattern(").next())
            .expect("whole reader body");
        assert!(whole.contains("foreground_scintilla_field(true, true)"));
        assert!(source.contains("apply_path: ApplyPath::Scintilla {"));
        assert!(source.contains("apply_path: if used_webview {"));
        assert!(source.contains("fn foreground_scintilla_field("));
    }

    #[test]
    fn webview_composer_uses_value_pattern_writer() {
        let source = include_str!("assist.rs").replace("\r\n", "\n");
        let inner = source
            .split("fn read_focused_field_inner(")
            .nth(1)
            .and_then(|rest| rest.split("fn caret_font_style(").next())
            .expect("read_focused_field_inner body");
        assert!(inner.contains("apply_path: if used_webview {"));
        assert!(inner.contains("ApplyPath::ValuePattern"));
        let helper = source
            .split("fn value_pattern_target(")
            .nth(1)
            .and_then(|rest| rest.split("fn set_value_pattern_field(").next())
            .expect("value_pattern_target body");
        assert!(helper.contains("GetFocusedElement()"));
        assert!(helper.contains("eq_ignore_ascii_case(expected_app)"));
        assert!(helper.contains("GetCurrentPatternAs::<IUIAutomationValuePattern>"));
        assert!(helper.contains("focused_webview_child(automation)"));
        assert!(helper.contains("process_parent_pid(child_pid) != Some(focused_pid)"));
        assert!(helper.contains("focused_name.eq_ignore_ascii_case(\"msedgewebview2\")"));
        assert!(helper.contains("webview_pid: None"));
        assert!(helper.contains("webview_pid: Some(child_pid)"));
        let setter = source
            .split("fn set_value_pattern_field(")
            .nth(1)
            .and_then(|rest| rest.split("fn caret_apply(").next())
            .expect("set_value_pattern_field body");
        assert!(setter.contains("let target = value_pattern_target(&automation, expected_app)?"));
        assert!(setter.contains("if target.webview_pid.is_none() {"));
        assert!(setter.contains("pattern.SetValue"));
        assert!(setter.contains("after != replacement"));
        assert!(setter.contains("if set_verified {"));
        assert!(!setter.contains("SetFocus"));
        assert!(setter.contains("send_select_all()?"));
        assert!(setter.contains("insert_accepted_text(replacement, false)?"));
        assert!(setter.contains("if Instant::now() >= deadline {"));
        assert!(source.contains("fn process_parent_pid("));
        assert!(source.contains("fn send_select_all()"));
        assert!(source.contains("const VK_A: u16 = 0x41;"));
    }

    #[test]
    fn reply_and_new_actions_are_explicit_and_copy_safe() {
        assert!(MENU_REPLY_INSTRUCTION.contains("reply"));
        assert!(MENU_REPLY_INSTRUCTION.contains("message in Text"));
        assert!(MENU_REPLY_INSTRUCTION.contains("no subject line"));
        assert!(MENU_NEW_INSTRUCTION.contains("drafting request"));
        assert!(caret_mode_instruction("reply").contains("reply"));
        assert!(caret_mode_instruction("new").contains("drafting request"));
        assert_eq!(
            caret_mode_instruction("neutral"),
            caret_instruction("neutral")
        );
        assert_eq!(
            bound_menu_prompt(Some("  write a short note  ")),
            "write a short note"
        );
        assert_eq!(bound_menu_prompt(None), "");
        let long = "ক".repeat(MENU_PROMPT_MAX_CHARS + 25);
        assert_eq!(
            bound_menu_prompt(Some(&long)).chars().count(),
            MENU_PROMPT_MAX_CHARS
        );
        assert!(bound_menu_prompt(Some(" \n\t ")).is_empty());
        assert!(menu_text_is_blank(" \n\u{200b}\u{200c}\u{feff}\u{fffc}\n"));
        assert!(!menu_text_is_blank("hello"));
        assert_eq!(menu_modifier_bit(0x10), Some(1));
        assert_eq!(menu_modifier_bit(0xA2), Some(2));
        assert_eq!(menu_modifier_bit(0xA4), Some(4));
        assert_eq!(menu_modifier_bit(0x43), None);
        assert!(!menu_action_can_apply(&PendingMenuAction::Reply {
            replacement: "Thanks".into(),
        }));
        let field = FocusedField {
            line: "x".into(),
            selection: None,
            context: String::new(),
            window_context: String::new(),
            suffix: String::new(),
            whole_text: Some("x".into()),
            whole_text_too_long: false,
            caret: None,
            target: 1,
            app_id: "notepad".into(),
            window_title: String::new(),
            field_kind: FieldKind::Normal,
            font_px: 15.0,
            font_style: FontStyle::default(),
            dark: false,
            writable: true,
            exact: true,
            apply_path: ApplyPath::UiaText,
        };
        assert!(!menu_action_can_apply_with_path(
            &field,
            &PendingMenuAction::Reply {
                replacement: "Thanks".into(),
            }
        ));
        let pending = PendingMenuResult {
            field: field.clone(),
            action: PendingMenuAction::Reply {
                replacement: "Thanks".into(),
            },
            preview: "Thanks".into(),
        };
        assert!(!field_matches_pending(&field, &pending));
        let insert = PendingMenuAction::Insert {
            replacement: "New draft".into(),
        };
        let whole = PendingMenuAction::WholeField {
            original: "x".into(),
            replacement: "New draft".into(),
        };
        let selection = PendingMenuAction::Selection {
            selected: "x".into(),
            replacement: "New draft".into(),
        };
        assert!(menu_action_can_apply_with_path(&field, &insert));
        assert!(menu_action_can_apply_with_path(&field, &whole));
        assert!(menu_action_can_apply_with_path(&field, &selection));
        let mut unknown = field.clone();
        unknown.apply_path = ApplyPath::Unknown;
        assert!(menu_action_can_apply_with_path(&unknown, &insert));
        assert!(menu_action_can_apply_with_path(&unknown, &selection));
        assert!(!menu_action_can_apply_with_path(&unknown, &whole));
        let mut read_only = field.clone();
        read_only.writable = false;
        assert!(!menu_action_can_apply_with_path(&read_only, &insert));
        assert!(!menu_action_can_apply_with_path(&read_only, &selection));
        assert!(!menu_action_can_apply_with_path(&read_only, &whole));
        let mut placeholder = field.clone();
        placeholder.line = "\u{fffc}\n".into();
        placeholder.whole_text = Some("\u{fffc}\n".into());
        assert!(field_matches_pending(
            &placeholder,
            &PendingMenuResult {
                field: placeholder.clone(),
                action: insert,
                preview: "New draft".into(),
            }
        ));
        let source = include_str!("assist.rs").replace("\r\n", "\n");
        assert!(
            source.contains("\"Reply ready — Copy it, then paste it into your compose field.\"")
        );
        assert!(source.contains("prompt: Option<String>"));
        assert!(source.contains("if new_mode && prompt_text.is_empty()"));
        assert!(source.contains("if matches!(pending.action, PendingMenuAction::Reply { .. })"));
        assert!(source.contains("Reply drafts are copy-only. Use Copy instead."));
        assert!(source.contains("MENU_MODIFIERS"));
        assert!(source.contains("FOCUSED_WEBVIEW_CACHE"));
        assert!(source.contains("fn set_caret_menu_prompt_editing("));
        assert!(source.contains("SWP_FRAMECHANGED"));
        assert!(source.contains("if MENU_PROMPT_EDITING.load(Ordering::SeqCst)"));
        assert!(source.contains("let digit = if vk == 0x30 { 10 } else { vk - 0x30 };"));
        assert!(source.contains("\"copyOnlyHint\": copy_only_hint"));
        assert!(source.contains("format!(\"Reply draft · {} chars\""));
        assert!(source.contains("format!(\"New text · {chars} chars\")"));
    }

    #[test]
    fn caret_menu_stays_nonactivating() {
        let source = include_str!("assist.rs").replace("\r\n", "\n");
        let helper = source
            .split("fn apply_caret_menu_noactivate_style(")
            .nth(1)
            .and_then(|rest| rest.split("fn show_caret_menu_window(").next())
            .expect("noactivate style helper");
        assert!(helper.contains("WS_EX_NOACTIVATE"));
        assert!(helper.contains("WS_EX_TOOLWINDOW"));
        assert!(helper.contains("WS_EX_APPWINDOW"));
        assert!(helper.contains("SetWindowLongPtrW"));
        let windows_show = source
            .split("fn show_caret_menu_window(")
            .nth(1)
            .and_then(|rest| rest.split("fn show_caret_menu_window(").next())
            .expect("windows show helper");
        assert!(windows_show.contains("apply_caret_menu_noactivate_style(window);"));
        assert!(windows_show.contains("ShowWindow(hwnd, SW_SHOWNOACTIVATE)"));
        assert!(windows_show.contains("SetWindowPos("));
        assert!(windows_show.contains("HWND_TOPMOST"));
        assert!(windows_show.contains("SWP_NOACTIVATE"));
        let shown = source
            .split("fn show_caret_menu(")
            .nth(1)
            .and_then(|rest| rest.split("fn prewarm_ai(").next())
            .expect("show_caret_menu body");
        assert!(shown.contains("show_caret_menu_window(&window);"));
        assert!(!shown.contains("let _ = window.show();"));
        let restored = source
            .split("fn restore_hidden_caret_menu(")
            .nth(1)
            .and_then(|rest| rest.split("fn read_menu_field_settled(").next())
            .expect("restore_hidden_caret_menu body");
        assert!(restored.contains("show_caret_menu_window(window);"));
        assert!(!restored.contains("let _ = window.show();"));
        assert!(source.contains("apply_caret_menu_noactivate_style(&window);"));
        let hide_helper = source
            .split("fn hide_caret_menu_window(")
            .nth(1)
            .and_then(|rest| rest.split("fn hide_caret_menu_window(").next())
            .expect("windows hide helper");
        assert!(hide_helper.contains("ShowWindow(hwnd, SW_HIDE)"));
        assert!(hide_helper.contains("let _ = window.hide();"));
        let hidden = source
            .split("fn hide_caret_menu(app: &AppHandle)")
            .nth(1)
            .and_then(|rest| rest.split("pub fn close_caret_menu(").next())
            .expect("hide_caret_menu body");
        assert!(hidden.contains("hide_caret_menu_window(&window);"));
        assert!(!hidden.contains("let _ = window.hide();"));
        let apply_body = source
            .split("fn caret_apply_inner(")
            .nth(1)
            .and_then(|rest| rest.split("pub fn caret_copy(").next())
            .expect("caret_apply_inner body");
        let first_read = apply_body
            .find("let mut fresh_field = read_menu_field_settled();")
            .expect("fresh read before hiding");
        let fallback_hide = apply_body
            .find("if fresh_field.is_none() {")
            .expect("hide fallback");
        assert!(first_read < fallback_hide);
    }

    #[test]
    fn terminal_surfaces_are_read_only_and_never_whole_field() {
        assert!(is_terminal_surface("windowsterminal", "TermControl"));
        assert!(is_terminal_surface("WindowsTerminal.exe", "TermControl"));
        assert!(is_terminal_surface("conhost", "ConsoleWindowClass"));
        assert!(is_terminal_surface("wezterm-gui", "org.wezfurlong.wezterm"));
        assert!(is_terminal_surface("unknown", "termcontrol"));
        assert!(is_terminal_surface("", "CASCADIA_HOSTING_WINDOW_CLASS"));
        assert!(!is_terminal_surface("chrome", "Chrome_WidgetWin_1"));
        assert!(!is_terminal_surface("msedge", "Chrome_WidgetWin_1"));
        assert!(!is_terminal_surface("notepad", "RichEditD2DPT"));
        assert!(!is_terminal_surface("notepad++", "Scintilla"));
        assert!(!is_terminal_surface(
            "lekhok-winforms-test",
            "WindowsForms10.EDIT.app.0"
        ));
        assert!(!is_terminal_surface("winword", "_WwG"));

        let source = include_str!("assist.rs").replace("\r\n", "\n");
        let probe = source
            .split("fn probe_writable_element(")
            .nth(1)
            .and_then(|rest| rest.split("fn has_editable_pattern(").next())
            .expect("probe_writable_element body");
        assert!(probe.contains("if is_terminal_surface_class(&class_name)"));
        assert!(probe.contains("reason: \"read-only-field\""));
        let selection = source
            .split("fn read_selection_field()")
            .nth(1)
            .and_then(|rest| rest.split("/// Selected text and bounds").next())
            .expect("read_selection_field body");
        assert!(selection.contains("!is_terminal_surface(&app_id, &class_name)"));
        let inner = source
            .split("fn read_focused_field_inner(")
            .nth(1)
            .and_then(|rest| rest.split("fn caret_font_style(").next())
            .expect("read_focused_field_inner body");
        assert!(inner.contains("terminal surface: read-only"));
        let caret = source
            .split("fn read_caret_surface(read_selection_text: bool)")
            .nth(1)
            .and_then(|rest| rest.split("fn selection_from_pattern(").next())
            .expect("read_caret_surface body");
        assert!(caret.contains("caret surface: terminal read-only"));
        let read_only = source
            .split("fn focused_read_only_surface(app: &AppHandle) -> bool")
            .nth(1)
            .and_then(|rest| rest.split("fn lookup_menu_field(").next())
            .expect("focused_read_only_surface body");
        assert!(read_only.contains("if is_terminal_surface(&app_id, &class_name)"));
    }

    #[test]
    fn whole_field_text_is_bounded_without_truncation() {
        let short = "Hello world".to_string();
        assert_eq!(bound_menu_text(&short), (Some(short.clone()), false));
        let limit = "ক".repeat(MENU_FIELD_MAX_CHARS);
        assert_eq!(
            bound_menu_text(&limit),
            (Some(limit.clone()), false),
            "exactly at the limit is still safe"
        );
        let over = format!("{limit}x");
        assert_eq!(bound_menu_text(&over), (None, true));
    }

    #[test]
    fn field_extension_merges_long_fields_but_rejects_rewrites() {
        let base = "This is a complete paragraph for rewriting. ".repeat(30);
        let merged = merge_field_extension(&base, "It continues naturally.")
            .expect("a long whole field may receive a short continuation");
        assert!(merged.starts_with(base.trim_end()));
        assert!(merged.ends_with(" It continues naturally."));
        assert!(merged.chars().count() > MAX_LINE_CHARS as usize);
        assert_eq!(
            merge_field_extension("First paragraph.", "Second paragraph.").unwrap(),
            "First paragraph. Second paragraph."
        );
        assert_eq!(
            merge_field_extension("Hello", "Hello world.").unwrap(),
            "Hello world."
        );
        assert!(merge_field_extension("Hello", "hello").is_none());
        assert!(
            merge_field_extension("This is a complete test", "This is a rewritten test").is_none()
        );
        assert!(merge_field_extension("", "   ").is_none());
    }

    #[test]
    fn short_completion_probe_detects_two_char_word_prefix() {
        assert!(!short_completion_probe("a"));
        assert!(short_completion_probe("ba"));
        assert!(short_completion_probe("ami"));
        assert!(!short_completion_probe("ba "));
        assert!(short_completion_probe("\u{0986}\u{09AE}"));
    }

    #[test]
    fn learned_two_char_prefix_completes_from_local_engine() {
        let mut engine = lekhok_core::Engine::new();
        for _ in 0..3 {
            engine.observe("back");
        }
        let prediction = engine.predict(&lekhok_core::PredictRequest {
            text_before: "ba".into(),
            ..Default::default()
        });
        let best = prediction
            .suggestions
            .first()
            .expect("learned prefix completion");
        assert_eq!(best.text, "back");
        assert_eq!(best.replace_chars, 2);
        assert_eq!(best.kind, lekhok_core::SuggestionKind::WordCompletion);
    }

    #[test]
    fn ai_alternate_never_replaces_local_primary() {
        let local = offer("I will get ba", "I will get back");
        let second_local = offer("I will get ba", "I will get back soon");
        let ai = Offer {
            base: "I will get ba".into(),
            replacement: "I will get back to you.".into(),
            suffix: String::new(),
            allow_replace: true,
            app_id: "notepad".into(),
            target: 1,
            origin: OfferOrigin::Ai,
        };
        let mut offers = vec![local.clone(), second_local];
        assert_eq!(
            merge_ai_offer(&mut offers, 0, &ai),
            AiOfferOutcome::Appended
        );
        assert_eq!(offers.len(), 3);
        assert_eq!(offers[0].origin, OfferOrigin::Local);
        assert_eq!(offers[0].replacement, "I will get back");
        assert_eq!(offers[2].origin, OfferOrigin::Ai);

        // The final AI answer updates the alternate in place without changing
        // the local primary or cycle order.
        let ai_partial = Offer {
            replacement: "I will get back tomorrow.".into(),
            ..ai.clone()
        };
        assert_eq!(
            merge_ai_offer(&mut offers, 0, &ai_partial),
            AiOfferOutcome::Updated { displayed: false }
        );
        assert_eq!(offers.len(), 3);
        assert_eq!(offers[0].replacement, "I will get back");
        assert_eq!(offers[2].replacement, "I will get back tomorrow.");

        // A duplicate or stale AI result never adds another cycle entry.
        let duplicate = Offer {
            replacement: "I will get back".into(),
            ..ai.clone()
        };
        let mut duplicate_offers = vec![local.clone()];
        assert_eq!(
            merge_ai_offer(&mut duplicate_offers, 0, &duplicate),
            AiOfferOutcome::Duplicate
        );
        assert_eq!(duplicate_offers.len(), 1);
        let stale = Offer {
            base: "I will get".into(),
            ..ai.clone()
        };
        assert_eq!(
            merge_ai_offer(&mut offers, 0, &stale),
            AiOfferOutcome::Stale
        );
        assert_eq!(offers.len(), 3);

        // When no local offer exists, the AI offer becomes the primary and
        // later final results update it in place.
        let mut ai_only = Vec::new();
        assert_eq!(merge_ai_offer(&mut ai_only, 0, &ai), AiOfferOutcome::Empty);
        assert!(ai_only.is_empty());
        ai_only.push(ai.clone());
        let final_ai = Offer {
            replacement: "I will get back to you soon.".into(),
            ..ai
        };
        assert_eq!(
            merge_ai_offer(&mut ai_only, 0, &final_ai),
            AiOfferOutcome::Updated { displayed: true }
        );
        assert_eq!(ai_only.len(), 1);
        assert_eq!(ai_only[0].replacement, "I will get back to you soon.");
    }

    #[test]
    fn busy_counter_stays_busy_until_the_last_release() {
        let counter = BusyCounter::new();
        assert!(counter.acquire());
        assert!(!counter.acquire());
        assert_eq!(counter.active(), 2);
        assert!(!counter.release());
        assert_eq!(counter.active(), 1);
        assert!(counter.release());
        assert_eq!(counter.active(), 0);
    }

    #[test]
    fn caret_menu_has_summarize_and_expand_actions() {
        assert!(caret_instruction("summarize").contains("Summarize"));
        assert!(caret_instruction("expand").contains("Expand"));
        assert!(caret_instruction("proofread").contains("Proofread"));
        assert!(caret_is_continuation("extend"));
        assert!(!caret_is_continuation("summarize"));
        assert!(!caret_is_continuation("rephrase"));
    }

    #[test]
    fn menu_actions_apply_only_with_a_real_change() {
        assert!(menu_action_can_apply(&PendingMenuAction::Selection {
            selected: "hello".into(),
            replacement: "hi".into(),
        }));
        assert!(menu_action_can_apply(&PendingMenuAction::Insert {
            replacement: "hello".into(),
        }));
        assert!(!menu_action_can_apply(&PendingMenuAction::Insert {
            replacement: "   ".into(),
        }));
        // Whole-field replacement is allowed only when it actually changes
        // text and stays inside the shared preview/result bound.
        assert!(menu_action_can_apply(&PendingMenuAction::WholeField {
            original: "hello".into(),
            replacement: "hello there".into(),
        }));
        assert!(!menu_action_can_apply(&PendingMenuAction::WholeField {
            original: "hello".into(),
            replacement: "hello".into(),
        }));
        assert!(!menu_action_can_apply(&PendingMenuAction::WholeField {
            original: "hello".into(),
            replacement: "   ".into(),
        }));
        assert!(menu_action_can_apply(&PendingMenuAction::WholeField {
            original: "hello".into(),
            replacement: "x".repeat(MENU_RESULT_MAX_CHARS),
        }));
        assert!(!menu_action_can_apply(&PendingMenuAction::WholeField {
            original: "hello".into(),
            replacement: "x".repeat(MENU_RESULT_MAX_CHARS + 1),
        }));
    }

    #[test]
    fn pending_insert_and_selection_are_refused_when_target_changes() {
        let field = FocusedField {
            line: String::new(),
            selection: Some("draft text".into()),
            context: String::new(),
            window_context: String::new(),
            suffix: String::new(),
            whole_text: None,
            whole_text_too_long: false,
            caret: None,
            target: 11,
            app_id: "chrome".into(),
            window_title: String::new(),
            field_kind: FieldKind::Normal,
            font_px: 15.0,
            font_style: FontStyle::default(),
            dark: false,
            writable: true,
            exact: true,
            apply_path: ApplyPath::UiaText,
        };
        let selection_pending = PendingMenuResult {
            field: field.clone(),
            action: PendingMenuAction::Selection {
                selected: "draft text".into(),
                replacement: "summary".into(),
            },
            preview: "summary".into(),
        };
        assert!(field_matches_pending(&field, &selection_pending));
        let mut other_target = field.clone();
        other_target.target = 12;
        assert!(!field_matches_pending(&other_target, &selection_pending));
        let mut other_app = field.clone();
        other_app.app_id = "notepad".into();
        assert!(!field_matches_pending(&other_app, &selection_pending));
        let mut no_selection = field.clone();
        no_selection.selection = None;
        assert!(!field_matches_pending(&no_selection, &selection_pending));

        let empty = FocusedField {
            line: String::new(),
            selection: None,
            exact: false,
            ..field.clone()
        };
        let insert_pending = PendingMenuResult {
            field: empty.clone(),
            action: PendingMenuAction::Insert {
                replacement: "pasted".into(),
            },
            preview: "pasted".into(),
        };
        assert!(field_matches_pending(&empty, &insert_pending));
        let mut typed = empty.clone();
        typed.line = "typing".into();
        assert!(!field_matches_pending(&typed, &insert_pending));
        assert!(!field_matches_pending(&field, &insert_pending));
    }

    #[test]
    fn learning_guard_blocks_secrets_links_and_identifiers() {
        assert!(is_learnable_text("I will send the report tomorrow."));
        assert!(is_learnable_text("আমি কাল অফিসে যাব।"));
        assert!(!is_learnable_text(""));
        assert!(!is_learnable_text("See https://example.com for details"));
        assert!(!is_learnable_text("Mail me at person@example.com today"));
        assert!(!is_learnable_text("Card 4111 1111 1111 1111 is ready"));
        assert!(!is_learnable_text(
            "token abcdefghijklmnopqrstuvwxyz0123456789"
        ));
        // A sensitive continuation is refused when the full accepted line
        // carries the sensitive data, even if the new word alone looks clean.
        let sensitive = offer(
            "Mail me at person@example.com ",
            "Mail me at person@example.com today",
        );
        assert_eq!(local_accept_learning_text(&sensitive), None);
    }

    #[test]
    fn accepted_text_keeps_its_line_out_of_learning() {
        if let Ok(mut slot) = super::LAST_ACCEPTED.lock() {
            *slot = Some(super::AcceptedText {
                app_id: "notepad".into(),
                replacement: "Hello world".into(),
                at: std::time::Instant::now(),
                whole_field: false,
            });
        }
        assert!(accepted_line_guard("notepad", "Hello world"));
        assert!(accepted_line_guard("notepad", "Hello world again"));
        assert!(!accepted_line_guard("chrome", "Hello world again"));
        assert!(!accepted_line_guard("notepad", "A different line"));
        assert!(accepted_chunk_skip("notepad"));
        assert!(!accepted_chunk_skip("chrome"));
        if let Ok(mut slot) = super::LAST_ACCEPTED.lock() {
            *slot = Some(super::AcceptedText {
                app_id: "notepad".into(),
                replacement: "First line\nSecond line".into(),
                at: std::time::Instant::now(),
                whole_field: true,
            });
        }
        assert!(
            accepted_line_guard("notepad", "A different first line"),
            "a whole-field model replacement stays out of learning on every line"
        );
        assert!(!accepted_line_guard("chrome", "A different first line"));
        if let Ok(mut slot) = super::LAST_ACCEPTED.lock() {
            *slot = None;
        }
    }

    #[test]
    fn caret_menu_theme_matches_the_desktop_theme_names() {
        assert_eq!(normalize_theme("dark"), "dark");
        assert_eq!(normalize_theme("light"), "light");
        assert_eq!(normalize_theme("colorful"), "colorful");
        assert_eq!(normalize_theme("solarized"), "dark");
    }

    #[test]
    fn stuck_caret_is_detected_only_when_accepted_text_sits_after_the_caret() {
        let field = FocusedField {
            line: "Hello".into(),
            selection: None,
            context: String::new(),
            window_context: String::new(),
            suffix: " world".into(),
            whole_text: None,
            whole_text_too_long: false,
            caret: None,
            target: 5,
            app_id: "notepad".into(),
            window_title: String::new(),
            field_kind: FieldKind::Normal,
            font_px: 15.0,
            font_style: FontStyle::default(),
            dark: false,
            writable: true,
            exact: true,
            apply_path: ApplyPath::Unknown,
        };
        assert!(caret_stuck_before_insert(&field, "Hello", " world"));
        let moved = FocusedField {
            line: "Hello world".into(),
            suffix: String::new(),
            ..field.clone()
        };
        assert!(!caret_stuck_before_insert(&moved, "Hello", " world"));
        let other_line = FocusedField {
            line: "Other".into(),
            ..field.clone()
        };
        assert!(!caret_stuck_before_insert(&other_line, "Hello", " world"));
        let inexact = FocusedField {
            exact: false,
            ..field.clone()
        };
        assert!(!caret_stuck_before_insert(&inexact, "Hello", " world"));
        assert!(!caret_stuck_before_insert(&field, "Hello", " "));
    }

    #[test]
    fn correction_chips_are_never_ghosts_or_learned() {
        let fix = offer("teh ", "the ");
        let (ghost, is_fix) = ghost_text(&fix);
        assert!(ghost.is_empty());
        assert!(is_fix);
        assert_eq!(change_label(&fix.base, &fix.replacement), "teh → the");
        assert_eq!(local_accept_learning_text(&fix), None);
        // A fix chip is not a valid AI continuation either: apply the same
        // Guard used by the frozen local-first `maybe_ai_with` path.
        assert!(ghost_text(&offer("i went to the markt", "I went to the market.")).1);
        // Normal continuations keep their ghost and are learnable.
        let next = offer("I will get ba", "I will get back");
        assert_eq!(ghost_text(&next), ("ck".to_string(), false));
        assert_eq!(local_accept_learning_text(&next).as_deref(), Some("back"));
    }

    #[test]
    fn proofread_edits_are_exact_single_token_changes() {
        let edits = super::proofread_edits("i has a apple ", "I have an apple");
        assert_eq!(edits.len(), 3, "got {edits:?}");
        // Nearest the end of the line first.
        assert_eq!(edits[0].replacement, "an");
        assert_eq!(edits[1].replacement, "have");
        assert_eq!(edits[2].replacement, "I");

        let offers =
            super::proofread_offers("i has a apple ", "", "I have an apple", true, "notepad", 7);
        assert_eq!(offers.len(), 3);
        assert!(offers
            .iter()
            .all(|offer| offer.origin == OfferOrigin::AiFix));
        let article = offers
            .iter()
            .find(|offer| offer.replacement == "i has an apple ")
            .expect("article fix");
        let (backspaces, insert) = replacement_plan(&article.base, &article.replacement);
        assert_eq!(backspaces, " apple ".len());
        assert_eq!(insert, "n apple ");
        assert_eq!(format!("{}{}", "i has a", insert), article.replacement);

        // No-op, token-count changes, rewrites and cross-script outputs are
        // not converted into fix chips.
        assert!(super::proofread_edits("I am fine", "I am fine").is_empty());
        assert!(super::proofread_edits("I will send", "I will send the file.").is_empty());
        assert!(super::proofread_edits("This is wrong", "Completely different").is_empty());
        assert!(super::proofread_edits("আমি ভালো", "ami bhalo").is_empty());
        assert!(
            super::proofread_offers("I am fine", "", "I am fine", true, "notepad", 1).is_empty()
        );
        // Value fields cannot replace earlier words.
        assert!(super::proofread_offers(
            "i has a apple",
            "",
            "I have an apple",
            false,
            "notepad",
            1
        )
        .is_empty());
    }

    #[test]
    fn caret_word_extraction_handles_bengali_and_punctuation() {
        assert_eq!(super::caret_word_from_line("hello world"), "world");
        assert_eq!(super::caret_word_from_line("hello   "), "hello");
        assert_eq!(super::caret_word_from_line("আমি ভালো আছি"), "আছি");
        assert_eq!(super::caret_word_from_line("word, "), "");
        assert_eq!(super::caret_word_from_line("dont"), "dont");
    }

    #[test]
    fn fix_chip_spans_expand_to_corrected_word() {
        assert_eq!(changed_span_chars("teh ", "the "), Some((0, 3)));
        assert_eq!(
            changed_span_chars("i has a apple ", "I has a apple "),
            Some((0, 1))
        );
        assert_eq!(
            changed_span_chars("i has a apple ", "i have a apple "),
            Some((2, 5))
        );
        assert_eq!(
            changed_span_chars("i has a apple ", "i has an apple "),
            Some((6, 7))
        );
        assert_eq!(changed_span_chars("dont ", "doesn't "), Some((0, 4)));
        assert_eq!(changed_span_chars("same", "same"), None);
        assert_eq!(changed_span_chars("hello", ""), Some((0, 5)));
    }

    #[test]
    fn chip_layout_centers_clamps_and_stacks_neighbors() {
        let work = Some((0, 0, 800, 600));
        let span1 = RECT {
            left: 100,
            top: 200,
            right: 140,
            bottom: 218,
        };
        let span2 = RECT {
            left: 120,
            top: 200,
            right: 170,
            bottom: 218,
        };
        let fallback = RECT {
            left: 300,
            top: 220,
            right: 301,
            bottom: 238,
        };
        let boxes = layout_chip_boxes(
            &[Some(span1), Some(span2)],
            &[8, 8],
            fallback,
            15.0,
            1.0,
            &[work, work],
            4,
        );
        assert_eq!(boxes.len(), 2);
        // Both sit above the corrected spans, are centered near them, and the
        // second neighbor is stacked into another lane instead of overlapping.
        assert!(boxes[0].bottom <= span1.top);
        assert!(boxes[1].bottom <= span2.top || boxes[1].top >= span2.bottom);
        assert!(boxes[0].left < span1.right && boxes[0].right > span1.left);
        let overlap = boxes[0].left < boxes[1].right
            && boxes[1].left < boxes[0].right
            && boxes[0].top < boxes[1].bottom
            && boxes[1].top < boxes[0].bottom;
        assert!(!overlap, "neighbor chips must not overlap: {boxes:?}");

        // A correction near a monitor edge clamps inside the work area.
        let edge = RECT {
            left: 790,
            top: 595,
            right: 800,
            bottom: 599,
        };
        let clamped = layout_chip_boxes(&[Some(edge)], &[4], fallback, 15.0, 1.0, &[work], 4);
        assert!(clamped[0].right <= 800);
        assert!(clamped[0].left >= 0);
        assert!(clamped[0].top >= 0);
        assert!(clamped[0].bottom <= 600);

        // No UIA geometry falls back to the caret/ghost position.
        let fallback_box = layout_chip_boxes(&[None], &[4], fallback, 15.0, 1.0, &[work], 4);
        assert!(fallback_box[0].top < fallback.top);
        assert!(fallback_box[0].left <= fallback.left);
    }

    #[test]
    fn local_worker_freshness_drops_superseded_or_cleared_jobs() {
        assert!(super::local_job_fresh(7, 7, 3, 3));
        assert!(!super::local_job_fresh(6, 7, 3, 3));
        assert!(!super::local_job_fresh(7, 7, 2, 3));
        assert!(!super::local_job_fresh(6, 7, 2, 3));
    }

    #[test]
    fn ghost_phase_and_session_fingerprint_are_stable() {
        assert_eq!(GhostPhase::Idle.as_str(), "idle");
        assert_eq!(GhostPhase::LocalResolving.as_str(), "local-resolving");
        assert_eq!(GhostPhase::LocalShown.as_str(), "local-shown");
        assert_eq!(GhostPhase::AiPending.as_str(), "ai-pending");
        assert_eq!(GhostPhase::AiReady.as_str(), "ai-ready");
        assert_eq!(GhostPhase::Accepted.as_str(), "accepted");
        assert_eq!(GhostPhase::Dismissed.as_str(), "dismissed");
        let base = ghost_fingerprint("notepad", 7, "I will", "", "ctx", "short", "neutral");
        assert_eq!(
            base,
            ghost_fingerprint("notepad", 7, "I will", "", "ctx", "short", "neutral")
        );
        assert_ne!(
            base,
            ghost_fingerprint("notepad", 7, "I will go", "", "ctx", "short", "neutral")
        );
        assert_ne!(
            base,
            ghost_fingerprint("chrome", 7, "I will", "", "ctx", "short", "neutral")
        );
        assert_ne!(
            base,
            ghost_fingerprint("notepad", 7, "I will", " there", "ctx", "short", "neutral")
        );
    }

    #[test]
    fn secondary_slot_shows_only_final_ai_alternate() {
        let local = offer("I will get ba", "I will get back");
        let ai = Offer {
            base: "I will get ba".into(),
            replacement: "I will get ba tomorrow.".into(),
            suffix: String::new(),
            allow_replace: true,
            app_id: "notepad".into(),
            target: 1,
            origin: OfferOrigin::Ai,
        };
        let shown = super::Shown {
            offers: vec![local.clone(), ai.clone()],
            index: 0,
            caret: RECT {
                left: 0,
                top: 0,
                right: 1,
                bottom: 18,
            },
            font_px: 15.0,
            font_style: FontStyle::default(),
            dark: false,
            chips: Vec::new(),
        };
        let ready = super::secondary_for(&shown).expect("AI alternate preview");
        assert_eq!(ready.state, "ready");
        assert_eq!(ready.source, "ai");
        assert_eq!(ready.text, " tomorrow.");

        // When AI itself is primary, no secondary slot duplicates it.
        let mut ai_active = shown;
        ai_active.index = 1;
        assert!(super::secondary_for(&ai_active).is_none());
        assert_eq!(super::source_label(OfferOrigin::Local), "local");
        assert_eq!(super::source_label(OfferOrigin::AiFix), "ai-fix");
    }

    #[test]
    fn split_scintilla_line_preserves_midline_suffix() {
        let bytes = "hello world".as_bytes();
        assert_eq!(
            super::split_scintilla_line(bytes, 5),
            ("hello".to_string(), " world".to_string())
        );
        let bengali = "আমি ভালো আছি".as_bytes();
        let cut = "আমি".len();
        let (before, after) = super::split_scintilla_line(bengali, cut);
        assert_eq!(before, "আমি");
        assert_eq!(after, " ভালো আছি");
        let (trailing, empty) = super::split_scintilla_line(b"hello \r\n", 6);
        assert_eq!(trailing, "hello ");
        assert_eq!(empty, "");
        assert_eq!(
            super::split_scintilla_line(b"", 0),
            (String::new(), String::new())
        );
    }

    #[test]
    fn write_anywhere_diagnostics_are_metadata_only() {
        let value = serde_json::to_value(super::WriteAnywhereDiagnostics {
            enabled: true,
            app_id: "notepad++".into(),
            app_name: "Notepad++".into(),
            field_kind: "normal".into(),
            reader: "scintilla".into(),
            gate: "eligible".into(),
            line_chars: 12,
            has_caret: true,
            exact: true,
            learned_words: 4,
            local_offers: 1,
            alternatives: 2,
            active_source: "local".into(),
            ai_state: "streaming".into(),
            ghost_phase: "ai-pending".into(),
            proofread_state: "idle".into(),
            last_local_us: 120,
            last_local_build_us: 80,
            local_worker_jobs: 3,
            local_worker_drops: 1,
            local_cache_hits: 2,
            overlay_emit_skips: 4,
            overlay_place_skips: 5,
            last_uia_read_us: 64,
            last_ai_first_token_ms: 842,
            last_hide_reason: String::new(),
            floating_ai_enabled: true,
            icon_visible: true,
            icon_hidden_reason: String::new(),
            icon_transitions: 2,
            uia_available: true,
        })
        .expect("diagnostics serialize");
        let object = value.as_object().expect("diagnostics object");
        for forbidden in [
            "text",
            "line",
            "suffix",
            "title",
            "windowTitle",
            "url",
            "selection",
            "key",
            "replacement",
            "prompt",
        ] {
            assert!(
                !object.contains_key(forbidden),
                "diagnostics must not include {forbidden}"
            );
        }
        assert_eq!(object["appId"], "notepad++");
        assert_eq!(object["reader"], "scintilla");
    }

    #[test]
    fn sentence_punctuation_and_space_preview_matches_accept_text() {
        assert_eq!(
            super::ensure_sentence_punctuation("Hello world".into(), "world"),
            "Hello world."
        );
        assert_eq!(
            super::ensure_sentence_punctuation("What time is it".into(), "is it"),
            "What time is it?"
        );
        assert_eq!(
            super::ensure_sentence_punctuation("He said hi. What time is it".into(), "is it"),
            "He said hi. What time is it?"
        );
        let bengali =
            "\u{0986}\u{09AE}\u{09BF} \u{09AD}\u{09BE}\u{09B2}\u{09CB} \u{0986}\u{099B}\u{09BF}";
        let fixed = super::ensure_sentence_punctuation(bengali.into(), "\u{0986}\u{099B}\u{09BF}");
        assert!(fixed.ends_with('\u{0964}'), "got {fixed}");
        assert_eq!(
            super::ensure_sentence_punctuation("Hello world.".into(), "world."),
            "Hello world."
        );

        let make = |replacement: &str, suffix: &str| Offer {
            base: "Hello".into(),
            replacement: replacement.into(),
            suffix: suffix.into(),
            allow_replace: true,
            app_id: "notepad".into(),
            target: 1,
            origin: OfferOrigin::Local,
        };
        let mut plain = make("Hello there", "");
        super::decorate_ghost_spacing(&mut plain);
        assert_eq!(plain.replacement, "Hello there ");
        assert_eq!(super::ghost_text(&plain), (" there ".to_string(), false));

        let mut punctuated = make("Hello there.", "");
        super::decorate_ghost_spacing(&mut punctuated);
        assert_eq!(punctuated.replacement, "Hello there.");
        assert_eq!(
            super::ghost_text(&punctuated),
            (" there.".to_string(), false)
        );

        // Mid-line ghosts show a fix chip and never gain a trailing space.
        let mut mid = make("Hello there", "friend");
        super::decorate_ghost_spacing(&mut mid);
        assert_eq!(mid.replacement, "Hello there");
        assert!(super::ghost_text(&mid).1);
    }

    #[test]
    fn local_ghost_failures_are_classified_without_false_runtime_toasts() {
        use super::{classify_local_ghost_failure, LocalGhostFailure};
        use crate::local_model::ModelPackError;
        assert_eq!(
            classify_local_ghost_failure(&ModelPackError::Busy),
            LocalGhostFailure::Silent
        );
        assert_eq!(
            classify_local_ghost_failure(&ModelPackError::Invalid(
                "local generation cancelled".into()
            )),
            LocalGhostFailure::Silent
        );
        assert_eq!(
            classify_local_ghost_failure(&ModelPackError::SensitiveContent),
            LocalGhostFailure::Silent
        );
        match classify_local_ghost_failure(&ModelPackError::InsufficientRam {
            required_mb: 2978,
            available_mb: 1500,
        }) {
            LocalGhostFailure::Notice { code, message } => {
                assert_eq!(code, "local.insufficient_ram");
                assert!(message.contains("2978"));
                assert!(message.contains("1500"));
            }
            other => panic!("unexpected RAM classification: {other:?}"),
        }
        match classify_local_ghost_failure(&ModelPackError::RuntimeUnavailable(
            "pinned runtime missing".into(),
        )) {
            LocalGhostFailure::Report { code, message } => {
                assert_eq!(code, "local.runtime_missing");
                assert!(!message.contains("Reinstall"));
            }
            other => panic!("unexpected runtime classification: {other:?}"),
        }
    }

    #[test]
    fn merge_ai_adds_punctuation_to_a_multi_word_continuation() {
        assert_eq!(
            super::merge_ai("I will send", "you the file"),
            Some("I will send you the file.".into())
        );
        assert_eq!(
            super::merge_ai("What time", "is the meeting"),
            Some("What time is the meeting?".into())
        );
        assert_eq!(
            super::merge_ai("I will send", "the file."),
            Some("I will send the file.".into())
        );
    }

    #[test]
    fn whatsapp_web_message_is_chat_and_not_site_blocked() {
        assert_eq!(
            classify_field_text("chrome", "Type a message", "", "Document"),
            FieldKind::Chat
        );
        assert_eq!(
            classify_field_text("msedge", "Type a message", "", "Group"),
            FieldKind::Chat
        );
        let decision = crate::site_rules::classify(
            "chrome",
            "WhatsApp - Google Chrome",
            "Type a message",
            FieldKind::Chat,
        );
        assert!(!decision.blocked);
    }

    #[test]
    fn offer_identity_keeps_trailing_spaces_and_normalizes_linebreaks() {
        let trained = offer("hello ", "hello there ");
        assert!(offer_matches_line(&trained, "hello ", ""));
        // A line ending in a space must not look stale/missing every poll.
        assert!(!offer_matches_line(&trained, "hello", ""));
        assert!(!offer_matches_line(&trained, "hello ", "x"));
        let mut crlf = offer("hello \r\n", "hello there ");
        crlf.suffix = "after\r\n".into();
        assert!(offer_matches_line(&crlf, "hello ", "after"));
        assert!(same_offer_line("hello ", "hello "));
        assert!(!same_offer_line("hello ", "hello"));
        assert_eq!(line_without_linebreaks("hello \r\n"), "hello ");
    }

    #[test]
    fn local_ai_and_ghost_gates_wait_for_quiet_and_cold_loads() {
        assert_eq!(local_ai_delay("instant"), Duration::from_millis(250));
        assert_eq!(local_ai_delay("balanced"), Duration::from_millis(400));
        assert_eq!(local_ai_delay("pause"), Duration::from_millis(900));
        assert_eq!(ghost_paint_idle("instant"), Duration::from_millis(40));
        assert_eq!(ghost_paint_idle("balanced"), Duration::from_millis(140));
        assert_eq!(ghost_paint_idle("pause"), Duration::from_millis(300));
        assert!(!should_start_auto_local_ai(
            Duration::from_millis(100),
            "balanced",
            true
        ));
        assert!(should_start_auto_local_ai(
            Duration::from_millis(700),
            "balanced",
            true
        ));
        // Cold local pack: a short pause must not start a long model load.
        assert!(!should_start_auto_local_ai(
            Duration::from_millis(700),
            "balanced",
            false
        ));
        assert!(should_start_auto_local_ai(
            Duration::from_millis(1700),
            "balanced",
            false
        ));
    }

    #[test]
    fn read_only_icon_hide_requires_confirmation_and_resets_on_surface() {
        let started = Instant::now();
        let hold = Duration::from_millis(300);
        let mut since = None;
        assert!(!read_only_should_hide(&mut since, started, true, hold));
        assert!(since.is_some());
        assert!(!read_only_should_hide(
            &mut since,
            started + Duration::from_millis(100),
            true,
            hold
        ));
        // A valid writable read in between resets the confirmation window.
        assert!(!read_only_should_hide(
            &mut since,
            started + Duration::from_millis(150),
            false,
            hold
        ));
        assert!(since.is_none());
        assert!(!read_only_should_hide(
            &mut since,
            started + Duration::from_millis(200),
            true,
            hold
        ));
        assert!(read_only_should_hide(
            &mut since,
            started + Duration::from_millis(500),
            true,
            hold
        ));
    }

    #[test]
    fn source_badge_marks_local_or_ai_and_counts_alternatives() {
        assert_eq!(super::source_badge_text(OfferOrigin::Local, 0, 1), "LOCAL");
        assert_eq!(
            super::source_badge_text(OfferOrigin::DictionaryLocal, 1, 3),
            "LOCAL 2/3"
        );
        assert_eq!(super::source_badge_text(OfferOrigin::Ai, 0, 2), "AI 1/2");
        assert_eq!(super::source_badge_text(OfferOrigin::AiFix, 0, 1), "AI");
    }

    #[test]
    fn source_badge_box_sits_above_caret_and_clamps_to_work_area() {
        let caret = RECT {
            left: 100,
            top: 100,
            right: 101,
            bottom: 118,
        };
        let above = super::layout_source_badge_box(caret, 5, 1.0, Some((0, 0, 800, 600)));
        assert_eq!(above.left, 100);
        assert!(above.bottom <= caret.top);
        assert!(above.right > above.left);

        let top_edge = RECT {
            left: 10,
            top: 2,
            right: 11,
            bottom: 20,
        };
        let flipped = super::layout_source_badge_box(top_edge, 5, 1.0, Some((0, 0, 800, 600)));
        assert!(flipped.top >= top_edge.bottom);
        assert!(flipped.top >= 0 && flipped.bottom <= 600);

        let right_edge = RECT {
            left: 795,
            top: 100,
            right: 796,
            bottom: 118,
        };
        let clamped = super::layout_source_badge_box(right_edge, 9, 1.0, Some((0, 0, 800, 600)));
        assert!(clamped.right <= 798);
    }

    #[test]
    fn shown_matches_is_stable_and_rejects_changed_offer_or_caret() {
        let local = offer("hello ", "hello there ");
        let shown = super::Shown {
            offers: vec![local],
            index: 0,
            caret: RECT {
                left: 10,
                top: 20,
                right: 11,
                bottom: 38,
            },
            font_px: 15.0,
            font_style: FontStyle::default(),
            dark: false,
            chips: Vec::new(),
        };
        let mut same = shown.clone();
        assert!(shown_matches(&shown, &same));
        same.offers[0].replacement = "hello world ".into();
        assert!(!shown_matches(&shown, &same));
        let mut moved = shown.clone();
        moved.caret.left += 4;
        assert!(!shown_matches(&shown, &moved));
    }

    #[test]
    fn explicit_ai_guard_blocks_automatic_work_and_releases() {
        let before = super::EXPLICIT_AI_ACTIVE.load(Ordering::SeqCst);
        let guard = ExplicitAiGuard::begin();
        assert_eq!(super::EXPLICIT_AI_ACTIVE.load(Ordering::SeqCst), before + 1);
        drop(guard);
        assert_eq!(super::EXPLICIT_AI_ACTIVE.load(Ordering::SeqCst), before);
    }

    #[test]
    fn priority_and_rendering_wiring_stays_present() {
        let source = include_str!("assist.rs").replace("\r\n", "\n");
        assert!(source.contains("runtime.run_when_available(request, EXPLICIT_LOCAL_AI_WAIT)"));
        assert!(source.contains("run_caret_ai_with_source(app, request, local, true)"));
        assert!(source.contains("run_caret_ai_with_source(app, request, local, false)"));
        assert!(source.contains("run_meaning_ai"));
        assert!(
            source.contains("run_proofread_ai(&app, &request, local, &state().proofread_cancel)")
        );
        assert!(source.contains("run_streaming_with_limit("));
        assert!(source.contains("execute_streaming_ghost(candidate, &key, request"));
        assert!(source.contains("let _explicit = ExplicitAiGuard::begin();"));
        assert!(source.contains("offer_matches_line(&offer, &line, &suffix)"));
        assert!(source.contains("if same_visible {"));
        assert!(source.contains("read_only_should_hide("));
        assert!(source.contains("should_request_auto_ai("));
        assert!(source.contains("dictionary.complete_local(prefix, 3)"));
        assert!(source.contains("dictionary.complete_shared(prefix, 3)"));
        assert!(source.contains("OfferOrigin::DictionaryLocal => \"local-dictionary\""));
        assert!(source.contains("OfferOrigin::DictionaryShared => \"shared-dictionary\""));
        let banned = ["offer.base.trim_end() !=", "line"].concat();
        assert!(!source.contains(&banned));
    }

    #[test]
    fn local_dictionary_completion_helpers_are_conservative() {
        assert_eq!(trailing_completion_prefix("please pro"), Some((7, "pro")));
        assert_eq!(trailing_completion_prefix("hello "), None);
        assert_eq!(trailing_completion_prefix("a"), None);
        assert_eq!(trailing_completion_prefix("hello123"), None);
        assert_eq!(trailing_completion_prefix("মি"), Some((0, "মি")));
        assert_eq!(trailing_completion_prefix("আমি"), Some((0, "আমি")));
        assert_eq!(trailing_completion_prefix("aমি"), None);
        assert_eq!(trailing_completion_prefix("prompt."), None);
        assert_eq!(match_completion_case("pro", "prompt"), "prompt");
        assert_eq!(match_completion_case("Pro", "prompt"), "Prompt");
        assert!(should_request_auto_ai(true, false));
        assert!(!should_request_auto_ai(true, true));
        assert!(!should_request_auto_ai(false, false));
    }

    #[test]
    fn async_ghost_runtime_queues_keys_and_keeps_overlay_stable() {
        let source = include_str!("assist.rs").replace("\r\n", "\n");
        let main = include_str!("main.rs").replace("\r\n", "\n");
        let hook_start = source
            .find("unsafe extern \"system\" fn keyboard_hook")
            .expect("keyboard hook");
        let hook_end = source[hook_start..]
            .find("fn wait_for_accept_release")
            .map(|offset| hook_start + offset)
            .unwrap_or(source.len());
        let hook = &source[hook_start..hook_end];
        assert!(hook.contains("send_hook_command(GhostCommand::Accept)"));
        assert!(hook.contains("send_hook_command(GhostCommand::Hide)"));
        assert!(!hook.contains("std::thread::spawn"));
        assert!(!hook.contains("read_focused_field"));
        assert!(source.contains("lekhok-ghost-keys"));
        assert!(source.contains("lekhok-ghost-accept"));
        assert!(source.contains("lekhok-assist-hook"));
        assert!(source.contains("send_assist_window") || source.contains("show_assist_window"));
        assert!(source.contains("clear_offer_keep_window"));
        assert!(source.contains("assist_window_is_visible"));
        assert!(source.contains("lock_uia_access()"));
        assert!(source.contains("fn flush_learned_profile(_app: &AppHandle) {}"));
        assert!(source.contains("force suggest cycled local alternative"));
        assert!(source.contains(".shadow(false)"));
        assert!(source.contains("fn source_badge_text"));
        assert!(source.contains("if !force {\n        if let Some(cached) = ghost_cache_get"));
        assert!(source.contains("if !force && ghost_text(&current).1"));
        assert!(source.contains("if force && existing_ai"));
        assert!(source.contains("Offer a different natural continuation"));
        assert!(source.contains("line_ended_enter"));
        assert!(main.contains("assist::queue_force_suggest(app)"));
    }

    #[test]
    fn keyless_private_lan_ghost_ai_is_allowed() {
        let source = include_str!("assist.rs").replace("\r\n", "\n");
        assert!(
            source.contains("if key.trim().is_empty() && !ai::endpoint_accepts_keyless(&config)")
        );
    }

    #[test]
    fn compose_ai_chip_accepts_only_an_exact_continuation() {
        // Echoed continuation: the chip replaces only the in-memory preview.
        let chip = compose_ai_chip_from_answer("Earlier ", "আমি", "Earlier আমি ভালো আছি।")
            .expect("pure continuation");
        assert_eq!(chip, "আমি ভালো আছি।");

        // Bare continuation from small models is appended after the preview
        // when the echoed-base split fails closed (for example script switch).
        let chip = compose_ai_chip_from_answer("", "hello", "বিশ্ব আজ").expect("bare continuation");
        assert_eq!(chip, "hello বিশ্ব আজ।");

        // Any correction of the typed base is rejected instead of applied
        // silently through a chip.
        assert!(compose_ai_chip_from_answer("i ", "went", "I went to the store.").is_none());
        assert!(compose_ai_chip_from_answer("", "hello", "hello").is_none());
        assert!(compose_ai_chip_from_answer("", "hello", "").is_none());
        assert!(
            compose_ai_chip_from_answer("", "hello", "a completely different sentence here")
                .is_none()
        );
    }
}
