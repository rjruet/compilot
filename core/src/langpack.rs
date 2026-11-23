//! Twenty on-device language packs and a small, explainable language-ID floor.
//!
//! This is not a trained classifier. Each pack carries a script, a stop-word
//! list, and a few distinctive spelling markers. Unknown Latin tokens default
//! to English; unknown tokens in a single-script pack use that pack. The floor
//! exists so Phase 3 can publish per-language scores and so a future ranking
//! model has a stable contract to replace.
//!
//! Everything here is offline and deterministic.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Script classes the core can recognise without a font or platform API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScriptClass {
    Latin,
    Bengali,
    Devanagari,
    Arabic,
    Cyrillic,
    Greek,
    Hebrew,
    Tamil,
    Telugu,
    Other,
}

/// One language pack. Stop words are product-facing data, not a corpus.
#[derive(Debug, Clone, Copy)]
pub struct LanguagePack {
    pub code: &'static str,
    pub name: &'static str,
    pub script: ScriptClass,
    /// High-frequency function words and a few common content words. This is a
    /// lexicon floor, not a corpus.
    pub stopwords: &'static [&'static str],
    /// Distinctive characters or sequences used when a stop word is absent.
    pub markers: &'static [&'static str],
}

const EN: &[&str] = &[
    "the", "and", "is", "are", "to", "of", "in", "that", "it", "you", "for", "on", "with", "as",
    "was", "this", "be", "at", "by", "from", "or", "an", "but", "not", "have", "will",
];
const BN: &[&str] = &[
    "আমি",
    "তুমি",
    "আপনি",
    "আমরা",
    "এবং",
    "কিন্তু",
    "একটা",
    "এই",
    "সে",
    "তা",
    "কি",
    "কেন",
    "কেমন",
    "ভালো",
    "ধন্যবাদ",
    "বাংলা",
    "আছে",
    "হবে",
    "না",
    "হ্যাঁ",
];
const ES: &[&str] = &[
    "el", "la", "de", "que", "y", "en", "un", "una", "es", "son", "por", "con", "para", "como",
    "pero", "más", "muy", "no", "sí", "este", "esta", "los", "las", "del", "mercado", "está",
    "abierto", "ciudad", "hola", "gracias", "bueno", "quiero", "comprar", "libro", "bonita",
];
const FR: &[&str] = &[
    "le", "la", "de", "et", "à", "un", "une", "est", "sont", "en", "que", "pour", "dans", "ce",
    "il", "qui", "ne", "sur", "se", "pas", "plus", "par", "je", "avec", "les", "des", "marché",
    "ouvert", "ville", "bonjour", "merci", "très", "bien", "veux", "acheter", "livre", "belle",
];
const DE: &[&str] = &[
    "der", "die", "das", "und", "in", "den", "von", "zu", "mit", "sich", "des", "auf", "für",
    "ist", "sind", "im", "dem", "nicht", "ein", "eine", "als", "auch", "es", "an", "werden", "aus",
    "markt", "offen", "stadt", "danke", "gut", "sehr", "hallo", "ich", "möchte", "buch", "kaufen",
    "schön",
];
const PT: &[&str] = &[
    "o", "a", "de", "que", "e", "do", "da", "em", "um", "uma", "para", "é", "com", "não", "os",
    "no", "se", "na", "por", "mais", "as", "dos", "como", "mas", "foi", "muito", "mercado", "está",
    "aberto", "cidade", "olá", "obrigado", "bom", "hoje", "eu", "quero", "comprar", "livro",
    "bonita",
];
const HI: &[&str] = &[
    "मैं",
    "तुम",
    "आप",
    "हम",
    "और",
    "लेकिन",
    "एक",
    "यह",
    "वह",
    "क्या",
    "क्यों",
    "कैसे",
    "अच्छा",
    "धन्यवाद",
    "हिंदी",
    "भारत",
    "है",
    "हैं",
    "नहीं",
    "हाँ",
];
const UR: &[&str] = &[
    "میں",
    "تم",
    "آپ",
    "ہم",
    "اور",
    "لیکن",
    "ایک",
    "یہ",
    "وہ",
    "کیا",
    "کیوں",
    "کیسے",
    "اچھا",
    "شکریہ",
    "اردو",
    "پاکستان",
    "ہے",
    "ہیں",
    "نہیں",
    "جی",
    "ہوں",
];
const AR: &[&str] = &[
    "أنا",
    "أنت",
    "هو",
    "هي",
    "نحن",
    "و",
    "لكن",
    "هذا",
    "هذه",
    "ماذا",
    "لماذا",
    "كيف",
    "جيد",
    "شكرا",
    "العربية",
    "مرحبا",
    "في",
    "من",
    "على",
    "لا",
    "نعم",
];
const RU: &[&str] = &[
    "я",
    "ты",
    "он",
    "она",
    "мы",
    "и",
    "но",
    "это",
    "что",
    "почему",
    "как",
    "хорошо",
    "спасибо",
    "русский",
    "привет",
    "да",
    "нет",
    "в",
    "на",
    "не",
];
const TR: &[&str] = &[
    "bir",
    "ve",
    "bu",
    "da",
    "de",
    "için",
    "ile",
    "olarak",
    "çok",
    "ama",
    "daha",
    "ne",
    "gibi",
    "o",
    "ben",
    "sen",
    "var",
    "yok",
    "en",
    "kadar",
    "sonra",
    "değil",
    "gün",
    "güzel",
    "teşekkür",
    "merhaba",
    "iyi",
    "bugün",
    "hava",
    "ederim",
    "arkadaş",
];
const ID: &[&str] = &[
    "yang",
    "dan",
    "di",
    "itu",
    "ini",
    "dengan",
    "untuk",
    "tidak",
    "dari",
    "dalam",
    "akan",
    "pada",
    "juga",
    "saya",
    "kami",
    "anda",
    "adalah",
    "ke",
    "bisa",
    "ada",
    "orang",
    "indonesia",
    "buku",
    "baik",
    "terima",
    "kasih",
    "belajar",
    "bahasa",
    "datang",
    "karena",
    "hujan",
];
const MS: &[&str] = &[
    "yang", "dan", "di", "itu", "ini", "dengan", "untuk", "tidak", "dari", "dalam", "akan", "pada",
    "juga", "saya", "kami", "anda", "ialah", "ke", "boleh", "ada", "buku", "baik", "terima",
    "kasih", "orang", "malaysia", "kerana", "pelajar", "datang", "hujan",
];
const FA: &[&str] = &[
    "من",
    "تو",
    "او",
    "ما",
    "و",
    "اما",
    "این",
    "آن",
    "چه",
    "چرا",
    "چگونه",
    "خوب",
    "ممنون",
    "فارسی",
    "ایران",
    "سلام",
    "است",
    "هست",
    "هستم",
    "نه",
    "بله",
    "امروز",
    "میخوانیم",
    "در",
    "زندگی",
    "میکند",
];
const TA: &[&str] = &[
    "நான்",
    "நீ",
    "அவர்",
    "நாங்கள்",
    "மற்றும்",
    "ஆனால்",
    "இது",
    "என்ன",
    "ஏன்",
    "எப்படி",
    "நல்ல",
    "நன்றி",
    "தமிழ்",
    "வணக்கம்",
    "ஆம்",
    "இல்லை",
];
const TE: &[&str] = &[
    "నేను",
    "నీవు",
    "అతను",
    "మేము",
    "మరియు",
    "కానీ",
    "ఇది",
    "ఏమి",
    "ఎందుకు",
    "ఎలా",
    "మంచి",
    "ధన్యవాదాలు",
    "తెలుగు",
    "నమస్కారం",
    "అవును",
    "కాదు",
];
const EL: &[&str] = &[
    "εγώ",
    "εσύ",
    "αυτός",
    "αυτή",
    "εμείς",
    "και",
    "αλλά",
    "αυτό",
    "τι",
    "γιατί",
    "πώς",
    "καλά",
    "ευχαριστώ",
    "ελληνικά",
    "γεια",
    "ναι",
    "όχι",
    "είναι",
];
const HE: &[&str] = &[
    "אני",
    "אתה",
    "הוא",
    "היא",
    "אנחנו",
    "ו",
    "אבל",
    "זה",
    "מה",
    "למה",
    "איך",
    "טוב",
    "תודה",
    "עברית",
    "שלום",
    "כן",
    "לא",
    "הוא",
];
const UK: &[&str] = &[
    "я",
    "ти",
    "він",
    "вона",
    "ми",
    "і",
    "але",
    "це",
    "що",
    "чому",
    "як",
    "добре",
    "дякую",
    "українська",
    "привіт",
    "так",
    "ні",
    "є",
    "на",
    "не",
    "вдома",
    "говоримо",
    "українською",
    "за",
    "допомогу",
];
const VI: &[&str] = &[
    "và", "của", "là", "có", "trong", "không", "được", "cho", "một", "những", "người", "này", "để",
    "đã", "với", "ra", "đến", "từ", "hiện", "như", "tôi", "khỏe", "hôm", "nay", "trời", "đẹp",
    "cảm", "ơn", "bạn", "rất", "nhiều",
];

