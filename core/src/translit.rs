//! Phonetic Bengali typing for a Latin keyboard (Avro-style).
//!
//! The writer types `ami bhalo achhi` and the editor shows `আমি ভালো আছি`.
//! Consonants take the inherent vowel unless a vowel letter follows, exactly
//! as Bengali works, so `kal` → কাল and `kol` → কোল without special cases.
//! A `+` types a hasant (`k+sh` → ক্শ); a doubled consonant joins too (`kk` → ক্ক).
//! Whole words that phonetics cannot reach (`kemon`, `keno`, `school`) come from
//! a small exception table rather than a dictionary dependency.
//!
//! Everything here is pure and offline; no text leaves the process.

use std::collections::HashMap;

/// Convert the Latin runs in `text` to Bengali. Spaces, punctuation and any
/// already-Bengali text pass through untouched, so callers can hand it a whole
/// line or a single word.
pub fn transliterate(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if is_word_char(chars[index]) {
            let start = index;
            while index < chars.len() && is_word_char(chars[index]) {
                index += 1;
            }
            let token: String = chars[start..index].iter().collect();
            out.push_str(&convert_word(&token));
        } else {
            out.push(chars[index]);
            index += 1;
        }
    }
    out
}

fn is_word_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '+'
}

fn convert_word(token: &str) -> String {
    if let Some(word) = exception(token) {
        return word.to_string();
    }
    let chars: Vec<char> = token.chars().collect();
    let mut out = String::with_capacity(token.len() * 2);
    let mut index = 0;
    let mut after_consonant = false;
    let mut after_hasant = false;
    let mut last_consonant: Option<&'static str> = None;
    let mut at_word_start = true;

    while index < chars.len() {
        let ch = chars[index];

        if let Some(digit) = ch.to_digit(10) {
            out.push(std::char::from_u32('০' as u32 + digit).unwrap_or(ch));
            after_consonant = false;
            after_hasant = false;
            last_consonant = None;
            at_word_start = false;
            index += 1;
            continue;
        }

        if ch == '+' {
            out.push('\u{09CD}'); // hasant
            after_consonant = false;
            after_hasant = true;
            last_consonant = None;
            at_word_start = false;
            index += 1;
            continue;
        }

        if let Some((latin, matra, independent, used)) = vowel(&chars[index..]) {
            if after_consonant {
                out.push_str(matra);
            } else if at_word_start && latin == "o" && token.chars().count() > 1 {
                // Word-initial "o" is অ in Bengali: onek → অনেক.
                out.push('অ');
            } else {
                out.push_str(independent);
            }
            after_consonant = false;
            after_hasant = false;
            last_consonant = None;
            at_word_start = false;
            index += used;
            continue;
        }

        if let Some((latin, bengali, used)) = consonant(&chars[index..]) {
            let is_ng = latin == "ng";
            let vowel_follows = vowel(&chars[index + used..]).is_some();
            if is_ng {
                if vowel_follows {
                    out.push_str("ঙ্গ");
                    after_consonant = true;
                    last_consonant = Some("g");
                } else {
                    out.push('ং');
                    after_consonant = false;
                    last_consonant = None;
                }
            } else {
                if !after_hasant && last_consonant == Some(latin) {
                    out.push('\u{09CD}');
                }
                out.push_str(bengali);
                after_consonant = true;
                last_consonant = Some(latin);
            }
            after_hasant = false;
            at_word_start = false;
            index += used;
            continue;
        }

        out.push(ch);
        after_consonant = false;
        after_hasant = false;
        last_consonant = None;
        at_word_start = false;
        index += 1;
    }
    out
}

/// Vowel at the head of `chars`: Latin spelling, matra form, independent form.
fn vowel(chars: &[char]) -> Option<(&'static str, &'static str, &'static str, usize)> {
    let two: String = chars.iter().take(2).collect();
    let pair = match two.as_str() {
        "oi" => Some(("oi", "\u{09C8}", "ঐ", 2)),
        "ou" => Some(("ou", "\u{09CC}", "ঔ", 2)),
        "ee" => Some(("ee", "\u{09C0}", "ঈ", 2)),
        "oo" => Some(("oo", "\u{09C2}", "ঊ", 2)),
        "aa" => Some(("aa", "\u{09BE}", "আ", 2)),
        "ri" => Some(("ri", "\u{09C3}", "ঋ", 2)),
        _ => None,
    };
    if pair.is_some() {
        return pair;
    }
    match chars.first().copied()? {
        'a' => Some(("a", "\u{09BE}", "আ", 1)),
        'i' => Some(("i", "\u{09BF}", "ই", 1)),
        'u' => Some(("u", "\u{09C1}", "উ", 1)),
        'e' => Some(("e", "\u{09C7}", "এ", 1)),
        'o' => Some(("o", "\u{09CB}", "ও", 1)),
        _ => None,
    }
}

