//! Layer A grammar correction: deterministic, offline rules for the two
//! writing languages Lekhok supports.
//!
//! Only high-confidence mistakes are rewritten. A rule that guesses at style
//! would replace a writer's own words, so the bar is "no fluent writer would
//! type this by choice": a doubled word, `a` before a vowel, `he don't`,
//! `should of`, `your welcome`, `আমারকে`. Anything subtler is left for the
//! optional AI layer, which the writer explicitly opts into.
//!
//! `check` carries the whole corrected line, because Lekhok's suggestion
//! contract replaces text backwards from the caret. `local_edits` exposes the
//! same hard rules as byte ranges so a caller can rewrite only the tail from
//! the edit to the caret, keeping the words before it untouched.

use crate::tokenizer;

/// One corrected version of the line.
#[derive(Debug, Clone, PartialEq)]
pub struct GrammarFix {
    /// The corrected line, with the original leading and trailing whitespace.
    pub text: String,
    /// True for mistakes that should outrank a prediction, false for
    /// politeness fixes (capitalising the first letter) that should not.
    pub hard: bool,
    /// Short description, used in trace logs while testing.
    pub note: &'static str,
}

/// One hard rule scoped to the exact bytes it rewrites.
#[derive(Debug, Clone, PartialEq)]
pub struct LocalEdit {
    /// Byte offset in the input.
    pub start: usize,
    /// Byte offset, exclusive.
    pub end: usize,
    pub replacement: String,
    pub note: &'static str,
}

/// The hard edits `check` would apply, sorted by `start`, as byte ranges the
/// caller can apply locally instead of retyping the whole line.
pub fn local_edits(text: &str) -> Vec<LocalEdit> {
    hard_edits(text)
        .into_iter()
        .map(|edit| LocalEdit {
            start: edit.start,
            end: edit.end,
            replacement: edit.replacement,
            note: edit.note,
        })
        .collect()
}

#[derive(Debug, Clone)]
struct Token {
    /// Byte range in the original text.
    start: usize,
    end: usize,
    /// Lowercase form, for comparisons.
    lower: String,
}

impl Token {
    fn original<'a>(&self, text: &'a str) -> &'a str {
        &text[self.start..self.end]
    }
}

#[derive(Debug, Clone)]
struct Edit {
    start: usize,
    end: usize,
    replacement: String,
    note: &'static str,
}

/// Check a finished line (the caret follows a space, punctuation, or the end
/// of the text). Returns at most two fixes: the strongest hard rule plus the
/// soft capitalisation rule, so the UI never fills with near-duplicates.
pub fn check(text_before: &str) -> Vec<GrammarFix> {
    let mut out = Vec::new();
    let edits = hard_edits(text_before);
    if !edits.is_empty() {
        out.push(GrammarFix {
            text: apply(text_before, &edits),
            hard: true,
            note: edits[0].note,
        });
    }
    if let Some(edit) = capitalisation_edit(text_before) {
        out.push(GrammarFix {
            text: apply(text_before, &[edit.clone()]),
            hard: false,
            note: edit.note,
        });
    }
    out
}

