use std::collections::{HashMap, HashSet};

use crate::model::SuggestionKind;
use crate::tokenizer::{self, Script};

#[derive(Debug, Clone, Default)]
pub struct Counts {
    pub words: HashMap<String, u32>,
    pub bigrams: HashMap<(String, String), u32>,
    pub trigrams: HashMap<(String, String, String), u32>,
    pub phrases: HashMap<String, u32>,
}

#[derive(Debug, Clone)]
pub struct Candidate {
    pub text: String,
    pub score: f32,
    pub kind: SuggestionKind,
}

/// Mistakes that are unambiguous enough to fix without a large learned corpus.
/// The key is the lowercase typed form; the value is the normal spelling.
const HIGH_CONFIDENCE_FIXES: &[(&str, &str)] = &[
    ("teh", "the"),
    ("hte", "the"),
    ("adn", "and"),
    ("nad", "and"),
    ("taht", "that"),
    ("thta", "that"),
    ("jsut", "just"),
    ("waht", "what"),
    ("yuo", "you"),
    ("thsi", "this"),
    ("tihs", "this"),
    ("wiht", "with"),
    ("iwth", "with"),
    ("woudl", "would"),
    ("shoudl", "should"),
    ("coudl", "could"),
    ("wnat", "want"),
    ("haev", "have"),
    ("ahve", "have"),
    ("abotu", "about"),
    ("recieve", "receive"),
    ("recieved", "received"),
    ("recieving", "receiving"),
    ("thier", "their"),
    ("freind", "friend"),
    ("freinds", "friends"),
    ("seperate", "separate"),
    ("seperated", "separated"),
    ("definately", "definitely"),
    ("occured", "occurred"),
    ("occuring", "occurring"),
    ("becuase", "because"),
    ("becasue", "because"),
    ("beacuse", "because"),
    ("wich", "which"),
    ("tomorow", "tomorrow"),
    ("tommorow", "tomorrow"),
    ("mesage", "message"),
    ("metting", "meeting"),
    ("reponse", "response"),
    ("attachement", "attachment"),
    ("neccessary", "necessary"),
    ("necesary", "necessary"),
    ("accomodate", "accommodate"),
    ("untill", "until"),
    ("alwasy", "always"),
    ("allways", "always"),
    ("thign", "thing"),
    ("thigns", "things"),
    ("somethign", "something"),
    ("everthing", "everything"),
    ("evrything", "everything"),
    ("quesiton", "question"),
    ("questoin", "question"),
    ("buisness", "business"),
    ("busines", "business"),
    ("enviroment", "environment"),
    ("goverment", "government"),
    ("developement", "development"),
    ("managment", "management"),
    ("experiance", "experience"),
    ("expierence", "experience"),
    ("importent", "important"),
    ("diffrent", "different"),
    ("differnt", "different"),
    ("undrstand", "understand"),
    ("ধন্নবাদ", "ধন্যবাদ"),
    ("বাংলাদেস", "বাংলাদেশ"),
];

pub struct Predictor {
    counts: Counts,
    /// Two-character prefix buckets over `counts.words`, rebuilt on profile
    /// load and updated on new words/forget. Completion only scans the
    /// learned words sharing the current prefix instead of the whole profile.
    prefix_buckets: HashMap<String, Vec<String>>,
    index_ready: bool,
    /// User correction memory: lowercase typed token → accepted replacement.
    /// Checked before deterministic rules and the compact lexicon.
    corrections: HashMap<String, String>,
    /// Last-seen logical clock per word for recency/frequency ranking.
    recency: HashMap<String, u64>,
    clock: u64,
}

const MAX_PROFILE_WORDS: usize = 20_000;
const MAX_PROFILE_BIGRAMS: usize = 50_000;
const MAX_PROFILE_TRIGRAMS: usize = 50_000;
const MAX_PROFILE_PHRASES: usize = 2_000;
const MAX_CORRECTIONS: usize = 500;

fn prefix_bucket_key(word: &str) -> Option<String> {
    let mut chars = word.chars();
    let first = chars.next()?;
    let second = chars.next()?;
    let mut key = String::with_capacity(first.len_utf8() + second.len_utf8());
    key.push(first);
    key.push(second);
    Some(key)
}

impl Default for Predictor {
    fn default() -> Self {
        Self::new()
    }
}

impl Predictor {
    pub fn new() -> Self {
        Predictor {
            counts: Counts::default(),
            prefix_buckets: HashMap::new(),
            index_ready: true,
            corrections: HashMap::new(),
            recency: HashMap::new(),
            clock: 0,
        }
    }

    fn index_word(&mut self, word: &str) {
        if !self.index_ready {
            return;
        }
        let Some(key) = prefix_bucket_key(word) else {
            return;
        };
        let bucket = self.prefix_buckets.entry(key).or_default();
        if !bucket.iter().any(|existing| existing == word) {
            bucket.push(word.to_string());
        }
    }

    fn rebuild_prefix_index(&mut self) {
        self.prefix_buckets.clear();
        for word in self.counts.words.keys() {
            if let Some(key) = prefix_bucket_key(word) {
                self.prefix_buckets
                    .entry(key)
                    .or_default()
                    .push(word.clone());
            }
        }
        self.index_ready = true;
    }

    pub fn counts(&self) -> &Counts {
        &self.counts
    }

    pub fn counts_mut(&mut self) -> &mut Counts {
        // A caller mutating the raw maps invalidates the derived bucket index;
        // completion falls back to a full scan until the next load/replacement.
        self.index_ready = false;
        self.prefix_buckets.clear();
        &mut self.counts
    }

    pub fn replace_counts(&mut self, counts: Counts) {
        self.counts = counts;
        self.rebuild_prefix_index();
        self.prune();
    }

