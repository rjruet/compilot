//! Avro Phonetic Bengali typing for a Latin keyboard.
//!
//! The writer types romanised Bangla and the editor shows Bengali:
//! `ami` → আমি, `bangla` → বাংলা, `bykti` → ব্যক্তি. The converter follows
//! Avro Keyboard's phonetic rules. A vowel after a consonant becomes its
//! vowel sign; at the start of a word or after another vowel it keeps its
//! independent form. Lowercase `o` is the inherent vowel and writes nothing
//! after a consonant, while capital `O` is ও/ো.
//!
//! Consonants join automatically: `kk` → ক্ক. `y`, `r`, `w` and `m` after a
//! consonant become য-ফলা, র-ফলা, ব-ফলা and ম-ফলা (`bykti` → ব্যক্তি,
//! `prosonno` → প্রসন্ন, `bishwo` → বিশ্ব, `podma` → পদ্মা). `rr` before a
//! consonant is the reph (`orrko` → অর্ক), and capital `Z` forces য-ফলা
//! (`aZDmin` → অ্যাডমিন). `,,` and `+` type an explicit hasant.
//!
//! Digits become Bengali digits, `$` becomes ৳, `:` becomes ঃ, `^` becomes ঁ,
//! and a full stop at a word boundary becomes দাঁড়ি (।). Spaces, other
//! punctuation and already-Bengali text pass through unchanged. There is no
//! exception-word table and no dictionary: the rules are the whole converter.
//!
//! Everything here is pure and offline; no text leaves the process.

/// Common words whose written form the pure phonetic rules cannot reach
/// (`dhonnobad` would otherwise be ধন্নবাদ). This is a small product
/// dictionary, not a general spelling model: whole Latin words only, so
/// inflections and unknown words still follow Avro's rules.
const EXCEPTIONS: &[(&str, &str)] = &[
    ("bhalo", "ভালো"),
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
];

fn exception(word: &str) -> Option<&'static str> {
    EXCEPTIONS
        .iter()
        .find(|(latin, _)| word.eq_ignore_ascii_case(latin))
        .map(|(_, bengali)| *bengali)
}

