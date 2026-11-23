//! Phase 4 style profiles, snippets, and undo grouping.
//!
//! The rule layer here is intentionally conservative: it never changes meaning,
//! never rewrites outside the selected span, and refuses to expand a snippet
//! when the result would exceed the configured budget. A shell must still run
//! the privacy gate before applying any of it.

use serde::{Deserialize, Serialize};

/// A writing style the writer can choose per app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    #[default]
    Neutral,
    Formal,
    Concise,
    Friendly,
}

impl Style {
    pub fn name(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Formal => "formal",
            Self::Concise => "concise",
            Self::Friendly => "friendly",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "neutral" => Some(Self::Neutral),
            "formal" => Some(Self::Formal),
            "concise" => Some(Self::Concise),
            "friendly" => Some(Self::Friendly),
            _ => None,
        }
    }
}

/// Per-app style settings. The defaults are no-ops, so enabling this module
/// cannot silently rewrite text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleProfile {
    pub style: Style,
    /// Expand contractions for a formal surface (`don't` -> `do not`).
    pub expand_contractions: bool,
    /// Remove filler words at the start of a clause (`just`, `really`).
    pub remove_fillers: bool,
    /// Maximum characters this profile may rewrite in one edit.
    pub max_edit_chars: usize,
}

impl Default for StyleProfile {
    fn default() -> Self {
        Self {
            style: Style::Neutral,
            expand_contractions: false,
            remove_fillers: false,
            max_edit_chars: 240,
        }
    }
}

impl StyleProfile {
    pub fn formal() -> Self {
        Self {
            style: Style::Formal,
            expand_contractions: true,
            remove_fillers: true,
            ..Self::default()
        }
    }

    pub fn is_noop(&self) -> bool {
        !self.expand_contractions && !self.remove_fillers
    }

    /// Apply the profile to one line. Returns `None` when the line is longer
    /// than the edit budget or no rule changes it, so the caller can avoid an
    /// unnecessary offer.
    pub fn apply(&self, text: &str) -> Option<String> {
        if self.is_noop() || text.chars().count() > self.max_edit_chars {
            return None;
        }
        let mut out = text.to_string();
        if self.expand_contractions {
            out = expand_contractions(&out);
        }
        if self.remove_fillers {
            out = remove_leading_fillers(&out);
        }
        (out != text).then_some(out)
    }
}

const CONTRACTIONS: &[(&str, &str)] = &[
    ("don't", "do not"),
    ("doesn't", "does not"),
    ("didn't", "did not"),
    ("can't", "cannot"),
    ("won't", "will not"),
    ("wouldn't", "would not"),
    ("shouldn't", "should not"),
    ("couldn't", "could not"),
    ("isn't", "is not"),
    ("aren't", "are not"),
    ("wasn't", "was not"),
    ("weren't", "were not"),
    ("haven't", "have not"),
    ("hasn't", "has not"),
    ("hadn't", "had not"),
    ("I'm", "I am"),
    ("I've", "I have"),
    ("I'll", "I will"),
    ("I'd", "I would"),
    ("you're", "you are"),
    ("you've", "you have"),
    ("you'll", "you will"),
    ("we're", "we are"),
    ("we've", "we have"),
    ("they're", "they are"),
    ("they've", "they have"),
    ("it's", "it is"),
    ("that's", "that is"),
    ("there's", "there is"),
];

/// Expand whole-word contractions. Case is preserved for the first letter.
pub fn expand_contractions(text: &str) -> String {
    let mut out = text.to_string();
    for (short, long) in CONTRACTIONS {
        out = replace_whole_word(&out, short, long);
    }
    out
}