    /// Restore persisted correction memory and recency clocks.
    pub fn replace_memory(
        &mut self,
        corrections: impl IntoIterator<Item = (String, String)>,
        recency: impl IntoIterator<Item = (String, u64)>,
    ) {
        self.corrections.clear();
        for (typed, replacement) in corrections {
            let typed = typed.trim().to_lowercase();
            let replacement = replacement.trim().to_string();
            if !typed.is_empty() && !replacement.is_empty() && typed != replacement.to_lowercase() {
                self.corrections.insert(typed, replacement);
            }
        }
        if self.corrections.len() > MAX_CORRECTIONS {
            let mut keys: Vec<String> = self.corrections.keys().cloned().collect();
            keys.sort();
            for key in keys.into_iter().skip(MAX_CORRECTIONS) {
                self.corrections.remove(&key);
            }
        }
        self.recency = recency.into_iter().collect();
        self.clock = self.recency.values().copied().max().unwrap_or(0);
    }

    pub fn corrections(&self) -> &HashMap<String, String> {
        &self.corrections
    }

    pub fn recency(&self) -> &HashMap<String, u64> {
        &self.recency
    }

    /// Record an explicitly accepted user correction. This is the strongest
    /// tier of the correction hierarchy and is bounded so a long-lived profile
    /// cannot grow without limit.
    pub fn record_correction(&mut self, original: &str, replacement: &str) {
        let typed = original.trim().to_lowercase();
        let fixed = replacement.trim();
        if typed.is_empty()
            || fixed.is_empty()
            || typed.chars().count() > 64
            || fixed.chars().count() > 64
            || typed == fixed.to_lowercase()
            || typed.split_whitespace().count() != 1
            || fixed.split_whitespace().count() != 1
        {
            return;
        }
        if !self.corrections.contains_key(&typed) && self.corrections.len() >= MAX_CORRECTIONS {
            if let Some(oldest) = self
                .corrections
                .keys()
                .min_by(|a, b| {
                    let ra = self.recency.get(*a).copied().unwrap_or(0);
                    let rb = self.recency.get(*b).copied().unwrap_or(0);
                    ra.cmp(&rb).then_with(|| a.cmp(b))
                })
                .cloned()
            {
                self.corrections.remove(&oldest);
            }
        }
        self.corrections.insert(typed, fixed.to_string());
    }

    fn prune(&mut self) {
        if self.counts.words.len() > MAX_PROFILE_WORDS {
            let mut entries: Vec<(String, u32, u64)> = self
                .counts
                .words
                .iter()
                .map(|(word, count)| {
                    (
                        word.clone(),
                        *count,
                        self.recency.get(word).copied().unwrap_or(0),
                    )
                })
                .collect();
            entries.sort_by(|a, b| {
                b.1.cmp(&a.1)
                    .then_with(|| b.2.cmp(&a.2))
                    .then_with(|| a.0.cmp(&b.0))
            });
            entries.truncate(MAX_PROFILE_WORDS);
            let keep: std::collections::HashSet<String> =
                entries.into_iter().map(|(word, _, _)| word).collect();
            self.counts.words.retain(|word, _| keep.contains(word));
        }
        fn prune_weighted<K: Ord + Clone>(map: &mut HashMap<K, u32>, keep_limit: usize)
        where
            K: std::hash::Hash + Eq,
        {
            if map.len() <= keep_limit {
                return;
            }
            let mut entries: Vec<(K, u32)> = map.iter().map(|(k, v)| (k.clone(), *v)).collect();
            entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            entries.truncate(keep_limit);
            let keep: std::collections::HashSet<K> = entries.into_iter().map(|(k, _)| k).collect();
            map.retain(|k, _| keep.contains(k));
        }
        prune_weighted(&mut self.counts.bigrams, MAX_PROFILE_BIGRAMS);
        prune_weighted(&mut self.counts.trigrams, MAX_PROFILE_TRIGRAMS);
        prune_weighted(&mut self.counts.phrases, MAX_PROFILE_PHRASES);
        let words = &self.counts.words;
        self.recency.retain(|word, _| words.contains_key(word));
        if self.counts.words.len() > MAX_PROFILE_WORDS {
            self.rebuild_prefix_index();
        } else if self.index_ready {
            // Keep buckets in step with pruning without a full rebuild when
            // profiles stay small.
            for bucket in self.prefix_buckets.values_mut() {
                bucket.retain(|word| self.counts.words.contains_key(word));
            }
        }
    }

    /// Learn from committed text. Words in `skip` are never learned again.
    pub fn observe(&mut self, text: &str, skip: &HashSet<String>) {
        for sentence in tokenizer::sentences(text) {
            let words = tokenizer::words(&sentence);
            if words.is_empty() {
                continue;
            }
            for word in &words {
                if !skip.contains(word) {
                    let is_new = !self.counts.words.contains_key(word);
                    *self.counts.words.entry(word.clone()).or_insert(0) += 1;
                    self.clock = self.clock.saturating_add(1);
                    self.recency.insert(word.clone(), self.clock);
                    if is_new {
                        self.index_word(word);
                    }
                }
            }
            for pair in words.windows(2) {
                if !skip.contains(&pair[0]) && !skip.contains(&pair[1]) {
                    *self
                        .counts
                        .bigrams
                        .entry((pair[0].clone(), pair[1].clone()))
                        .or_insert(0) += 1;
                }
            }
            for triple in words.windows(3) {
                if !skip.contains(&triple[0])
                    && !skip.contains(&triple[1])
                    && !skip.contains(&triple[2])
                {
                    *self
                        .counts
                        .trigrams
                        .entry((triple[0].clone(), triple[1].clone(), triple[2].clone()))
                        .or_insert(0) += 1;
                }
            }
            if words.len() >= 2 && words.len() <= 24 {
                *self.counts.phrases.entry(words.join(" ")).or_insert(0) += 1;
            }
        }
        self.prune();
    }

