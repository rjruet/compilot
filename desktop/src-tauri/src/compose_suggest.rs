//! Local-first suggestion chips for the caret compose overlay.
//!
//! Suggestions are computed off the keyboard-hook thread from the current
//! in-memory preview plus the existing bounded assist context where available.
//! Local completions and next-word continuations appear first; an opt-in AI
//! continuation is appended only after the normal quiet-pause, privacy and
//! cancellation gates. Nothing here is logged, learned or persisted.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use lekhok_core::{FieldKind, PredictRequest, PrivacyPolicy, SuggestionKind};

use crate::assist::{self, ComposeFieldContext};
use crate::compose_overlay::{self, ComposeChip};

const MAX_CHIPS: usize = 4;
const MAX_LOCAL_CHIPS: usize = 3;
const MAX_LOCAL_COMPLETIONS: usize = 2;
const MAX_LOCAL_CONTINUATIONS: usize = 2;
const MAX_CHIP_CHARS: usize = 64;
const MAX_CHIP_WORDS: usize = 5;
const MAX_PREVIEW_CHARS: usize = 64;
const AI_POLL: Duration = Duration::from_millis(25);

#[derive(Default)]
struct State {
    revision: u64,
    preview: String,
    board: Option<String>,
    chips: Vec<ComposeChip>,
    selected: usize,
    ai_cancel: Option<Arc<AtomicBool>>,
    context: Option<ComposeFieldContext>,
    context_probed: bool,
    last_ai: Option<(String, Instant)>,
}

struct LocalJob {
    revision: u64,
    preview: String,
}

struct AiJob {
    revision: u64,
    preview: String,
    context: Option<ComposeFieldContext>,
}

struct SuggestWorker<T> {
    started: AtomicBool,
    pending: Mutex<Option<T>>,
    wake: Condvar,
}

static STATE: Mutex<State> = Mutex::new(State {
    revision: 0,
    preview: String::new(),
    board: None,
    chips: Vec::new(),
    selected: 0,
    ai_cancel: None,
    context: None,
    context_probed: false,
    last_ai: None,
});
static LOCAL_WORKER: OnceLock<SuggestWorker<LocalJob>> = OnceLock::new();
static AI_WORKER: OnceLock<SuggestWorker<AiJob>> = OnceLock::new();

fn lock_state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|error| error.into_inner())
}

fn local_worker() -> &'static SuggestWorker<LocalJob> {
    LOCAL_WORKER.get_or_init(|| SuggestWorker {
        started: AtomicBool::new(false),
        pending: Mutex::new(None),
        wake: Condvar::new(),
    })
}

fn ai_worker() -> &'static SuggestWorker<AiJob> {
    AI_WORKER.get_or_init(|| SuggestWorker {
        started: AtomicBool::new(false),
        pending: Mutex::new(None),
        wake: Condvar::new(),
    })
}

fn ensure_workers(app: &AppHandle) {
    let local = local_worker();
    if !local.started.swap(true, Ordering::SeqCst) {
        let handle = app.clone();
        if thread::Builder::new()
            .name("lekhok-compose-suggest".into())
            .spawn(move || local_worker_loop(handle))
            .is_err()
        {
            local.started.store(false, Ordering::SeqCst);
        }
    }
    let ai = ai_worker();
    if !ai.started.swap(true, Ordering::SeqCst) {
        let handle = app.clone();
        if thread::Builder::new()
            .name("lekhok-compose-ai".into())
            .spawn(move || ai_worker_loop(handle))
            .is_err()
        {
            ai.started.store(false, Ordering::SeqCst);
        }
    }
}

