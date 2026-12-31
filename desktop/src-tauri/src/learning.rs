//! Personal learning ingestion: exact-match skip, local-first spelling
//! correction, explicit AI spelling fallback, and corrected insert-only
//! profile updates.
//!
//! The keystroke path never calls AI or touches this module's network path.
//! Editor commits and the external UIA learner enqueue bounded text; one
//! background worker applies local correction synchronously and only asks the
//! configured model for the unresolved words/phrase when the explicit
//! `learningAiSpelling` setting is on.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::Mutex;

use lekhok_core::ai::{AiAction, AiActionRequest};
use lekhok_core::tokenizer;
use tauri::{AppHandle, Manager};

use crate::{dictionary, DesktopState};

const QUEUE_CAPACITY: usize = 256;
const MAX_LEARN_CHARS: usize = 2000;
const MAX_AI_SPELL_CHARS: usize = 1200;

static LEARNING_SENDER: Mutex<Option<SyncSender<(u64, String)>>> = Mutex::new(None);
static LEARNING_EPOCH: AtomicU64 = AtomicU64::new(0);

/// Start the single ordered learning worker once during app setup. Jobs are
/// applied in commit order; the worker saves the profile through the existing
/// encrypted atomic writer.
pub fn start(app: AppHandle) {
    let (sender, receiver) = mpsc::sync_channel::<(u64, String)>(QUEUE_CAPACITY);
    if let Ok(mut slot) = LEARNING_SENDER.lock() {
        if slot.is_some() {
            return;
        }
        *slot = Some(sender);
    }
    let _ = std::thread::Builder::new()
        .name("lekhok-learning".into())
        .spawn(move || {
            while let Ok((epoch, text)) = receiver.recv() {
                if epoch == LEARNING_EPOCH.load(Ordering::SeqCst) {
                    process_job(&app, &text);
                }
            }
        });
}

/// Queue a user-authored learned chunk. If the bounded queue is full the
/// chunk is dropped rather than blocking typing or growing without bound.
pub fn submit(text: String) {
    let text = text.trim().to_string();
    if text.is_empty() {
        return;
    }
    if let Ok(slot) = LEARNING_SENDER.lock() {
        if let Some(sender) = slot.as_ref() {
            let _ = sender.try_send((LEARNING_EPOCH.load(Ordering::SeqCst), text));
        }
    }
}

/// Drop every already-queued learning job by advancing the epoch. Called when
/// the user clears/repairs/forgets learned data so stale jobs cannot rewrite
/// the freshly cleaned profile.
pub fn clear_pending() {
    LEARNING_EPOCH.fetch_add(1, Ordering::SeqCst);
}

fn learning_paused(app: &AppHandle) -> bool {
    app.try_state::<crate::AppState>()
        .and_then(|state| state.engine.lock().ok().map(|engine| engine.is_paused()))
        .unwrap_or(true)
}

pub(crate) trait LocalLookup {
    fn correction(&self, lower: &str) -> Option<String>;
    fn is_learned(&self, lower: &str) -> bool;
    fn is_dictionary(&self, word: &str) -> bool;
    fn builtin_fix(&self, word: &str) -> Option<String>;
    fn dictionary_typo(&self, _word: &str) -> Option<String> {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LocalResolution {
    pub text: String,
    pub corrections: Vec<(String, String)>,
    pub unknown: Vec<String>,
}

struct RuntimeLookup<'a> {
    engine: &'a lekhok_core::Engine,
    dictionary: Option<&'a dictionary::DictionaryState>,
}

impl LocalLookup for RuntimeLookup<'_> {
    fn correction(&self, lower: &str) -> Option<String> {
        self.engine.correction_for(lower)
    }

    fn is_learned(&self, lower: &str) -> bool {
        self.engine.is_learned_word(lower)
    }

    fn is_dictionary(&self, word: &str) -> bool {
        self.dictionary
            .map(|dictionary| dictionary.is_valid_word(word))
            .unwrap_or(false)
    }

    fn builtin_fix(&self, word: &str) -> Option<String> {
        self.engine.fix_word(word)
    }

    fn dictionary_typo(&self, word: &str) -> Option<String> {
        let dictionary = self.dictionary?;
        let fixes = dictionary.typo_fixes(word);
        if fixes.len() != 1 {
            return None;
        }
        let fix = &fixes[0];
        let chars = word.chars().count();
        if fix.start == 0
            && fix.end == chars
            && fix.original == word
            && !fix.replacement.is_empty()
            && !fix.replacement.eq_ignore_ascii_case(word)
        {
            Some(fix.replacement.clone())
        } else {
            None
        }
    }
}