fn hard_edits(text: &str) -> Vec<Edit> {
    let tokens = scan_tokens(text);
    let mut edits = Vec::new();
    if tokens.is_empty() {
        return edits;
    }

    for (index, token) in tokens.iter().enumerate() {
        let word = token.lower.as_str();
        let previous = index
            .checked_sub(1)
            .and_then(|i| tokens.get(i))
            .map(|t| t.original(text));
        let next = tokens
            .get(index + 1)
            .map(|t| t.original(text))
            .unwrap_or("");

        // A word repeated immediately is almost always a slip, except for the
        // handful of English phrases where the repetition is grammatical.
        if index > 0 {
            let before = &tokens[index - 1];
            if before.lower == token.lower && !matches!(token.lower.as_str(), "had" | "that" | "is")
            {
                // Remove the space before the duplicate and the duplicate.
                let start = before.end;
                let end = token.end;
                edits.push(Edit {
                    start,
                    end,
                    replacement: String::new(),
                    note: "repeated word",
                });
            }
        }

        // Contractions without the apostrophe.
        if let Some(fixed) = contraction(word) {
            if token.original(text) != fixed {
                edits.push(Edit {
                    start: token.start,
                    end: token.end,
                    replacement: fixed.to_string(),
                    note: "missing apostrophe",
                });
            }
        }

        // "should of" and friends want "should have".
        if word == "of" {
            if let Some(previous) = previous.map(str::to_lowercase) {
                if matches!(
                    previous.as_str(),
                    "should" | "could" | "would" | "must" | "might"
                ) {
                    edits.push(Edit {
                        start: token.start,
                        end: token.end,
                        replacement: "have".to_string(),
                        note: "should of",
                    });
                }
            }
        }

        // "your welcome" is "you're welcome".
        if word == "your" {
            let next_lower = next.to_lowercase();
            if matches!(
                next_lower.as_str(),
                "welcome" | "right" | "wrong" | "amazing"
            ) {
                edits.push(Edit {
                    start: token.start,
                    end: token.end,
                    replacement: with_case(token.original(text), "you're"),
                    note: "your / you're",
                });
            }
        }

        // "their is" is "there is".
        if word == "their" {
            let next_lower = next.to_lowercase();
            if matches!(next_lower.as_str(), "is" | "are" | "was" | "were") {
                edits.push(Edit {
                    start: token.start,
                    end: token.end,
                    replacement: with_case(token.original(text), "there"),
                    note: "their / there",
                });
            }
        }

        // "alot" is two words.
        if word == "alot" {
            edits.push(Edit {
                start: token.start,
                end: token.end,
                replacement: with_case(token.original(text), "a lot"),
                note: "alot",
            });
        }

        // Subject-verb agreement, restricted to forms with no other reading.
        let previous_lower = previous.map(str::to_lowercase);
        // The English pronoun "I" is always capitalised. This is stricter than
        // the soft sentence-start rule and is safe in every context.
        if word == "i" && token.original(text) != "I" {
            edits.push(Edit {
                start: token.start,
                end: token.end,
                replacement: "I".to_string(),
                note: "capitalise pronoun I",
            });
        }
        let question_form = previous_lower.as_deref().map_or(false, |p| {
            matches!(
                p,
                "do" | "does"
                    | "did"
                    | "can"
                    | "will"
                    | "would"
                    | "should"
                    | "could"
                    | "must"
                    | "may"
                    | "might"
            )
        });
        if word == "don't" || word == "dont" || word == "doesnt" {
            let replacement = if matches!(
                previous_lower.as_deref(),
                Some("he") | Some("she") | Some("it")
            ) {
                "doesn't"
            } else if word == "doesnt" {
                "doesn't"
            } else {
                "don't"
            };
            if token.original(text) != replacement {
                edits.push(Edit {
                    start: token.start,
                    end: token.end,
                    replacement: with_case(token.original(text), replacement),
                    note: "he don't",
                });
            }
        }
        if word == "have" && !question_form {
            if let Some(previous) = previous_lower.as_deref() {
                if matches!(previous, "he" | "she" | "it") {
                    edits.push(Edit {
                        start: token.start,
                        end: token.end,
                        replacement: "has".to_string(),
                        note: "he have",
                    });
                }
            }
        }
        if word == "has" {
            if let Some(previous) = previous_lower.as_deref() {
                if matches!(previous, "i" | "they" | "we" | "you") {
                    edits.push(Edit {
                        start: token.start,
                        end: token.end,
                        replacement: "have".to_string(),
                        note: "I has",
                    });
                }
            }
        }
        if word == "is" {
            let replacement = match previous_lower.as_deref() {
                Some("i") => Some("am"),
                Some("they" | "we" | "you") => Some("are"),
                _ => None,
            };
            if let Some(replacement) = replacement {
                edits.push(Edit {
                    start: token.start,
                    end: token.end,
                    replacement: with_case(token.original(text), replacement),
                    note: "subject-verb agreement",
                });
            }
        }
        if word == "are" {
            if matches!(previous_lower.as_deref(), Some("he" | "she" | "it")) {
                edits.push(Edit {
                    start: token.start,
                    end: token.end,
                    replacement: with_case(token.original(text), "is"),
                    note: "subject-verb agreement",
                });
            }
        }
        if word == "was" {
            if let Some(previous) = previous_lower.as_deref() {
                if matches!(previous, "they" | "we" | "you") {
                    edits.push(Edit {
                        start: token.start,
                        end: token.end,
                        replacement: "were".to_string(),
                        note: "they was",
                    });
                }
            }
        }
        if word == "were" {
            if let Some(previous) = previous_lower.as_deref() {
                if previous == "i" {
                    let subjunctive = index >= 2
                        && matches!(
                            tokens[index - 2].lower.as_str(),
                            "if" | "as" | "though" | "wish"
                        );
                    if !subjunctive {
                        edits.push(Edit {
                            start: token.start,
                            end: token.end,
                            replacement: "was".to_string(),
                            note: "I were",
                        });
                    }
                }
            }
        }

        // "a"/"an" before the wrong sound.
        if word == "a" || word == "an" {
            if let Some(next_token) = tokens.get(index + 1) {
                let next_word = next_token.lower.as_str();
                let vowel = starts_with_vowel_sound(next_word);
                let needs_an = word == "a" && vowel;
                let needs_a = word == "an" && !vowel;
                if needs_an || needs_a {
                    edits.push(Edit {
                        start: token.start,
                        end: token.end,
                        replacement: with_case(
                            token.original(text),
                            if needs_an { "an" } else { "a" },
                        ),
                        note: "a / an",
                    });
                }
            }
        }

        // Bengali case markers that double the possessive.
        if let Some(fixed) = bengali_case_marker(word) {
            edits.push(Edit {
                start: token.start,
                end: token.end,
                replacement: fixed.to_string(),
                note: "Bengali case marker",
            });
        }
    }

    // Space before punctuation ("hello ,") and a missing space after a comma
    // ("hello,how") are both mechanical slips in either script.
    for (i, ch) in text.char_indices() {
        if matches!(ch, ',' | '.' | ';' | ':' | '!' | '?' | '।') {
            let mut before = text[..i].chars().rev();
            if let Some(' ') = before.next() {
                // Do not touch an ellipsis or an intentional spaced dash.
                let after = text[i + ch.len_utf8()..].chars().next();
                if after != Some(ch) {
                    let start = text[..i].trim_end_matches(' ').len();
                    edits.push(Edit {
                        start,
                        end: i,
                        replacement: String::new(),
                        note: "space before punctuation",
                    });
                }
            }
            if ch == ',' {
                if let Some(next) = text[i + 1..].chars().next() {
                    if next.is_alphabetic() {
                        edits.push(Edit {
                            start: i + 1,
                            end: i + 1,
                            replacement: " ".to_string(),
                            note: "missing space after comma",
                        });
                    }
                }
            }
        }
    }

    edits.sort_by_key(|edit| edit.start);
    // Drop overlapping edits, keeping the earlier (stronger) rule.
    let mut kept: Vec<Edit> = Vec::new();
    for edit in edits {
        if kept.last().map_or(true, |last| edit.start >= last.end) {
            kept.push(edit);
        }
    }
    kept
}