/// Update the suggestion state for a new compose preview. Empty previews clear
/// and hide; error previews keep the visible composition but drop chips and
/// invalidate in-flight AI work.
pub(crate) fn update_preview(app: &AppHandle, preview: &str, board: Option<&str>, error: bool) {
    if preview.trim().is_empty() {
        clear(app);
        return;
    }
    let board = board.map(str::to_string).filter(|value| !value.is_empty());
    if error {
        let mut state = lock_state();
        state.revision = state.revision.wrapping_add(1);
        state.preview = preview.to_string();
        state.board = board;
        state.chips.clear();
        state.selected = 0;
        if let Some(cancel) = state.ai_cancel.take() {
            cancel.store(true, Ordering::SeqCst);
        }
        compose_overlay::update(app, preview, state.board.as_deref(), &state.chips, 0);
        return;
    }
    ensure_workers(app);
    let revision = {
        let mut state = lock_state();
        state.revision = state.revision.wrapping_add(1);
        state.preview = preview.to_string();
        state.board = board;
        state.chips.clear();
        state.selected = 0;
        if let Some(cancel) = state.ai_cancel.take() {
            cancel.store(true, Ordering::SeqCst);
        }
        compose_overlay::update(app, preview, state.board.as_deref(), &state.chips, 0);
        state.revision
    };
    let worker = local_worker();
    if let Ok(mut slot) = worker.pending.lock() {
        *slot = Some(LocalJob {
            revision,
            preview: preview.to_string(),
        });
    }
    worker.wake.notify_one();
}

/// Clear all suggestion state and hide the compose overlay. Pending and
/// in-flight AI work is cancelled by invalidating the revision and setting the
/// per-job cancel flag.
pub(crate) fn clear(app: &AppHandle) {
    {
        let mut state = lock_state();
        state.revision = state.revision.wrapping_add(1);
        state.preview.clear();
        state.board = None;
        state.chips.clear();
        state.selected = 0;
        state.context = None;
        state.context_probed = false;
        state.last_ai = None;
        if let Some(cancel) = state.ai_cancel.take() {
            cancel.store(true, Ordering::SeqCst);
        }
        compose_overlay::hide(app);
    }
    if let Some(worker) = LOCAL_WORKER.get() {
        if let Ok(mut slot) = worker.pending.lock() {
            *slot = None;
        }
        worker.wake.notify_all();
    }
    if let Some(worker) = AI_WORKER.get() {
        if let Ok(mut slot) = worker.pending.lock() {
            *slot = None;
        }
        worker.wake.notify_all();
    }
}

fn current_revision(revision: u64) -> bool {
    lock_state().revision == revision
}

fn preview_is_current(revision: u64, preview: &str) -> bool {
    let state = lock_state();
    state.revision == revision && state.preview == preview
}

fn target_active(app: &AppHandle, context: &Option<ComposeFieldContext>) -> bool {
    match context {
        Some(current) => assist::compose_target_allowed(app, current),
        None => crate::keyboard_input::gate_snapshot().is_some(),
    }
}

fn schedule_ai(
    app: &AppHandle,
    revision: u64,
    preview: String,
    context: Option<ComposeFieldContext>,
) {
    if !assist::compose_ai_enabled(app) || !target_active(app, &context) {
        return;
    }
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut state = lock_state();
        if state.revision != revision || state.preview != preview {
            return;
        }
        if let Some(previous) = state.ai_cancel.replace(cancel) {
            previous.store(true, Ordering::SeqCst);
        }
    }
    let worker = ai_worker();
    if let Ok(mut slot) = worker.pending.lock() {
        *slot = Some(AiJob {
            revision,
            preview,
            context,
        });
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
        if !current_revision(job.revision) {
            continue;
        }
        let enabled = assist::compose_chips_enabled(&app);
        let (context, probe) = {
            let state = lock_state();
            if state.revision != job.revision || state.preview != job.preview {
                continue;
            }
            (state.context.clone(), !state.context_probed)
        };
        let context = if !enabled {
            None
        } else if probe {
            let probed = assist::compose_field_context(&app);
            let mut state = lock_state();
            if state.revision == job.revision && state.preview == job.preview {
                state.context = probed.clone();
                state.context_probed = true;
            }
            probed
        } else {
            context
        };
        let chips = if enabled {
            build_local_chips(&app, &job.preview, context.as_ref())
        } else {
            Vec::new()
        };
        let applied = {
            let mut state = lock_state();
            if state.revision != job.revision || state.preview != job.preview {
                false
            } else {
                state.chips = chips;
                state.selected = 0;
                compose_overlay::update(
                    &app,
                    &state.preview,
                    state.board.as_deref(),
                    &state.chips,
                    state.selected,
                );
                true
            }
        };
        if applied && enabled {
            schedule_ai(&app, job.revision, job.preview, context);
        }
    }
}