/// The twenty Phase 3 packs, in stable order. `en` is first because unknown
/// Latin text defaults to English.
pub const PACKS: &[LanguagePack] = &[
    LanguagePack {
        code: "en",
        name: "English",
        script: ScriptClass::Latin,
        stopwords: EN,
        markers: &[],
    },
    LanguagePack {
        code: "bn",
        name: "Bengali",
        script: ScriptClass::Bengali,
        stopwords: BN,
        markers: &[],
    },
    LanguagePack {
        code: "es",
        name: "Spanish",
        script: ScriptClass::Latin,
        stopwords: ES,
        markers: &["ñ", "¿", "¡"],
    },
    LanguagePack {
        code: "fr",
        name: "French",
        script: ScriptClass::Latin,
        stopwords: FR,
        markers: &["ç", "œ", "à", "ê"],
    },
    LanguagePack {
        code: "de",
        name: "German",
        script: ScriptClass::Latin,
        stopwords: DE,
        markers: &["ß", "ä", "ö", "ü"],
    },
    LanguagePack {
        code: "pt",
        name: "Portuguese",
        script: ScriptClass::Latin,
        stopwords: PT,
        markers: &["ã", "õ", "ç"],
    },
    LanguagePack {
        code: "hi",
        name: "Hindi",
        script: ScriptClass::Devanagari,
        stopwords: HI,
        markers: &[],
    },
    LanguagePack {
        code: "ur",
        name: "Urdu",
        script: ScriptClass::Arabic,
        stopwords: UR,
        markers: &["ٹ", "ڈ", "ڑ", "ں", "ے"],
    },
    LanguagePack {
        code: "ar",
        name: "Arabic",
        script: ScriptClass::Arabic,
        stopwords: AR,
        markers: &["ة", "ى", "ؤ", "ئ"],
    },
    LanguagePack {
        code: "ru",
        name: "Russian",
        script: ScriptClass::Cyrillic,
        stopwords: RU,
        markers: &["ы", "э", "ё", "ъ"],
    },
    LanguagePack {
        code: "tr",
        name: "Turkish",
        script: ScriptClass::Latin,
        stopwords: TR,
        markers: &["ğ", "ş", "ı", "İ"],
    },
    LanguagePack {
        code: "id",
        name: "Indonesian",
        script: ScriptClass::Latin,
        stopwords: ID,
        markers: &["adalah", "bisa", "kita"],
    },
    LanguagePack {
        code: "ms",
        name: "Malay",
        script: ScriptClass::Latin,
        stopwords: MS,
        markers: &["ialah", "boleh"],
    },
    LanguagePack {
        code: "fa",
        name: "Persian",
        script: ScriptClass::Arabic,
        stopwords: FA,
        markers: &["پ", "چ", "ژ", "گ"],
    },
    LanguagePack {
        code: "ta",
        name: "Tamil",
        script: ScriptClass::Tamil,
        stopwords: TA,
        markers: &[],
    },
    LanguagePack {
        code: "te",
        name: "Telugu",
        script: ScriptClass::Telugu,
        stopwords: TE,
        markers: &[],
    },
    LanguagePack {
        code: "el",
        name: "Greek",
        script: ScriptClass::Greek,
        stopwords: EL,
        markers: &[],
    },
    LanguagePack {
        code: "he",
        name: "Hebrew",
        script: ScriptClass::Hebrew,
        stopwords: HE,
        markers: &[],
    },
    LanguagePack {
        code: "uk",
        name: "Ukrainian",
        script: ScriptClass::Cyrillic,
        stopwords: UK,
        markers: &["і", "ї", "є", "ґ"],
    },
    LanguagePack {
        code: "vi",
        name: "Vietnamese",
        script: ScriptClass::Latin,
        stopwords: VI,
        markers: &["đ", "ơ", "ư", "ạ", "ế"],
    },
];