fn capitalisation_edit(text: &str) -> Option<Edit> {
    let first = text.chars().find(|ch| ch.is_alphabetic())?;
    if !first.is_ascii_lowercase() {
        return None;
    }
    let start = text.find(first)?;
    let upper: String = first.to_uppercase().collect();
    Some(Edit {
        start,
        end: start + first.len_utf8(),
        replacement: upper,
        note: "capitalise sentence",
    })
}

fn apply(text: &str, edits: &[Edit]) -> String {
    let mut edits: Vec<&Edit> = edits.iter().collect();
    edits.sort_by_key(|edit| edit.start);
    let mut out = String::with_capacity(text.len() + 8);
    let mut cursor = 0;
    for edit in edits {
        if edit.start < cursor || edit.end > text.len() {
            continue;
        }
        out.push_str(&text[cursor..edit.start]);
        out.push_str(&edit.replacement);
        cursor = edit.end;
    }
    out.push_str(&text[cursor..]);
    out
}

fn scan_tokens(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut start: Option<usize> = None;
    for (i, ch) in text.char_indices() {
        if tokenizer::is_word_char(ch) {
            if start.is_none() {
                start = Some(i);
            }
        } else if let Some(begin) = start.take() {
            tokens.push(Token {
                start: begin,
                end: i,
                lower: text[begin..i].to_lowercase(),
            });
        }
    }
    if let Some(begin) = start {
        tokens.push(Token {
            start: begin,
            end: text.len(),
            lower: text[begin..].to_lowercase(),
        });
    }
    tokens
}