fn ai_worker_loop(app: AppHandle) {
    let worker = ai_worker();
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
        if job.preview.trim().is_empty() || !preview_is_current(job.revision, &job.preview) {
            continue;
        }
        if !assist::compose_ai_enabled(&app) || !target_active(&app, &job.context) {
            continue;
        }
        let cancel = {
            let state = lock_state();
            if state.revision != job.revision || state.preview != job.preview {
                continue;
            }
            state
                .ai_cancel
                .clone()
                .unwrap_or_else(|| Arc::new(AtomicBool::new(false)))
        };
        let delay = assist::compose_ai_delay(&app);
        let started = Instant::now();
        let mut cancelled = false;
        while started.elapsed() < delay {
            if cancel.load(Ordering::SeqCst) || !preview_is_current(job.revision, &job.preview) {
                cancelled = true;
                break;
            }
            let remaining = delay.saturating_sub(started.elapsed());
            thread::sleep(remaining.min(AI_POLL));
        }
        if cancelled
            || cancel.load(Ordering::SeqCst)
            || !preview_is_current(job.revision, &job.preview)
            || !target_active(&app, &job.context)
        {
            continue;
        }
        let now = Instant::now();
        let min_interval = assist::compose_ai_min_interval(&app);
        {
            let mut state = lock_state();
            if state.revision != job.revision || state.preview != job.preview {
                continue;
            }
            if let Some((last_preview, last_at)) = state.last_ai.as_ref() {
                if last_preview == &job.preview || now.duration_since(*last_at) < min_interval {
                    continue;
                }
            }
            state.last_ai = Some((job.preview.clone(), now));
        }
        let Some(text) =
            assist::compose_ai_suggestion(&app, &job.preview, job.context.as_ref(), &cancel)
        else {
            continue;
        };
        if cancel.load(Ordering::SeqCst)
            || !preview_is_current(job.revision, &job.preview)
            || !target_active(&app, &job.context)
        {
            continue;
        }
        let mut state = lock_state();
        if state.revision != job.revision || state.preview != job.preview {
            continue;
        }
        let mut selected = state.selected;
        if append_ai_chip(&mut state.chips, &mut selected, text) {
            state.selected = selected;
            compose_overlay::update(
                &app,
                &state.preview,
                state.board.as_deref(),
                &state.chips,
                state.selected,
            );
        }
    }
}

/// Bounded slice of the existing focused-field context used for ranking.
struct LocalChipInput<'a> {
    preview: &'a str,
    field_line: &'a str,
    field_context: Option<&'a str>,
    app_id: Option<&'a str>,
    field_kind: FieldKind,
}

fn completion_prefix_char(ch: char) -> bool {
    ch.is_alphabetic() || ('\u{0980}'..='\u{09FF}').contains(&ch)
}

/// True when appending at the caret cannot corrupt the next word. A suffix
/// that starts with a letter/digit/Indic code point means the caret is inside a
/// word, so no suggestion chip is offered.
fn compose_suffix_safe(suffix: &str) -> bool {
    let Some(first) = suffix.chars().next() else {
        return true;
    };
    !(first.is_alphanumeric() || ('\u{0980}'..='\u{09FF}').contains(&first))
}

