use unicode_segmentation::UnicodeSegmentation;

/// Split text into sentences on common end punctuation, including the
/// Bengali danda, and on line breaks.
pub fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if matches!(ch, '.' | '!' | '?' | '।' | '\n' | ';') {
            let trimmed = current.trim();
            if !trimmed.is_empty() {
                out.push(trimmed.to_string());
            }
            current.clear();
        } else {
            current.push(ch);
        }
    }
    let trimmed = current.trim();
    if !trimmed.is_empty() {
        out.push(trimmed.to_string());
    }
    out
}

/// Lowercased, Unicode-aware words. Handles Bengali and Latin scripts.
pub fn words(text: &str) -> Vec<String> {
    text.unicode_words().map(|w| w.to_lowercase()).collect()
}

/// Byte spans of the same Unicode word units returned by [`words`]. Shells use
/// these spans to apply spelling fixes while preserving punctuation and casing.
pub fn word_spans(text: &str) -> Vec<(usize, usize)> {
    text.unicode_word_indices()
        .map(|(start, word)| (start, start + word.len()))
        .collect()
}

pub fn last_words(text: &str, n: usize) -> Vec<String> {
    let mut words = words(text);
    let start = words.len().saturating_sub(n);
    words.drain(..start);
    words
}

/// The word currently being typed, if the caret sits inside one.
/// Returns `None` when the caret follows whitespace or punctuation.
pub fn current_prefix(text: &str) -> Option<String> {
    let mut start = text.len();
    let mut found = false;
    for (i, ch) in text.char_indices().rev() {
        if is_word_char(ch) {
            start = i;
            found = true;
        } else {
            break;
        }
    }
    if !found || start == text.len() {
        None
    } else {
        Some(text[start..].to_string())
    }
}

pub fn is_word_char(ch: char) -> bool {
    // Bengali vowel signs and the hasant are combining marks, which
    // `is_alphanumeric` rejects; without them a word like ধন্যবাদ would be
    // read from the first conjunct on and never reach the spelling checker.
    ch.is_alphanumeric()
        || ch == '\''
        || ch == '\u{2019}'
        || ch == '-'
        || ch == '_'
        || ('\u{0980}'..='\u{09FF}').contains(&ch)
}

pub fn starts_new_sentence(text: &str) -> bool {
    let trimmed = text.trim_end();
    trimmed.is_empty()
        || trimmed.ends_with('.')
        || trimmed.ends_with('!')
        || trimmed.ends_with('?')
        || trimmed.ends_with('।')
        || trimmed.ends_with('\n')
}

pub fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Script of a word, used to keep Bengali and English suggestions apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script {
    Bengali,
    Latin,
    Other,
}

pub fn is_bengali_char(ch: char) -> bool {
    ('\u{0980}'..='\u{09FF}').contains(&ch)
}

pub fn script_of(text: &str) -> Script {
    for ch in text.chars() {
        if is_bengali_char(ch) {
            return Script::Bengali;
        }
        if ch.is_ascii_alphabetic() {
            return Script::Latin;
        }
    }
    Script::Other
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_after_space_is_none() {
        assert_eq!(current_prefix("hello "), None);
        assert_eq!(current_prefix("hello"), Some("hello".into()));
        assert_eq!(current_prefix("hello wor"), Some("wor".into()));
    }

    #[test]
    fn prefix_handles_bengali() {
        assert_eq!(current_prefix("আমি ভালো আছ"), Some("আছ".into()));
        assert_eq!(current_prefix("আমি "), None);
    }

    #[test]
    fn prefix_keeps_bengali_conjuncts_together() {
        assert_eq!(current_prefix("আমি ধন্যবাদ"), Some("ধন্যবাদ".into()));
        assert_eq!(current_prefix("আমি ধন্নবাদ"), Some("ধন্নবাদ".into()));
    }

    #[test]
    fn prefix_ignores_trailing_punctuation() {
        assert_eq!(current_prefix("hello."), None);
        assert_eq!(current_prefix("(wor"), Some("wor".into()));
    }

    #[test]
    fn sentences_split_on_danda() {
        let s = sentences("আমি ভালো আছি। আপনি কেমন আছেন?");
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn words_are_lowercased() {
        assert_eq!(words("Hello World"), vec!["hello", "world"]);
    }

    #[test]
    fn detects_scripts() {
        assert_eq!(script_of("ভালো"), Script::Bengali);
        assert_eq!(script_of("hello"), Script::Latin);
        assert_eq!(script_of("123"), Script::Other);
    }
}