fn replace_whole_word(text: &str, needle: &str, replacement: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(index) = find_ascii_case_insensitive(rest, needle) {
        let before = &rest[..index];
        let after = &rest[index + needle.len()..];
        let left_ok = before
            .chars()
            .last()
            .map(|ch| !ch.is_alphabetic())
            .unwrap_or(true);
        let right_ok = after
            .chars()
            .next()
            .map(|ch| !ch.is_alphabetic())
            .unwrap_or(true);
        if !left_ok || !right_ok {
            out.push_str(&rest[..index + needle.len()]);
            rest = after;
            continue;
        }
        out.push_str(before);
        let first_upper = rest[index..]
            .chars()
            .next()
            .map(|ch| ch.is_uppercase())
            .unwrap_or(false);
        if first_upper {
            let mut chars = replacement.chars();
            if let Some(first) = chars.next() {
                out.extend(first.to_uppercase());
                out.extend(chars);
            }
        } else {
            out.push_str(replacement);
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    haystack
        .to_ascii_lowercase()
        .find(&needle.to_ascii_lowercase())
}

const FILLERS: &[&str] = &["just ", "really ", "actually ", "basically ", "very "];

fn remove_leading_fillers(text: &str) -> String {
    let mut out = text.to_string();
    for filler in FILLERS {
        let lower = out.to_ascii_lowercase();
        if lower.starts_with(filler) {
            out.replace_range(..filler.len(), "");
            break;
        }
    }
    out
}

/// One reusable snippet. Triggers are short ASCII tokens with a leading `;`
/// so ordinary prose does not expand by accident.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snippet {
    pub trigger: String,
    pub expansion: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnippetError {
    InvalidTrigger,
    DuplicateTrigger,
    EmptyExpansion,
    TooLong,
}

impl std::fmt::Display for SnippetError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTrigger => write!(
                formatter,
                "trigger must start with ';' and contain no spaces"
            ),
            Self::DuplicateTrigger => write!(formatter, "trigger already exists"),
            Self::EmptyExpansion => write!(formatter, "expansion is empty"),
            Self::TooLong => write!(formatter, "expansion exceeds the snippet budget"),
        }
    }
}

impl std::error::Error for SnippetError {}

/// Snippet table with a hard expansion budget. It never runs on its own; the
/// shell calls `expand` only after the privacy gate says the field is eligible.
#[derive(Debug, Clone)]
pub struct SnippetBook {
    snippets: Vec<Snippet>,
    max_expansion_chars: usize,
}

impl Default for SnippetBook {
    fn default() -> Self {
        Self {
            snippets: Vec::new(),
            max_expansion_chars: 2_000,
        }
    }
}

impl SnippetBook {
    pub fn with_budget(max_expansion_chars: usize) -> Self {
        Self {
            snippets: Vec::new(),
            max_expansion_chars,
        }
    }

    pub fn snippets(&self) -> &[Snippet] {
        &self.snippets
    }

    pub fn insert(&mut self, snippet: Snippet) -> Result<(), SnippetError> {
        let trigger = snippet.trigger.trim().to_string();
        if !trigger.starts_with(';')
            || trigger.len() < 2
            || trigger.chars().any(char::is_whitespace)
        {
            return Err(SnippetError::InvalidTrigger);
        }
        if snippet.expansion.trim().is_empty() {
            return Err(SnippetError::EmptyExpansion);
        }
        if snippet.expansion.chars().count() > self.max_expansion_chars {
            return Err(SnippetError::TooLong);
        }
        if self
            .snippets
            .iter()
            .any(|existing| existing.trigger.eq_ignore_ascii_case(&trigger))
        {
            return Err(SnippetError::DuplicateTrigger);
        }
        let mut snippet = snippet;
        snippet.trigger = trigger;
        self.snippets.push(snippet);
        Ok(())
    }

    pub fn remove(&mut self, trigger: &str) -> bool {
        let before = self.snippets.len();
        self.snippets
            .retain(|snippet| !snippet.trigger.eq_ignore_ascii_case(trigger.trim()));
        self.snippets.len() != before
    }