    /// Learn only words, phrases and n-grams that are not already present.
    /// Existing entries are never incremented or touched; `skip_words` lets a
    /// shell exclude exact local-dictionary words while still learning new
    /// phrases and context n-grams around them.
    pub fn observe_new_only(
        &mut self,
        text: &str,
        skip: &HashSet<String>,
        skip_words: &HashSet<String>,
        skip_phrases: &HashSet<String>,
    ) -> bool {
        let mut changed = false;
        for sentence in tokenizer::sentences(text) {
            let words = tokenizer::words(&sentence);
            if words.is_empty() {
                continue;
            }
            for word in &words {
                if skip.contains(word) || skip_words.contains(word) {
                    continue;
                }
                if self.counts.words.contains_key(word) {
                    continue;
                }
                self.counts.words.insert(word.clone(), 1);
                self.clock = self.clock.saturating_add(1);
                self.recency.insert(word.clone(), self.clock);
                self.index_word(word);
                changed = true;
            }
            for pair in words.windows(2) {
                if skip.contains(&pair[0]) || skip.contains(&pair[1]) {
                    continue;
                }
                let key = (pair[0].clone(), pair[1].clone());
                if !self.counts.bigrams.contains_key(&key) {
                    self.counts.bigrams.insert(key, 1);
                    changed = true;
                }
            }
            for triple in words.windows(3) {
                if skip.contains(&triple[0])
                    || skip.contains(&triple[1])
                    || skip.contains(&triple[2])
                {
                    continue;
                }
                let key = (triple[0].clone(), triple[1].clone(), triple[2].clone());
                if !self.counts.trigrams.contains_key(&key) {
                    self.counts.trigrams.insert(key, 1);
                    changed = true;
                }
            }
            if words.len() >= 2
                && words.len() <= 24
                && !words.iter().any(|word| skip.contains(word))
            {
                let phrase = words.join(" ");
                if !skip_phrases.contains(&phrase) && !self.counts.phrases.contains_key(&phrase) {
                    self.counts.phrases.insert(phrase, 1);
                    changed = true;
                }
            }
        }
        if changed {
            self.prune();
        }
        changed
    }