fn with_case(original: &str, replacement: &str) -> String {
    if original.chars().next().map_or(false, char::is_uppercase) {
        tokenizer::capitalize(replacement)
    } else {
        replacement.to_string()
    }
}

fn contraction(word: &str) -> Option<&'static str> {
    Some(match word {
        "cant" => "can't",
        "wont" => "won't",
        "isnt" => "isn't",
        "arent" => "aren't",
        "wasnt" => "wasn't",
        "werent" => "weren't",
        "didnt" => "didn't",
        "doesnt" => "doesn't",
        "couldnt" => "couldn't",
        "shouldnt" => "shouldn't",
        "wouldnt" => "wouldn't",
        "hasnt" => "hasn't",
        "havent" => "haven't",
        "hadnt" => "hadn't",
        "couldve" => "could've",
        "shouldve" => "should've",
        "wouldve" => "would've",
        "mustnt" => "mustn't",
        "neednt" => "needn't",
        "mightnt" => "mightn't",
        "aint" => "ain't",
        "im" => "I'm",
        "ive" => "I've",
        "youre" => "you're",
        "youve" => "you've",
        "theyre" => "they're",
        "theyve" => "they've",
        "weve" => "we've",
        "whats" => "what's",
        "wheres" => "where's",
        "whos" => "who's",
        "thats" => "that's",
        _ => return None,
    })
}

fn bengali_case_marker(word: &str) -> Option<&'static str> {
    Some(match word {
        "আমারকে" => "আমাকে",
        "তোমারকে" => "তোমাকে",
        "আপনারকে" => "আপনাকে",
        "তারকে" => "তাকে",
        "এখানকে" => "এখানে",
        "ওখানকে" => "ওখানে",
        _ => return None,
    })
}