fn build_local_chips_with<F>(
    engine: &mut lekhok_core::Engine,
    input: &LocalChipInput<'_>,
    dictionary_complete: F,
) -> Vec<ComposeChip>
where
    F: Fn(&str) -> Vec<String>,
{
    let preview = input.preview.trim();
    if preview.is_empty() || preview.chars().count() > MAX_PREVIEW_CHARS {
        return Vec::new();
    }
    let policy = PrivacyPolicy::default();
    let virtual_line = format!("{}{}", input.field_line, preview);
    if policy
        .check(input.field_kind, input.app_id, &virtual_line, true)
        .is_some()
    {
        return Vec::new();
    }
    if input
        .field_context
        .is_some_and(|context| policy.contains_context_secret(context))
    {
        return Vec::new();
    }
    let context_arg = input.field_context.map(str::to_string);
    let preview_chars = preview.chars().count();
    let mut completions: Vec<String> = Vec::new();
    let mut continuations: Vec<String> = Vec::new();

    let completion = engine.predict(&PredictRequest {
        text_before: virtual_line.clone(),
        context: context_arg.clone(),
        app_id: input.app_id.map(str::to_string),
        field_kind: input.field_kind,
        max_words: None,
        language: None,
    });
    if completion.blocked.is_some() {
        return Vec::new();
    }
    for suggestion in completion.suggestions {
        if suggestion.kind == SuggestionKind::WordCompletion
            && suggestion.replace_chars == preview_chars
        {
            let text = suggestion.text.trim();
            if !text.is_empty() && !text.eq_ignore_ascii_case(preview) {
                push_unique_text(&mut completions, text);
            }
        }
    }

    let next = engine.predict(&PredictRequest {
        text_before: format!("{virtual_line} "),
        context: context_arg,
        app_id: input.app_id.map(str::to_string),
        field_kind: input.field_kind,
        max_words: None,
        language: None,
    });
    if next.blocked.is_none() {
        for suggestion in next.suggestions {
            if suggestion.kind != SuggestionKind::Correction && suggestion.replace_chars == 0 {
                let text = suggestion.text.trim();
                if !text.is_empty() {
                    push_unique_text(&mut continuations, text);
                }
            }
        }
    }

    if (2..=32).contains(&preview_chars) && preview.chars().all(completion_prefix_char) {
        let lower_preview = preview.to_lowercase();
        for candidate in dictionary_complete(preview) {
            let candidate = candidate.trim();
            if candidate.is_empty() || candidate.eq_ignore_ascii_case(preview) {
                continue;
            }
            if !candidate.to_lowercase().starts_with(&lower_preview) {
                continue;
            }
            push_unique_text(&mut completions, candidate);
        }
    }

    let mut chips: Vec<ComposeChip> = Vec::new();
    for text in completions.into_iter().take(MAX_LOCAL_COMPLETIONS) {
        let text = clip_compose_phrase(&text);
        if text.is_empty() || text == preview {
            continue;
        }
        if chips.iter().any(|chip| chip.text == text) {
            continue;
        }
        chips.push(ComposeChip {
            text,
            kind: "completion".to_string(),
            source: "local".to_string(),
        });
        if chips.len() >= MAX_LOCAL_CHIPS {
            break;
        }
    }
    let continuation_slots = MAX_LOCAL_CHIPS
        .saturating_sub(chips.len())
        .min(MAX_LOCAL_CONTINUATIONS);
    for text in continuations.into_iter().take(continuation_slots) {
        let text = clip_compose_phrase(&text);
        if text.is_empty() {
            continue;
        }
        let full = if starts_with_attached_punctuation(&text) {
            format!("{preview}{text}")
        } else {
            format!("{preview} {text}")
        };
        let full = clip_compose_phrase(&full);
        if full.is_empty() || full == preview {
            continue;
        }
        if chips.iter().any(|chip| chip.text == full) {
            continue;
        }
        chips.push(ComposeChip {
            text: full,
            kind: "continuation".to_string(),
            source: "local".to_string(),
        });
        if chips.len() >= MAX_LOCAL_CHIPS {
            break;
        }
    }
    chips
}

fn build_local_chips(
    app: &AppHandle,
    preview: &str,
    context: Option<&ComposeFieldContext>,
) -> Vec<ComposeChip> {
    if !assist::compose_chips_enabled(app) {
        return Vec::new();
    }
    let preview = preview.trim();
    if preview.is_empty() || preview.chars().count() > MAX_PREVIEW_CHARS {
        return Vec::new();
    }
    if crate::keyboard_input::gate_snapshot().is_none() {
        return Vec::new();
    }
    if let Some(current) = context {
        if !assist::compose_target_allowed(app, current) || !compose_suffix_safe(&current.suffix) {
            return Vec::new();
        }
    }
    let Some(app_state) = app.try_state::<crate::AppState>() else {
        return Vec::new();
    };
    let mut engine = match app_state.engine.lock() {
        Ok(engine) => engine,
        Err(_) => return Vec::new(),
    };
    let input = LocalChipInput {
        preview,
        field_line: context.map(|value| value.line.as_str()).unwrap_or(""),
        field_context: context
            .map(|value| value.context.as_str())
            .filter(|value| !value.is_empty()),
        app_id: context.map(|value| value.app_id.as_str()),
        field_kind: context
            .map(|value| value.field_kind)
            .unwrap_or(FieldKind::Normal),
    };
    let dictionary = app.try_state::<crate::dictionary::DictionaryState>();
    build_local_chips_with(&mut engine, &input, |prefix| {
        let Some(dictionary) = dictionary.as_ref() else {
            return Vec::new();
        };
        if !(2..=32).contains(&prefix.chars().count())
            || !prefix.chars().all(completion_prefix_char)
            || dictionary.is_valid_word(prefix)
        {
            return Vec::new();
        }
        let mut candidates = dictionary.complete_local(prefix, 3);
        if candidates.is_empty() {
            candidates = dictionary.complete_shared(prefix, 3);
        }
        candidates
    })
}