fn match_case(original: &str, replacement: &str) -> String {
    let mut replacement_chars = replacement.chars();
    let Some(first) = replacement_chars.next() else {
        return String::new();
    };
    let original_first_upper = original
        .chars()
        .find(|ch| ch.is_alphabetic())
        .is_some_and(char::is_uppercase);
    if !original_first_upper {
        return replacement.to_string();
    }
    let mut out = String::with_capacity(replacement.len());
    out.extend(first.to_uppercase());
    out.push_str(replacement_chars.as_str());
    out
}

fn opaque_token(token: &str) -> bool {
    token
        .chars()
        .any(|ch| ch.is_ascii_digit() || matches!(ch, '_' | '@' | '/' | '\\' | ':' | '=' | '#'))
}

fn trim_edge_punctuation(token: &str) -> &str {
    token.trim_matches(|ch: char| {
        matches!(
            ch,
            '.' | ','
                | ';'
                | ':'
                | '!'
                | '?'
                | '"'
                | '\''
                | '('
                | ')'
                | '['
                | ']'
                | '{'
                | '}'
                | '<'
                | '>'
                | '|'
                | '“'
                | '”'
                | '‘'
                | '’'
        )
    })
}

fn segment_is_opaque(segment: &str) -> bool {
    if segment.is_empty() {
        return false;
    }
    if segment
        .chars()
        .any(|ch| ch.is_ascii_digit() || matches!(ch, '@' | '/' | '\\' | '_' | ':' | '=' | '#'))
    {
        return true;
    }
    if segment.to_lowercase().starts_with("www.") {
        return true;
    }
    if let Some(dot) = segment.find('.') {
        let before = &segment[..dot];
        let after = &segment[dot + 1..];
        if !before.is_empty()
            && !after.is_empty()
            && before.chars().last().is_some_and(char::is_alphanumeric)
            && after.chars().next().is_some_and(char::is_alphanumeric)
        {
            return true;
        }
    }
    false
}

/// Whitespace-delimited tokens that look like URLs, domains, emails, numbers
/// or identifiers. They are never spell-corrected, sent to AI, or stored as
/// learned words.
fn opaque_segments(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (index, ch) in text.char_indices() {
        if ch.is_whitespace() {
            if let Some(begin) = start.take() {
                let raw = &text[begin..index];
                let trimmed = trim_edge_punctuation(raw);
                if !trimmed.is_empty() {
                    let offset = trimmed.as_ptr() as usize - raw.as_ptr() as usize;
                    if segment_is_opaque(trimmed) {
                        out.push((begin + offset, begin + offset + trimmed.len()));
                    }
                }
            }
        } else if start.is_none() {
            start = Some(index);
        }
    }
    if let Some(begin) = start {
        let raw = &text[begin..];
        let trimmed = trim_edge_punctuation(raw);
        if !trimmed.is_empty() {
            let offset = trimmed.as_ptr() as usize - raw.as_ptr() as usize;
            if segment_is_opaque(trimmed) {
                out.push((begin + offset, begin + offset + trimmed.len()));
            }
        }
    }
    out
}

fn in_opaque_segment(segments: &[(usize, usize)], start: usize, end: usize) -> bool {
    segments
        .iter()
        .any(|&(seg_start, seg_end)| start >= seg_start && end <= seg_end)
}

fn dedup_push(target: &mut Vec<String>, value: String) {
    if !target.contains(&value) {
        target.push(value);
    }
}

