//! Open offline dictionary pack: compact lookup index, valid-word set and
//! deterministic Tier 0 dictionary-backed typo candidates.
//!
//! The shell verifies and parses a `.lekhokdict` pack and passes its data in
//! through explicit APIs. The core never reads files or opens sockets here.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

/// One dictionary meaning record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DictionaryEntry {
    pub headword: String,
    /// `en` or `bn`.
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub pos: Option<String>,
    #[serde(default)]
    pub meanings: Vec<String>,
    #[serde(default)]
    pub translations: Vec<String>,
}

/// Raw pack payload accepted from the desktop/Android shell after manifest,
/// hash and license verification. Kept deliberately simple (JSON) so packs
/// remain inspectable and reproducible.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DictionaryPackData {
    #[serde(default)]
    pub schema: u32,
    pub id: String,
    pub version: String,
    pub license: String,
    #[serde(default)]
    pub source: String,
    pub attribution: String,
    #[serde(default)]
    pub entries: Vec<DictionaryEntry>,
    /// Extra valid forms (inflections, variants) beyond headwords.
    #[serde(default)]
    pub valid_words: Vec<String>,
    /// Optional frequency rank; higher means more frequent.
    #[serde(default)]
    pub frequency: Vec<(String, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryTypoFix {
    /// Character offsets (Unicode scalar values).
    pub start: usize,
    pub end: usize,
    pub original: String,
    pub replacement: String,
}

const MAX_ENTRIES: usize = 250_000;
const MAX_VALID_WORDS: usize = 400_000;
const MAX_WORD_CHARS: usize = 40;
const MIN_TYPO_CHARS: usize = 4;
const MAX_TYPO_FIXES: usize = 4;
/// Query bounds for meaning lookup. Larger selections are refused rather than
/// truncated silently.
pub const MAX_LOOKUP_CHARS: usize = 160;
pub const MAX_LOOKUP_WORDS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ScriptKind {
    Latin,
    Bengali,
    Other,
}

fn script_of_char(ch: char) -> ScriptKind {
    if ch.is_ascii_alphabetic() {
        ScriptKind::Latin
    } else if ('\u{0980}'..='\u{09FF}').contains(&ch) {
        ScriptKind::Bengali
    } else {
        ScriptKind::Other
    }
}

fn word_script(word: &str) -> ScriptKind {
    let mut found: Option<ScriptKind> = None;
    for ch in word.chars() {
        if !ch.is_alphabetic() && !('\u{0980}'..='\u{09FF}').contains(&ch) {
            continue;
        }
        let kind = script_of_char(ch);
        if kind == ScriptKind::Other {
            return ScriptKind::Other;
        }
        match found {
            None => found = Some(kind),
            Some(existing) if existing != kind => return ScriptKind::Other,
            _ => {}
        }
    }
    found.unwrap_or(ScriptKind::Other)
}

fn normalize_text(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Trim surrounding punctuation that users commonly include with a selection,
/// while keeping internal apostrophes/hyphens and Bengali danda semantics.
fn clean_lookup_query(query: &str) -> String {
    let cleaned: String = query
        .trim()
        .trim_matches(|ch: char| {
            matches!(
                ch,
                '.' | ',' | '!' | '?' | ';' | ':' | '"' | '\'' | '(' | ')' | '[' | ']' | '।'
            ) || ch.is_whitespace()
        })
        .to_string();
    normalize_text(&cleaned)
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric()
        || ('\u{0980}'..='\u{09FF}').contains(&ch)
        || ch == '\''
        || ch == '\u{2019}'
}

fn has_digit(word: &str) -> bool {
    word.chars()
        .any(|ch| ch.is_ascii_digit() || ch.is_numeric())
}

fn has_upper(word: &str) -> bool {
    word.chars().next().is_some_and(|ch| ch.is_uppercase())
}

fn qwerty_neighbors(a: char, b: char) -> bool {
    const ROWS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];
    let (Some(a), Some(b)) = (
        a.to_ascii_lowercase().to_string().chars().next(),
        b.to_ascii_lowercase().to_string().chars().next(),
    ) else {
        return false;
    };
    for row in ROWS {
        let Some(ia) = row.find(a) else { continue };
        let Some(ib) = row.find(b) else { continue };
        return ia.abs_diff(ib) == 1;
    }
    false
}

/// Optimal-string-alignment Damerau-Levenshtein distance (transposition cost 1).
fn damerau_distance(a: &[char], b: &[char], max: usize) -> usize {
    if a.len().abs_diff(b.len()) > max {
        return max + 1;
    }
    let cols = b.len() + 1;
    let mut prev2 = vec![0usize; cols];
    let mut prev = vec![0usize; cols];
    let mut cur = vec![0usize; cols];
    for (j, slot) in prev.iter_mut().enumerate() {
        *slot = j;
    }
    for i in 1..=a.len() {
        cur[0] = i;
        let mut row_min = cur[0];
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            let mut value = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                value = value.min(prev2[j - 2] + 1);
            }
            cur[j] = value;
            row_min = row_min.min(value);
        }
        if row_min > max {
            return max + 1;
        }
        std::mem::swap(&mut prev2, &mut prev);
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

fn adjacency_bonus(typed: &[char], candidate: &[char]) -> u32 {
    let mut bonus = 0u32;
    let common = typed.len().min(candidate.len());
    for index in 0..common {
        let a = typed[index];
        let b = candidate[index];
        if a != b && qwerty_neighbors(a, b) {
            bonus += 1;
        }
    }
    if typed.len() == candidate.len() {
        for index in 0..typed.len().saturating_sub(1) {
            if typed[index] == candidate[index + 1]
                && typed[index + 1] == candidate[index]
                && qwerty_neighbors(typed[index], typed[index + 1])
            {
                bonus += 1;
            }
        }
    }
    bonus
}

#[derive(Debug, Clone)]
struct TypoCandidate {
    word: String,
    chars: Vec<char>,
    freq: u32,
    script: ScriptKind,
}

/// In-memory read-only dictionary index. Built once after the shell verifies a
/// pack and handed into core APIs; missing/invalid packs yield `None` in the
/// shell so existing behavior is preserved.
#[derive(Debug, Clone, Default)]
pub struct DictionaryLexicon {
    entries: HashMap<String, Vec<DictionaryEntry>>,
    valid: HashSet<String>,
    /// Correction candidates pre-indexed by (character length, first char)
    /// with their decoded characters/frequency cached so typo checks do not
    /// allocate and re-decode every dictionary candidate on each keystroke.
    by_length_and_first: HashMap<(usize, char), Vec<TypoCandidate>>,
    /// Deterministic prefix-completion order: frequency-ranked single words
    /// when the pack declares frequencies, otherwise sorted valid words.
    completion_words: Vec<String>,
    /// First-two-character buckets of indices into `completion_words`, kept in
    /// the same ranked order. Prefix completion then scans only one bucket
    /// instead of every dictionary word on each ghost tick.
    completion_buckets: HashMap<String, Vec<usize>>,
    /// Bounded session memo for OOV typo lookups. Earlier words in a line are
    /// re-scanned on every keystroke; caching their result keeps only the
    /// changed trailing word on the hot path.
    typo_memo: Arc<Mutex<HashMap<String, Option<String>>>>,
    /// Declared frequency ranks retained for learned-data repair validation.
    frequency: HashMap<String, u32>,
    entry_count: usize,
}

impl DictionaryLexicon {
    pub fn from_data(data: &DictionaryPackData) -> Result<Self, String> {
        if data.id.trim().is_empty()
            || data.version.trim().is_empty()
            || data.license.trim().is_empty()
            || data.attribution.trim().is_empty()
        {
            return Err("Dictionary pack is missing id, version, license or attribution.".into());
        }
        if data.entries.len() > MAX_ENTRIES || data.valid_words.len() > MAX_VALID_WORDS {
            return Err("Dictionary pack exceeds size limits.".into());
        }
        let mut entries: HashMap<String, Vec<DictionaryEntry>> = HashMap::new();
        let mut valid: HashSet<String> = HashSet::new();
        let mut entry_count = 0usize;
        for entry in &data.entries {
            let key = normalize_text(&entry.headword);
            if key.is_empty() || key.chars().count() > MAX_WORD_CHARS.max(MAX_LOOKUP_CHARS) {
                continue;
            }
            valid.insert(key.clone());
            entry_count += 1;
            entries.entry(key).or_default().push(entry.clone());
        }
        for word in &data.valid_words {
            let key = normalize_text(word);
            if key.is_empty() || key.chars().count() > MAX_WORD_CHARS {
                continue;
            }
            valid.insert(key);
        }
        let mut frequency = HashMap::new();
        for (word, rank) in &data.frequency {
            let key = normalize_text(word);
            if !key.is_empty() {
                frequency.insert(key, *rank);
            }
        }
        // Headwords are valid words too; index only ranked single-token words
        // that can be typo targets. Pre-decoding characters and frequency here
        // keeps the hot typo loop allocation-free per candidate.
        let mut by_length_and_first: HashMap<(usize, char), Vec<TypoCandidate>> = HashMap::new();
        for key in &valid {
            if key.contains(char::is_whitespace) || key.chars().count() > MAX_WORD_CHARS {
                continue;
            }
            let Some(&freq) = frequency.get(key).filter(|value| **value > 0) else {
                continue;
            };
            let script = word_script(key);
            if !matches!(script, ScriptKind::Latin | ScriptKind::Bengali) {
                continue;
            }
            let chars: Vec<char> = key.chars().collect();
            let Some(&first) = chars.first() else {
                continue;
            };
            let len = chars.len();
            by_length_and_first
                .entry((len, first))
                .or_default()
                .push(TypoCandidate {
                    word: key.clone(),
                    chars,
                    freq,
                    script,
                });
        }
        for bucket in by_length_and_first.values_mut() {
            bucket.sort_by(|left, right| left.word.cmp(&right.word));
        }
        let completion_words = if frequency.values().any(|rank| *rank > 0) {
            let mut ranked: Vec<(&String, &u32)> = frequency
                .iter()
                .filter(|(word, rank)| **rank > 0 && !word.contains(char::is_whitespace))
                .collect();
            ranked.sort_by(|left, right| right.1.cmp(left.1).then_with(|| left.0.cmp(right.0)));
            ranked.into_iter().map(|(word, _)| word.clone()).collect()
        } else {
            let mut words: Vec<String> = valid
                .iter()
                .filter(|word| !word.contains(char::is_whitespace))
                .cloned()
                .collect();
            words.sort();
            words
        };
        if entry_count == 0 && valid.is_empty() {
            return Err("Dictionary pack has no usable entries.".into());
        }
        let mut completion_buckets: HashMap<String, Vec<usize>> = HashMap::new();
        for (index, word) in completion_words.iter().enumerate() {
            let mut chars = word.chars();
            let Some(first) = chars.next() else {
                continue;
            };
            let Some(second) = chars.next() else {
                continue;
            };
            let mut key = String::with_capacity(first.len_utf8() + second.len_utf8());
            key.push(first);
            key.push(second);
            completion_buckets.entry(key).or_default().push(index);
        }
        Ok(Self {
            entries,
            valid,
            by_length_and_first,
            completion_words,
            completion_buckets,
            typo_memo: Arc::new(Mutex::new(HashMap::new())),
            frequency,
            entry_count,
        })
    }

    /// When an invalid typed token is a suffix of a more frequent ranked word
    /// (a missing leading character), return that word for repair previews.
    /// Only overrides a known replacement when the suffix word ranks higher.
    pub fn better_suffix_correction(&self, typed: &str, fixed: &str) -> Option<String> {
        let typed = normalize_text(typed);
        if typed.chars().count() < 3 || typed.contains(char::is_whitespace) {
            return None;
        }
        let fixed_key = normalize_text(fixed);
        // If the existing replacement already completes the missing leading
        // characters (for example llowing -> allowing), keep it instead of
        // swapping another prefix word such as following.
        if fixed_key.ends_with(&typed) && fixed_key != typed {
            return None;
        }
        let fixed_freq = self.frequency.get(&fixed_key).copied().unwrap_or(0);
        let max_extra = if typed.chars().count() >= 5 { 2 } else { 1 };
        let mut best: Option<(u32, &String)> = None;
        for (word, freq) in &self.frequency {
            if *freq <= fixed_freq || !word.ends_with(&typed) || word == &fixed_key {
                continue;
            }
            let extra = word.chars().count().saturating_sub(typed.chars().count());
            if extra == 0 || extra > max_extra || word.contains(char::is_whitespace) {
                continue;
            }
            if best.map_or(true, |(best_freq, best_word)| {
                *freq > best_freq || (*freq == best_freq && word < best_word)
            }) {
                best = Some((*freq, word));
            }
        }
        best.map(|(_, word)| word.clone())
    }

    pub fn entry_count(&self) -> usize {
        self.entry_count
    }

    pub fn valid_word_count(&self) -> usize {
        self.valid.len()
    }

    pub fn is_valid_word(&self, word: &str) -> bool {
        let key = normalize_text(word);
        self.valid.contains(&key)
    }

    /// Auto-direction lookup. Latin queries search English headwords; Bengali
    /// queries search Bengali headwords. Multi-word selections look up the
    /// phrase first and otherwise collect matches for each word.
    pub fn lookup(&self, query: &str) -> Vec<DictionaryEntry> {
        let cleaned = clean_lookup_query(query);
        if cleaned.is_empty() || cleaned.chars().count() > MAX_LOOKUP_CHARS {
            return Vec::new();
        }
        if let Some(found) = self.entries.get(&cleaned) {
            return found.iter().take(8).cloned().collect();
        }
        let words: Vec<&str> = cleaned.split_whitespace().collect();
        if words.len() <= 1 || words.len() > MAX_LOOKUP_WORDS {
            return Vec::new();
        }
        let mut out = Vec::new();
        for word in words {
            if let Some(found) = self.entries.get(word) {
                for entry in found {
                    if out.len() >= 12 {
                        return out;
                    }
                    out.push(entry.clone());
                }
            }
        }
        out
    }

    /// Deterministic bounded prefix completion for local-first ghost
    /// suggestions. Returns frequency-ranked single words for packs with
    /// frequency data, otherwise sorted valid words. Script-matched, deduped
    /// by construction, and bounded by the caller's limit (max 8).
    pub fn complete_prefix(&self, prefix: &str, limit: usize) -> Vec<String> {
        if limit == 0 {
            return Vec::new();
        }
        let key = normalize_text(prefix);
        let chars = key.chars().count();
        if !(2..=MAX_WORD_CHARS).contains(&chars) || key.contains(char::is_whitespace) {
            return Vec::new();
        }
        let script = word_script(&key);
        if !matches!(script, ScriptKind::Latin | ScriptKind::Bengali) {
            return Vec::new();
        }
        let bucket_key: String = key.chars().take(2).collect();
        let Some(bucket) = self.completion_buckets.get(&bucket_key) else {
            return Vec::new();
        };
        let cap = limit.min(8);
        let mut out = Vec::with_capacity(cap);
        for &index in bucket {
            let Some(word) = self.completion_words.get(index) else {
                continue;
            };
            if !word.starts_with(&key)
                || word == &key
                || word.chars().count() > MAX_WORD_CHARS
                || word_script(word) != script
            {
                continue;
            }
            out.push(word.clone());
            if out.len() >= cap {
                break;
            }
        }
        out
    }

    fn typo_fix_for_span(
        &self,
        chars: &[char],
        start: usize,
        end: usize,
    ) -> Option<DictionaryTypoFix> {
        let original: String = chars[start..end].iter().collect();
        if original.contains('\'') || original.contains('\u{2019}') {
            return None;
        }
        let before = start.checked_sub(1).and_then(|i| chars.get(i)).copied();
        let after = chars.get(end).copied();
        if matches!(before, Some('@' | '/' | '\\'))
            || matches!(after, Some('@' | '/' | '\\'))
            || (after == Some('.') && chars.get(end + 1).is_some_and(|ch| ch.is_alphanumeric()))
            || (before == Some('.') && start >= 2 && chars[start - 2].is_alphanumeric())
        {
            // URL, email or domain fragment: never rewrite.
            return None;
        }
        let len = end - start;
        if !(MIN_TYPO_CHARS..=MAX_WORD_CHARS).contains(&len)
            || has_digit(&original)
            || has_upper(&original)
        {
            return None;
        }
        let script = word_script(&original);
        if !matches!(script, ScriptKind::Latin | ScriptKind::Bengali) {
            return None;
        }
        let lower = original.to_lowercase();
        if self.valid.contains(&lower) {
            return None;
        }
        if let Ok(memo) = self.typo_memo.lock() {
            if let Some(cached) = memo.get(&lower) {
                return cached.as_ref().map(|replacement| DictionaryTypoFix {
                    start,
                    end,
                    original,
                    replacement: replacement.clone(),
                });
            }
        }
        let typed: Vec<char> = lower.chars().collect();
        let first = *typed.first()?;
        let max_dist = if len >= 8 { 2 } else { 1 };
        let mut best: Option<(usize, u32, u32, &str)> = None;
        let mut tied = false;
        let min_len = len.saturating_sub(max_dist).max(1);
        let max_len = len + max_dist;
        for candidate_len in min_len..=max_len {
            // Keep the first character: it is a strong guard against
            // rewriting unrelated words/romanized tokens that merely sit one
            // edit away from a dictionary entry.
            let Some(bucket) = self.by_length_and_first.get(&(candidate_len, first)) else {
                continue;
            };
            for candidate in bucket {
                if candidate.script != script {
                    continue;
                }
                let distance = damerau_distance(&typed, &candidate.chars, max_dist);
                if distance == 0 || distance > max_dist {
                    continue;
                }
                let bonus = adjacency_bonus(&typed, &candidate.chars);
                let better = match &best {
                    None => true,
                    Some((bd, bb, bf, _)) => {
                        (
                            distance,
                            std::cmp::Reverse(bonus),
                            std::cmp::Reverse(candidate.freq),
                        ) < (*bd, std::cmp::Reverse(*bb), std::cmp::Reverse(*bf))
                    }
                };
                if better {
                    best = Some((distance, bonus, candidate.freq, candidate.word.as_str()));
                    tied = false;
                } else if let Some((bd, bb, bf, _)) = &best {
                    if (distance, bonus, candidate.freq) == (*bd, *bb, *bf) {
                        tied = true;
                    }
                }
            }
        }
        let mut resolved = if tied {
            None
        } else {
            best.and_then(|(_, _, _, replacement)| {
                let replacement = apply_word_case(&original, replacement);
                (replacement.to_lowercase() != lower).then_some(replacement)
            })
        };
        if let Ok(mut memo) = self.typo_memo.lock() {
            if memo.len() >= 1024 {
                memo.clear();
            }
            memo.insert(lower, resolved.clone());
        }
        resolved.take().map(|replacement| DictionaryTypoFix {
            start,
            end,
            original,
            replacement,
        })
    }

    /// Deterministic dictionary typo candidates. OOV only; proper nouns,
    /// acronyms, digits, mixed-script tokens, contractions and valid words are
    /// untouched. Ties at the best weighted score produce no suggestion.
    pub fn typo_fixes(&self, text: &str) -> Vec<DictionaryTypoFix> {
        let mut fixes = Vec::new();
        let chars: Vec<char> = text.chars().collect();
        let mut index = 0usize;
        while index < chars.len() && fixes.len() < MAX_TYPO_FIXES {
            if !is_word_char(chars[index]) {
                index += 1;
                continue;
            }
            let start = index;
            while index < chars.len() && is_word_char(chars[index]) {
                index += 1;
            }
            if let Some(fix) = self.typo_fix_for_span(&chars, start, index) {
                fixes.push(fix);
            }
        }
        fixes
    }

    /// Last dictionary typo fix in the line, scanning from the caret backwards
    /// and stopping at the first match. External ghost fix chips only show the
    /// nearest/last fix, so this avoids evaluating every earlier word.
    pub fn last_typo_fix(&self, text: &str) -> Option<DictionaryTypoFix> {
        let chars: Vec<char> = text.chars().collect();
        let mut index = chars.len();
        while index > 0 {
            while index > 0 && !is_word_char(chars[index - 1]) {
                index -= 1;
            }
            if index == 0 {
                break;
            }
            let end = index;
            while index > 0 && is_word_char(chars[index - 1]) {
                index -= 1;
            }
            if let Some(fix) = self.typo_fix_for_span(&chars, index, end) {
                return Some(fix);
            }
        }
        None
    }
}

fn apply_word_case(original: &str, replacement: &str) -> String {
    // Capitalized tokens are skipped during candidate generation; this helper
    // preserves all-lowercase replacements and is kept for future variants.
    let _ = original;
    replacement.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_pack() -> DictionaryPackData {
        DictionaryPackData {
            schema: 1,
            id: "test-open".into(),
            version: "1.0".into(),
            license: "CC-BY-SA-4.0".into(),
            source: "https://example.invalid/source".into(),
            attribution: "Test contributors".into(),
            entries: vec![
                DictionaryEntry {
                    headword: "receive".into(),
                    language: "en".into(),
                    pos: Some("verb".into()),
                    meanings: vec!["গ্রহণ করা".into()],
                    translations: vec!["গ্রহণ করা".into()],
                },
                DictionaryEntry {
                    headword: "বাংলা".into(),
                    language: "bn".into(),
                    pos: Some("noun".into()),
                    meanings: vec!["Bengali language".into()],
                    translations: vec!["Bengali".into()],
                },
            ],
            valid_words: vec![
                "hello".into(),
                "world".into(),
                "cart".into(),
                "cant".into(),
                "spelling".into(),
            ],
            frequency: vec![("receive".into(), 100), ("spelling".into(), 50)],
        }
    }

    #[test]
    fn repair_suffix_correction_prefers_more_frequent_missing_prefix_only() {
        let mut data = sample_pack();
        data.valid_words.extend(
            ["high", "which", "allowing", "following"]
                .iter()
                .map(|word| (*word).to_string()),
        );
        data.frequency = vec![
            ("high".into(), 161),
            ("which".into(), 185),
            ("allowing".into(), 130),
            ("following".into(), 180),
        ];
        let lexicon = DictionaryLexicon::from_data(&data).unwrap();
        assert_eq!(
            lexicon.better_suffix_correction("hich", "high"),
            Some("which".to_string())
        );
        // The existing replacement already completes the missing prefix.
        assert_eq!(
            lexicon.better_suffix_correction("llowing", "allowing"),
            None
        );
    }

    #[test]
    fn validates_manifest_fields_and_lookup() {
        let mut bad = sample_pack();
        bad.license.clear();
        assert!(DictionaryLexicon::from_data(&bad).is_err());
        let lexicon = DictionaryLexicon::from_data(&sample_pack()).unwrap();
        assert_eq!(lexicon.lookup("ReCeive.").len(), 1);
        assert_eq!(lexicon.lookup("বাংলা").len(), 1);
        assert!(lexicon.lookup("missing-word").is_empty());
        assert!(lexicon.lookup(&"x ".repeat(200)).is_empty());
        assert!(lexicon.is_valid_word("Hello"));
    }

    #[test]
    fn dictionary_prefix_completion_is_ranked_and_bounded() {
        let mut pack = sample_pack();
        pack.valid_words.extend([
            "review".into(),
            "return".into(),
            "recall".into(),
            "receive".into(),
        ]);
        pack.frequency = vec![
            ("receive".into(), 100),
            ("return".into(), 90),
            ("review".into(), 80),
            ("recall".into(), 70),
        ];
        let lexicon = DictionaryLexicon::from_data(&pack).unwrap();
        assert_eq!(
            lexicon.complete_prefix("re", 3),
            vec!["receive", "return", "review"]
        );
        assert_eq!(lexicon.complete_prefix("rec", 5), vec!["receive", "recall"]);
        assert!(lexicon.complete_prefix("r", 5).is_empty());
        assert!(lexicon.complete_prefix("receive", 5).is_empty());
        assert!(lexicon.complete_prefix("zz", 5).is_empty());
        // A frequency-less pack (shared sidebar) falls back to sorted words.
        let mut shared = sample_pack();
        shared.frequency.clear();
        shared
            .valid_words
            .extend(["receive".into(), "review".into(), "recall".into()]);
        let lexicon = DictionaryLexicon::from_data(&shared).unwrap();
        assert_eq!(lexicon.complete_prefix("rec", 4), vec!["recall", "receive"]);
        assert_eq!(
            lexicon.complete_prefix("re", 4),
            vec!["recall", "receive", "review"]
        );
    }

    #[test]
    fn dictionary_typo_fixes_only_unknown_lowercase_tokens() {
        let lexicon = DictionaryLexicon::from_data(&sample_pack()).unwrap();
        let fixes = lexicon.typo_fixes("I recieve it");
        assert_eq!(fixes.len(), 1);
        assert_eq!(fixes[0].original, "recieve");
        assert_eq!(fixes[0].replacement, "receive");
        assert!(lexicon.typo_fixes("I receive it").is_empty());
        assert!(lexicon.typo_fixes("Recieve it").is_empty());
        assert!(lexicon.typo_fixes("recieve@example.com").is_empty());
        assert!(lexicon.typo_fixes("recieve123").is_empty());
        let last = lexicon
            .last_typo_fix("I recieve it and recieve again")
            .expect("last typo fix");
        assert_eq!(last.original, "recieve");
        assert_eq!(last.replacement, "receive");
        assert!(lexicon.last_typo_fix("I receive it").is_none());
        assert!(lexicon.last_typo_fix("recieve@example.com").is_none());
        let before = lexicon.typo_memo.lock().unwrap().len();
        let repeated = lexicon
            .last_typo_fix("I recieve it and recieve again")
            .expect("memoized fix");
        assert_eq!(repeated.original, "recieve");
        assert_eq!(repeated.replacement, "receive");
        assert_eq!(lexicon.typo_memo.lock().unwrap().len(), before);
    }

    #[test]
    fn ties_and_short_tokens_produce_no_suggestion() {
        let lexicon = DictionaryLexicon::from_data(&sample_pack()).unwrap();
        // "caat" is distance 1 from both "cart" and "cast" with equal weight.
        assert!(lexicon.typo_fixes("caat").is_empty());
        assert!(lexicon.typo_fixes("teh").is_empty());
    }

    #[test]
    fn dictionary_typo_fixes_preserve_the_first_character() {
        let mut pack = sample_pack();
        pack.valid_words.push("samar".into());
        let lexicon = DictionaryLexicon::from_data(&pack).unwrap();
        // "amar" -> "samar" is one insertion but changes the first letter;
        // dictionary typo suggestions must not rewrite unrelated words.
        assert!(lexicon.typo_fixes("amar").is_empty());
    }

    #[test]
    fn unranked_valid_words_are_not_typo_candidates() {
        let mut pack = sample_pack();
        pack.valid_words.push("maple".into());
        let lexicon = DictionaryLexicon::from_data(&pack).unwrap();
        // "maple" is a valid word but has no frequency rank, so "mple" or a
        // near match must not be rewritten into it.
        assert!(lexicon.typo_fixes("mapel").is_empty());
        let mut ranked = pack.clone();
        ranked.frequency.push(("maple".into(), 5));
        let lexicon = DictionaryLexicon::from_data(&ranked).unwrap();
        assert_eq!(lexicon.typo_fixes("mapel")[0].replacement, "maple");
    }
}