fn push_unique_text(values: &mut Vec<String>, value: &str) {
    let value = value.trim();
    if value.is_empty() || values.iter().any(|existing| existing == value) {
        return;
    }
    values.push(value.to_string());
}

fn starts_with_attached_punctuation(text: &str) -> bool {
    text.trim_start().chars().next().is_some_and(|ch| {
        matches!(
            ch,
            '.' | ',' | '!' | '?' | ';' | ':' | ')' | ']' | '}' | '%' | '।' | '॥'
        )
    })
}

fn clip_compose_phrase(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() || words.iter().any(|word| word.chars().any(char::is_control)) {
        return String::new();
    }
    let mut out = String::new();
    for word in words.iter().take(MAX_CHIP_WORDS) {
        let separator = usize::from(!out.is_empty());
        if out.chars().count() + word.chars().count() + separator > MAX_CHIP_CHARS {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    if out.is_empty() {
        words[0].chars().take(MAX_CHIP_CHARS).collect()
    } else {
        out
    }
}

fn append_ai_chip(chips: &mut Vec<ComposeChip>, selected: &mut usize, text: String) -> bool {
    let text = clip_compose_phrase(&text);
    if text.is_empty() || chips.len() >= MAX_CHIPS || chips.iter().any(|chip| chip.text == text) {
        return false;
    }
    chips.push(ComposeChip {
        text,
        kind: "continuation".to_string(),
        source: "ai".to_string(),
    });
    if *selected >= chips.len() {
        *selected = chips.len().saturating_sub(1);
    }
    true
}

/// Return the exact chip text for `preview` at the 1-based visible chip
/// `number`, without changing the current selection. The preview match
/// prevents a fast key from accepting stale chips.
pub(crate) fn numbered_text_for(preview: &str, number: usize) -> Option<String> {
    let state = lock_state();
    chip_text_for(&state, preview, number)
}

fn chip_text_for(state: &State, preview: &str, number: usize) -> Option<String> {
    if number == 0 || state.preview != preview {
        return None;
    }
    state
        .chips
        .get(number - 1)
        .map(|chip| chip.text.clone())
        .filter(|text| !text.is_empty())
}

/// Return the exact chip text for `preview`, if chips are current and one is
/// selected. The preview match prevents a fast key from accepting stale chips.
pub(crate) fn selected_text_for(preview: &str) -> Option<String> {
    let state = lock_state();
    chip_text_for(&state, preview, state.selected + 1)
}

/// Cycle the selected chip while compose chips exist. Returns `None` when it
/// is not safe to consume the key (no alternative, or a stale preview).
pub(crate) fn cycle_for(preview: &str, delta: isize) -> Option<usize> {
    let mut state = lock_state();
    if state.preview != preview || state.chips.len() <= 1 {
        return None;
    }
    let len = state.chips.len() as isize;
    let next = (state.selected as isize + delta).rem_euclid(len) as usize;
    state.selected = next;
    Some(next)
}

/// Re-emit the current chip selection after the hook cycles it.
pub(crate) fn publish_selection(app: &AppHandle, preview: &str) {
    let mut state = lock_state();
    if state.preview != preview {
        return;
    }
    if state.chips.is_empty() {
        state.selected = 0;
    } else if state.selected >= state.chips.len() {
        state.selected = 0;
    }
    compose_overlay::update(
        app,
        &state.preview,
        state.board.as_deref(),
        &state.chips,
        state.selected,
    );
}

/// Test seam: populate suggestion state for the current preview.
#[cfg(test)]
pub(crate) fn set_test_chips(preview: &str, chips: Vec<ComposeChip>) {
    let mut state = lock_state();
    state.revision = state.revision.wrapping_add(1);
    state.preview = preview.to_string();
    state.board = None;
    state.chips = chips;
    state.selected = 0;
}

#[cfg(test)]
pub(crate) fn test_clear() {
    let mut state = lock_state();
    state.revision = state.revision.wrapping_add(1);
    state.preview.clear();
    state.board = None;
    state.chips.clear();
    state.selected = 0;
    state.context = None;
    state.context_probed = false;
    state.last_ai = None;
    if let Some(cancel) = state.ai_cancel.take() {
        cancel.store(true, Ordering::SeqCst);
    }
}

#[cfg(test)]
static TEST_MUTEX: Mutex<()> = Mutex::new(());

#[cfg(test)]
pub(crate) fn test_guard() -> std::sync::MutexGuard<'static, ()> {
    TEST_MUTEX
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local_chip(text: &str, kind: &str) -> ComposeChip {
        ComposeChip {
            text: text.to_string(),
            kind: kind.to_string(),
            source: "local".to_string(),
        }
    }

    #[test]
    fn compose_chip_clipping_is_word_bounded_and_bounded() {
        let clipped = clip_compose_phrase("one two three four five six seven");
        assert_eq!(clipped, "one two three four five");
        assert!(
            clip_compose_phrase("x".repeat(100).as_str())
                .chars()
                .count()
                <= MAX_CHIP_CHARS
        );
        assert_eq!(clip_compose_phrase("  \"বাংলা ভাষা\"  "), "\"বাংলা ভাষা\"");
        assert_eq!(clip_compose_phrase("line\nbreak"), "line break");
        assert_eq!(clip_compose_phrase("\u{0}bad"), "");
        assert_eq!(clip_compose_phrase("   "), "");
    }

    #[test]
    fn compose_selection_matches_current_preview_only() {
        let _guard = test_guard();
        test_clear();
        let preview = "__compose_chip_preview_unique__";
        set_test_chips(
            preview,
            vec![
                local_chip("chip-one", "completion"),
                ComposeChip {
                    text: "chip-two".into(),
                    kind: "continuation".into(),
                    source: "ai".into(),
                },
            ],
        );
        assert_eq!(selected_text_for(preview), Some("chip-one".to_string()));
        assert_eq!(selected_text_for("other-preview"), None);
        assert_eq!(cycle_for(preview, 1), Some(1));
        assert_eq!(selected_text_for(preview), Some("chip-two".to_string()));
        assert_eq!(cycle_for(preview, 1), Some(0));
        assert_eq!(cycle_for("other-preview", 1), None);
        test_clear();
    }

    #[test]
    fn compose_numbered_chip_lookup_ignores_selection_and_stale_previews() {
        let _guard = test_guard();
        test_clear();
        let preview = "__compose_chip_number_unique__";
        set_test_chips(
            preview,
            vec![
                local_chip("chip-one", "completion"),
                ComposeChip {
                    text: "chip-two".into(),
                    kind: "continuation".into(),
                    source: "ai".into(),
                },
            ],
        );
        assert_eq!(numbered_text_for(preview, 1), Some("chip-one".to_string()));
        assert_eq!(numbered_text_for(preview, 2), Some("chip-two".to_string()));
        assert_eq!(numbered_text_for(preview, 0), None);
        assert_eq!(numbered_text_for(preview, 3), None);
        assert_eq!(numbered_text_for("other-preview", 1), None);
        assert_eq!(cycle_for(preview, 1), Some(1));
        assert_eq!(numbered_text_for(preview, 1), Some("chip-one".to_string()));
        assert_eq!(numbered_text_for(preview, 2), Some("chip-two".to_string()));
        assert_eq!(selected_text_for(preview), Some("chip-two".to_string()));
        test_clear();
    }

    #[test]
    fn local_chips_offer_completions_then_continuations_locally() {
        let mut engine = lekhok_core::Engine::new();
        for _ in 0..5 {
            engine.observe("hello world");
        }
        let completion_input = LocalChipInput {
            preview: "hel",
            field_line: "",
            field_context: None,
            app_id: None,
            field_kind: FieldKind::Normal,
        };
        let chips = build_local_chips_with(&mut engine, &completion_input, |_| Vec::new());
        let first = chips.first().expect("learned prefix completion");
        assert_eq!(first.text, "hello");
        assert_eq!(first.kind, "completion");
        assert_eq!(first.source, "local");
        assert!(chips.iter().all(|chip| chip.source == "local"));

        let continuation_input = LocalChipInput {
            preview: "hello",
            field_line: "",
            field_context: None,
            app_id: None,
            field_kind: FieldKind::Normal,
        };
        let chips = build_local_chips_with(&mut engine, &continuation_input, |_| Vec::new());
        assert!(
            chips.iter().any(|chip| {
                chip.kind == "continuation" && chip.source == "local" && chip.text == "hello world"
            }),
            "expected local continuation, got {chips:?}"
        );

        let dictionary_input = LocalChipInput {
            preview: "pro",
            field_line: "",
            field_context: None,
            app_id: None,
            field_kind: FieldKind::Normal,
        };
        let chips = build_local_chips_with(&mut engine, &dictionary_input, |prefix| {
            vec![
                "project".to_string(),
                "process".to_string(),
                "other".to_string(),
            ]
            .into_iter()
            .filter(|candidate| candidate.starts_with(prefix))
            .collect()
        });
        assert_eq!(
            chips.first().map(|chip| chip.text.as_str()),
            Some("project")
        );
        assert!(chips.iter().all(|chip| chip.source == "local"));
    }

    #[test]
    fn local_chips_respect_privacy_and_bounded_counts() {
        let mut engine = lekhok_core::Engine::new();
        let secret_input = LocalChipInput {
            preview: "4111111111111111",
            field_line: "",
            field_context: None,
            app_id: None,
            field_kind: FieldKind::Normal,
        };
        assert!(build_local_chips_with(&mut engine, &secret_input, |_| Vec::new()).is_empty());
        let password_input = LocalChipInput {
            preview: "hel",
            field_line: "",
            field_context: None,
            app_id: None,
            field_kind: FieldKind::Password,
        };
        assert!(build_local_chips_with(&mut engine, &password_input, |_| Vec::new()).is_empty());
        let blocked_app_input = LocalChipInput {
            preview: "hel",
            field_line: "",
            field_context: None,
            app_id: Some("onepassword"),
            field_kind: FieldKind::Normal,
        };
        assert!(build_local_chips_with(&mut engine, &blocked_app_input, |_| Vec::new()).is_empty());
        let bounded_input = LocalChipInput {
            preview: "pro",
            field_line: "",
            field_context: None,
            app_id: None,
            field_kind: FieldKind::Normal,
        };
        let chips = build_local_chips_with(&mut engine, &bounded_input, |_| {
            vec![
                "project".into(),
                "process".into(),
                "program".into(),
                "progress".into(),
            ]
        });
        assert!(chips.len() <= MAX_LOCAL_CHIPS);
        assert!(chips
            .iter()
            .all(|chip| chip.text.chars().count() <= MAX_CHIP_CHARS));
    }

    #[test]
    fn ai_chip_appends_without_replacing_local_primary() {
        let mut chips = vec![
            local_chip("আমার", "completion"),
            local_chip("আমি ভালো", "continuation"),
        ];
        let mut selected = 0;
        assert!(append_ai_chip(
            &mut chips,
            &mut selected,
            "আমি ভালো আছি।".into()
        ));
        assert_eq!(selected, 0);
        assert_eq!(chips[0].text, "আমার");
        assert_eq!(chips[0].source, "local");
        assert_eq!(chips.last().map(|chip| chip.source.as_str()), Some("ai"));
        assert!(!append_ai_chip(
            &mut chips,
            &mut selected,
            "আমি ভালো আছি।".into()
        ));
        selected = 1;
        assert!(append_ai_chip(
            &mut chips,
            &mut selected,
            "আমি ভালো আছি না।".into()
        ));
        assert_eq!(selected, 1);
        assert_eq!(chips[1].source, "local");
        let mut extra = 0;
        loop {
            let candidate = format!("extra {extra}");
            extra += 1;
            if !append_ai_chip(&mut chips, &mut selected, candidate) {
                break;
            }
            assert!(chips.len() <= MAX_CHIPS);
        }
        assert!(chips.len() <= MAX_CHIPS);
    }

    #[test]
    fn suffix_safety_blocks_mid_word_appends() {
        assert!(compose_suffix_safe(""));
        assert!(compose_suffix_safe(" next"));
        assert!(compose_suffix_safe("."));
        assert!(!compose_suffix_safe("ld"));
        assert!(!compose_suffix_safe("বাংলা"));
        assert!(!compose_suffix_safe("2"));
    }
}