    /// Word completion for the word under the caret (plan §5: after 2 chars).
    pub fn complete(&self, prefix: &str, context: &[String], limit: usize) -> Vec<Candidate> {
        let prefix_lc = prefix.to_lowercase();
        if prefix_lc.chars().count() < 2 {
            return Vec::new();
        }
        let previous = context.last();
        let target = tokenizer::script_of(&prefix_lc);
        let mut out = Vec::new();
        let push_candidate = |word: &String, count: u32, out: &mut Vec<Candidate>| {
            if word == &prefix_lc
                || !word.starts_with(&prefix_lc)
                || !script_compatible(word, target)
            {
                return;
            }
            let mut score =
                count as f32 + self.recency.get(word).copied().unwrap_or(0) as f32 * 0.001;
            if let Some(prev) = previous {
                if let Some(&bigram) = self.counts.bigrams.get(&(prev.clone(), word.clone())) {
                    score += bigram as f32 * 8.0;
                }
            }
            out.push(Candidate {
                text: apply_case(prefix, word),
                score,
                kind: SuggestionKind::WordCompletion,
            });
        };
        let bucket = if self.index_ready {
            prefix_bucket_key(&prefix_lc).and_then(|key| self.prefix_buckets.get(&key))
        } else {
            None
        };
        if let Some(bucket) = bucket {
            for word in bucket {
                let count = self.counts.words.get(word).copied().unwrap_or(0);
                if count > 0 {
                    push_candidate(word, count, &mut out);
                }
            }
        } else {
            for (word, &count) in &self.counts.words {
                push_candidate(word, count, &mut out);
            }
        }
        out.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.text.cmp(&b.text))
        });
        out.truncate(limit);
        out
    }

    /// Phrase / next-word prediction. The first candidate is the most
    /// complete useful phrase; later candidates are single words.
    pub fn next(&self, context: &[String], max_words: usize, limit: usize) -> Vec<Candidate> {
        let Some(last) = context.last() else {
            return Vec::new();
        };
        self.next_for_target(context, max_words, limit, tokenizer::script_of(last), 1.0)
    }

    /// Next-word / phrase prediction that keeps the primary script first but
    /// also returns candidates in the other supported script when they exist.
    /// This is what language `Auto` uses, so a mixed English/Bengali document
    /// does not hard-lock the caret to whichever script appeared last.
    pub fn next_bilingual(
        &self,
        context: &[String],
        max_words: usize,
        limit: usize,
    ) -> Vec<Candidate> {
        let Some(last) = context.last() else {
            return Vec::new();
        };
        let primary = tokenizer::script_of(last);
        if primary == Script::Other {
            return self.next_for_target(context, max_words, limit, primary, 1.0);
        }
        let secondary = if primary == Script::Latin {
            Script::Bengali
        } else {
            Script::Latin
        };
        let secondary_scale = Self::secondary_script_scale(context, secondary);
        let mut out =
            self.next_for_target(context, max_words, limit.saturating_mul(2), primary, 1.0);
        let mut other = self.next_for_target(
            context,
            max_words,
            limit.saturating_mul(2),
            secondary,
            secondary_scale,
        );
        out.append(&mut other);
        out.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.text.cmp(&b.text))
        });
        let mut seen = HashSet::new();
        out.retain(|candidate| seen.insert(candidate.text.to_lowercase()));
        out.truncate(limit);
        out
    }

    /// Weight the non-caret script by how much of the recent context already
    /// uses it. A purely English line keeps Bengali alternatives quiet; a line
    /// that is already code-switching lets them compete.
    fn secondary_script_scale(context: &[String], secondary: Script) -> f32 {
        let recent: Vec<Script> = context
            .iter()
            .rev()
            .take(6)
            .map(|word| tokenizer::script_of(word))
            .filter(|script| *script != Script::Other)
            .collect();
        if recent.is_empty() {
            return 0.72;
        }
        let matches = recent.iter().filter(|script| **script == secondary).count();
        0.55 + 0.4 * (matches as f32 / recent.len() as f32)
    }

    fn next_for_target(
        &self,
        context: &[String],
        max_words: usize,
        limit: usize,
        target: Script,
        score_scale: f32,
    ) -> Vec<Candidate> {
        let max_words = max_words.clamp(1, 18);
        let mut out: Vec<Candidate> = Vec::new();

        if let Some((phrase, count)) = self.phrase_continuation(context, max_words, target) {
            let len = phrase.len();
            out.push(Candidate {
                text: phrase.join(" "),
                score: (count as f32 * 10.0 + len as f32) * score_scale,
                kind: if len >= 4 {
                    SuggestionKind::Sentence
                } else {
                    SuggestionKind::Phrase
                },
            });
        }

        if let Some((chain, score)) = self.chain(context, max_words, target) {
            let text = chain.join(" ");
            if !out.iter().any(|c| c.text == text) {
                let len = chain.len();
                out.push(Candidate {
                    text,
                    score: score * score_scale,
                    kind: if len >= 4 {
                        SuggestionKind::Sentence
                    } else {
                        SuggestionKind::Phrase
                    },
                });
            }
        }

        let mut singles = self.next_word_scores(context);
        singles.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        for (word, score) in singles.into_iter() {
            if !script_compatible(&word, target) {
                continue;
            }
            if !out.iter().any(|c| c.text == word) {
                out.push(Candidate {
                    text: word,
                    score: score * score_scale,
                    kind: SuggestionKind::NextWord,
                });
            }
        }
        out.truncate(limit);
        out
    }

    /// Spell correction only when the typed word is unknown and a much more
    /// frequent near-neighbour exists (plan §16).
    /// A finished word may only be rewritten for an explicit high-confidence
    /// typo. Edit-distance guessing is reserved for in-progress prefixes,
    /// where the writer's intent is still visible; applying it to a finished
    /// line turns valid words into different ones ("late" → "later").
    /// User correction memory outranks deterministic rules and the compact
    /// lexicon. A word the writer has repeatedly typed and kept is treated as
    /// intentional learned vocabulary and is not rewritten by the built-in
    /// table (an explicit correction memory entry still wins).
    pub fn spellfix_high_confidence(&self, word: &str) -> Option<Candidate> {
        let lower = word.to_lowercase();
        if let Some(fixed) = self.corrections.get(&lower) {
            return Some(Candidate {
                text: apply_case(word, fixed),
                score: 2_000.0,
                kind: SuggestionKind::Correction,
            });
        }
        if self.counts.words.get(&lower).copied().unwrap_or(0) >= 3 {
            return None;
        }
        HIGH_CONFIDENCE_FIXES
            .iter()
            .find(|(typo, _)| *typo == lower)
            .map(|(_, fixed)| Candidate {
                text: apply_case(word, fixed),
                score: 1_000.0,
                kind: SuggestionKind::Correction,
            })
    }

    pub fn spellfix(&self, word: &str, context: &[String]) -> Option<Candidate> {
        let lower = word.to_lowercase();
        if let Some(fixed) = self.corrections.get(&lower) {
            return Some(Candidate {
                text: apply_case(word, fixed),
                score: 2_000.0,
                kind: SuggestionKind::Correction,
            });
        }
        let typed: Vec<char> = lower.chars().collect();
        if typed.len() < 3 || self.counts.words.contains_key(&lower) {
            return None;
        }
        if let Some((_, fixed)) = HIGH_CONFIDENCE_FIXES
            .iter()
            .find(|(typo, _)| *typo == lower)
        {
            return Some(Candidate {
                text: apply_case(word, fixed),
                score: 1_000.0,
                kind: SuggestionKind::Correction,
            });
        }
        let max_distance = if typed.len() >= 6 { 2 } else { 1 };
        let target = tokenizer::script_of(word);
        let previous = context.last();
        let mut best: Option<(String, f32, usize)> = None;
        for (candidate, &count) in &self.counts.words {
            if count < 10 || !script_compatible(candidate, target) {
                continue;
            }
            let cand: Vec<char> = candidate.chars().collect();
            if cand.len().abs_diff(typed.len()) > max_distance {
                continue;
            }
            let distance = levenshtein(&typed, &cand, max_distance);
            if distance == 0 || distance > max_distance {
                continue;
            }
            let context_boost = previous
                .and_then(|prev| self.counts.bigrams.get(&(prev.clone(), candidate.clone())))
                .copied()
                .unwrap_or(0) as f32
                * 12.0;
            let score = count as f32 + context_boost - distance as f32 * 8.0;
            let better = match &best {
                None => true,
                Some((best_text, best_score, best_distance)) => {
                    score > *best_score
                        || (score == *best_score
                            && (distance < *best_distance
                                || (distance == *best_distance && candidate < best_text)))
                }
            };
            if better {
                best = Some((candidate.clone(), score, distance));
            }
        }
        best.map(|(text, score, _)| Candidate {
            text: apply_case(word, &text),
            score,
            kind: SuggestionKind::Correction,
        })
    }

    fn phrase_continuation(
        &self,
        context: &[String],
        max_words: usize,
        target: Script,
    ) -> Option<(Vec<String>, u32)> {
        let max_k = context.len().min(6);
        for k in (1..=max_k).rev() {
            let suffix = &context[context.len() - k..];
            let mut best: Option<(Vec<String>, u32)> = None;
            for (phrase, &count) in &self.counts.phrases {
                let phrase_words: Vec<&str> = phrase.split(' ').collect();
                if phrase_words.len() <= k
                    || !phrase_words[..k]
                        .iter()
                        .zip(suffix)
                        .all(|(phrase_word, context_word)| phrase_word == context_word)
                    || !script_compatible(phrase_words[0], target)
                    || !phrase_words[k..]
                        .iter()
                        .all(|phrase_word| script_compatible(phrase_word, target))
                {
                    continue;
                }
                let rest: Vec<String> = phrase_words[k..]
                    .iter()
                    .map(|word| (*word).to_string())
                    .collect();
                if rest.len() > max_words {
                    continue;
                }
                let better = match &best {
                    None => true,
                    Some((best_rest, best_count)) => {
                        count > *best_count || (count == *best_count && rest < *best_rest)
                    }
                };
                if better {
                    best = Some((rest, count));
                }
            }
            if best.is_some() {
                return best;
            }
        }
        None
    }

    fn chain(
        &self,
        context: &[String],
        max_words: usize,
        target: Script,
    ) -> Option<(Vec<String>, f32)> {
        let mut history: Vec<String> = context.to_vec();
        let mut words: Vec<String> = Vec::new();
        let mut score = 0.0f32;
        for step in 0..max_words {
            let mut scores = self.next_word_scores(&history);
            if scores.is_empty() {
                break;
            }
            scores.sort_by(|a, b| {
                b.1.partial_cmp(&a.1)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.0.cmp(&b.0))
            });
            let (word, word_score) = scores.remove(0);
            if !script_compatible(&word, target) {
                break;
            }
            if step > 0 && word_score < 2.0 {
                break;
            }
            if words.last() == Some(&word) {
                break;
            }
            score = word_score;
            words.push(word.clone());
            history.push(word);
            if history.len() > 4 {
                history.remove(0);
            }
        }
        if words.is_empty() {
            None
        } else {
            Some((words, score))
        }
    }

    fn next_word_scores(&self, context: &[String]) -> Vec<(String, f32)> {
        let Some(previous) = context.last() else {
            return Vec::new();
        };
        let before_previous = if context.len() >= 2 {
            Some(&context[context.len() - 2])
        } else {
            None
        };
        let mut map: HashMap<String, f32> = HashMap::new();
        for ((a, b), count) in &self.counts.bigrams {
            if a == previous {
                *map.entry(b.clone()).or_insert(0.0) += *count as f32;
            }
        }
        if let Some(prev2) = before_previous {
            for ((a, b, c), count) in &self.counts.trigrams {
                if a == prev2 && b == previous {
                    *map.entry(c.clone()).or_insert(0.0) += *count as f32 * 2.0;
                }
            }
        }
        for (candidate, value) in map.iter_mut() {
            *value += self.recency.get(candidate).copied().unwrap_or(0) as f32 * 0.01;
        }
        map.into_iter().collect()
    }

    pub fn update_word(
        &mut self,
        original: &str,
        new_word: &str,
        count: u32,
    ) -> Result<(), String> {
        if count == 0 {
            return Err("Count must be at least 1.".into());
        }
        let old = original.trim().to_string();
        let new = normalize_learned_word(new_word)?;
        if !self.counts.words.contains_key(&old) {
            return Err("That learned word no longer exists.".into());
        }
        if new != old && self.counts.words.contains_key(&new) {
            return Err("That word already exists in learned data.".into());
        }
        let retained_recency = self.recency.get(&old).copied().unwrap_or(0);
        if new != old {
            self.remove_word_internal(&old);
            self.recency.insert(new.clone(), retained_recency);
        }
        self.counts.words.insert(new, count);
        self.rebuild_prefix_index();
        self.prune();
        Ok(())
    }

    pub fn remove_word(&mut self, word: &str) -> Result<(), String> {
        let word = word.trim().to_string();
        if !self.counts.words.contains_key(&word) {
            return Err("That learned word no longer exists.".into());
        }
        self.remove_word_internal(&word);
        Ok(())
    }

    fn remove_word_internal(&mut self, word: &str) {
        self.counts.words.remove(word);
        self.corrections
            .retain(|typed, fixed| typed != word && fixed.to_lowercase() != word);
        self.recency.remove(word);
        if let Some(key) = prefix_bucket_key(word) {
            if let Some(bucket) = self.prefix_buckets.get_mut(&key) {
                bucket.retain(|existing| existing != word);
            }
        }
        self.counts
            .bigrams
            .retain(|(a, b), _| a != word && b != word);
        self.counts
            .trigrams
            .retain(|(a, b, c), _| a != word && b != word && c != word);
        self.counts
            .phrases
            .retain(|phrase, _| !phrase.split(' ').any(|part| part == word));
    }

    pub fn update_phrase(
        &mut self,
        original: &str,
        new_phrase: &str,
        count: u32,
    ) -> Result<(), String> {
        if count == 0 {
            return Err("Count must be at least 1.".into());
        }
        let old = original.trim().to_string();
        let new = normalize_learned_phrase(new_phrase)?;
        if !self.counts.phrases.contains_key(&old) {
            return Err("That learned phrase no longer exists.".into());
        }
        if new != old && self.counts.phrases.contains_key(&new) {
            return Err("That phrase already exists in learned data.".into());
        }
        self.counts.phrases.remove(&old);
        self.counts.phrases.insert(new, count);
        self.prune();
        Ok(())
    }

    pub fn remove_phrase(&mut self, phrase: &str) -> Result<(), String> {
        let phrase = phrase.trim().to_string();
        if self.counts.phrases.remove(&phrase).is_none() {
            return Err("That learned phrase no longer exists.".into());
        }
        Ok(())
    }

    pub fn update_correction(
        &mut self,
        original: &str,
        typed: &str,
        replacement: &str,
    ) -> Result<(), String> {
        let old = original.trim().to_lowercase();
        let new_typed = normalize_learned_word(typed)?.to_lowercase();
        let new_fixed = normalize_learned_word(replacement)?;
        if new_typed == new_fixed.to_lowercase() {
            return Err("Typed word and replacement must differ.".into());
        }
        if !self.corrections.contains_key(&old) {
            return Err("That learned correction no longer exists.".into());
        }
        if new_typed != old && self.corrections.contains_key(&new_typed) {
            return Err("That typed word already has a learned correction.".into());
        }
        if new_typed != old {
            self.corrections.remove(&old);
        }
        self.corrections.insert(new_typed, new_fixed);
        Ok(())
    }

    pub fn remove_correction(&mut self, typed: &str) -> Result<(), String> {
        let typed = typed.trim().to_lowercase();
        if self.corrections.remove(&typed).is_none() {
            return Err("That learned correction no longer exists.".into());
        }
        Ok(())
    }

    pub fn clear_learned(&mut self, kind: &str) -> Result<(), String> {
        match kind {
            "words" => {
                self.counts.words.clear();
                self.counts.bigrams.clear();
                self.counts.trigrams.clear();
                self.counts.phrases.clear();
                self.recency.clear();
                self.prefix_buckets.clear();
            }
            "phrases" => self.counts.phrases.clear(),
            "corrections" => self.corrections.clear(),
            "all" => {
                self.counts = Counts::default();
                self.corrections.clear();
                self.recency.clear();
                self.clock = 0;
                self.prefix_buckets.clear();
                self.index_ready = true;
            }
            _ => return Err("Unknown learned-data category.".into()),
        }
        self.prune();
        Ok(())
    }

    fn remove_ngrams_containing(&mut self, word: &str) {
        self.counts
            .bigrams
            .retain(|(a, b), _| a != word && b != word);
        self.counts
            .trigrams
            .retain(|(a, b, c), _| a != word && b != word && c != word);
        self.counts
            .phrases
            .retain(|phrase, _| !phrase.split(' ').any(|part| part == word));
    }

    pub fn prune_memory(&mut self) {
        self.prune();
    }

    pub fn phrase_count(&self, phrase: &str) -> Option<u32> {
        self.counts.phrases.get(phrase).copied()
    }

    /// Remove a phrase directly (byte-for-byte key) for repair/delete paths.
    pub fn remove_phrase_raw(&mut self, phrase: &str) -> bool {
        self.counts.phrases.remove(phrase).is_some()
    }

    /// Insert a repaired phrase with its retained count.
    pub fn insert_phrase_raw(&mut self, phrase: String, count: u32) {
        self.counts.phrases.insert(phrase, count.max(1));
    }

    /// Remove a correction mapping directly for repair/delete paths.
    pub fn remove_correction_raw(&mut self, typed: &str) -> bool {
        self.corrections.remove(typed).is_some()
    }

    /// Insert a validated repaired correction mapping.
    pub fn insert_correction_raw(&mut self, typed: String, replacement: String) {
        self.corrections.insert(typed, replacement);
    }

    /// Remove a word's n-grams/phrases even when the word itself was never in
    /// the unigram map (for example a token only present in legacy n-grams).
    pub fn remove_ngrams_for(&mut self, word: &str) {
        self.remove_ngrams_containing(word);
    }

    pub fn forget(&mut self, word: &str) {
        let word = word.to_lowercase();
        self.counts.words.remove(&word);
        self.corrections
            .retain(|typed, fixed| typed != &word && fixed.to_lowercase() != word);
        self.recency.remove(&word);
        if let Some(key) = prefix_bucket_key(&word) {
            if let Some(bucket) = self.prefix_buckets.get_mut(&key) {
                bucket.retain(|existing| existing != &word);
            }
        }
        self.counts
            .bigrams
            .retain(|(a, b), _| a != &word && b != &word);
        self.counts
            .trigrams
            .retain(|(a, b, c), _| a != &word && b != &word && c != &word);
        self.counts
            .phrases
            .retain(|phrase, _| !phrase.split(' ').any(|part| part == word));
    }

    /// Most used learned phrases, for the learning panel. `min_count` hides
    /// the seeded corpus until the user has actually repeated a phrase.
    pub fn top_phrases(&self, limit: usize, min_count: u32) -> Vec<(String, u32)> {
        let mut phrases: Vec<(String, u32)> = self
            .counts
            .phrases
            .iter()
            .filter(|(_, count)| **count >= min_count)
            .map(|(phrase, count)| (phrase.clone(), *count))
            .collect();
        phrases.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        phrases.truncate(limit);
        phrases
    }
}