/// Consonant at the head of `chars`: Latin spelling, Bengali letter, length.
fn consonant(chars: &[char]) -> Option<(&'static str, &'static str, usize)> {
    let three: String = chars.iter().take(3).collect();
    if three == "kkh" {
        return Some(("kkh", "ক্ষ", 3));
    }
    if three == "chh" {
        return Some(("chh", "ছ", 3));
    }
    let two: String = chars.iter().take(2).collect();
    let digraph = match two.as_str() {
        "kh" => Some(("kh", "খ", 2)),
        "gh" => Some(("gh", "ঘ", 2)),
        "ch" => Some(("ch", "চ", 2)),
        "jh" => Some(("jh", "ঝ", 2)),
        "th" => Some(("th", "থ", 2)),
        "dh" => Some(("dh", "ধ", 2)),
        "ph" => Some(("ph", "ফ", 2)),
        "bh" => Some(("bh", "ভ", 2)),
        "sh" => Some(("sh", "শ", 2)),
        "Rh" => Some(("Rh", "ঢ়", 2)),
        "ng" => Some(("ng", "ং", 2)),
        _ => None,
    };
    if digraph.is_some() {
        return digraph;
    }
    let single = match chars.first().copied()? {
        'k' => ("k", "ক"),
        'g' => ("g", "গ"),
        'c' => ("c", "চ"),
        'j' => ("j", "জ"),
        't' => ("t", "ত"),
        'd' => ("d", "দ"),
        'n' => ("n", "ন"),
        'p' => ("p", "প"),
        'f' => ("f", "ফ"),
        'b' => ("b", "ব"),
        'm' => ("m", "ম"),
        'z' => ("z", "জ"),
        'r' => ("r", "র"),
        'l' => ("l", "ল"),
        's' => ("s", "স"),
        'h' => ("h", "হ"),
        'y' => ("y", "য"),
        'q' => ("q", "ক"),
        'v' => ("v", "ভ"),
        'w' => ("w", "ও"),
        'x' => ("x", "ক্স"),
        'T' => ("T", "ট"),
        'D' => ("D", "ড"),
        'N' => ("N", "ণ"),
        'S' => ("S", "শ"),
        'R' => ("R", "ড়"),
        'Y' => ("Y", "য়"),
        'Z' => ("Z", "য"),
        'W' => ("W", "ও"),
        _ => return None,
    };
    Some((single.0, single.1, 1))
}

/// Frequent words the letter rules would spell differently. Lowercase keys;
/// the table only answers for a whole token.
fn exception(token: &str) -> Option<&'static str> {
    use std::sync::OnceLock;
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        HashMap::from([
            ("kemon", "কেমন"),
            ("keno", "কেন"),
            ("onek", "অনেক"),
            ("ekhon", "এখন"),
            ("takhon", "তখন"),
            ("jokhon", "যখন"),
            ("kokhon", "কখন"),
            ("kothay", "কোথায়"),
            ("kivabe", "কীভাবে"),
            ("hoy", "হয়"),
            ("dhonnobad", "ধন্যবাদ"),
            ("dhonnyobad", "ধন্যবাদ"),
            ("sundor", "সুন্দর"),
            ("shundor", "সুন্দর"),
            ("school", "স্কুল"),
            ("college", "কলেজ"),
            ("please", "প্লিজ"),
            ("dhaka", "ঢাকা"),
            ("mach", "মাছ"),
            ("dal", "ডাল"),
            ("acho", "আছো"),
            ("achho", "আছো"),
            ("biryani", "বিরিয়ানি"),
            ("bhai", "ভাই"),
        ])
    });
    let key = token.to_ascii_lowercase();
    table.get(key.as_str()).copied()
}

#[cfg(test)]
mod tests {
    use super::transliterate;

    #[test]
    fn types_bengali_from_a_latin_keyboard() {
        assert_eq!(transliterate("ami"), "আমি");
        assert_eq!(transliterate("bhalo"), "ভালো");
        assert_eq!(transliterate("achhi"), "আছি");
        assert_eq!(transliterate("amar nam"), "আমার নাম");
        assert_eq!(transliterate("tumi kemon achho"), "তুমি কেমন আছো");
    }

    #[test]
    fn consonants_take_the_inherent_vowel() {
        assert_eq!(transliterate("kal"), "কাল");
        assert_eq!(transliterate("kol"), "কোল");
        assert_eq!(transliterate("bangla"), "বাংলা");
        assert_eq!(transliterate("bangladesh"), "বাংলাদেশ");
    }

    #[test]
    fn clusters_and_hasant() {
        assert_eq!(transliterate("kk"), "ক্ক");
        assert_eq!(transliterate("k+sh"), "ক্শ");
        assert_eq!(transliterate("kkhoma"), "ক্ষোমা");
    }

    #[test]
    fn punctuation_and_digits_survive() {
        assert_eq!(transliterate("ami, bhalo."), "আমি, ভালো.");
        assert_eq!(transliterate("2026"), "২০২৬");
        assert_eq!(transliterate("hello"), "হেল্লো");
    }

    #[test]
    fn common_words_use_the_exception_table() {
        assert_eq!(transliterate("kemon"), "কেমন");
        assert_eq!(transliterate("onek"), "অনেক");
        assert_eq!(transliterate("school"), "স্কুল");
        assert_eq!(transliterate("dhonnobad"), "ধন্যবাদ");
    }
}
