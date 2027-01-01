//! Bijoy Classic Unicode — the positional Bangla keyboard layout.
//!
//! A positional layout does not care how a word is pronounced: every physical
//! key carries one Bengali letter, exactly as on the printed Bijoy boards that
//! typists learn by muscle memory. `d` is the pre-base `ি` sign and `j` is ক,
//! so `dj` is কি. Shift carries the second letter of a key (`k`), and the
//! conversion key `g` turns vowel signs into independent vowels (`gf` is আ).
//!
//! The persisted setting and TSF profile still use the historical name
//! `unibijoy`. That identifier is intentionally unchanged; the behavior behind
//! it is the classic Bijoy Unicode layout. There is no AltGr layer: Ctrl and
//! Alt shortcuts belong to the application.
//!
//! Everything here is pure and offline; no text leaves the process.

/// One physical key: the Bengali text produced in each layer.
///
/// The AltGr fields remain in the public shape for source compatibility with
/// shells that display the table. Classic Bijoy Unicode leaves both empty.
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

/// The classic Bijoy Unicode layout on a US QWERTY keyboard.
///
/// Digits produce Bengali digits. Shifted digit symbols follow the Bijoy
/// Unicode chart, including ৳, ÷, ঁ and ×. Ordinary punctuation keeps its
/// familiar Latin form so commas, brackets and sentence delimiters remain
/// usable without leaving the layout.
pub fn lookup(key_ch: char) -> Option<Key> {
    let key_ch = key_ch.to_ascii_lowercase();
    Some(match key_ch {
        '`' => key("\u{200c}", "\u{200c}"), // ZWNJ on both layers
        '1' => key("১", "!"),
        '2' => key("২", "@"),
        '3' => key("৩", "#"),
        '4' => key("৪", "৳"),
        '5' => key("৫", "%"),
        '6' => key("৬", "÷"),
        '7' => key("৭", "ঁ"),
        '8' => key("৮", "×"),
        '9' => key("৯", "("),
        '0' => key("০", ")"),
        '-' => key("-", "_"),
        '=' => key("=", "+"),
        'q' => key("ঙ", "ং"),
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
        '\\' => key("ৎ", "ঃ"),
        'a' => key("ৃ", "র্"),
        's' => key("ু", "ূ"),
        'd' => key("ি", "ী"),
        'f' => key("া", "অ"),
        'g' => key("্", "।"),
        'h' => key("ব", "ভ"),
        'j' => key("ক", "খ"),
        'k' => key("ত", "থ"),
        'l' => key("দ", "ধ"),
        ';' => key(";", ":"),
        '\'' => key("'", "\""),
        'z' => key("্র", "্য"),
        'x' => key("ও", "ৗ"),
        'c' => key("ে", "ৈ"),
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

/// The text a single physical key produces.
///
/// `key_ch` is the US character under the finger (`j`, `,`, `1`). `shift`
/// selects the upper layer. `altgr` is accepted for source compatibility but
/// always returns `None`: classic Bijoy Unicode has no AltGr layer.
pub fn keystroke(key_ch: char, shift: bool, altgr: bool) -> Option<&'static str> {
    if altgr {
        return None;
    }
    let entry = lookup(key_ch)?;
    let text = if shift { entry.shift } else { entry.normal };
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

const HASANT: char = '\u{09cd}';
const REPH: &str = "র্";
const RA_PHALA: &str = "্র";
const YA_PHALA: &str = "্য";

#[derive(Debug, Default)]
struct Cluster {
    /// Base consonant(s), including any hasant and following consonant.
    base: String,
    /// Reph is stored separately because Unicode writes it before the cluster.
    reph: bool,
    /// A pre-base sign waiting for this consonant when it was typed first.
    pre: Option<char>,
    /// Signs typed after the consonant, in typing order.
    post: String,
}

impl Cluster {
    fn ends_with_hasant(&self) -> bool {
        self.base.ends_with(HASANT)
    }

    fn render(&self) -> String {
        let (pre, post) = normalize_marks(self.pre, &self.post);
        let base = self.base.replace("র্য", "র\u{200d}্য");
        let mut out = String::with_capacity(base.len() + post.len() + 8);
        if self.reph {
            out.push_str(REPH);
        }
        out.push_str(&base);
        // Pre-base signs are typed before the consonant, but Unicode stores
        // them after it: `dj` is ক + ি, not ি + ক.
        if let Some(pre) = pre {
            out.push(pre);
        }
        out.push_str(&post);
        out
    }
}

/// Fold the two-part o-kar/au-kar input into its single Unicode sign.
fn normalize_marks(pre: Option<char>, post: &str) -> (Option<char>, String) {
    let mut post_out = String::with_capacity(post.len());
    for ch in post.chars() {
        match (post_out.chars().last(), ch) {
            (Some('ে'), 'া') => {
                post_out.pop();
                post_out.push('ো');
            }
            (Some('ে' | 'ৈ'), 'ৗ') => {
                post_out.pop();
                post_out.push('ৌ');
            }
            (Some('ৈ'), 'া') => {
                post_out.pop();
                post_out.push('ৌ');
            }
            _ => post_out.push(ch),
        }
    }

    let mut pre = pre;
    if let Some(first) = post_out.chars().next() {
        let replacement = match (pre, first) {
            (Some('ে'), 'া') => Some('ো'),
            (Some('ে' | 'ৈ'), 'ৗ') => Some('ৌ'),
            (Some('ৈ'), 'া') => Some('ৌ'),
            _ => None,
        };
        if let Some(replacement) = replacement {
            post_out.replace_range(..first.len_utf8(), &replacement.to_string());
            pre = None;
        }
    }
    (pre, post_out)
}

/// Replay physical keys into Bengali text.
///
/// The composer keeps the current consonant cluster open so a following `g`
/// can join it to another consonant. A pre-base sign is always held for the
/// consonant that follows it, even when an earlier cluster is still open:
/// `d` `n` must render স + ি, never ব + া + ি + স. When the run ends or a
/// post-base mark arrives first, the pending sign falls back to the open
/// consonant, so `n` `d` also renders সি.
#[derive(Debug, Default)]
struct Composer {
    output: String,
    cluster: Option<Cluster>,
    pending_pre: Option<char>,
    pending_hasant: bool,
}

impl Composer {
    fn flush_cluster(&mut self) {
        if let Some(cluster) = self.cluster.take() {
            self.output.push_str(&cluster.render());
        }
    }

    /// Commit a pre-base sign that was waiting for a consonant but is no
    /// longer followed by one. With an open cluster the sign belongs to that
    /// cluster; otherwise it is emitted as literal text.
    fn attach_pending_pre(&mut self) {
        let Some(pre) = self.pending_pre.take() else {
            return;
        };
        if let Some(cluster) = self.cluster.as_mut() {
            cluster.post.push(pre);
        } else {
            self.output.push(pre);
        }
    }

    fn push_literal(&mut self, text: &str) {
        self.attach_pending_pre();
        self.flush_cluster();
        self.pending_hasant = false;
        self.output.push_str(text);
    }

    fn remove_pending_hasant(&mut self) {
        if let Some(cluster) = self.cluster.as_mut() {
            if cluster.ends_with_hasant() {
                cluster.base.pop();
                if cluster.base.is_empty() {
                    self.cluster = None;
                }
            }
        }
        self.pending_pre = None;
        self.pending_hasant = false;
    }

    fn independent_vowel(&mut self, text: &str) {
        self.remove_pending_hasant();
        self.push_literal(text);
    }

    fn push_hasant(&mut self) {
        if let Some(cluster) = self.cluster.as_mut() {
            if !cluster.ends_with_hasant() {
                cluster.base.push(HASANT);
            }
        }
        self.pending_hasant = true;
    }

    fn push_prebase(&mut self, ch: char) {
        if self.pending_hasant {
            let vowel = match ch {
                'ি' => "ই",
                'ী' => "ঈ",
                'ু' => "উ",
                'ূ' => "ঊ",
                'ৃ' => "ঋ",
                'ে' => "এ",
                'ৈ' => "ঐ",
                'ো' => "ও",
                'ৌ' => "ঔ",
                _ => unreachable!("only Bengali vowel signs reach push_prebase"),
            };
            self.independent_vowel(vowel);
            return;
        }
        // New UniBijoy is typed in visual order: the sign comes before the
        // consonant it shapes. Keep it pending even if an earlier cluster is
        // still open, otherwise `...f d n` corrupts into `...বািস`.
        if self.pending_pre.is_some() {
            self.attach_pending_pre();
        }
        self.pending_pre = Some(ch);
    }

    fn push_consonant(&mut self, text: &str) {
        let pending_pre = self.pending_pre.take();
        let joins_previous = self.cluster.as_ref().is_some_and(Cluster::ends_with_hasant);
        if joins_previous {
            let cluster = self
                .cluster
                .as_mut()
                .expect("joining cluster checked above");
            cluster.base.push_str(text);
            if let Some(pre) = pending_pre {
                if cluster.pre.is_none() {
                    cluster.pre = Some(pre);
                } else {
                    cluster.post.push(pre);
                }
            }
        } else {
            self.flush_cluster();
            self.cluster = Some(Cluster {
                base: text.to_string(),
                pre: pending_pre,
                ..Cluster::default()
            });
        }
        self.pending_hasant = false;
    }

    fn push_phala(&mut self, text: &str) {
        self.attach_pending_pre();
        if let Some(cluster) = self.cluster.as_mut() {
            if !cluster.ends_with_hasant() {
                cluster.base.push(HASANT);
            }
            // RA_PHALA/YA_PHALA include their own hasant for standalone use.
            // The cluster already has one, so append only the consonant.
            cluster
                .base
                .push_str(if text == RA_PHALA { "র" } else { "য" });
            self.pending_hasant = false;
        } else {
            self.push_literal(text);
        }
    }

    fn push_reph(&mut self) {
        self.attach_pending_pre();
        if let Some(cluster) = self.cluster.as_mut() {
            cluster.reph = true;
            self.pending_hasant = false;
        } else {
            self.push_literal(REPH);
        }
    }

    fn push_post_mark(&mut self, text: &str) {
        self.attach_pending_pre();
        if let Some(cluster) = self.cluster.as_mut() {
            cluster.post.push_str(text);
            self.pending_hasant = false;
        } else {
            self.push_literal(text);
        }
    }

    fn push(&mut self, text: &'static str) {
        if text == "্" {
            self.push_hasant();
            return;
        }
        if matches!(text, "ি" | "ে" | "ৈ" | "ো" | "ৌ") {
            // Pre-base signs are typed before the consonant they shape. The
            // old board emits ো/ৌ directly on x, so include them here too.
            self.push_prebase(text.chars().next().expect("non-empty key text"));
            return;
        }

        if self.pending_hasant {
            let vowel = match text {
                "া" | "অ" => Some("আ"),
                "ি" => Some("ই"),
                "ী" => Some("ঈ"),
                "ু" => Some("উ"),
                "ূ" => Some("ঊ"),
                "ৃ" => Some("ঋ"),
                "ে" => Some("এ"),
                "ৈ" => Some("ঐ"),
                "ো" => Some("ও"),
                "ৗ" => Some("ঔ"),
                "।" => Some("॥"),
                _ => None,
            };
            if let Some(vowel) = vowel {
                self.independent_vowel(vowel);
                return;
            }
        }

        match text {
            "অ" | "ও" => self.push_literal(text),
            "্র" => self.push_phala(RA_PHALA),
            "্য" => self.push_phala(YA_PHALA),
            "র্" => self.push_reph(),
            "া" | "ী" | "ু" | "ূ" | "ৃ" | "ৗ" => self.push_post_mark(text),
            "ং" | "ঃ" | "ঁ" => self.push_post_mark(text),
            _ if is_consonant(text) => self.push_consonant(text),
            _ => self.push_literal(text),
        }
    }

    fn finish(mut self) -> String {
        // A sign with no following consonant belongs to the open cluster, so
        // `jd` at the end of a run still renders কি. A lone sign with no
        // cluster deliberately renders nothing; its raw key still owns an
        // active composition.
        if self.cluster.is_some() {
            self.attach_pending_pre();
        }
        self.flush_cluster();
        self.output
    }
}

fn is_consonant(text: &str) -> bool {
    let mut chars = text.chars();
    let Some(ch) = chars.next() else {
        return false;
    };
    if !matches!(ch, '\u{0995}'..='\u{09b9}' | '\u{09dc}'..='\u{09df}') {
        return false;
    }
    // The table may store a nukta letter either precomposed (য়) or as
    // base + U+09BC (য + ়). Both are one consonant for composition.
    match chars.next() {
        None => true,
        Some('\u{09bc}') => chars.next().is_none(),
        Some(_) => false,
    }
}

/// Replay physical `(US key, shift)` presses in order.
///
/// This is the pure counterpart of the TSF editing buffer. It always starts
/// from the raw keystrokes, so deleting one press recomputes the same text as
/// typing the remaining prefix from scratch.
pub fn render_keystrokes<'a>(keys: impl IntoIterator<Item = (char, bool)>) -> String {
    let mut composer = Composer::default();
    for (key, shift) in keys {
        if let Some(mapped) = keystroke(key, shift, false) {
            composer.push(mapped);
        }
    }
    composer.finish()
}

/// Low-level composition repairs retained for shells that use them directly.
/// The full classic composer above handles pre-base ordering and o-kar input.
const COMPOSE: &[(&str, &str)] = &[
    ("র\u{200d}্যো", "র্যো"),
    ("র্য", "র\u{200d}্য"),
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

/// Apply a low-level composition repair to the end of `text`.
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

/// Convert a string of US key characters to Bijoy Classic Unicode.
///
/// ASCII uppercase selects Shift. Characters the layout does not carry pass
/// through unchanged, which keeps spaces and literal text usable in the
/// playground converter.
pub fn convert(text: &str) -> String {
    let mut composer = Composer::default();
    for ch in text.chars() {
        let shift = ch.is_ascii_uppercase();
        match keystroke(ch, shift, false) {
            Some(mapped) => composer.push(mapped),
            None => composer.push_literal(&ch.to_string()),
        }
    }
    composer.finish()
}

/// The historical UniBijoy board, kept as it shipped before the Bijoy Classic
/// Unicode rewrite: the original four-layer key chart (including `x` o-kar
/// and AltGr independent vowels) with the shared sign-first composer so a
/// pre-base sign typed before its consonant binds to that consonant.
///
/// It is a separate module so the persisted `unibijoy` value keeps its
/// Classic key chart while the floating bar can offer the original
/// four-layer board as `unibijoy_old`.
pub mod old {
    /// One physical key: the Bengali text produced in each of the four layers.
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

    /// The original UniBijoy chart on a US QWERTY keyboard. `x` is the o-kar,
    /// not the independent ও; digits follow the printed chart.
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

    /// The text a single physical key produces. `altgr` is the Ctrl+Alt layer.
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

    /// Composition repairs, in the order the board applies them.
    const COMPOSE: &[(&str, &str)] = &[
        ("র\u{200d}্যো", "র্যো"),
        ("র্য", "র\u{200d}্য"),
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

    pub fn compose_rules() -> &'static [(&'static str, &'static str)] {
        COMPOSE
    }

    /// Apply the first composition rule that matches the end of `text`.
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

    /// Type US key characters in the historical board. Uppercase selects Shift;
    /// characters the board does not carry pass through unchanged.
    pub fn convert(text: &str) -> String {
        let mut composer = super::Composer::default();
        for ch in text.chars() {
            let shift = ch.is_ascii_uppercase();
            match lookup(ch) {
                Some(_) => {
                    if let Some(mapped) = keystroke(ch, shift, false) {
                        composer.push(mapped);
                    }
                }
                None => composer.push_literal(&ch.to_string()),
            }
        }
        composer.finish()
    }

    /// Replay raw `(key, shift, altgr)` presses through the shared sign-first
    /// composer. Pre-base signs typed before a consonant bind to that consonant
    /// (`d` `j` = কি; `... u d Y ...` keeps জ + ছি, not জি + ছ); a trailing
    /// sign still attaches to the open cluster (`j` `d` = কি).
    pub fn render_keystrokes<'a>(keys: impl IntoIterator<Item = (char, bool, bool)>) -> String {
        let mut composer = super::Composer::default();
        for (key, shift, altgr) in keys {
            if let Some(mapped) = keystroke(key, shift, altgr) {
                composer.push(mapped);
            }
        }
        composer.finish()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn historical_keys_carry_bengali_letters() {
            assert_eq!(keystroke('j', false, false), Some("ক"));
            assert_eq!(keystroke('k', false, false), Some("ত"));
            assert_eq!(keystroke('d', false, false), Some("ি"));
            assert_eq!(keystroke('a', false, false), Some("ৃ"));
            assert_eq!(keystroke('x', false, false), Some("ো"));
            assert_eq!(keystroke('2', true, false), Some("ঁ"));
            assert_eq!(keystroke('6', true, false), Some("ঃ"));
        }

        #[test]
        fn shift_and_altgr_keep_their_layers() {
            assert_eq!(keystroke('s', true, false), Some("ূ"));
            assert_eq!(keystroke('d', true, false), Some("ী"));
            assert_eq!(keystroke('d', false, true), Some("ই"));
            assert_eq!(keystroke('d', true, true), Some("ঈ"));
            assert_eq!(keystroke('x', false, true), Some("ও"));
            assert_eq!(keystroke('x', true, true), Some("ঔ"));
            assert_eq!(keystroke('j', false, true), None);
        }

        #[test]
        fn historical_chart_matches_original_four_layers() {
            assert_eq!(keystroke('q', false, false), Some("ং"));
            assert_eq!(keystroke('q', true, false), Some("ঙ"));
            assert_eq!(keystroke('\\', false, false), Some("ৱ"));
            assert_eq!(keystroke('\\', true, false), Some("ৰ"));
            assert_eq!(keystroke('x', false, false), Some("ো"));
            assert_eq!(keystroke('x', true, false), Some("ৌ"));
            assert_eq!(keystroke('x', false, true), Some("ও"));
            assert_eq!(keystroke('x', true, true), Some("ঔ"));
            assert_eq!(keystroke('a', false, true), Some("ঋ"));
            assert_eq!(keystroke('a', false, false), Some("ৃ"));
        }

        #[test]
        fn sign_first_prebase_signs_bind_to_the_following_consonant() {
            assert_eq!(convert("jd"), "কি");
            assert_eq!(convert("dj"), "কি");
            assert_eq!(convert("cj"), "কে");
            assert_eq!(convert("Cj"), "কৈ");
            assert_eq!(convert("xj"), "কো");
            assert_eq!(convert("Xj"), "কৌ");
            assert_eq!(convert("jx"), "কো");
            assert_eq!(convert("123"), "১২৩");
            assert_eq!(convert("HfVhfdn icWcY"), "ভালবাসি হয়েছে");
            assert_eq!(convert("JsudYVfm"), "খুজছিলাম");
            assert_eq!(
                render_keystrokes([
                    ('j', true, false),
                    ('s', false, false),
                    ('u', false, false),
                    ('d', false, false),
                    ('y', true, false),
                    ('v', true, false),
                    ('f', false, false),
                    ('m', false, false),
                ]),
                "খুজছিলাম"
            );
        }

        #[test]
        fn hasant_plus_vowel_sign_composes_to_the_vowel() {
            assert_eq!(convert("jgf"), "কআ");
            assert_eq!(convert("gd"), "ই");
        }

        #[test]
        fn ya_phala_keeps_its_joiner() {
            assert_eq!(convert("vZ"), "র\u{200d}্য");
            assert_eq!(keystroke('z', false, false), Some("্র"));
        }

        #[test]
        fn raw_keys_use_shift_and_altgr() {
            assert_eq!(
                render_keystrokes([
                    ('j', false, false),
                    ('d', false, false),
                    (' ', false, false),
                ]),
                "কি"
            );
            assert_eq!(render_keystrokes([('s', false, true)]), "উ");
            assert_eq!(render_keystrokes([('h', true, false)]), "ভ");
        }

        #[test]
        fn unlisted_characters_pass_through() {
            assert_eq!(convert("hi!"), "বহ!");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::BengaliScheme;

    fn render(keys: &str) -> String {
        render_keystrokes(keys.chars().map(|ch| (ch, ch.is_ascii_uppercase())))
    }

    #[test]
    fn classic_key_layers_match_bijoy() {
        let expected = [
            ('q', "ঙ", "ং"),
            ('w', "য", "য়"),
            ('e', "ড", "ঢ"),
            ('r', "প", "ফ"),
            ('t', "ট", "ঠ"),
            ('y', "চ", "ছ"),
            ('u', "জ", "ঝ"),
            ('i', "হ", "ঞ"),
            ('o', "গ", "ঘ"),
            ('p', "ড়", "ঢ়"),
            ('\\', "ৎ", "ঃ"),
            ('a', "ৃ", "র্"),
            ('s', "ু", "ূ"),
            ('d', "ি", "ী"),
            ('f', "া", "অ"),
            ('g', "্", "।"),
            ('h', "ব", "ভ"),
            ('j', "ক", "খ"),
            ('k', "ত", "থ"),
            ('l', "দ", "ধ"),
            ('z', "্র", "্য"),
            ('x', "ও", "ৗ"),
            ('c', "ে", "ৈ"),
            ('v', "র", "ল"),
            ('b', "ন", "ণ"),
            ('n', "স", "ষ"),
            ('m', "ম", "শ"),
        ];
        for (key, normal, shift) in expected {
            assert_eq!(keystroke(key, false, false), Some(normal), "key {key}");
            assert_eq!(
                keystroke(key.to_ascii_uppercase(), true, false),
                Some(shift),
                "Shift+{key}"
            );
        }
        assert_eq!(keystroke('7', true, false), Some("ঁ"));
    }

    #[test]
    fn required_classic_examples_render_exactly() {
        let cases = [
            ("dj", "কি"),
            ("cj", "কে"),
            ("Cj", "কৈ"),
            ("cjf", "কো"),
            ("cjX", "কৌ"),
            ("gf", "আ"),
            ("gd", "ই"),
            ("gs", "উ"),
            ("gc", "এ"),
            ("gX", "ঔ"),
            ("F", "অ"),
            ("x", "ও"),
            ("jgk", "ক্ত"),
            ("qgj", "ঙ্ক"),
            ("jgNgm", "ক্ষ্ম"),
            ("jQ", "কং"),
            ("p", "ড়"),
            ("P", "ঢ়"),
            ("w", "য"),
            ("W", "য়"),
            ("v", "র"),
            ("V", "ল"),
            ("\\", "ৎ"),
            ("a", "ৃ"),
            ("z", "্র"),
        ];
        for (keys, expected) in cases {
            assert_eq!(render(keys), expected, "keys {keys:?}");
            assert_eq!(convert(keys), expected, "convert {keys:?}");
        }
        assert_eq!(render("A"), "র্");
        assert_eq!(render("Z"), "্য");
        assert_eq!(render_keystrokes([('\\', true)]), "ঃ");
        assert_eq!(render_keystrokes([('7', true)]), "ঁ");
    }

    #[test]
    fn prebase_signs_wait_then_follow_the_consonant_in_unicode() {
        for (sign, expected) in [('d', "কি"), ('c', "কে"), ('C', "কৈ")] {
            let keys = [sign, 'j'];
            assert_eq!(render_keystrokes([(sign, false)]), "");
            assert_eq!(
                render_keystrokes(keys.map(|key| (key, key.is_ascii_uppercase()))),
                expected
            );
        }
        assert_eq!(render("djgk"), "ক্তি");
        assert_eq!(render("cjgkf"), "ক্তো");
        assert_eq!(render("CjgNgm"), "ক্ষ্মৈ");
    }

    #[test]
    fn prebase_signs_bind_to_the_next_consonant_mid_word() {
        // Reported regression: a sign typed after an open vowel used to attach
        // to the previous cluster, producing বািস / হেয়ছে instead of
        // বাসি / হয়েছে.
        assert_eq!(render("HfVhfdn"), "ভালবাসি");
        assert_eq!(render("icWcY"), "হয়েছে");
        assert_eq!(convert("HfVhfdn icWcY"), "ভালবাসি হয়েছে");
        // At the end of a run the sign still belongs to the open consonant.
        assert_eq!(render("nd"), "সি");
    }

    #[test]
    fn traditional_postbase_order_remains_compatible() {
        assert_eq!(render("jd"), "কি");
        assert_eq!(render("jc"), "কে");
        assert_eq!(render("jC"), "কৈ");
        assert_eq!(render("jcf"), "কো");
        assert_eq!(render("jCX"), "কৌ");
    }

    #[test]
    fn independent_vowels_and_dari_use_the_conversion_key() {
        let cases = [
            ("gf", "আ"),
            ("gF", "আ"),
            ("gd", "ই"),
            ("gD", "ঈ"),
            ("gs", "উ"),
            ("gS", "ঊ"),
            ("ga", "ঋ"),
            ("gc", "এ"),
            ("gC", "ঐ"),
            ("gx", "ও"),
            ("gX", "ঔ"),
            ("G", "।"),
            ("gG", "॥"),
        ];
        for (keys, expected) in cases {
            assert_eq!(render(keys), expected, "keys {keys:?}");
        }
        assert_eq!(render("jgf"), "কআ");
    }

    #[test]
    fn conjuncts_reph_and_phalas_compose_in_unicode_order() {
        assert_eq!(render("jgk"), "ক্ত");
        assert_eq!(render("qgj"), "ঙ্ক");
        assert_eq!(render("qgo"), "ঙ্গ");
        assert_eq!(render("ogL"), "গ্ধ");
        assert_eq!(render("jgN"), "ক্ষ");
        assert_eq!(render("jgNgm"), "ক্ষ্ম");
        assert_eq!(render("jz"), "ক্র");
        assert_eq!(render("jZ"), "ক্য");
        assert_eq!(render("jzz"), "ক্র্র");
        assert_eq!(render("vZ"), "র\u{200d}্য");
        assert_eq!(render("jA"), "র্ক");
        assert_eq!(render("jgkA"), "র্ক্ত");
        assert_eq!(render("A"), "র্");
        assert_eq!(render("djA"), "র্কি");
    }

    #[test]
    fn digits_and_punctuation_follow_the_classic_chart() {
        assert_eq!(convert("1234567890"), "১২৩৪৫৬৭৮৯০");
        assert_eq!(keystroke('4', true, false), Some("৳"));
        assert_eq!(keystroke('6', true, false), Some("÷"));
        assert_eq!(keystroke('7', true, false), Some("ঁ"));
        assert_eq!(keystroke('8', true, false), Some("×"));
        assert_eq!(convert("!@#৳%÷ঁ×()"), "!@#৳%÷ঁ×()");
        assert_eq!(convert("j,.;:'[]{}-_=+/?"), "ক,.;:'[]{}-_=+/?");
        assert_eq!(convert("jG"), "ক।");
        assert_eq!(convert("gG"), "॥");
        assert_eq!(convert("`"), "\u{200c}");
        assert_eq!(convert("hi!"), "বহ!");
    }

    #[test]
    fn classic_layout_has_no_altgr_layer() {
        for key in "1234567890qwertyuiop[]\\asdfghjkl;'zxcvbnm,./`".chars() {
            assert_eq!(keystroke(key, false, true), None, "AltGr+{key}");
            assert_eq!(keystroke(key, true, true), None, "AltGr+Shift+{key}");
            let entry = lookup(key).expect("listed classic key");
            assert!(entry.altgr.is_empty());
            assert!(entry.altgr_shift.is_empty());
        }
    }

    #[test]
    fn persisted_unibijoy_value_is_unchanged() {
        let value = serde_json::to_value(BengaliScheme::UniBijoy).unwrap();
        assert_eq!(value, "unibijoy");
        let scheme: BengaliScheme = serde_json::from_value(value).unwrap();
        assert_eq!(scheme, BengaliScheme::UniBijoy);

        let old = serde_json::to_value(BengaliScheme::UniBijoyOld).unwrap();
        assert_eq!(old, "unibijoy_old");
        let scheme: BengaliScheme = serde_json::from_value(old).unwrap();
        assert_eq!(scheme, BengaliScheme::UniBijoyOld);
    }

    #[test]
    fn mapped_letters_and_digits_never_leak_latin() {
        let keys = "1234567890qwertyuiop[]\\asdfghjkl;'zxcvbnm,./`\
                    QWERTYUIOPASDFGHJKLZXCVBNM";
        let text = convert(keys);
        assert!(
            !text.chars().any(|ch| ch.is_ascii_alphabetic()),
            "Latin leaked from classic layout: {text:?}"
        );
    }

    fn next_random(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *seed
    }

    #[test]
    fn long_random_buffers_recompose_exactly_after_every_backspace() {
        const KEYS: &[u8] = b"jgkqdcfCsaxzvwpWVQ\\AZ176,./[]";
        let mut seed = 0xB1_0091;
        let keys: Vec<(char, bool)> = (0..1024)
            .map(|_| {
                let key = KEYS[next_random(&mut seed) as usize % KEYS.len()] as char;
                (key, key.is_ascii_uppercase())
            })
            .collect();
        let mut prefixes = Vec::with_capacity(keys.len() + 1);
        prefixes.push(render_keystrokes(std::iter::empty()));
        for length in 1..=keys.len() {
            let text = render_keystrokes(keys[..length].iter().copied());
            assert!(!text.chars().any(|ch| ch.is_ascii_alphabetic()));
            prefixes.push(text);
        }
        for length in (0..keys.len()).rev() {
            assert_eq!(
                render_keystrokes(keys[..length].iter().copied()),
                prefixes[length],
                "prefix length {length}"
            );
        }
    }

    #[test]
    fn very_long_random_buffer_is_bounded_and_panic_free() {
        let keys = b"djcgfsaxzQNCX\\APWV197,./";
        let mut seed = 0x51_A7_2026;
        let text = render_keystrokes((0..10_000).map(|_| {
            let key = keys[next_random(&mut seed) as usize % keys.len()] as char;
            (key, key.is_ascii_uppercase())
        }));
        assert!(!text.chars().any(|ch| ch.is_ascii_alphabetic()));
        assert!(text.chars().count() <= 50_000);
    }
}