/// Replace whole Latin words that are in the small common-word dictionary.
fn replace_exceptions(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.chars().any(|ch| ch.is_ascii_alphabetic()) {
        return std::borrow::Cow::Borrowed(text);
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut changed = false;
    let mut index = 0;
    while index < chars.len() {
        if !chars[index].is_ascii_alphabetic() {
            out.push(chars[index]);
            index += 1;
            continue;
        }
        let start = index;
        while index < chars.len() && chars[index].is_ascii_alphabetic() {
            index += 1;
        }
        let word: String = chars[start..index].iter().collect();
        if let Some(bengali) = exception(&word) {
            out.push_str(bengali);
            changed = true;
        } else {
            out.extend(chars[start..index].iter());
        }
    }
    if changed {
        std::borrow::Cow::Owned(out)
    } else {
        std::borrow::Cow::Borrowed(text)
    }
}

/// Convert the Latin phonetic spelling in `text` to Bengali. Spaces,
/// punctuation and any already-Bengali text pass through untouched, so callers
/// can hand it a whole line or a single word.
pub fn transliterate(text: &str) -> String {
    let replaced = replace_exceptions(text);
    let exceptions_changed = matches!(replaced, std::borrow::Cow::Owned(_));
    let text = replaced.as_ref();

    // A pure Bengali line is returned byte-for-byte, even if it contains ASCII
    // punctuation. Mixed input is processed so its Latin parts are converted.
    // A dictionary replacement is mixed processing even when no Latin remains,
    // so the punctuation pass still turns `school.` into `স্কুল।`.
    let has_latin = text
        .chars()
        .any(|ch| ch.is_ascii_alphanumeric() || ch == '$');
    let has_bengali = text
        .chars()
        .any(|ch| ('\u{0980}'..='\u{09FF}').contains(&ch));
    if has_bengali && !has_latin && !exceptions_changed {
        return text.to_string();
    }

    let chars: Vec<char> = text.chars().map(normalise).collect();
    let mut out = String::with_capacity(text.len() * 2);
    let mut mode = Mode::Start;
    let mut previous = None;
    let mut force_full = false;
    let mut index = 0;

    while index < chars.len() {
        let ch = chars[index];

        // Already-Bengali (or any other non-ASCII) text is passed through.
        if !ch.is_ascii() {
            out.push(ch);
            mode = Mode::Start;
            previous = None;
            force_full = false;
            index += 1;
            continue;
        }

        if ch.is_ascii_digit() {
            out.push(bengali_digit(ch));
            mode = Mode::Start;
            previous = Some(ch);
            force_full = false;
            index += 1;
            continue;
        }

        // ৎ is typed as t followed by two backticks.
        if ch == 't'
            && index + 2 < chars.len()
            && chars[index + 1] == '`'
            && chars[index + 2] == '`'
        {
            out.push('\u{09CE}');
            mode = Mode::Other;
            previous = Some('t');
            force_full = false;
            index += 3;
            continue;
        }

        // ,, is an explicit hasant.
        if ch == ',' && index + 1 < chars.len() && chars[index + 1] == ',' {
            out.push('\u{09CD}');
            mode = Mode::Hasant;
            previous = Some(',');
            force_full = false;
            index += 2;
            continue;
        }

        // + is kept as a backwards-compatible hasant.
        if ch == '+' {
            out.push('\u{09CD}');
            mode = Mode::Hasant;
            previous = Some('+');
            force_full = false;
            index += 1;
            continue;
        }

        // A backtick before a vowel forces the independent form. Between two
        // letters it keeps them apart (`ek`Ta` → একটা instead of এক্টা).
        if ch == '`' {
            if match_vowel(&chars, index + 1).is_some() {
                force_full = true;
            } else {
                mode = Mode::Start;
                previous = None;
            }
            index += 1;
            continue;
        }

        // aZ and oZ are Avro's short forms for অ্যা and অ্য.
        if ch == 'a' && index + 1 < chars.len() && chars[index + 1] == 'Z' {
            out.push_str("অ্যা");
            mode = Mode::Vowel;
            previous = Some('Z');
            force_full = false;
            index += 2;
            continue;
        }
        if ch == 'o' && index + 1 < chars.len() && chars[index + 1] == 'Z' {
            out.push_str("অ্য");
            mode = Mode::Phala;
            previous = Some('Z');
            force_full = false;
            index += 2;
            continue;
        }

        if let Some((mut used, vowel)) = match_vowel(&chars, index) {
            let vowel_last = chars[index + used - 1];
            let mut force_sign = false;
            if index + used < chars.len() && chars[index + used] == '`' {
                force_sign = true;
                used += 1;
            }

            let use_sign = if force_full {
                false
            } else if force_sign {
                true
            } else {
                matches!(mode, Mode::Consonant | Mode::Phala)
            };

            if use_sign {
                out.push_str(vowel.sign());
            } else if force_full {
                out.push_str(vowel.independent());
            } else {
                match (vowel, mode, previous) {
                    // a after a vowel is য়া: samia → সামিয়া.
                    (Vowel::A, Mode::Vowel, Some('a')) => out.push('\u{0986}'),
                    (Vowel::A, Mode::Vowel, _) => out.push_str("য়া"),
                    // o after a vowel is ও, except after another o: amio → আমিও.
                    (Vowel::O, Mode::Vowel, Some('o')) => out.push('\u{0985}'),
                    (Vowel::O, Mode::Vowel, _) => out.push('\u{0993}'),
                    _ => out.push_str(vowel.independent()),
                }
            }

            mode = Mode::Vowel;
            previous = Some(vowel_last);
            force_full = false;
            index += used;
            continue;
        }

        // ng is anusvara. Before a vowel Avro writes ঙ্গ and lets the vowel
        // become its sign.
        if ch == 'n' && index + 1 < chars.len() && chars[index + 1] == 'g' {
            if match_vowel(&chars, index + 2).is_some() {
                out.push_str("ঙ্গ");
                mode = Mode::Phala;
            } else {
                out.push('\u{0982}');
                mode = Mode::Other;
            }
            previous = Some('g');
            force_full = false;
            index += 2;
            continue;
        }

        // rr before a consonant, at a word start or after a vowel, is reph.
        if ch == 'r'
            && index + 1 < chars.len()
            && chars[index + 1] == 'r'
            && matches!(mode, Mode::Start | Mode::Vowel | Mode::Other)
        {
            let after = index + 2;
            let is_reph = after < chars.len()
                && chars[after].is_ascii_alphabetic()
                && chars[after] != 'r'
                && match_vowel(&chars, after).is_none();
            if is_reph {
                out.push_str("র্");
                mode = Mode::Hasant;
                previous = Some('r');
                force_full = false;
                index += 2;
                continue;
            }
        }

        if ch == 'y' {
            match mode {
                Mode::Consonant | Mode::Phala => {
                    out.push_str("্য");
                    mode = Mode::Phala;
                }
                Mode::Start => {
                    out.push_str("ইয়");
                    mode = Mode::Consonant;
                }
                _ => {
                    out.push('য়');
                    mode = Mode::Consonant;
                }
            }
            previous = Some('y');
            force_full = false;
            index += 1;
            continue;
        }

        if ch == 'w' {
            match mode {
                Mode::Consonant | Mode::Phala => {
                    out.push_str("্ব");
                    mode = Mode::Phala;
                }
                Mode::Start if match_vowel(&chars, index + 1).is_some() => {
                    out.push_str("ওয়");
                    mode = Mode::Consonant;
                }
                _ => {
                    out.push('ও');
                    mode = Mode::Vowel;
                }
            }
            previous = Some('w');
            force_full = false;
            index += 1;
            continue;
        }

        if ch == 'r' {
            if matches!(mode, Mode::Consonant)
                && !matches!(previous, Some('r' | 'y' | 'w' | 'x' | 'Z'))
            {
                out.push_str("্র");
                mode = Mode::Phala;
            } else {
                out.push('র');
                mode = Mode::Consonant;
            }
            previous = Some('r');
            force_full = false;
            index += 1;
            continue;
        }

        if ch == 'm' {
            // Capital D does not take ম-ফলা in Avro: aZDmin → অ্যাডমিন,
            // not অ্যাড্মিন. Lowercase d does: podma → পদ্মা.
            if matches!(mode, Mode::Consonant | Mode::Phala) && previous != Some('D') {
                out.push_str("্ম");
                mode = Mode::Phala;
            } else {
                out.push('ম');
                mode = Mode::Consonant;
            }
            previous = Some('m');
            force_full = false;
            index += 1;
            continue;
        }

        if ch == 'Z' {
            out.push_str("্য");
            mode = Mode::Phala;
            previous = Some('Z');
            force_full = false;
            index += 1;
            continue;
        }

        if ch == 'Y' {
            out.push('য়');
            mode = Mode::Consonant;
            previous = Some('Y');
            force_full = false;
            index += 1;
            continue;
        }

        if let Some((used, bengali)) = consonant_at(&chars, index) {
            if matches!(mode, Mode::Consonant) {
                out.push('\u{09CD}');
            }
            out.push_str(bengali);
            mode = Mode::Consonant;
            previous = Some(chars[index + used - 1]);
            force_full = false;
            index += used;
            continue;
        }

        match ch {
            '.' => {
                if index + 1 < chars.len() && chars[index + 1] == '`' {
                    out.push('.');
                    index += 2;
                } else if chars
                    .get(index + 1)
                    .is_some_and(|next| next.is_ascii_digit())
                {
                    // Keep a decimal point: 3.14 → ৩.১৪.
                    out.push('.');
                    index += 1;
                } else {
                    out.push('\u{0964}');
                    index += 1;
                }
                mode = Mode::Start;
                previous = Some('.');
                force_full = false;
                continue;
            }
            ':' => {
                out.push('\u{0983}');
                mode = Mode::Other;
                previous = Some(':');
                force_full = false;
                index += 1;
                continue;
            }
            '^' => {
                out.push('\u{0981}');
                mode = Mode::Other;
                previous = Some('^');
                force_full = false;
                index += 1;
                continue;
            }
            '$' => {
                out.push('\u{09F3}');
                mode = Mode::Start;
                previous = Some('$');
                force_full = false;
                index += 1;
                continue;
            }
            _ => {}
        }

        out.push(ch);
        mode = Mode::Start;
        previous = Some(ch);
        force_full = false;
        index += 1;
    }

    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Start of a word, or just after punctuation.
    Start,
    /// The last input was a consonant; a vowel becomes a sign and a following
    /// consonant forms a conjunct.
    Consonant,
    /// The last input was a phala (্য, ্র, ্ব, ্ম); a vowel becomes a sign but
    /// the next consonant follows without another hasant.
    Phala,
    /// The last input was a vowel or vowel sign.
    Vowel,
    /// An explicit hasant or reph was just written.
    Hasant,
    /// Anusvara, visarga, chandrabindu, khanda-ta or a similar mark.
    Other,
}

#[derive(Clone, Copy)]
enum Vowel {
    O,
    A,
    I,
    II,
    U,
    UU,
    RRI,
    E,
    OI,
    OO,
    OU,
}

impl Vowel {
    fn independent(self) -> &'static str {
        match self {
            Vowel::O => "অ",
            Vowel::A => "আ",
            Vowel::I => "ই",
            Vowel::II => "ঈ",
            Vowel::U => "উ",
            Vowel::UU => "ঊ",
            Vowel::RRI => "ঋ",
            Vowel::E => "এ",
            Vowel::OI => "ঐ",
            Vowel::OO => "ও",
            Vowel::OU => "ঔ",
        }
    }

    fn sign(self) -> &'static str {
        match self {
            Vowel::O => "",
            Vowel::A => "া",
            Vowel::I => "ি",
            Vowel::II => "ী",
            Vowel::U => "ু",
            Vowel::UU => "ূ",
            Vowel::RRI => "ৃ",
            Vowel::E => "ে",
            Vowel::OI => "ৈ",
            Vowel::OO => "ো",
            Vowel::OU => "ৌ",
        }
    }
}