pub fn pack(code: &str) -> Option<&'static LanguagePack> {
    let code = code.trim().to_ascii_lowercase();
    PACKS.iter().find(|pack| pack.code == code)
}

/// Script of one character. Combining marks are attributed to their block.
pub fn script_of_char(ch: char) -> ScriptClass {
    let code = ch as u32;
    match code {
        0x0980..=0x09FF => ScriptClass::Bengali,
        0x0900..=0x097F => ScriptClass::Devanagari,
        0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF => ScriptClass::Arabic,
        0x0400..=0x04FF => ScriptClass::Cyrillic,
        0x0370..=0x03FF => ScriptClass::Greek,
        0x0590..=0x05FF => ScriptClass::Hebrew,
        0x0B80..=0x0BFF => ScriptClass::Tamil,
        0x0C00..=0x0C7F => ScriptClass::Telugu,
        0x0041..=0x024F => ScriptClass::Latin,
        0x1E00..=0x1EFF => ScriptClass::Latin,
        0x0300..=0x036F => ScriptClass::Latin,
        _ if ch.is_ascii_alphabetic() => ScriptClass::Latin,
        _ => ScriptClass::Other,
    }
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || !matches!(script_of_char(ch), ScriptClass::Other)
}

pub fn normalize(token: &str) -> String {
    token
        .trim_matches(|ch: char| !is_word_char(ch))
        .to_lowercase()
}