/// Apply correction memory, local dictionary validity, high-confidence builtin
/// fixes and dictionary typo fixes to word units while preserving every
/// non-word character and original casing. Unknown tokens are left for the
/// AI spelling fallback.
pub(crate) fn resolve_locally(text: &str, lookup: &impl LocalLookup) -> LocalResolution {
    let spans = tokenizer::word_spans(text);
    let protected = opaque_segments(text);
    let mut out = String::with_capacity(text.len());
    let mut corrections = Vec::new();
    let mut unknown = Vec::new();
    let mut last = 0usize;

    for (start, end) in spans {
        if start < last || end > text.len() {
            continue;
        }
        out.push_str(&text[last..start]);
        let raw = &text[start..end];
        let lower = raw.to_lowercase();
        if in_opaque_segment(&protected, start, end)
            || opaque_token(raw)
            || !raw.chars().any(|ch| ch.is_alphabetic())
        {
            out.push_str(raw);
            last = end;
            continue;
        }

        let mut replacement: Option<String> = None;
        if let Some(fix) = lookup.correction(&lower) {
            if !fix.trim().is_empty() && !fix.eq_ignore_ascii_case(raw) {
                replacement = Some(match_case(raw, fix.trim()));
            }
        }
        if replacement.is_none() && !lookup.is_dictionary(raw) && !lookup.is_learned(&lower) {
            if let Some(fix) = lookup.builtin_fix(raw) {
                if !fix.trim().is_empty() && !fix.eq_ignore_ascii_case(raw) {
                    replacement = Some(match_case(raw, fix.trim()));
                }
            }
            if replacement.is_none() {
                if let Some(fix) = lookup.dictionary_typo(raw) {
                    if !fix.trim().is_empty() && !fix.eq_ignore_ascii_case(raw) {
                        replacement = Some(match_case(raw, fix.trim()));
                    }
                }
            }
            if replacement.is_none() {
                dedup_push(&mut unknown, lower.clone());
            }
        }

        if let Some(fixed) = replacement {
            out.push_str(&fixed);
            if !fixed.to_lowercase().eq(&lower) {
                corrections.push((lower, fixed));
            }
        } else {
            out.push_str(raw);
        }
        last = end;
    }
    out.push_str(&text[last..]);

    LocalResolution {
        text: out,
        corrections,
        unknown,
    }
}

fn script_bucket(word: &str) -> u8 {
    let Some(ch) = word.chars().find(|ch| ch.is_alphabetic()) else {
        return 255;
    };
    let code = ch as u32;
    match code {
        0x0041..=0x024F => 0,                   // Latin
        0x0980..=0x09FF => 1,                   // Bengali
        0x0900..=0x097F => 2,                   // Devanagari
        0x0600..=0x06FF | 0x0750..=0x077F => 3, // Arabic
        0x0400..=0x04FF => 4,                   // Cyrillic
        0x0370..=0x03FF => 5,                   // Greek
        0x0590..=0x05FF => 6,                   // Hebrew
        0x0B80..=0x0BFF => 7,                   // Tamil
        0x0C00..=0x0C7F => 8,                   // Telugu
        0x0E00..=0x0E7F => 9,                   // Thai
        0x3040..=0x30FF => 10,                  // Kana
        0x4E00..=0x9FFF => 11,                  // Han
        0xAC00..=0xD7AF => 12,                  // Hangul
        _ => 254,
    }
}

fn char_edit_distance(left: &str, right: &str) -> usize {
    let a: Vec<char> = left.chars().collect();
    let b: Vec<char> = right.chars().collect();
    let mut prev_prev: Vec<usize> = vec![0; b.len() + 1];
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        current[0] = i;
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut value = (prev[j] + 1)
                .min(current[j - 1] + 1)
                .min(prev[j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                value = value.min(prev_prev[j - 2] + 1);
            }
            current[j] = value;
        }
        std::mem::swap(&mut prev_prev, &mut prev);
        std::mem::swap(&mut prev, &mut current);
    }
    prev[b.len()]
}

fn punctuation_skeleton(text: &str) -> String {
    let spans = tokenizer::word_spans(text);
    let mut out = String::new();
    let mut last = 0usize;
    for (start, end) in spans {
        if start < last || end > text.len() {
            continue;
        }
        out.extend(text[last..start].chars().filter(|ch| !ch.is_whitespace()));
        last = end;
    }
    out.extend(text[last..].chars().filter(|ch| !ch.is_whitespace()));
    out
}