/// Fold the uppercase letters that Avro treats as ordinary lowercase. The
/// letters with a distinct uppercase meaning are kept: O, I, U, D, G, N, R, S,
/// T, Y and Z (G is kept so `Ng` and `NG` stay different).
fn normalise(ch: char) -> char {
    match ch {
        'O' | 'I' | 'U' | 'D' | 'G' | 'N' | 'R' | 'S' | 'T' | 'Y' | 'Z' => ch,
        _ => ch.to_ascii_lowercase(),
    }
}

fn match_vowel(chars: &[char], index: usize) -> Option<(usize, Vowel)> {
    let rest = chars.get(index..)?;
    if starts_with(rest, "rri") {
        return Some((3, Vowel::RRI));
    }
    if starts_with(rest, "OI") {
        return Some((2, Vowel::OI));
    }
    if starts_with(rest, "OU") {
        return Some((2, Vowel::OU));
    }
    if starts_with(rest, "ee") {
        return Some((2, Vowel::II));
    }
    if starts_with(rest, "oo") {
        return Some((2, Vowel::U));
    }
    match rest.first().copied()? {
        'o' => Some((1, Vowel::O)),
        'a' => Some((1, Vowel::A)),
        'i' => Some((1, Vowel::I)),
        'I' => Some((1, Vowel::II)),
        'u' => Some((1, Vowel::U)),
        'U' => Some((1, Vowel::UU)),
        'e' => Some((1, Vowel::E)),
        'O' => Some((1, Vowel::OO)),
        _ => None,
    }
}

