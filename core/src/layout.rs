//! UniBijoy — the positional Bangla keyboard layout.
//!
//! Unlike phonetic typing, a positional layout does not care how a word is
//! pronounced: every physical key carries one Bengali letter, exactly as on
//! the printed Bijoy boards that typists learn by muscle memory. `j` is ক,
//! `d` is ি, so `jd` is কি. Shift carries the second letter of a key (`k`),
//! and AltGr carries the independent vowel of the same family (ই, উ, এ …).
//!
//! Two small tables keep the layout honest:
//!
//! * the key table below, transcribed from <https://unibijoy.com/keyboard.html>
//!   (Normal / Shift / AltGr / AltGr+Shift), and
//! * the composition rules that turn a key sequence into its written form —
//!   `্` + `া` becomes আ, and র + ্ + য gains a ZWJ so it stays a ya-phala.
//!
//! Everything here is pure and offline; no text leaves the process.

/// One physical key: the Bengali text produced in each of the four layers.
/// `None` means the layer produces nothing.
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub normal: &'static str,
    pub shift: &'static str,
    pub altgr: &'static str,
    pub altgr_shift: &'static str,
}

const fn key(normal: &'static str, shift: &'static str) -> Key {
    Key {
        normal,
        shift,
        altgr: "",
        altgr_shift: "",
    }
}

const fn key4(
    normal: &'static str,
    shift: &'static str,
    altgr: &'static str,
    altgr_shift: &'static str,
) -> Key {
    Key {
        normal,
        shift,
        altgr,
        altgr_shift,
    }
}

/// The layout as printed on the UniBijoy chart. Keys are the US QWERTY
/// characters they sit on; punctuation keeps its Latin form so the typist can
/// still type a comma or a full stop without leaving the layout.
pub fn lookup(key_ch: char) -> Option<Key> {
    let key_ch = key_ch.to_ascii_lowercase();
    Some(match key_ch {
        '`' => key("\u{200c}", "\u{200d}"), // ZWNJ, ZWJ
        '1' => key("১", "!"),
        '2' => key("২", "ঁ"),
        '3' => key("৩", "#"),
        '4' => key("৪", "৳"),
        '5' => key("৫", "%"),
        '6' => key("৬", "ঃ"),
        '7' => key("৭", "ৎ"),
        '8' => key("৮", "*"),
        '9' => key("৯", "("),
        '0' => key("০", ")"),
        '-' => key("-", "_"),
        '=' => key("=", "+"),
        'q' => key("ং", "ঙ"),
        'w' => key("য", "য়"),
        'e' => key("ড", "ঢ"),
        'r' => key("প", "ফ"),
        't' => key("ট", "ঠ"),
        'y' => key("চ", "ছ"),
        'u' => key("জ", "ঝ"),
        'i' => key("হ", "ঞ"),
        'o' => key("গ", "ঘ"),
        'p' => key("ড়", "ঢ়"),
        '[' => key("[", "{"),
        ']' => key("]", "}"),
        '\\' => key("ৱ", "ৰ"),
        'a' => key4("ৃ", "র্", "ঋ", ""),
        's' => key4("ু", "ূ", "উ", "ঊ"),
        'd' => key4("ি", "ী", "ই", "ঈ"),
        'f' => key4("া", "অ", "আ", "অ"),
        'g' => key("্", "।"),
        'h' => key("ব", "ভ"),
        'j' => key("ক", "খ"),
        'k' => key("ত", "থ"),
        'l' => key("দ", "ধ"),
        ';' => key(";", ":"),
        '\'' => key("'", "\""),
        'z' => key("্র", "্য"),
        'x' => key4("ো", "ৌ", "ও", "ঔ"),
        'c' => key4("ে", "ৈ", "এ", "ঐ"),
        'v' => key("র", "ল"),
        'b' => key("ন", "ণ"),
        'n' => key("স", "ষ"),
        'm' => key("ম", "শ"),
        ',' => key(",", "<"),
        '.' => key(".", ">"),
        '/' => key("/", "?"),
        _ => return None,
    })
}