/// Does an English word begin with a vowel sound? The exceptions are words
/// spelled with a vowel but said with a consonant ("a university") and words
/// spelled with a consonant but said with a vowel ("an hour").
fn starts_with_vowel_sound(word: &str) -> bool {
    const CONSONANT_SOUND: &[&str] = &[
        "university",
        "unicorn",
        "uniform",
        "union",
        "unique",
        "unit",
        "united",
        "user",
        "useful",
        "usual",
        "usually",
        "european",
        "one",
        "once",
        "ewe",
        "ubiquitous",
        "utility",
        "utensil",
        "uranium",
    ];
    const VOWEL_SOUND: &[&str] = &["hour", "honest", "honour", "honor", "heir", "honestly"];
    if CONSONANT_SOUND.contains(&word) {
        return false;
    }
    if VOWEL_SOUND.contains(&word) {
        return true;
    }
    word.chars().next().map_or(false, |ch| {
        matches!(ch.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed(text: &str) -> String {
        check(text)
            .into_iter()
            .find(|fix| fix.hard)
            .map(|fix| fix.text)
            .unwrap_or_else(|| text.to_string())
    }

    #[test]
    fn fixes_doubled_word() {
        assert_eq!(fixed("I think the the meeting "), "I think the meeting ");
        assert_eq!(fixed("আমি আমি যাব "), "আমি যাব ");
    }

    #[test]
    fn keeps_grammatical_had_had() {
        assert_eq!(fixed("he had had enough "), "he had had enough ");
    }

    #[test]
    fn fixes_subject_verb_agreement() {
        assert_eq!(fixed("he don't know "), "he doesn't know ");
        assert_eq!(fixed("I has a plan "), "I have a plan ");
        assert_eq!(fixed("they was late "), "they were late ");
        assert_eq!(fixed("they is late "), "they are late ");
        assert_eq!(fixed("she are here "), "she is here ");
        assert_eq!(fixed("I were there "), "I was there ");
        assert_eq!(fixed("if I were you "), "if I were you ");
    }

    #[test]
    fn capitalises_the_english_pronoun_i() {
        assert_eq!(fixed("i think i can "), "I think I can ");
    }

    #[test]
    fn fixes_articles() {
        assert_eq!(fixed("I saw a apple "), "I saw an apple ");
        assert_eq!(fixed("it took an hour "), "it took an hour ");
        assert_eq!(fixed("a university "), "a university ");
        assert_eq!(fixed("an university "), "a university ");
    }

    #[test]
    fn fixes_contractions() {
        assert_eq!(fixed("I dont know "), "I don't know ");
        assert_eq!(fixed("youre right "), "you're right ");
        assert_eq!(fixed("Im here "), "I'm here ");
        assert_eq!(fixed("we couldve waited "), "we could've waited ");
        assert_eq!(fixed("theyve arrived "), "they've arrived ");
        assert_eq!(fixed("you mustnt go "), "you mustn't go ");
    }

    #[test]
    fn fixes_should_of() {
        assert_eq!(fixed("we should of waited "), "we should have waited ");
        assert_eq!(fixed("your welcome "), "you're welcome ");
        assert_eq!(fixed("their is a problem "), "there is a problem ");
        assert_eq!(fixed("alot of work "), "a lot of work ");
    }

    #[test]
    fn fixes_bengali_case_marker() {
        assert_eq!(fixed("আমারকে একটা কথা বলুন "), "আমাকে একটা কথা বলুন ");
        assert_eq!(fixed("তারকে দেখেছি "), "তাকে দেখেছি ");
    }

    #[test]
    fn fixes_spacing_around_punctuation() {
        assert_eq!(fixed("hello ,how are you "), "hello, how are you ");
    }

    #[test]
    fn capitalisation_is_soft() {
        let fixes = check("i think it works ");
        assert!(fixes
            .iter()
            .any(|fix| !fix.hard && fix.text.starts_with("I think")));
        assert!(fixes
            .iter()
            .all(|fix| fix.note != "capitalise sentence" || !fix.hard));
    }

    #[test]
    fn leaves_clean_text_alone() {
        assert!(check("The meeting is at 4. ").is_empty());
        assert!(check("আমি ভালো আছি। ").is_empty());
    }

    #[test]
    fn local_edits_cover_only_the_bad_word() {
        let edits = local_edits("he dont know ");
        assert_eq!(edits.len(), 1, "got {edits:?}");
        let edit = &edits[0];
        assert_eq!((edit.start, edit.end), (3, 7));
        assert_eq!(edit.replacement, "doesn't");
        assert_eq!(&"he dont know "[edit.start..edit.end], "dont");
    }

    #[test]
    fn local_edits_are_empty_for_clean_text() {
        assert!(local_edits("The meeting is at 4. ").is_empty());
        assert!(local_edits("আমি ভালো আছি। ").is_empty());
    }
}