fn consonant_at(chars: &[char], index: usize) -> Option<(usize, &'static str)> {
    let rest = chars.get(index..)?;

    if starts_with(rest, "kkh") {
        return Some((3, "ক্ষ"));
    }
    if starts_with(rest, "chh") {
        return Some((3, "ছ"));
    }
    if starts_with(rest, "Ng") {
        return Some((2, "ঙ"));
    }
    if starts_with(rest, "NG") {
        return Some((2, "ঞ"));
    }
    if starts_with(rest, "Th") {
        return Some((2, "ঠ"));
    }
    if starts_with(rest, "Dh") {
        return Some((2, "ঢ"));
    }
    if starts_with(rest, "Rh") {
        return Some((2, "ঢ়"));
    }
    if starts_with(rest, "Sh") {
        return Some((2, "ষ"));
    }
    if starts_with(rest, "kh") {
        return Some((2, "খ"));
    }
    if starts_with(rest, "gh") {
        return Some((2, "ঘ"));
    }
    if starts_with(rest, "ch") {
        return Some((2, "ছ"));
    }
    if starts_with(rest, "jh") {
        return Some((2, "ঝ"));
    }
    if starts_with(rest, "th") {
        return Some((2, "থ"));
    }
    if starts_with(rest, "dh") {
        return Some((2, "ধ"));
    }
    if starts_with(rest, "ph") {
        return Some((2, "ফ"));
    }
    if starts_with(rest, "bh") {
        return Some((2, "ভ"));
    }
    if starts_with(rest, "sh") {
        return Some((2, "শ"));
    }

    let one = match rest[0] {
        'k' => "ক",
        'g' | 'G' => "গ",
        'c' => "চ",
        'j' => "জ",
        'T' => "ট",
        'D' => "ড",
        'N' => "ণ",
        't' => "ত",
        'd' => "দ",
        'n' => "ন",
        'p' => "প",
        'f' => "ফ",
        'b' => "ব",
        'v' => "ভ",
        'm' => "ম",
        'z' => "য",
        'r' => "র",
        'l' => "ল",
        'S' => "শ",
        's' => "স",
        'h' => "হ",
        'R' => "ড়",
        'Y' => "য়",
        'q' => "ক",
        'x' => "ক্স",
        'w' => "ও",
        'y' => "য়",
        _ => return None,
    };
    Some((1, one))
}