/// Dominant script of a token or line. Ties use the first script seen.
pub fn dominant_script(text: &str) -> ScriptClass {
    let mut counts: Vec<(ScriptClass, usize)> = Vec::new();
    for ch in text.chars().filter(|ch| ch.is_alphabetic()) {
        let script = script_of_char(ch);
        if script == ScriptClass::Other {
            continue;
        }
        if let Some((_, count)) = counts.iter_mut().find(|(seen, _)| *seen == script) {
            *count += 1;
        } else {
            counts.push((script, 1));
        }
    }
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(script, _)| script)
        .unwrap_or(ScriptClass::Other)
}

/// Classify one token with the deterministic default for its script. This is
/// the single-token API; sentence-level callers should use `classify_text`,
/// which uses the surrounding evidence before falling back.
pub fn classify_token(token: &str) -> Option<&'static str> {
    classify_evidence(token).or_else(|| fallback_for(token))
}

/// Strict evidence: a stop word, a marker, or the only pack for a script.
/// Shared words return `None` instead of being credited arbitrarily.
fn classify_evidence(token: &str) -> Option<&'static str> {
    let token = normalize(token);
    if token.is_empty() {
        return None;
    }
    let script = dominant_script(&token);
    if script == ScriptClass::Other {
        return None;
    }
    let candidates: Vec<&'static LanguagePack> =
        PACKS.iter().filter(|pack| pack.script == script).collect();
    if candidates.len() == 1 {
        return candidates.first().map(|pack| pack.code);
    }

    let mut best_score = 0u32;
    let mut best_codes: Vec<&'static str> = Vec::new();
    for candidate in &candidates {
        let mut score = 0u32;
        if candidate.stopwords.contains(&token.as_str()) {
            score += 10;
        }
        for marker in candidate.markers {
            if token.contains(marker) {
                score += 3;
            }
        }
        if score > best_score {
            best_score = score;
            best_codes.clear();
            best_codes.push(candidate.code);
        } else if score == best_score && score > 0 {
            best_codes.push(candidate.code);
        }
    }
    // A word shared by two packs is ambiguous, not evidence for whichever pack
    // happens to be first in the table.
    if best_codes.len() == 1 {
        best_codes.first().copied()
    } else {
        None
    }
}

fn fallback_for(token: &str) -> Option<&'static str> {
    let script = dominant_script(&normalize(token));
    match script {
        ScriptClass::Other => None,
        ScriptClass::Latin => Some("en"),
        ScriptClass::Arabic => Some("ar"),
        ScriptClass::Cyrillic => Some("ru"),
        _ => PACKS
            .iter()
            .find(|pack| pack.script == script)
            .map(|pack| pack.code),
    }
}

/// One classified token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackToken {
    pub text: String,
    pub code: String,
}