fn script_compatible(word: &str, target: Script) -> bool {
    target == Script::Other || tokenizer::script_of(word) == target
}

fn normalize_learned_word(value: &str) -> Result<String, String> {
    let word = value.trim();
    if word.is_empty() {
        return Err("Word cannot be empty.".into());
    }
    if word.chars().count() > 64
        || word.split_whitespace().count() != 1
        || word.chars().any(|ch| ch.is_control())
    {
        return Err("Word must be a single token up to 64 characters.".into());
    }
    Ok(word.to_lowercase())
}

fn normalize_learned_phrase(value: &str) -> Result<String, String> {
    let phrase = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let words = phrase.split(' ').filter(|part| !part.is_empty()).count();
    if phrase.is_empty()
        || !(2..=24).contains(&words)
        || phrase.chars().count() > 512
        || phrase.chars().any(|ch| ch.is_control())
    {
        return Err("Phrase must be 2-24 words and at most 512 characters.".into());
    }
    Ok(phrase.to_lowercase())
}

fn apply_case(typed: &str, word: &str) -> String {
    let mut chars = word.chars();
    match (typed.chars().next(), chars.next()) {
        (Some(typed_first), Some(word_first)) if typed_first.is_uppercase() => {
            word_first.to_uppercase().collect::<String>() + chars.as_str()
        }
        _ => word.to_string(),
    }
}