/// The text a single physical key produces. `key_ch` is the US character under
/// the finger (`'j'`, `','`, `'1'`); `shift` and `altgr` are the modifier
/// layers. Returns `None` for a key the layout does not carry.
pub fn keystroke(key_ch: char, shift: bool, altgr: bool) -> Option<&'static str> {
    let entry = lookup(key_ch)?;
    let text = if altgr && shift {
        entry.altgr_shift
    } else if altgr {
        entry.altgr
    } else if shift {
        entry.shift
    } else {
        entry.normal
    };
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// The composition rules, in the order the layout applies them (the first one
/// that matches the end of the line wins).
const COMPOSE: &[(&str, &str)] = &[
    // র + ZWJ + ্য + ো collapses to a plain র্যো without a visible joiner.
    ("র\u{200d}্যো", "র্যো"),
    // র + ্য is a ya-phala: keep a ZWJ so র and ্য never fuse into a reph.
    ("র্য", "র\u{200d}্য"),
    // A consonant's hasant followed by a vowel sign is really the independent
    // vowel: ক + ্ + া is আ, not কা.
    ("্া", "আ"),
    ("্ি", "ই"),
    ("্ী", "ঈ"),
    ("্ু", "উ"),
    ("্ূ", "ঊ"),
    ("্ৃ", "ঋ"),
    ("্ে", "এ"),
    ("্ৈ", "ঐ"),
    ("্ো", "ও"),
    ("্ৌ", "ঔ"),
    // A vowel sign cannot carry ো/ৌ; the o-kar breaks into its own ও.
    ("াো", "াও"),
    ("াৌ", "াঔ"),
    ("িো", "িও"),
    ("িৌ", "িঔ"),
    ("ীো", "ীও"),
    ("ীৌ", "ীঔ"),
    ("ুো", "ুও"),
    ("ুৌ", "ুঔ"),
    ("ূো", "ূও"),
    ("ূৌ", "ূঔ"),
    ("েো", "েও"),
    ("েৌ", "েঔ"),
    ("ৈো", "ৈও"),
    ("ৈৌ", "ৈঔ"),
];

/// The composition rules, so a shell can mirror them without a round-trip.
pub fn compose_rules() -> &'static [(&'static str, &'static str)] {
    COMPOSE
}

/// Apply the composition rules to the end of `text`, the way the layout does
/// after every keystroke. Returns true when something changed.
pub fn compose_tail(text: &mut String) -> bool {
    for (sequence, replacement) in COMPOSE {
        if text.ends_with(sequence) {
            let keep = text.len() - sequence.len();
            text.truncate(keep);
            text.push_str(replacement);
            return true;
        }
    }
    false
}

/// Type `text` in the layout: map every character through its key and run the
/// composition rules after each one. Characters the layout does not carry are
/// passed through unchanged.
pub fn convert(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for ch in text.chars() {
        // A capital letter is a shifted key: `W` is য়, not য.
        let shift = ch.is_ascii_uppercase();
        match lookup(ch) {
            Some(_) => {
                if let Some(mapped) = keystroke(ch, shift, false) {
                    out.push_str(mapped);
                }
            }
            None => out.push(ch),
        }
        compose_tail(&mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positional_keys_carry_bengali_letters() {
        assert_eq!(keystroke('j', false, false), Some("ক"));
        assert_eq!(keystroke('k', false, false), Some("ত"));
        assert_eq!(keystroke('d', false, false), Some("ি"));
        assert_eq!(keystroke('a', false, false), Some("ৃ"));
    }

    #[test]
    fn shift_and_altgr_carry_their_own_letters() {
        assert_eq!(keystroke('s', true, false), Some("ূ"));
        assert_eq!(keystroke('d', true, false), Some("ী"));
        assert_eq!(keystroke('d', false, true), Some("ই"));
        assert_eq!(keystroke('d', true, true), Some("ঈ"));
        // A key with no AltGr letter types nothing in that layer.
        assert_eq!(keystroke('j', false, true), None);
    }

    #[test]
    fn a_typed_word_becomes_bengali() {
        // কি is ক on j and ি on d.
        assert_eq!(convert("jd"), "কি");
        // ১২৩ come from the digit row.
        assert_eq!(convert("123"), "১২৩");
    }

    #[test]
    fn hasant_plus_vowel_sign_composes_to_the_vowel() {
        // g is ্ and f is া; together they are আ, not a joined vowel sign.
        assert_eq!(convert("jgf"), "কআ");
        // A lone hasant plus ি is the letter ই.
        assert_eq!(convert("gd"), "ই");
    }

    #[test]
    fn ya_phala_keeps_its_joiner() {
        // র (v) + ্য (Shift+Z) keeps a ZWJ so the letters stay a ya-phala.
        assert_eq!(convert("vZ"), "র\u{200d}্য");
        // A lowercase z is the ra-phala, not a hasant.
        assert_eq!(keystroke('z', false, false), Some("্র"));
    }

    #[test]
    fn letters_outside_the_layout_pass_through() {
        assert_eq!(convert("hi!"), "বহ!");
    }
}