/// Accept only bounded spelling edits: same word count, same script, same
/// leading case, same punctuation skeleton, protected tokens unchanged, and a
/// small per-word edit distance. Reject translations, rewrites, additions or
/// commentary from the model.
pub(crate) fn validate_ai_spelling(
    input: &str,
    output: &str,
    allowed_unknown: &HashSet<String>,
) -> Option<String> {
    let cleaned = output.trim();
    if cleaned.is_empty()
        || cleaned.len() > input.len().saturating_mul(2).saturating_add(64)
        || cleaned.matches('\n').count() != input.matches('\n').count()
        || punctuation_skeleton(input) != punctuation_skeleton(cleaned)
    {
        return None;
    }
    let input_spans = tokenizer::word_spans(input);
    let output_spans = tokenizer::word_spans(cleaned);
    if input_spans.len() != output_spans.len() {
        return None;
    }
    let input_segments = opaque_segments(input);
    let output_segments = opaque_segments(cleaned);
    if input_segments.len() != output_segments.len()
        || input_segments
            .iter()
            .zip(output_segments.iter())
            .any(|(&(a, b), &(c, d))| input[a..b] != cleaned[c..d])
    {
        return None;
    }
    for ((in_start, in_end), (out_start, out_end)) in
        input_spans.into_iter().zip(output_spans.into_iter())
    {
        let original = &input[in_start..in_end];
        let corrected = &cleaned[out_start..out_end];
        if original == corrected {
            continue;
        }
        // AI may only touch words the local dictionary pass could not resolve.
        if !allowed_unknown.contains(&original.to_lowercase()) {
            return None;
        }
        if in_opaque_segment(&input_segments, in_start, in_end)
            || in_opaque_segment(&output_segments, out_start, out_end)
        {
            return None;
        }
        if opaque_token(original)
            || opaque_token(corrected)
            || script_bucket(original) != script_bucket(corrected)
            || original.chars().next().is_some_and(char::is_uppercase)
                != corrected.chars().next().is_some_and(char::is_uppercase)
        {
            return None;
        }
        let original_len = original.chars().count();
        let corrected_len = corrected.chars().count();
        if original_len == 0 || corrected_len == 0 {
            return None;
        }
        let max_length_delta = if original_len >= 6 { 2 } else { 1 };
        if original_len.abs_diff(corrected_len) > max_length_delta {
            return None;
        }
        let max_edits = if original_len >= 6 { 2 } else { 1 };
        if char_edit_distance(original, corrected) > max_edits {
            return None;
        }
    }
    Some(cleaned.to_string())
}

/// Single-token corrections derived from an accepted AI spelling result.
pub(crate) fn spelling_corrections_between(input: &str, output: &str) -> Vec<(String, String)> {
    let input_spans = tokenizer::word_spans(input);
    let output_spans = tokenizer::word_spans(output);
    if input_spans.len() != output_spans.len() {
        return Vec::new();
    }
    let mut pairs = Vec::new();
    for ((in_start, in_end), (out_start, out_end)) in
        input_spans.into_iter().zip(output_spans.into_iter())
    {
        let original = &input[in_start..in_end];
        let corrected = &output[out_start..out_end];
        if original != corrected
            && !opaque_token(original)
            && !opaque_token(corrected)
            && !original.chars().any(char::is_whitespace)
            && !corrected.chars().any(char::is_whitespace)
        {
            pairs.push((original.to_lowercase(), corrected.to_string()));
        }
    }
    pairs
}

/// Exact normalized words present in the local dictionary; these are skipped
/// as unigram learn targets while still forming context n-grams/phrases.
pub(crate) fn collect_dictionary_known_words(
    text: &str,
    is_dictionary: impl Fn(&str) -> bool,
) -> HashSet<String> {
    let mut known = HashSet::new();
    for (start, end) in tokenizer::word_spans(text) {
        let word = &text[start..end];
        if word.chars().any(|ch| ch.is_alphabetic()) && is_dictionary(word) {
            known.insert(word.to_lowercase());
        }
    }
    known
}

/// Exact normalized multi-word phrases already present in the local
/// dictionary are skipped from phrase learning as well.
pub(crate) fn collect_dictionary_known_phrases(
    text: &str,
    is_dictionary: impl Fn(&str) -> bool,
) -> HashSet<String> {
    let mut known = HashSet::new();
    for sentence in tokenizer::sentences(text) {
        let words = tokenizer::words(&sentence);
        if words.len() >= 2 && words.len() <= 24 {
            let phrase = words.join(" ");
            if is_dictionary(&phrase) {
                known.insert(phrase);
            }
        }
    }
    known
}

fn ai_spelling_enabled(app: &AppHandle) -> bool {
    app.try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| settings.learning_ai_spelling && !settings.assist_incognito)
        })
        .unwrap_or(false)
}