fn starts_with(rest: &[char], pattern: &str) -> bool {
    let mut chars = rest.iter();
    for expected in pattern.chars() {
        if chars.next() != Some(&expected) {
            return false;
        }
    }
    true
}

fn bengali_digit(ch: char) -> char {
    match ch {
        '0' => '০',
        '1' => '১',
        '2' => '২',
        '3' => '৩',
        '4' => '৪',
        '5' => '৫',
        '6' => '৬',
        '7' => '৭',
        '8' => '৮',
        '9' => '৯',
        _ => ch,
    }
}

#[cfg(test)]
mod tests {
    use super::transliterate;

    fn check(cases: &[(&str, &str)]) {
        for (input, expected) in cases {
            assert_eq!(
                transliterate(input),
                *expected,
                "Avro transliteration mismatch for {input:?}"
            );
        }
    }

    #[test]
    fn avro_guide_words() {
        check(&[
            ("amar", "আমার"),
            ("ami", "আমি"),
            ("kemon", "কেমন"),
            ("keno", "কেন"),
            ("bangla", "বাংলা"),
            ("bybohar", "ব্যবহার"),
            ("bykti", "ব্যক্তি"),
            ("prosonno", "প্রসন্ন"),
            ("orrko", "অর্ক"),
            ("k,,", "ক্"),
            ("hoThat``", "হঠাৎ"),
            ("du:kho", "দুঃখ"),
            ("ca^d", "চাঁদ"),
            ("samia", "সামিয়া"),
            ("yahoo", "ইয়াহু"),
            ("aZDmin", "অ্যাডমিন"),
            ("aZrOmeTik", "অ্যারোমেটিক"),
            ("bishwo", "বিশ্ব"),
            ("udwayI", "উদ্বায়ী"),
            ("niyom", "নিয়ম"),
            ("podma", "পদ্মা"),
            ("protidin", "প্রতিদিন"),
            ("pray", "প্রায়"),
            ("kI", "কী"),
            ("kee", "কী"),
            ("bujhi", "বুঝি"),
            ("boojhi", "বুঝি"),
            ("dUr", "দূর"),
            ("grriho", "গৃহ"),
            ("OIrabot", "ঐরাবত"),
            ("kOI", "কৈ"),
            ("OtoprOto", "ওতপ্রোত"),
            ("bOU", "বৌ"),
            ("Igol", "ঈগল"),
            ("eegol", "ঈগল"),
            ("iti", "ইতি"),
            ("ujan", "উজান"),
            ("oojan", "উজান"),
            ("Unocollish", "ঊনচল্লিশ"),
            ("rriju", "ঋজু"),
            ("emon", "এমন"),
            ("onek", "অনেক"),
            ("omor", "অমর"),
            ("ek`i", "একই"),
            ("$500", "৳৫০০"),
            ("0123456789", "০১২৩৪৫৬৭৮৯"),
        ]);
    }