    /// Exact trigger lookup. No fuzzy matching: an unexpected expansion is a
    /// wrong correction, which is a P0 bug.
    pub fn expand(&self, trigger: &str) -> Option<&str> {
        self.snippets
            .iter()
            .find(|snippet| snippet.trigger.eq_ignore_ascii_case(trigger.trim()))
            .map(|snippet| snippet.expansion.as_str())
    }
}

/// One undoable edit group. A shell uses the id to coalesce a preview and its
/// acceptance so a single `Ctrl+Z` removes the whole change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditGroup {
    pub id: u64,
    pub start: usize,
    pub end: usize,
    pub replacement: String,
    /// Consecutive edits with the same group id share one undo step.
    pub coalesce: bool,
}

impl EditGroup {
    pub fn new(id: u64, start: usize, end: usize, replacement: String) -> Self {
        Self {
            id,
            start,
            end,
            replacement,
            coalesce: true,
        }
    }

    pub fn apply(&self, text: &str) -> Option<String> {
        if self.start > self.end
            || self.end > text.len()
            || !text.is_char_boundary(self.start)
            || !text.is_char_boundary(self.end)
        {
            return None;
        }
        let mut out = text.to_string();
        out.replace_range(self.start..self.end, &self.replacement);
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formal_profile_expands_contractions_and_removes_one_filler() {
        let profile = StyleProfile::formal();
        assert_eq!(
            profile.apply("I don't really want to go.").as_deref(),
            Some("I do not really want to go.")
        );
        assert_eq!(profile.apply("just send it").as_deref(), Some("send it"));
    }

    #[test]
    fn neutral_profile_never_rewrites() {
        assert!(StyleProfile::default().apply("I don't care").is_none());
    }

    #[test]
    fn long_lines_are_refused() {
        let profile = StyleProfile {
            expand_contractions: true,
            max_edit_chars: 8,
            ..StyleProfile::default()
        };
        assert!(profile.apply("I don't want to go").is_none());
    }

    #[test]
    fn whole_word_contractions_keep_case() {
        assert_eq!(expand_contractions("Don't stop"), "Do not stop");
        assert_eq!(expand_contractions("a cantaloupe"), "a cantaloupe");
    }

    #[test]
    fn snippets_require_a_safe_trigger_and_expand_exactly() {
        let mut book = SnippetBook::default();
        assert_eq!(
            book.insert(Snippet {
                trigger: "addr".into(),
                expansion: "Address".into(),
                description: String::new(),
            }),
            Err(SnippetError::InvalidTrigger)
        );
        book.insert(Snippet {
            trigger: ";addr".into(),
            expansion: "12 Example Road".into(),
            description: "office address".into(),
        })
        .unwrap();
        assert_eq!(book.expand(";ADDR"), Some("12 Example Road"));
        assert_eq!(book.expand(";ad"), None);
        assert!(book.remove(";addr"));
    }

    #[test]
    fn snippet_budget_and_duplicates_are_enforced() {
        let mut book = SnippetBook::with_budget(4);
        let long = Snippet {
            trigger: ";long".into(),
            expansion: "too long".into(),
            description: String::new(),
        };
        assert_eq!(book.insert(long), Err(SnippetError::TooLong));
        book.insert(Snippet {
            trigger: ";ok".into(),
            expansion: "fine".into(),
            description: String::new(),
        })
        .unwrap();
        assert_eq!(
            book.insert(Snippet {
                trigger: ";OK".into(),
                expansion: "okay".into(),
                description: String::new(),
            }),
            Err(SnippetError::DuplicateTrigger)
        );
    }

    #[test]
    fn edit_group_respects_char_boundaries() {
        let group = EditGroup::new(1, 0, 4, "good".into());
        assert_eq!(group.apply("well done").as_deref(), Some("good done"));
        let bad = EditGroup::new(2, 1, 2, "x".into());
        assert!(bad.apply("আমি").is_none());
    }
}