fn apply_spelling_pairs(text: &str, pairs: &[(String, String)]) -> String {
    if pairs.is_empty() {
        return text.to_string();
    }
    let fixes: HashMap<&str, &str> = pairs
        .iter()
        .map(|(typed, fixed)| (typed.as_str(), fixed.as_str()))
        .collect();
    let mut out = String::with_capacity(text.len());
    let mut last = 0usize;
    for (start, end) in tokenizer::word_spans(text) {
        if start < last || end > text.len() {
            continue;
        }
        out.push_str(&text[last..start]);
        let raw = &text[start..end];
        if let Some(fixed) = fixes.get(raw.to_lowercase().as_str()) {
            out.push_str(&match_case(raw, fixed));
        } else {
            out.push_str(raw);
        }
        last = end;
    }
    out.push_str(&text[last..]);
    out
}

fn process_job(app: &AppHandle, text: &str) {
    let text = text.trim();
    if text.is_empty()
        || text.chars().count() > MAX_LEARN_CHARS
        || learning_paused(app)
        || !crate::assist::is_learnable_text(text)
    {
        return;
    }
    if !ai_spelling_enabled(app) {
        let incognito = app
            .try_state::<DesktopState>()
            .and_then(|desktop| {
                desktop
                    .settings
                    .lock()
                    .ok()
                    .map(|settings| settings.assist_incognito)
            })
            .unwrap_or(true);
        if incognito {
            return;
        }
    }

    let local = {
        let Some(state) = app.try_state::<crate::AppState>() else {
            return;
        };
        let Ok(engine) = state.engine.lock() else {
            return;
        };
        let dictionary = app.try_state::<dictionary::DictionaryState>();
        let lookup = RuntimeLookup {
            engine: &engine,
            dictionary: dictionary.as_ref().map(|state| state.inner()),
        };
        resolve_locally(text, &lookup)
    };

    let mut final_text = local.text.clone();
    let mut corrections = local.corrections.clone();

    let unknown_text = local.unknown.join(" ");
    if !local.unknown.is_empty()
        && unknown_text.chars().count() <= MAX_AI_SPELL_CHARS
        && ai_spelling_enabled(app)
    {
        // Send only the unresolved tokens, never the surrounding line. The
        // returned tokens are applied back onto the locally normalized text so
        // the rest of the writer's text stays on this device.
        let request = AiActionRequest {
            action: AiAction::SpellCorrect,
            text: unknown_text.clone(),
            context: None,
            instruction: None,
        };
        if let Ok(output) = crate::assist::run_caret_ai_background(app, &request) {
            let allowed_unknown: HashSet<String> = local.unknown.iter().cloned().collect();
            if let Some(validated) = validate_ai_spelling(&unknown_text, &output, &allowed_unknown)
            {
                let pairs = spelling_corrections_between(&unknown_text, &validated);
                let rewritten = apply_spelling_pairs(&local.text, &pairs);
                if rewritten != local.text {
                    corrections.extend(pairs);
                    final_text = rewritten;
                }
            }
        }
    }

    let dictionary = app.try_state::<dictionary::DictionaryState>();
    let skip_words = collect_dictionary_known_words(&final_text, |word| {
        dictionary
            .as_ref()
            .map(|state| state.inner().is_valid_word(word))
            .unwrap_or(false)
    });
    let skip_phrases = collect_dictionary_known_phrases(&final_text, |phrase| {
        dictionary
            .as_ref()
            .map(|state| state.inner().is_valid_word(phrase))
            .unwrap_or(false)
    });

    if let Some(state) = app.try_state::<crate::AppState>() {
        if let Ok(mut engine) = state.engine.lock() {
            let _ = engine.learn_corrected(&final_text, &skip_words, &skip_phrases, &corrections);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeLookup {
        corrections: std::collections::HashMap<String, String>,
        learned: HashSet<String>,
        dictionary: HashSet<String>,
        builtin: std::collections::HashMap<String, String>,
        dictionary_typo: std::collections::HashMap<String, String>,
    }

    impl Default for FakeLookup {
        fn default() -> Self {
            Self {
                corrections: Default::default(),
                learned: Default::default(),
                dictionary: Default::default(),
                builtin: Default::default(),
                dictionary_typo: Default::default(),
            }
        }
    }

    impl LocalLookup for FakeLookup {
        fn correction(&self, lower: &str) -> Option<String> {
            self.corrections.get(lower).cloned()
        }
        fn is_learned(&self, lower: &str) -> bool {
            self.learned.contains(lower)
        }
        fn is_dictionary(&self, word: &str) -> bool {
            self.dictionary.contains(&word.to_lowercase())
        }
        fn builtin_fix(&self, word: &str) -> Option<String> {
            self.builtin.get(&word.to_lowercase()).cloned()
        }
        fn dictionary_typo(&self, word: &str) -> Option<String> {
            self.dictionary_typo.get(&word.to_lowercase()).cloned()
        }
    }

    #[test]
    fn local_correction_uses_memory_dictionary_and_builtin_without_touching_urls() {
        let mut lookup = FakeLookup::default();
        lookup.corrections.insert("teh".into(), "the".into());
        lookup.dictionary.insert("receive".into());
        lookup.builtin.insert("recieve".into(), "receive".into());
        let source = "Teh recieve receive recievex https://example.com/a_1 user@example.com 123";
        let resolved = resolve_locally(source, &lookup);
        assert_eq!(
            resolved.text,
            "The receive receive recievex https://example.com/a_1 user@example.com 123"
        );
        assert!(resolved.corrections.contains(&("teh".into(), "The".into())));
        assert!(!resolved.unknown.contains(&"recieve".into()));
        assert_eq!(resolved.unknown, vec!["recievex".to_string()]);
    }

    #[test]
    fn local_correction_leaves_truly_unknown_words_for_ai() {
        let lookup = FakeLookup::default();
        let resolved = resolve_locally("Hello wrold", &lookup);
        assert_eq!(resolved.text, "Hello wrold");
        assert_eq!(
            resolved.unknown,
            vec!["hello".to_string(), "wrold".to_string()]
        );
        assert!(resolved.corrections.is_empty());
    }

    fn allowed(words: &[&str]) -> HashSet<String> {
        words.iter().map(|word| (*word).to_string()).collect()
    }

    #[test]
    fn ai_spelling_validation_accepts_word_typo_and_rejects_rewrites() {
        let unknown = allowed(&["teh", "recieve"]);
        assert_eq!(
            validate_ai_spelling("Teh report is ready.", "The report is ready.", &unknown),
            Some("The report is ready.".to_string())
        );
        assert_eq!(
            validate_ai_spelling("I recieve teh mail.", "I receive the mail.", &unknown),
            Some("I receive the mail.".to_string())
        );
        assert_eq!(
            validate_ai_spelling("I recieve teh mail.", "I got your message.", &unknown),
            None
        );
        assert_eq!(
            validate_ai_spelling("I recieve teh mail.", "Ich erhalte die Post.", &unknown),
            None
        );
        assert_eq!(
            validate_ai_spelling(
                "Visit https://example.com recieve",
                "Visit https://evil.test receive",
                &unknown
            ),
            None
        );
        assert_eq!(
            validate_ai_spelling("Card 4111 recieve", "Card 4222 receive", &unknown),
            None
        );
        assert_eq!(
            validate_ai_spelling("recieve it.", "receive it!", &unknown),
            None
        );
        // A word that was locally known is never rewritten by the model.
        assert_eq!(
            validate_ai_spelling("Teh report is ready.", "The report is steady.", &unknown),
            None
        );
    }

    #[test]
    fn ai_spelling_validation_preserves_bengali_and_mixed_language() {
        assert_eq!(
            validate_ai_spelling(
                "আমি bhalo achi",
                "আমি ভালো আছি",
                &allowed(&["bhalo", "achi"])
            ),
            None
        );
        assert_eq!(
            validate_ai_spelling("আমি ধন্নবাদ দিচ্ছি", "আমি ধন্যবাদ দিচ্ছি", &allowed(&["ধন্নবাদ"])),
            Some("আমি ধন্যবাদ দিচ্ছি".to_string())
        );
    }

    #[test]
    fn ai_spelling_pairs_rewrite_only_unknown_tokens_and_preserve_case() {
        let pairs = vec![("teh".to_string(), "the".to_string())];
        assert_eq!(
            apply_spelling_pairs("Teh cat and teh dog", &pairs),
            "The cat and the dog"
        );
        assert_eq!(
            apply_spelling_pairs("no change here", &pairs),
            "no change here"
        );
    }

    #[test]
    fn ai_correction_pairs_and_dictionary_known_words_are_collected() {
        let pairs = spelling_corrections_between("teh recieve", "the receive");
        assert_eq!(
            pairs,
            vec![
                ("teh".to_string(), "the".to_string()),
                ("recieve".to_string(), "receive".to_string())
            ]
        );
        let known = collect_dictionary_known_words("Hello wrold hello", |word| {
            word.eq_ignore_ascii_case("hello")
        });
        assert!(known.contains("hello"));
        assert_eq!(known.len(), 1);
    }
}