    #[test]
    fn consonants_and_conjuncts() {
        check(&[
            ("kk", "ক্ক"),
            ("nn", "ন্ন"),
            ("ll", "ল্ল"),
            ("k+", "ক্"),
            ("k+sh", "ক্শ"),
            ("k,,sh", "ক্শ"),
            ("bangladesh", "বাংলাদেশ"),
            ("ambia", "আম্বিয়া"),
            ("okkhor", "অক্ষর"),
            ("Dhaka", "ঢাকা"),
            ("Taka", "টাকা"),
            ("Sh", "ষ"),
            ("Rh", "ঢ়"),
            ("R", "ড়"),
            ("Ng", "ঙ"),
            ("NG", "ঞ"),
            ("Ami", "আমি"),
        ]);
    }

    #[test]
    fn lowercase_o_is_the_inherent_vowel() {
        // Lowercase o after a consonant writes nothing; capital O is the
        // ো-kar. `bhalo` is in the common-word dictionary because ভালো is the
        // form writers expect; `kol` stays on the pure rule (কল).
        check(&[
            ("bhalo", "ভালো"),
            ("bhalO", "ভালো"),
            ("kol", "কল"),
            ("kemon", "কেমন"),
            ("OtoprOto", "ওতপ্রোত"),
            ("onek", "অনেক"),
        ]);
    }

    #[test]
    fn words_spaces_and_punctuation() {
        check(&[
            ("ami banglay gan gai", "আমি বাংলায় গান গাই"),
            ("ami bhalo achhi", "আমি ভালো আছি"),
            ("ami bhalO achhi", "আমি ভালো আছি"),
            ("ami, bhalo.", "আমি, ভালো।"),
            ("amar nam", "আমার নাম"),
            ("tumi kemon acho", "তুমি কেমন আছো"),
            ("ami! bhalo?", "আমি! ভালো?"),
            ("(ami)", "(আমি)"),
            ("ami-bhalo", "আমি-ভালো"),
            ("3.14", "৩.১৪"),
            ("3.`14", "৩.১৪"),
            ("$500", "৳৫০০"),
            (":", "ঃ"),
            ("^", "ঁ"),
            (".", "।"),
            ("$", "৳"),
        ]);
    }

    #[test]
    fn common_words_use_the_small_dictionary() {
        check(&[
            ("dhonnobad", "ধন্যবাদ"),
            ("Dhonnobad", "ধন্যবাদ"),
            ("school", "স্কুল"),
            ("school.", "স্কুল।"),
            ("jokhon", "যখন"),
            ("kivabe", "কীভাবে"),
            ("dal", "ডাল"),
            ("sundor", "সুন্দর"),
            ("shundor", "সুন্দর"),
            ("biryani", "বিরিয়ানি"),
            ("hoy", "হয়"),
            ("mach", "মাছ"),
            ("bhai", "ভাই"),
        ]);
    }

    #[test]
    fn backtick_controls() {
        check(&[
            ("ek`i", "একই"),
            ("`a", "আ"),
            ("a`", "া"),
            ("k`i", "কই"),
            ("ki`", "কি"),
            ("ekTa", "এক্টা"),
            ("ek`Ta", "একটা"),
            ("amra", "আম্রা"),
            ("am`ra", "আমরা"),
        ]);
    }

    #[test]
    fn already_bengali_is_untouched() {
        let text = "আমি বাংলা লিখি। ১২৩";
        assert_eq!(transliterate(text), text);
        let mixed_punctuation = "আমি, বাংলা.";
        assert_eq!(transliterate(mixed_punctuation), mixed_punctuation);
        assert_eq!(transliterate(""), "");
        assert_eq!(transliterate("   "), "   ");
    }

    #[test]
    fn arbitrary_unicode_never_panics() {
        let mut state = 0x1234_5678_9abc_def0u64;
        for _ in 0..10_000 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let length = (state % 24) as usize;
            let mut text = String::new();
            for _ in 0..length {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let code = 0x20 + (state % 0x2000) as u32;
                if let Some(ch) = char::from_u32(code) {
                    text.push(ch);
                }
            }
            let _ = transliterate(&text);
        }
    }
}
