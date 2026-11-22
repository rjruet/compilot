//! Token-level language identification for English, Bengali script, and
//! romanized Bengali.
//!
//! This is deliberately small and explainable: script + a curated lexicon +
//! a few romanization-only sequences. It is the Phase 0/3 measurement floor,
//! not a trained LID model. Unknown Latin tokens default to English.

use crate::tokenizer;

/// Language of one token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectedLanguage {
    English,
    Bengali,
    RomanizedBengali,
    Other,
}

impl DetectedLanguage {
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "english",
            Self::Bengali => "bengali",
            Self::RomanizedBengali => "romanized_bengali",
            Self::Other => "other",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "english" | "en" => Some(Self::English),
            "bengali" | "bn" => Some(Self::Bengali),
            "romanized_bengali" | "romanized-bengali" | "banglish" => Some(Self::RomanizedBengali),
            "other" => Some(Self::Other),
            _ => None,
        }
    }
}

/// Counts for a line or field.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LanguageSummary {
    pub english: usize,
    pub bengali: usize,
    pub romanized_bengali: usize,
    pub other: usize,
}

impl LanguageSummary {
    pub fn total(self) -> usize {
        self.english + self.bengali + self.romanized_bengali + self.other
    }

    /// True when the line mixes English with Bengali script or romanized input.
    pub fn mixed(self) -> bool {
        (self.english > 0 && (self.bengali > 0 || self.romanized_bengali > 0))
            || (self.bengali > 0 && self.romanized_bengali > 0)
    }
}

/// Common romanized Bengali words. Keep this product-facing and explainable;
/// add a word only when the spelling is stable in Lekhok's Bengali input path.
const ROMANIZED_BENGALI: &[&str] = &[
    "ami",
    "tumi",
    "apni",
    "amra",
    "tomra",
    "apnara",
    "amar",
    "tomar",
    "apnar",
    "amader",
    "tomader",
    "apnader",
    "bhalo",
    "bhal",
    "kharap",
    "kemon",
    "keno",
    "onek",
    "ekhon",
    "takhon",
    "jokhon",
    "kokhon",
    "kothay",
    "kivabe",
    "hoy",
    "dhonnobad",
    "sundor",
    "shundor",
    "dhaka",
    "bangla",
    "bangali",
    "desh",
    "mach",
    "dal",
    "bhat",
    "pani",
    "cha",
    "dim",
    "doodh",
    "mangsho",
    "sabji",
    "torkari",
    "bhai",
    "bon",
    "didi",
    "dada",
    "ma",
    "baba",
    "khub",
    "valo",
    "kotha",
    "golpo",
    "gaan",
    "ghum",
    "bari",
    "ghore",
    "jai",
    "jao",
    "ashi",
    "asho",
    "gelam",
    "giye",
    "elam",
    "ese",
    "korbo",
    "korchi",
    "korchen",
    "kore",
    "koro",
    "ki",
    "kichu",
    "kichhu",
    "sob",
    "shob",
    "sab",
    "hobe",
    "hoyechhe",
    "hoyechhe",
    "achhe",
    "achho",
    "acho",
    "chhilo",
    "chilo",
    "biryani",
    "shokal",
    "bikal",
    "raat",
    "din",
    "bochor",
    "mas",
    "saptaho",
];

/// Common English function words and high-frequency words. The default for an
/// unknown Latin token is English, so this table mainly protects English words
/// whose spelling also looks like a romanized Bengali pattern.
const ENGLISH: &[&str] = &[
    "the",
    "and",
    "is",
    "are",
    "was",
    "were",
    "be",
    "been",
    "being",
    "have",
    "has",
    "had",
    "do",
    "does",
    "did",
    "will",
    "would",
    "can",
    "could",
    "should",
    "may",
    "might",
    "must",
    "i",
    "you",
    "he",
    "she",
    "it",
    "we",
    "they",
    "me",
    "him",
    "her",
    "us",
    "them",
    "my",
    "your",
    "his",
    "its",
    "our",
    "their",
    "this",
    "that",
    "these",
    "those",
    "a",
    "an",
    "to",
    "of",
    "in",
    "on",
    "at",
    "for",
    "with",
    "from",
    "by",
    "about",
    "as",
    "into",
    "over",
    "after",
    "before",
    "between",
    "under",
    "above",
    "not",
    "no",
    "yes",
    "please",
    "thank",
    "thanks",
    "hello",
    "world",
    "work",
    "time",
    "day",
    "good",
    "bad",
    "new",
    "old",
    "first",
    "last",
    "make",
    "get",
    "go",
    "come",
    "see",
    "know",
    "think",
    "want",
    "need",
    "use",
    "find",
    "give",
    "tell",
    "ask",
    "feel",
    "try",
    "leave",
    "call",
    "keep",
    "let",
    "begin",
    "seem",
    "help",
    "show",
    "hear",
    "play",
    "run",
    "move",
    "live",
    "believe",
    "hold",
    "bring",
    "happen",
    "write",
    "provide",
    "sit",
    "stand",
    "lose",
    "pay",
    "meet",
    "include",
    "continue",
    "set",
    "learn",
    "change",
    "lead",
    "understand",
    "watch",
    "follow",
    "stop",
    "create",
    "speak",
    "read",
    "allow",
    "add",
    "spend",
    "grow",
    "open",
    "walk",
    "win",
    "offer",
    "remember",
    "love",
    "consider",
    "appear",
    "buy",
    "wait",
    "serve",
    "die",
    "send",
    "expect",
    "build",
    "stay",
    "fall",
    "cut",
    "reach",
    "kill",
    "remain",
    "book",
    "look",
    "food",
    "room",
    "soon",
    "too",
    "school",
    "cool",
    "tool",
    "moon",
    "door",
    "floor",
    "poor",
    "wood",
    "foot",
    "stood",
    "took",
    "cook",
    "hook",
    "shook",
    "wool",
    "she",
    "ship",
    "shop",
    "shut",
    "share",
    "sharp",
    "short",
    "shout",
    "shock",
    "shoot",
    "fish",
    "wish",
    "dish",
    "push",
    "wash",
    "fresh",
    "finish",
    "khaki",
    "bhakti",
];

