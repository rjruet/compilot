//! The IME's editing buffer.
//!
//! A Bengali IME cannot simply translate each key press in isolation: the
//! same raw characters can compose differently as more arrive (`ক` + `্` +
//! `া` becomes `আ`), so deleting a keystroke means recomputing the tail. The
//! buffer therefore keeps the raw input and derives the visible text on
//! demand. The buffers are short (one word or one typing run), so replaying
//! them costs little and keeps backspace exact.
//!
//! Avro input is stored as Latin characters and converted phonetically.
//! UniBijoy input is stored as physical keystrokes, because the same Bengali
//! text can come from different layers and only the layout knows the mapping.

use lekhok_core::layout;
use lekhok_core::transliterate;

/// Which input method the buffer is recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Avro,
    UniBijoy,
    English,
}

/// One raw UniBijoy press: the US key under the finger and its modifiers.
/// The final Bengali text is not stored because composition depends on what
/// follows, so a backspace can recompute the whole tail.
#[derive(Clone, Copy, Debug)]
struct UniKey {
    key: char,
    shift: bool,
    altgr: bool,
}

/// Raw keystrokes plus the scheme that interprets them.
pub struct InputBuffer {
    scheme: Scheme,
    /// Latin characters for Avro (`a`, `m`, ...).
    avro: String,
    /// Physical UniBijoy keystrokes in typing order.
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

    /// Append one physical UniBijoy keystroke. Keys the layout does not carry
    /// in that layer are ignored, so they never enter the raw buffer.
    pub fn push_unibijoy(&mut self, key: char, shift: bool, altgr: bool) {
        if self.scheme != Scheme::UniBijoy {
            return;
        }
        if layout::keystroke(key, shift, altgr).is_some() {
            self.unibijoy.push(UniKey { key, shift, altgr });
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
    /// UniBijoy replays the stored keystrokes in order and applies the
    /// layout's composition rules after each one, mirroring
    /// [`layout::convert`] while starting from physical keys.
    pub fn text(&self) -> String {
        match self.scheme {
            Scheme::Avro => transliterate(&self.avro),
            Scheme::UniBijoy => {
                let mut out = String::with_capacity(self.unibijoy.len() * 3);
                for press in &self.unibijoy {
                    if let Some(produced) = layout::keystroke(press.key, press.shift, press.altgr) {
                        out.push_str(produced);
                        layout::compose_tail(&mut out);
                    }
                }
                out
            }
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
    use lekhok_core::layout;

    /// The text `layout::convert` would produce for a key sequence, derived
    /// from the same layout table the buffer uses.
    fn expected_unibijoy(keys: &[(char, bool, bool)]) -> String {
        let mut out = String::new();
        for &(key, shift, altgr) in keys {
            if let Some(produced) = layout::keystroke(key, shift, altgr) {
                out.push_str(produced);
                layout::compose_tail(&mut out);
            }
        }
        out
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

        // A UniBijoy press must not leak into an Avro buffer.
        buffer.push_unibijoy('j', false, false);
        assert_eq!(buffer.raw_len(), 3);
    }

    #[test]
    fn unibijoy_replays_keys_and_recomposes_after_backspace() {
        let mut buffer = InputBuffer::new(Scheme::UniBijoy);
        buffer.push_unibijoy('j', false, false);
        buffer.push_unibijoy('d', false, false);
        assert_eq!(buffer.raw_len(), 2);
        assert_eq!(
            buffer.text(),
            expected_unibijoy(&[('j', false, false), ('d', false, false)])
        );
        assert_eq!(buffer.text(), "কি");

        assert!(buffer.backspace());
        assert_eq!(buffer.raw_len(), 1);
        assert_eq!(buffer.text(), expected_unibijoy(&[('j', false, false)]));
        assert_eq!(buffer.text(), "ক");

        buffer.clear();
        assert!(buffer.is_empty());
        assert_eq!(buffer.text(), "");
        assert!(!buffer.backspace());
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
    fn unibijoy_ignores_keys_the_layout_does_not_carry() {
        let mut buffer = InputBuffer::new(Scheme::UniBijoy);
        // AltGr on `j` has no letter in the layout.
        buffer.push_unibijoy('j', false, true);
        assert!(buffer.is_empty());
        assert_eq!(buffer.text(), "");

        // AltGr + Shift on `s` is ঊ; `d` is ি.
        buffer.push_unibijoy('s', true, true);
        buffer.push_unibijoy('d', false, false);
        assert_eq!(buffer.raw_len(), 2);
        assert_eq!(
            buffer.text(),
            expected_unibijoy(&[('s', true, true), ('d', false, false)])
        );
    }

    #[test]
    fn long_mixed_buffers_do_not_panic() {
        let mut avro = InputBuffer::new(Scheme::Avro);
        for (index, ch) in "ami kemon achho? k,, 2026 +k".chars().enumerate() {
            avro.push_avro(ch);
            if index % 5 == 0 {
                let _ = avro.text();
            }
        }
        assert_eq!(
            avro.raw_len(),
            "ami kemon achho? k,, 2026 +k".chars().count()
        );
        let _ = avro.text();

        let mut uni = InputBuffer::new(Scheme::UniBijoy);
        for index in 0..200 {
            let key = ['j', 'd', 'g', 'f', 'v', 'z', 's', 'x', ' ', '?'][index % 10];
            let shift = index % 3 == 0;
            let altgr = index % 7 == 0;
            uni.push_unibijoy(key, shift, altgr);
            if index % 11 == 0 {
                let _ = uni.text();
            }
        }
        assert!(uni.raw_len() > 0);
        let _ = uni.text();

        while uni.backspace() {}
        assert!(uni.is_empty());
    }
}
