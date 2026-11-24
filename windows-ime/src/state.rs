//! The IME's editing buffer.
//!
//! A Bengali IME cannot simply translate each key press in isolation: the
//! same raw characters can compose differently as more arrive (`দ` + `ি` can
//! be typed as `dj` or `d` then `j`), so deleting a keystroke means recomputing
//! the tail. The buffer therefore keeps the raw input and derives the visible
//! text on demand. The buffers are short (one word or one typing run), so
//! replaying them costs little and keeps backspace exact.
//!
//! Avro input is stored as Latin characters and converted phonetically.
//! Bijoy Classic Unicode input is stored as physical keystrokes, because the
//! same Bengali text can come from different layers and only the layout knows
//! the mapping. The historical `UniBijoy` names remain for compatibility.

use lekhok_core::layout;
use lekhok_core::transliterate;

/// Which input method the buffer is recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Avro,
    UniBijoy,
    English,
}

/// One raw Bijoy press: the US key under the finger and its Shift layer.
/// The final Bengali text is not stored because composition depends on what
/// follows, so a backspace can recompute the whole tail.
#[derive(Clone, Copy, Debug)]
struct UniKey {
    key: char,
    shift: bool,
}

/// Raw keystrokes plus the scheme that interprets them.
pub struct InputBuffer {
    scheme: Scheme,
    /// Latin characters for Avro (`a`, `m`, ...).
    avro: String,
    /// Physical Bijoy Classic Unicode keystrokes in typing order.
    unibijoy: Vec<UniKey>,
    /// Raw Unicode text for the English suggestion profile.
    english: String,
}

impl InputBuffer {
    pub fn new(scheme: Scheme) -> Self {
        Self {
            scheme,
            avro: String::new(),
            unibijoy: Vec::new(),
            english: String::new(),
        }
    }

    /// Append one Latin/Avro character. Ignored when the buffer is not in
    /// Avro mode.
    pub fn push_avro(&mut self, ch: char) {
        if self.scheme == Scheme::Avro {
            self.avro.push(ch);
        }
    }

    /// Append one physical Bijoy Classic Unicode keystroke.
    ///
    /// `altgr` remains in the signature for source compatibility, but is
    /// ignored: the classic layout has no AltGr layer. Keys the layout does
    /// not carry are ignored, so they never enter the raw buffer.
    pub fn push_unibijoy(&mut self, key: char, shift: bool, altgr: bool) {
        if self.scheme != Scheme::UniBijoy || altgr {
            return;
        }
        if layout::keystroke(key, shift, false).is_some() {
            self.unibijoy.push(UniKey { key, shift });
        }
    }

    /// Append one English character for the suggestion profile. The live TSF
    /// path keeps its context in `EnglishSuggester`; this buffer exists so the
    /// scheme stays total and can be exercised by the unit tests.
    #[cfg(test)]
    pub fn push_english(&mut self, ch: char) {
        if self.scheme == Scheme::English {
            self.english.push(ch);
        }
    }

    /// Remove the most recent raw keystroke or character. Returns false when
    /// the buffer was already empty.
    pub fn backspace(&mut self) -> bool {
        match self.scheme {
            Scheme::Avro => self.avro.pop().is_some(),
            Scheme::UniBijoy => self.unibijoy.pop().is_some(),
            Scheme::English => self.english.pop().is_some(),
        }
    }

    pub fn clear(&mut self) {
        self.avro.clear();
        self.unibijoy.clear();
        self.english.clear();
    }

    pub fn is_empty(&self) -> bool {
        match self.scheme {
            Scheme::Avro => self.avro.is_empty(),
            Scheme::UniBijoy => self.unibijoy.is_empty(),
            Scheme::English => self.english.is_empty(),
        }
    }

    /// Compute the text the buffer currently represents.
    ///
    /// Avro runs the phonetic transliterator over the whole Latin run.
    /// Bijoy Classic Unicode replays the stored physical keys from the start,
    /// so pre-base signs, conjuncts, reph and phalas recompute exactly after
    /// every Backspace.
    pub fn text(&self) -> String {
        match self.scheme {
            Scheme::Avro => transliterate(&self.avro),
            Scheme::UniBijoy => layout::render_keystrokes(
                self.unibijoy.iter().map(|press| (press.key, press.shift)),
            ),
            Scheme::English => self.english.clone(),
        }
    }