/// Classify every token in a line using the line's own unambiguous evidence.
/// Each script is scored separately, so a Bengali word in an English sentence
/// is not forced into English just because Latin tokens outnumber it.
pub fn classify_text(text: &str) -> Vec<PackToken> {
    let raw: Vec<&str> = text
        .split_whitespace()
        .filter(|token| token.chars().any(|ch| ch.is_alphabetic()))
        .collect();
    if raw.is_empty() {
        return Vec::new();
    }

    let mut evidence: BTreeMap<(ScriptClass, &'static str), usize> = BTreeMap::new();
    for token in &raw {
        if let Some(code) = classify_evidence(token) {
            let script = dominant_script(&normalize(token));
            *evidence.entry((script, code)).or_insert(0) += 1;
        }
    }
    let mut dominant: BTreeMap<ScriptClass, (&'static str, usize)> = BTreeMap::new();
    for ((script, code), count) in evidence {
        let entry = dominant.entry(script).or_insert((code, 0));
        if count > entry.1 || (count == entry.1 && code < entry.0) {
            *entry = (code, count);
        }
    }

    raw.into_iter()
        .filter_map(|token| {
            let script = dominant_script(&normalize(token));
            if script == ScriptClass::Other {
                return None;
            }
            let code = classify_evidence(token)
                .or_else(|| dominant.get(&script).map(|(code, _)| *code))
                .or_else(|| fallback_for(token))?;
            Some(PackToken {
                text: token.to_string(),
                code: code.to_string(),
            })
        })
        .collect()
}

/// Token counts per pack.
pub fn summarise(text: &str) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for token in classify_text(text) {
        *out.entry(token.code).or_insert(0) += 1;
    }
    out
}

/// The pack with the most tokens. Ties break alphabetically for determinism.
pub fn dominant_language(text: &str) -> Option<&'static str> {
    let mut summary: Vec<(String, usize)> = summarise(text).into_iter().collect();
    summary.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    let (code, _) = summary.first()?;
    pack(code).map(|pack| pack.code)
}

/// True when `text` uses the pack's script. Used to reject a cross-script
/// candidate before it reaches the UI.
pub fn script_matches(code: &str, text: &str) -> bool {
    pack(code)
        .map(|pack| dominant_script(text) == pack.script)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exactly_twenty_packs_with_unique_codes() {
        assert_eq!(PACKS.len(), 20);
        let mut codes: Vec<&str> = PACKS.iter().map(|pack| pack.code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 20);
    }

    #[test]
    fn scripts_are_recognised() {
        assert_eq!(dominant_script("আমি"), ScriptClass::Bengali);
        assert_eq!(dominant_script("मैं"), ScriptClass::Devanagari);
        assert_eq!(dominant_script("أنا"), ScriptClass::Arabic);
        assert_eq!(dominant_script("я"), ScriptClass::Cyrillic);
        assert_eq!(dominant_script("εγώ"), ScriptClass::Greek);
        assert_eq!(dominant_script("אני"), ScriptClass::Hebrew);
        assert_eq!(dominant_script("நான்"), ScriptClass::Tamil);
        assert_eq!(dominant_script("నేను"), ScriptClass::Telugu);
        assert_eq!(dominant_script("hello"), ScriptClass::Latin);
        assert_eq!(dominant_script("khỏe"), ScriptClass::Latin);
        assert_eq!(dominant_script("123"), ScriptClass::Other);
    }

    #[test]
    fn every_pack_classifies_its_own_sample() {
        let samples = [
            ("en", "the market is open"),
            ("bn", "আমি ভালো আছি"),
            ("es", "el mercado está abierto"),
            ("fr", "le marché est ouvert"),
            ("de", "der Markt ist offen"),
            ("pt", "o mercado está aberto hoje"),
            ("hi", "मैं ठीक हूँ"),
            ("ur", "میں ٹھیک ہوں"),
            ("ar", "أنا بخير"),
            ("ru", "я дома"),
            ("tr", "bir gün çok güzel"),
            ("id", "saya adalah orang indonesia"),
            ("ms", "ini ialah buku yang boleh saya baca"),
            ("fa", "من خوب هستم"),
            ("ta", "நான் நலமாக இருக்கிறேன்"),
            ("te", "నేను బాగున్నాను"),
            ("el", "εγώ είμαι καλά"),
            ("he", "אני בסדר"),
            ("uk", "це є вдома"),
            ("vi", "tôi khỏe"),
        ];
        assert_eq!(samples.len(), 20);
        for (expected, text) in samples {
            assert_eq!(
                dominant_language(text),
                Some(expected),
                "expected {expected} for {text:?}"
            );
        }
    }

    #[test]
    fn code_switch_is_segmented_in_order() {
        let tokens = classify_text("I will call you পরে");
        let codes: Vec<&str> = tokens.iter().map(|token| token.code.as_str()).collect();
        assert_eq!(codes, vec!["en", "en", "en", "en", "bn"]);
    }

    #[test]
    fn unknown_latin_defaults_to_english_and_unknown_scripts_are_ignored() {
        assert_eq!(classify_token("xyzzy"), Some("en"));
        assert_eq!(classify_token("12345"), None);
        assert_eq!(classify_token("—"), None);
    }

    #[test]
    fn script_matching_guards_cross_script_offers() {
        assert!(script_matches("bn", "আমি"));
        assert!(!script_matches("bn", "hello"));
        assert!(script_matches("el", "εγώ"));
        assert!(!script_matches("unknown", "hello"));
    }
}