fn levenshtein(a: &[char], b: &[char], max: usize) -> usize {
    if a.len().abs_diff(b.len()) > max {
        return max + 1;
    }
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        current[0] = i;
        let mut row_min = current[0];
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            current[j] = (previous[j] + 1)
                .min(current[j - 1] + 1)
                .min(previous[j - 1] + cost);
            row_min = row_min.min(current[j]);
        }
        if row_min > max {
            return max + 1;
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        tokenizer::words(text)
    }

    #[test]
    fn bengali_high_confidence_fix() {
        let predictor = Predictor::new();
        let fix = predictor
            .spellfix_high_confidence("ধন্নবাদ")
            .expect("a known Bengali typo");
        assert_eq!(fix.text, "ধন্যবাদ");
        assert!(predictor.spellfix_high_confidence("ধন্যবাদ").is_none());
    }

    #[test]
    fn predicts_next_word_from_seed_corpus() {
        let mut predictor = Predictor::new();
        predictor.observe(
            "SpaceX will launch an unmanned spacecraft to Mars.",
            &HashSet::new(),
        );
        let context = words("SpaceX will launch an unmanned");
        let out = predictor.next(&context, 18, 3);
        assert!(
            out.iter().any(|c| c.text.contains("spacecraft")),
            "got {out:?}"
        );
    }

    #[test]
    fn completes_word_after_two_letters() {
        let mut predictor = Predictor::new();
        predictor.observe("back", &HashSet::new());
        let out = predictor.complete("ba", &words("i will get"), 3);
        assert!(out.iter().any(|c| c.text == "back"), "got {out:?}");
        assert!(predictor.complete("b", &[], 3).is_empty());
    }

    #[test]
    fn corrects_common_typo() {
        let predictor = Predictor::new();
        let fix = predictor.spellfix("recieve", &[]);
        assert_eq!(fix.map(|c| c.text), Some("receive".to_string()));
        let fix = predictor.spellfix("ধন্নবাদ", &[]);
        assert_eq!(fix.map(|c| c.text), Some("ধন্যবাদ".to_string()));
    }

    #[test]
    fn high_confidence_table_covers_common_transpositions() {
        let predictor = Predictor::new();
        for (typo, expected) in [
            ("teh", "the"),
            ("adn", "and"),
            ("taht", "that"),
            ("waht", "what"),
            ("recieve", "receive"),
            ("seperate", "separate"),
            ("becasue", "because"),
            ("neccessary", "necessary"),
            ("goverment", "government"),
        ] {
            let fix = predictor
                .spellfix_high_confidence(typo)
                .unwrap_or_else(|| panic!("{typo} should be in the high-confidence table"));
            assert_eq!(fix.text, expected, "{typo}");
        }
        assert!(predictor.spellfix_high_confidence("renspose").is_none());
    }

    #[test]
    fn prefix_index_tracks_observe_forget_replace_and_raw_invalidation() {
        let mut predictor = Predictor::new();
        predictor.observe("meeting message market", &HashSet::new());
        let first = predictor.complete("me", &[], 8);
        assert!(first.iter().any(|c| c.text == "meeting"), "got {first:?}");
        assert!(first.iter().any(|c| c.text == "message"), "got {first:?}");
        assert!(first.iter().all(|c| c.text.starts_with("me")));

        predictor.forget("meeting");
        let after_forget = predictor.complete("me", &[], 8);
        assert!(!after_forget.iter().any(|c| c.text == "meeting"));

        let mut counts = Counts::default();
        counts.words.insert("memo".into(), 4);
        counts.words.insert("mental".into(), 2);
        predictor.replace_counts(counts);
        let replaced = predictor.complete("me", &[], 8);
        assert!(
            replaced.iter().any(|c| c.text == "memo"),
            "got {replaced:?}"
        );
        assert!(!replaced.iter().any(|c| c.text == "market"));

        // Direct raw-map mutation invalidates the index and falls back to a
        // full scan without missing candidates.
        predictor.counts_mut().words.insert("mercury".into(), 3);
        let fallback = predictor.complete("me", &[], 8);
        assert!(
            fallback.iter().any(|c| c.text == "mercury"),
            "got {fallback:?}"
        );
        assert!(
            fallback.iter().any(|c| c.text == "memo"),
            "got {fallback:?}"
        );
    }

    #[test]
    fn phrase_is_capped_at_eighteen_words() {
        let mut predictor = Predictor::new();
        let long = (1..=30)
            .map(|i| format!("word{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        predictor.observe(&long, &HashSet::new());
        let out = predictor.next(&["word1".to_string()], 18, 3);
        let best = out.first().expect("a suggestion");
        assert!(best.text.split_whitespace().count() <= 18);
    }

    #[test]
    fn learns_new_transitions() {
        let mut predictor = Predictor::new();
        for _ in 0..4 {
            predictor.observe("quantum widget assembly", &HashSet::new());
        }
        let out = predictor.next(&["quantum".to_string()], 18, 3);
        assert!(out.iter().any(|c| c.text.contains("widget")), "got {out:?}");
    }

    #[test]
    fn forgotten_words_are_not_learned() {
        let mut predictor = Predictor::new();
        let mut skip = HashSet::new();
        skip.insert("secretproject".to_string());
        predictor.observe("secretproject alpha", &skip);
        assert!(!predictor.counts().words.contains_key("secretproject"));
    }

    #[test]
    fn bengali_prediction_works() {
        let mut predictor = Predictor::new();
        predictor.observe("আমি ভালো আছি।", &HashSet::new());
        let out = predictor.next(&words("আমি"), 18, 3);
        assert!(!out.is_empty(), "expected a Bengali continuation");
    }

    #[test]
    fn bengali_context_never_suggests_latin() {
        let predictor = Predictor::new();
        for context in [words("আমি"), words("আপনি"), words("আজ আমরা")] {
            let out = predictor.next(&context, 18, 5);
            for candidate in &out {
                assert_eq!(
                    tokenizer::script_of(&candidate.text),
                    Script::Bengali,
                    "latin candidate {:?} for context {:?}",
                    candidate.text,
                    context
                );
            }
        }
    }

    #[test]
    fn latin_context_never_suggests_bengali() {
        let predictor = Predictor::new();
        for context in [
            words("i will get"),
            words("please"),
            words("spacex will launch an unmanned"),
        ] {
            let out = predictor.next(&context, 18, 5);
            for candidate in &out {
                assert_eq!(
                    tokenizer::script_of(&candidate.text),
                    Script::Latin,
                    "bengali candidate {:?} for context {:?}",
                    candidate.text,
                    context
                );
            }
        }
    }

    #[test]
    fn bilingual_next_keeps_primary_script_and_offers_the_other() {
        let mut predictor = Predictor::new();
        let empty = HashSet::new();
        predictor.observe("hello world", &empty);
        predictor.observe("hello আমি", &empty);

        let latin = predictor.next(&words("hello"), 4, 4);
        assert!(
            latin.iter().any(|candidate| candidate.text == "world"),
            "got {latin:?}"
        );
        assert!(latin
            .iter()
            .all(|candidate| tokenizer::script_of(&candidate.text) == Script::Latin));

        let both = predictor.next_bilingual(&words("hello"), 4, 4);
        assert!(
            both.iter().any(|candidate| candidate.text == "world"),
            "got {both:?}"
        );
        assert!(
            both.iter().any(|candidate| candidate.text == "আমি"),
            "got {both:?}"
        );
        assert_eq!(
            tokenizer::script_of(&both[0].text),
            Script::Latin,
            "the caret script should stay first: {both:?}"
        );
    }

    #[test]
    fn mixed_context_raises_the_secondary_script_weight() {
        let english = words("hello there friend");
        assert!(
            Predictor::secondary_script_scale(&english, Script::Bengali) < 0.6,
            "a pure English line must not promote Bengali"
        );
        let mixed = vec!["hello".to_string(), "আমি".to_string(), "ভালো".to_string()];
        assert!(
            Predictor::secondary_script_scale(&mixed, Script::Bengali) > 0.7,
            "a line already using Bengali should let it compete"
        );
    }

    #[test]
    fn correction_memory_precedes_table_and_strongly_learned_words_win() {
        let mut predictor = Predictor::new();
        predictor.record_correction("teh", "tea");
        let fix = predictor.spellfix_high_confidence("Teh").unwrap();
        assert_eq!(fix.text, "Tea");
        predictor.record_correction("helo", "hello");
        assert_eq!(
            predictor.spellfix_high_confidence("helo").map(|c| c.text),
            Some("hello".to_string())
        );

        let mut learned = Predictor::new();
        learned.observe("teh teh teh", &HashSet::new());
        assert!(learned.spellfix_high_confidence("teh").is_none());
    }

    #[test]
    fn recency_breaks_equal_frequency_ties_and_corrections_are_bounded() {
        let mut predictor = Predictor::new();
        predictor.observe("amble", &HashSet::new());
        predictor.observe("amber", &HashSet::new());
        let out = predictor.complete("am", &[], 4);
        assert_eq!(out.first().map(|c| c.text.as_str()), Some("amber"));

        for index in 0..650 {
            let from = format!("typo{index}");
            let to = format!("fixed{index}");
            predictor.record_correction(&from, &to);
        }
        assert!(predictor.corrections().len() <= MAX_CORRECTIONS);
    }

    #[test]
    fn learned_data_edits_update_buckets_corrections_and_categories() {
        let mut predictor = Predictor::new();
        predictor.observe("alpha beta gamma", &HashSet::new());
        let phrase = predictor
            .counts()
            .phrases
            .keys()
            .next()
            .cloned()
            .expect("observed phrase");
        assert!(predictor.update_phrase(&phrase, "one two three", 5).is_ok());
        assert_eq!(predictor.counts().phrases.get("one two three"), Some(&5));
        assert!(!predictor.counts().phrases.contains_key(&phrase));
        assert!(predictor
            .update_phrase("one two three", "single", 2)
            .is_err());
        assert!(predictor
            .update_phrase("one two three", "one two three", 0)
            .is_err());

        predictor.record_correction("beta", "better");
        assert!(predictor.update_word("beta", "delta", 8).is_ok());
        assert!(predictor.counts().words.contains_key("delta"));
        assert!(!predictor.counts().words.contains_key("beta"));
        assert!(predictor
            .complete("de", &[], 4)
            .iter()
            .any(|c| c.text == "delta"));
        assert!(!predictor.corrections().contains_key("beta"));
        assert!(predictor.update_word("delta", "alpha", 2).is_err());
        assert!(predictor.update_word("delta", "", 2).is_err());
        assert!(predictor.update_word("delta", "bad word", 2).is_err());
        assert!(predictor.remove_word("missing").is_err());

        predictor.observe("gamma helper", &HashSet::new());
        assert!(predictor.counts().phrases.contains_key("gamma helper"));
        assert!(predictor.remove_word("gamma").is_ok());
        assert!(!predictor.counts().words.contains_key("gamma"));
        assert!(!predictor.counts().phrases.contains_key("gamma helper"));
        assert!(predictor.counts().phrases.contains_key("one two three"));
        assert!(predictor.remove_phrase("gamma helper").is_err());

        predictor.record_correction("teh", "the");
        assert!(predictor
            .update_correction("teh", "recieve", "receive")
            .is_ok());
        assert_eq!(
            predictor.corrections().get("recieve").map(String::as_str),
            Some("receive")
        );
        assert!(predictor
            .update_correction("recieve", "same", "same")
            .is_err());
        assert!(predictor.remove_correction("teh").is_err());
        assert!(predictor.remove_correction("recieve").is_ok());

        predictor.observe("hello world", &HashSet::new());
        predictor.clear_learned("phrases").unwrap();
        assert!(predictor.counts().phrases.is_empty());
        assert!(!predictor.counts().words.is_empty());
        predictor.clear_learned("words").unwrap();
        assert!(predictor.counts().words.is_empty());
        assert!(predictor.counts().bigrams.is_empty());
        predictor.clear_learned("corrections").unwrap();
        assert!(predictor.corrections().is_empty());
        assert!(predictor.clear_learned("unknown").is_err());
    }

    #[test]
    fn completions_stay_in_the_typed_script() {
        let mut predictor = Predictor::new();
        predictor.observe("আমি আজ অফিসে", &HashSet::new());
        let bengali = predictor.complete("আম", &[], 8);
        assert!(!bengali.is_empty(), "expected Bengali completions");
        for candidate in &bengali {
            assert_eq!(tokenizer::script_of(&candidate.text), Script::Bengali);
        }

        predictor.observe("back", &HashSet::new());
        let latin = predictor.complete("ba", &words("i will get"), 8);
        assert!(!latin.is_empty(), "expected Latin completions");
        for candidate in &latin {
            assert_eq!(tokenizer::script_of(&candidate.text), Script::Latin);
        }
    }
}