    /// Number of raw keystrokes or characters currently stored.
    pub fn raw_len(&self) -> usize {
        match self.scheme {
            Scheme::Avro => self.avro.chars().count(),
            Scheme::UniBijoy => self.unibijoy.len(),
            Scheme::English => self.english.chars().count(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{InputBuffer, Scheme};

    fn push_keys(buffer: &mut InputBuffer, keys: &str) {
        for key in keys.chars() {
            let (base, shift) = match key {
                '!' => ('1', true),
                '@' => ('2', true),
                '#' => ('3', true),
                '$' => ('4', true),
                '%' => ('5', true),
                '^' => ('6', true),
                '&' => ('7', true),
                '*' => ('8', true),
                '(' => ('9', true),
                ')' => ('0', true),
                '_' => ('-', true),
                '+' => ('=', true),
                '{' => ('[', true),
                '}' => (']', true),
                '|' => ('\\', true),
                ':' => (';', true),
                '"' => ('\'', true),
                '<' => (',', true),
                '>' => ('.', true),
                '?' => ('/', true),
                '~' => ('`', true),
                _ => (key, key.is_ascii_uppercase()),
            };
            buffer.push_unibijoy(base, shift, false);
        }
    }

    fn next_random(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *seed
    }

    #[test]
    fn avro_appends_and_backspaces_by_character() {
        let mut buffer = InputBuffer::new(Scheme::Avro);
        buffer.push_avro('a');
        buffer.push_avro('m');
        buffer.push_avro('i');
        assert_eq!(buffer.raw_len(), 3);
        assert_eq!(buffer.text(), "আমি");

        assert!(buffer.backspace());
        assert_eq!(buffer.raw_len(), 2);
        assert_eq!(buffer.text(), "আম");

        buffer.clear();
        assert!(buffer.is_empty());
        assert_eq!(buffer.raw_len(), 0);
        assert_eq!(buffer.text(), "");
        assert!(!buffer.backspace());
    }

    #[test]
    fn avro_handles_punctuation_and_stays_on_its_scheme() {
        let mut buffer = InputBuffer::new(Scheme::Avro);
        for ch in "k,,".chars() {
            buffer.push_avro(ch);
        }
        let text = buffer.text();
        assert_eq!(buffer.raw_len(), 3);
        assert!(!text.is_empty());
        assert!(
            !text.chars().any(|ch| ch.is_ascii_alphabetic()),
            "Avro output should not be Latin: {text:?}"
        );

        // A Bijoy press must not leak into an Avro buffer.
        buffer.push_unibijoy('j', false, false);
        assert_eq!(buffer.raw_len(), 3);
    }

    #[test]
    fn classic_bijoy_examples_render_exactly() {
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
            ("a", "ৃ"),
            ("A", "র্"),
            ("z", "্র"),
            ("Z", "্য"),
            ("1234567890", "১২৩৪৫৬৭৮৯০"),
        ];
        for (keys, expected) in cases {
            let mut buffer = InputBuffer::new(Scheme::UniBijoy);
            push_keys(&mut buffer, keys);
            assert_eq!(buffer.raw_len(), keys.chars().count(), "keys {keys:?}");
            assert_eq!(buffer.text(), expected, "keys {keys:?}");
            assert!(!buffer.text().chars().any(|ch| ch.is_ascii_alphabetic()));
        }

        let mut buffer = InputBuffer::new(Scheme::UniBijoy);
        buffer.push_unibijoy('\\', false, false);
        assert_eq!(buffer.text(), "ৎ");
        buffer.clear();
        buffer.push_unibijoy('\\', true, false);
        assert_eq!(buffer.text(), "ঃ");
        buffer.clear();
        buffer.push_unibijoy('7', true, false);
        assert_eq!(buffer.text(), "ঁ");
        buffer.clear();
        push_keys(&mut buffer, "j,.;:'[]{}-_=+/?");
        assert_eq!(buffer.text(), "ক,.;:'[]{}-_=+/?");
    }

    #[test]
    fn pending_prebase_signs_own_a_nonempty_raw_buffer() {
        for (sign, word) in [('d', "কি"), ('c', "কে"), ('C', "কৈ")] {
            let mut buffer = InputBuffer::new(Scheme::UniBijoy);
            buffer.push_unibijoy(sign, sign.is_ascii_uppercase(), false);
            assert_eq!(buffer.raw_len(), 1);
            assert!(!buffer.is_empty(), "the TSF must keep composing");
            assert_eq!(buffer.text(), "", "pending sign {sign} must not render");

            buffer.push_unibijoy('j', false, false);
            assert_eq!(buffer.text(), word);
            assert!(buffer.backspace());
            assert_eq!(buffer.raw_len(), 1);
            assert!(!buffer.is_empty());
            assert_eq!(buffer.text(), "");
            assert!(buffer.backspace());
            assert!(buffer.is_empty());
            assert_eq!(buffer.text(), "");
        }
    }

    #[test]
    fn lone_conversion_key_also_keeps_the_raw_composition() {
        let mut buffer = InputBuffer::new(Scheme::UniBijoy);
        buffer.push_unibijoy('g', false, false);
        assert_eq!(buffer.raw_len(), 1);
        assert!(!buffer.is_empty());
        assert_eq!(buffer.text(), "");
        buffer.push_unibijoy('f', false, false);
        assert_eq!(buffer.text(), "আ");
    }

    #[test]
    fn backspace_recomputes_every_raw_prefix_exactly() {
        const KEYS: &[u8] = b"djcgfsaxzQNCX\\APWV197,./";
        let mut seed = 0xB1_0091;
        let mut buffer = InputBuffer::new(Scheme::UniBijoy);
        let mut snapshots = vec![String::new()];
        for _ in 0..512 {
            let key = KEYS[next_random(&mut seed) as usize % KEYS.len()] as char;
            buffer.push_unibijoy(key, key.is_ascii_uppercase(), false);
            let text = buffer.text();
            assert!(!text.chars().any(|ch| ch.is_ascii_alphabetic()));
            snapshots.push(text);
        }
        assert_eq!(buffer.raw_len(), 512);
        for expected in snapshots.iter().rev().skip(1) {
            assert!(buffer.backspace());
            assert_eq!(&buffer.text(), expected);
        }
        assert!(buffer.is_empty());
        assert!(!buffer.backspace());
    }

    #[test]
    fn altgr_is_ignored_by_the_classic_buffer() {
        let mut buffer = InputBuffer::new(Scheme::UniBijoy);
        buffer.push_unibijoy('s', false, true);
        buffer.push_unibijoy('s', true, true);
        buffer.push_unibijoy('j', false, true);
        assert!(buffer.is_empty());
        assert_eq!(buffer.raw_len(), 0);
        assert_eq!(buffer.text(), "");
    }

    #[test]
    fn english_buffer_is_literal_context() {
        let mut buffer = InputBuffer::new(Scheme::English);
        buffer.push_english('h');
        buffer.push_english('i');
        assert_eq!(buffer.text(), "hi");
        assert_eq!(buffer.raw_len(), 2);
        assert!(buffer.backspace());
        assert_eq!(buffer.text(), "h");
        buffer.clear();
        assert!(buffer.is_empty());
    }

    #[test]
    fn long_random_buffers_do_not_panic_or_leak_latin() {
        const KEYS: &[u8] = b"djcgfsaxzQNCX\\APWV197,./";
        let mut seed = 0x51_A7_2026;
        let mut buffer = InputBuffer::new(Scheme::UniBijoy);
        for index in 0..4096 {
            let key = KEYS[next_random(&mut seed) as usize % KEYS.len()] as char;
            buffer.push_unibijoy(key, key.is_ascii_uppercase(), false);
            if index % 97 == 0 {
                let text = buffer.text();
                assert!(!text.chars().any(|ch| ch.is_ascii_alphabetic()));
            }
        }
        assert_eq!(buffer.raw_len(), 4096);
        let text = buffer.text();
        assert!(!text.chars().any(|ch| ch.is_ascii_alphabetic()));
        while buffer.backspace() {}
        assert!(buffer.is_empty());
        assert_eq!(buffer.text(), "");
    }
}