fn normalise(token: &str) -> String {
    token
        .trim_matches(|ch: char| {
            !ch.is_alphanumeric() && !(('\u{0980}'..='\u{09FF}').contains(&ch))
        })
        .to_lowercase()
}

fn looks_romanized(token: &str) -> bool {
    ["aa", "rri", "chh", "bh", "dh", "jh"]
        .iter()
        .any(|marker| token.contains(marker))
}

/// Classify one token. Bengali script wins; otherwise use the romanized
/// lexicon, then a small set of sequences that are rare in English, then the
/// English default.
pub fn classify_token(token: &str) -> DetectedLanguage {
    let token = normalise(token);
    if token.is_empty() {
        return DetectedLanguage::Other;
    }
    if token.chars().any(tokenizer::is_bengali_char) {
        return DetectedLanguage::Bengali;
    }
    if !token.chars().any(|ch| ch.is_ascii_alphabetic()) {
        return DetectedLanguage::Other;
    }
    if ROMANIZED_BENGALI.contains(&token.as_str()) {
        return DetectedLanguage::RomanizedBengali;
    }
    if ENGLISH.contains(&token.as_str()) {
        return DetectedLanguage::English;
    }
    if looks_romanized(&token) {
        return DetectedLanguage::RomanizedBengali;
    }
    DetectedLanguage::English
}

/// Classify every Unicode word in `text`, in order.
pub fn classify_text(text: &str) -> Vec<(String, DetectedLanguage)> {
    tokenizer::words(text)
        .into_iter()
        .map(|word| {
            let language = classify_token(&word);
            (word, language)
        })
        .collect()
}

/// Aggregate token counts for a line.
pub fn summarise(text: &str) -> LanguageSummary {
    let mut summary = LanguageSummary::default();
    for (_, language) in classify_text(text) {
        match language {
            DetectedLanguage::English => summary.english += 1,
            DetectedLanguage::Bengali => summary.bengali += 1,
            DetectedLanguage::RomanizedBengali => summary.romanized_bengali += 1,
            DetectedLanguage::Other => summary.other += 1,
        }
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_wins_over_romanization() {
        assert_eq!(classify_token("আমি"), DetectedLanguage::Bengali);
        assert_eq!(classify_token("বাংলা।"), DetectedLanguage::Bengali);
        assert_eq!(classify_token("hello"), DetectedLanguage::English);
        assert_eq!(classify_token("123"), DetectedLanguage::Other);
        assert_eq!(classify_token(""), DetectedLanguage::Other);
    }

    #[test]
    fn romanized_lexicon_and_patterns() {
        for token in ["ami", "tumi", "bhalo", "kemon", "dhonnobad", "bangla"] {
            assert_eq!(
                classify_token(token),
                DetectedLanguage::RomanizedBengali,
                "{token}"
            );
        }
        assert_eq!(classify_token("kotha"), DetectedLanguage::RomanizedBengali);
        assert_eq!(classify_token("bhai"), DetectedLanguage::RomanizedBengali);
        assert_eq!(classify_token("school"), DetectedLanguage::English);
        assert_eq!(classify_token("book"), DetectedLanguage::English);
    }

    #[test]
    fn mixed_lines_are_detected() {
        let summary = summarise("I am bhalo");
        assert_eq!(summary.english, 2);
        assert_eq!(summary.romanized_bengali, 1);
        assert!(summary.mixed());
        assert_eq!(summary.total(), 3);

        let bengali = summarise("আমি ভালো আছি");
        assert_eq!(bengali.bengali, 3);
        assert!(!bengali.mixed());

        let code_switch = summarise("I will call you পরে");
        assert_eq!(code_switch.english, 4);
        assert_eq!(code_switch.bengali, 1);
        assert!(code_switch.mixed());
    }
}
