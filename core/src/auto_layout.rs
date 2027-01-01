//! Automatic layout detection for explicit Auto layout mode.
//!
//! The writer's physical strokes (US base key + Shift + AltGr) are replayed in
//! memory through every supported layout. A small deterministic scorer compares
//! local word evidence, script/marker evidence and the session's last confirmed
//! board; no network, model, logging or persistence is involved. The visible
//! preview is the contract: callers commit exactly the previewed text.

use crate::layout;
use crate::translit;

/// Maximum buffered strokes for one auto word. Keeps the detector bounded.
pub const MAX_AUTO_STROKES: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Board {
    English,
    Avro,
    UniBijoy,
    UniBijoyOld,
}

impl Board {
    pub const ALL: [Board; 4] = [
        Board::English,
        Board::Avro,
        Board::UniBijoy,
        Board::UniBijoyOld,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Board::English => "English",
            Board::Avro => "Avro",
            Board::UniBijoy => "UniBijoy",
            Board::UniBijoyOld => "UniBijoy Old",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Board::English => "english",
            Board::Avro => "avro",
            Board::UniBijoy => "unibijoy",
            Board::UniBijoyOld => "unibijoy_old",
        }
    }

    pub fn from_code(value: &str) -> Option<Self> {
        match value {
            "english" => Some(Board::English),
            "avro" | "phonetic" => Some(Board::Avro),
            "unibijoy" => Some(Board::UniBijoy),
            "unibijoy_old" => Some(Board::UniBijoyOld),
            _ => None,
        }
    }

    pub fn is_bengali(self) -> bool {
        self != Board::English
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confidence {
    High,
    Medium,
    Low,
}

impl Confidence {
    pub fn label(self) -> &'static str {
        match self {
            Confidence::High => "high",
            Confidence::Medium => "medium",
            Confidence::Low => "low",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub base: char,
    pub shift: bool,
    pub altgr: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutoSnapshot {
    pub board: Board,
    pub preview: String,
    pub confidence: Confidence,
    pub ambiguous: bool,
    pub word_len: usize,
}

impl AutoSnapshot {
    pub fn empty() -> Self {
        Self {
            board: Board::English,
            preview: String::new(),
            confidence: Confidence::Low,
            ambiguous: false,
            word_len: 0,
        }
    }

    /// Visible badge showing the detected board and whether the guess is
    /// uncertain. Never used to hide the active board from the writer.
    pub fn badge(&self) -> String {
        if self.preview.is_empty() {
            String::new()
        } else if self.ambiguous {
            format!("Auto? {}", self.board.label())
        } else {
            format!("Auto · {}", self.board.label())
        }
    }
}

fn us_shifted(key: char) -> char {
    match key {
        '`' => '~',
        '1' => '!',
        '2' => '@',
        '3' => '#',
        '4' => '$',
        '5' => '%',
        '6' => '^',
        '7' => '&',
        '8' => '*',
        '9' => '(',
        '0' => ')',
        '-' => '_',
        '=' => '+',
        '[' => '{',
        ']' => '}',
        '\\' => '|',
        ';' => ':',
        '\'' => '"',
        ',' => '<',
        '.' => '>',
        '/' => '?',
        other => other.to_ascii_uppercase(),
    }
}

fn us_char(base: char, shift: bool) -> char {
    if shift {
        us_shifted(base)
    } else {
        base
    }
}

fn is_avro_word_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, '+' | '\'' | '`' | ':' | '^' | '$')
}

fn render_avro_word(raw: &str) -> String {
    let mut out = String::new();
    let mut run = String::new();
    for ch in raw.chars() {
        if is_avro_word_char(ch) {
            run.push(ch);
        } else {
            if !run.is_empty() {
                out.push_str(&translit::transliterate(&run));
                run.clear();
            }
            out.push(ch);
        }
    }
    if !run.is_empty() {
        out.push_str(&translit::transliterate(&run));
    }
    out
}

fn render_candidate(board: Board, strokes: &[Stroke]) -> String {
    match board {
        Board::English => strokes
            .iter()
            .map(|stroke| us_char(stroke.base, stroke.shift))
            .collect(),
        Board::Avro => {
            let raw: String = strokes
                .iter()
                .map(|stroke| us_char(stroke.base, stroke.shift))
                .collect();
            render_avro_word(&raw)
        }
        Board::UniBijoy => {
            layout::render_keystrokes(strokes.iter().map(|stroke| (stroke.base, stroke.shift)))
        }
        Board::UniBijoyOld => layout::old::render_keystrokes(
            strokes
                .iter()
                .map(|stroke| (stroke.base, stroke.shift, stroke.altgr)),
        ),
    }
}

fn has_bengali(text: &str) -> bool {
    text.chars()
        .any(|ch| ('\u{0980}'..='\u{09FF}').contains(&ch))
}

fn word_key(board: Board, text: &str) -> String {
    if board == Board::English {
        text.chars()
            .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '\'')
            .collect::<String>()
            .to_ascii_lowercase()
    } else {
        text.chars()
            .filter(|ch| ('\u{0980}'..='\u{09FF}').contains(ch) || ch.is_ascii_alphanumeric())
            .collect::<String>()
    }
}

const EN_WORDS: &[&str] = &[
    "a",
    "about",
    "after",
    "again",
    "all",
    "am",
    "an",
    "and",
    "any",
    "are",
    "as",
    "at",
    "auto",
    "back",
    "be",
    "because",
    "been",
    "before",
    "being",
    "bengali",
    "best",
    "better",
    "between",
    "both",
    "but",
    "by",
    "can",
    "close",
    "come",
    "computer",
    "could",
    "day",
    "did",
    "do",
    "does",
    "down",
    "each",
    "english",
    "even",
    "evening",
    "every",
    "file",
    "find",
    "first",
    "folder",
    "for",
    "friend",
    "from",
    "get",
    "give",
    "go",
    "good",
    "great",
    "had",
    "has",
    "have",
    "he",
    "hello",
    "help",
    "her",
    "here",
    "him",
    "his",
    "hi",
    "home",
    "how",
    "i",
    "if",
    "in",
    "input",
    "into",
    "is",
    "it",
    "its",
    "just",
    "keyboard",
    "know",
    "last",
    "layout",
    "like",
    "little",
    "long",
    "look",
    "made",
    "make",
    "many",
    "may",
    "me",
    "more",
    "morning",
    "most",
    "much",
    "my",
    "name",
    "new",
    "nice",
    "no",
    "not",
    "now",
    "of",
    "off",
    "ok",
    "old",
    "on",
    "one",
    "only",
    "open",
    "or",
    "other",
    "our",
    "out",
    "output",
    "over",
    "people",
    "play",
    "please",
    "right",
    "said",
    "same",
    "save",
    "say",
    "see",
    "she",
    "should",
    "so",
    "some",
    "still",
    "such",
    "take",
    "test",
    "than",
    "thank",
    "thanks",
    "that",
    "the",
    "their",
    "them",
    "then",
    "there",
    "these",
    "they",
    "thing",
    "think",
    "this",
    "those",
    "time",
    "to",
    "today",
    "tomorrow",
    "too",
    "two",
    "under",
    "up",
    "us",
    "use",
    "very",
    "want",
    "was",
    "way",
    "we",
    "well",
    "were",
    "what",
    "when",
    "where",
    "which",
    "while",
    "who",
    "why",
    "will",
    "with",
    "word",
    "words",
    "work",
    "world",
    "would",
    "yes",
    "yesterday",
    "you",
    "your",
];

const BN_WORDS: &[&str] = &[
    "অনেক",
    "অমর",
    "আছি",
    "আছো",
    "আজ",
    "আপনি",
    "আমরা",
    "আমি",
    "আমার",
    "আমাকে",
    "আর",
    "আলো",
    "ইতি",
    "ইয়াহু",
    "ঈগল",
    "উজান",
    "উদ্বায়ী",
    "ঊনচল্লিশ",
    "ঋজু",
    "এক",
    "একটি",
    "একই",
    "এখন",
    "এমন",
    "ঐরাবত",
    "কখন",
    "কর্ম",
    "কলেজ",
    "কথা",
    "কি",
    "কী",
    "কীভাবে",
    "কেন",
    "কেমন",
    "কো",
    "কৈ",
    "ক্চ",
    "ক্জ",
    "ক্ট",
    "ক্ড",
    "ক্ণ",
    "ক্ত",
    "ক্থ",
    "ক্দ",
    "ক্ধ",
    "ক্ন",
    "ক্প",
    "ক্ফ",
    "ক্ব",
    "ক্ম",
    "ক্য",
    "ক্র",
    "ক্ল",
    "ক্শ",
    "ক্স",
    "ক্ক",
    "খুব",
    "গান",
    "গাই",
    "গৃহ",
    "ঘরে",
    "চাঁদ",
    "চার",
    "ছোট",
    "জান",
    "জীবন",
    "টাকা",
    "ঠিক",
    "তখন",
    "তিন",
    "তুমি",
    "তোমার",
    "দুঃখ",
    "দুই",
    "দূর",
    "দেশ",
    "ধান",
    "ধন্যবাদ",
    "নদী",
    "নাম",
    "নিয়ম",
    "নেই",
    "পদ্মা",
    "পাঁচ",
    "পানি",
    "প্রতিদিন",
    "প্রায়",
    "প্রসন্ন",
    "প্রিয়",
    "বড়",
    "বাংলা",
    "বাংলাদেশ",
    "বাংলায়",
    "বাড়ি",
    "বুঝি",
    "বিশ্ব",
    "ব্যক্তি",
    "ব্যবহার",
    "ভাল",
    "ভালবাসি",
    "ভালো",
    "ভাই",
    "মনে",
    "মাছ",
    "মানুষ",
    "মাঠ",
    "মেঘ",
    "মুহূর্ত",
    "মূল্য",
    "যখন",
    "যায়",
    "যেমন",
    "যোগ",
    "রাত",
    "লিখি",
    "লোক",
    "শহর",
    "শিক্ষা",
    "শুভ",
    "শুরু",
    "শেষ",
    "সময়",
    "সকাল",
    "সঙ্গে",
    "সন্তান",
    "সব",
    "সবাই",
    "সহজ",
    "সোন",
    "সোনার",
    "সুন্দর",
    "স্কুল",
    "স্বাস্থ্য",
    "হয়",
    "হয়েছে",
    "হঠাৎ",
    "হবে",
    "হয়েছে",
    "হাসি",
    "খুজছিলাম",
    "খুঁজছিলাম",
    "খুজছি",
    "খুঁজছি",
    "আসছি",
    "যাচ্ছি",
    "করছি",
    "করব",
    "লিখছি",
    "পড়ছি",
    "বলছি",
    "দেখছি",
    "শুনছি",
    "জানি",
    "পারি",
    "দরকার",
    "ধন্যবাদ",
    "স্বাগতম",
    "শুভেচ্ছা",
    "আছে",
    "কোথায়",
    "প্লিজ",
    "ঢাকা",
    "ডাল",
    "বিরিয়ানি",
    "করছে",
    "হলো",
    "গেছে",
    "এসেছে",
    "বলেছে",
    "করেছে",
    "চাই",
    "চাও",
    "বুঝেছি",
    "দেখেছি",
    "শুনেছি",
    "জানিনা",
];

struct Candidate {
    board: Board,
    preview: String,
    score: f64,
    exact: bool,
    prefix: bool,
    marker: bool,
}

fn score_candidate(
    board: Board,
    preview: String,
    strokes: &[Stroke],
    preview_for_marker: &str,
    preferred: Option<Board>,
    session: Option<Board>,
) -> Candidate {
    let mut score = 0.0;
    let raw: String = strokes
        .iter()
        .map(|stroke| us_char(stroke.base, stroke.shift))
        .collect();
    let word = word_key(board, &preview);
    let words = if board == Board::English {
        EN_WORDS
    } else {
        BN_WORDS
    };
    let exact = !word.is_empty() && words.contains(&word.as_str());
    let prefix =
        !exact && word.chars().count() >= 2 && words.iter().any(|entry| entry.starts_with(&word));
    let has_altgr = strokes.iter().any(|stroke| stroke.altgr);

    match board {
        Board::English => {
            score += 0.35;
            if strokes.iter().all(|stroke| stroke.base.is_ascii()) {
                score += 0.05;
            }
            if exact {
                score += 0.55;
            } else if prefix {
                score += 0.18;
            }
        }
        Board::Avro => {
            if has_bengali(&preview) {
                score += 0.25;
            }
            if exact {
                score += 0.55;
            } else if prefix {
                score += 0.18;
            }
            if raw
                .chars()
                .any(|ch| matches!(ch, '+' | '`' | '^' | ':' | '$'))
            {
                score += 0.20;
            } else if !raw.is_empty() && has_bengali(&preview) {
                score += 0.04;
            }
        }
        Board::UniBijoy | Board::UniBijoyOld => {
            if has_bengali(&preview) {
                score += 0.25;
            }
            if exact {
                score += 0.55;
            } else if prefix {
                score += 0.18;
            }
        }
    }

    let altgr_supported = board == Board::UniBijoyOld
        && strokes.iter().all(|stroke| {
            !stroke.altgr || layout::old::keystroke(stroke.base, stroke.shift, true).is_some()
        });
    if has_altgr {
        if altgr_supported {
            score += 0.75;
        } else {
            score -= 0.15;
        }
    }

    let marker = has_altgr && altgr_supported
        || (board == Board::Avro
            && raw
                .chars()
                .any(|ch| matches!(ch, '+' | '`' | '^' | ':' | '$')))
        || (preview_for_marker.is_empty() && !preview.is_empty() && board != Board::English);
    if Some(board) == session {
        score += 0.20;
    }
    if Some(board) == preferred {
        score += 0.06;
    }

    Candidate {
        board,
        preview,
        score,
        exact,
        prefix,
        marker,
    }
}

#[derive(Clone, Debug, Default)]
pub struct AutoLayoutState {
    strokes: Vec<Stroke>,
    preferred: Option<Board>,
    session: Option<Board>,
}

impl AutoLayoutState {
    pub fn new(preferred: Option<Board>, session: Option<Board>) -> Self {
        Self {
            strokes: Vec::new(),
            preferred,
            session,
        }
    }

    pub fn set_preferred(&mut self, preferred: Option<Board>) {
        self.preferred = preferred;
    }

    pub fn set_session(&mut self, session: Option<Board>) {
        self.session = session;
    }

    pub fn session_board(&self) -> Option<Board> {
        self.session
    }

    pub fn clear_session(&mut self) {
        self.session = None;
    }

    pub fn clear_word(&mut self) {
        self.strokes.clear();
    }

    pub fn clear_all(&mut self) {
        self.strokes.clear();
        self.session = None;
    }

    pub fn is_empty(&self) -> bool {
        self.strokes.is_empty()
    }

    pub fn push(&mut self, base: char, shift: bool, altgr: bool) -> AutoSnapshot {
        if self.strokes.len() < MAX_AUTO_STROKES {
            self.strokes.push(Stroke {
                base: base.to_ascii_lowercase(),
                shift,
                altgr,
            });
        }
        self.snapshot()
    }

    pub fn backspace(&mut self) -> AutoSnapshot {
        self.strokes.pop();
        self.snapshot()
    }

    pub fn replay(
        preferred: Option<Board>,
        session: Option<Board>,
        strokes: impl IntoIterator<Item = (char, bool, bool)>,
    ) -> AutoSnapshot {
        let mut state = Self::new(preferred, session);
        for (base, shift, altgr) in strokes {
            if state.strokes.len() < MAX_AUTO_STROKES {
                state.strokes.push(Stroke {
                    base: base.to_ascii_lowercase(),
                    shift,
                    altgr,
                });
            }
        }
        state.snapshot()
    }

    pub fn snapshot(&self) -> AutoSnapshot {
        if self.strokes.is_empty() {
            return AutoSnapshot::empty();
        }
        let previews: Vec<(Board, String)> = Board::ALL
            .iter()
            .map(|board| (*board, render_candidate(*board, &self.strokes)))
            .collect();
        let reference = previews
            .iter()
            .find(|(board, _)| *board == Board::English)
            .map(|(_, text)| text.clone())
            .unwrap_or_default();
        let candidates: Vec<Candidate> = previews
            .into_iter()
            .map(|(board, preview)| {
                score_candidate(
                    board,
                    preview,
                    &self.strokes,
                    &reference,
                    self.preferred,
                    self.session,
                )
            })
            .collect();
        let mut best = 0usize;
        for index in 1..candidates.len() {
            let left = &candidates[index];
            let right = &candidates[best];
            let better = if (left.score - right.score).abs() < 1e-9 {
                let left_priority = (
                    Some(left.board) == self.session,
                    Some(left.board) == self.preferred,
                );
                let right_priority = (
                    Some(right.board) == self.session,
                    Some(right.board) == self.preferred,
                );
                left_priority > right_priority
            } else {
                left.score > right.score
            };
            if better {
                best = index;
            }
        }
        let winner = &candidates[best];
        let second = candidates
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != best)
            .map(|(_, candidate)| candidate.score)
            .fold(f64::NEG_INFINITY, f64::max);
        let margin = winner.score - second;
        let confidence = if winner.exact || winner.marker {
            if margin >= 0.05 {
                Confidence::High
            } else {
                Confidence::Medium
            }
        } else if winner.prefix && margin >= 0.06 {
            Confidence::Medium
        } else {
            Confidence::Low
        };
        let ambiguous = margin < 0.08 || confidence == Confidence::Low;
        AutoSnapshot {
            board: winner.board,
            preview: winner.preview.clone(),
            confidence,
            ambiguous,
            word_len: self.strokes.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_state(preferred: Option<Board>) -> AutoLayoutState {
        AutoLayoutState::new(preferred, None)
    }

    fn type_keys(state: &mut AutoLayoutState, text: &str) -> AutoSnapshot {
        let mut last = AutoSnapshot::empty();
        for ch in text.chars() {
            let base = ch.to_ascii_lowercase();
            last = state.push(base, ch.is_ascii_uppercase(), false);
        }
        last
    }

    #[test]
    fn detects_english_words() {
        for word in ["hello", "world", "keyboard", "please"] {
            let mut state = new_state(None);
            let snapshot = type_keys(&mut state, word);
            assert_eq!(snapshot.board, Board::English, "word {word}");
            assert_eq!(snapshot.preview, word);
        }
    }

    #[test]
    fn detects_avro_words_and_special_controls() {
        let cases = [
            ("ami", "আমি"),
            ("tumi", "তুমি"),
            ("bhalo", "ভালো"),
            ("du:kho", "দুঃখ"),
            ("k+sh", "ক্শ"),
        ];
        for (latin, expected) in cases {
            let mut state = new_state(None);
            let snapshot = type_keys(&mut state, latin);
            assert_eq!(snapshot.board, Board::Avro, "latin {latin}");
            assert_eq!(snapshot.preview, expected, "latin {latin}");
            assert_eq!(snapshot.confidence, Confidence::High, "latin {latin}");
        }
    }

    #[test]
    fn detects_positional_words_and_old_distinguishers() {
        let mut state = new_state(None);
        let snapshot = type_keys(&mut state, "dj");
        assert_eq!(snapshot.board, Board::UniBijoy);
        assert_eq!(snapshot.preview, "কি");

        let mut old = new_state(Some(Board::UniBijoyOld));
        let snapshot = type_keys(&mut old, "jd");
        assert_eq!(snapshot.board, Board::UniBijoyOld);
        assert_eq!(snapshot.preview, "কি");

        let mut old_x = new_state(None);
        let snapshot = type_keys(&mut old_x, "xj");
        assert_eq!(snapshot.board, Board::UniBijoyOld);
        assert_eq!(snapshot.preview, "কো");

        let mut old = new_state(None);
        let snapshot = old.push('s', false, true);
        assert_eq!(snapshot.board, Board::UniBijoyOld);
        assert_eq!(snapshot.preview, "উ");
    }

    #[test]
    fn session_preference_breaks_ties_without_blocking_strong_evidence() {
        let mut session = AutoLayoutState::new(Some(Board::UniBijoyOld), Some(Board::UniBijoyOld));
        let snapshot = type_keys(&mut session, "hello");
        assert_eq!(snapshot.board, Board::English);
        assert_eq!(snapshot.preview, "hello");

        let mut session = AutoLayoutState::new(None, Some(Board::English));
        let snapshot = type_keys(&mut session, "ami");
        assert_eq!(snapshot.board, Board::Avro);
        assert_eq!(snapshot.preview, "আমি");
    }

    #[test]
    fn ambiguous_short_tokens_fail_closed_to_english_preview() {
        let mut state = new_state(None);
        let snapshot = type_keys(&mut state, "k");
        assert_eq!(snapshot.board, Board::English);
        assert_eq!(snapshot.preview, "k");
        assert!(snapshot.ambiguous);
        assert_eq!(snapshot.badge(), "Auto? English");
    }

    #[test]
    fn backspace_clear_and_session_lifecycle() {
        let mut state = new_state(None);
        type_keys(&mut state, "hello");
        let back = state.backspace();
        assert_eq!(back.board, Board::English);
        assert_eq!(back.preview, "hell");
        assert_eq!(back.word_len, 4);
        state.clear_word();
        assert!(state.is_empty());
        assert_eq!(state.snapshot().preview, "");
        state.set_session(Some(Board::Avro));
        assert_eq!(state.session_board(), Some(Board::Avro));
        state.clear_all();
        assert_eq!(state.session_board(), None);
    }

    #[test]
    fn long_buffers_are_bounded() {
        let mut state = new_state(None);
        for _ in 0..MAX_AUTO_STROKES + 20 {
            state.push('a', false, false);
        }
        let snapshot = state.snapshot();
        assert_eq!(snapshot.word_len, MAX_AUTO_STROKES);
        assert!(snapshot.preview.len() <= MAX_AUTO_STROKES * 4);
    }

    #[test]
    fn mixed_language_sentences_preserve_committed_board_memory() {
        let mut state = new_state(None);
        let english = type_keys(&mut state, "hello");
        assert_eq!(english.board, Board::English);
        state.set_session(Some(english.board));
        state.clear_word();

        let avro = type_keys(&mut state, "ami");
        assert_eq!(avro.board, Board::Avro);
        assert_eq!(avro.preview, translit::transliterate("ami"));
        state.set_session(Some(avro.board));
        state.clear_word();

        let positional = type_keys(&mut state, "dj");
        assert_eq!(positional.board, Board::UniBijoy);
        assert_eq!(positional.preview, "\u{0995}\u{09bf}");
        state.set_session(Some(positional.board));
        state.clear_word();

        let old = state.push('s', false, true);
        assert_eq!(old.board, Board::UniBijoyOld);
        state.set_session(Some(old.board));
        state.clear_word();

        let english_again = type_keys(&mut state, "world");
        assert_eq!(english_again.board, Board::English);
        assert_eq!(english_again.preview, "world");

        // The replay helper used by desktop commands matches push order.
        let replayed = AutoLayoutState::replay(
            None,
            Some(Board::Avro),
            "ami"
                .chars()
                .map(|ch| (ch, false, false))
                .collect::<Vec<_>>(),
        );
        assert_eq!(replayed.board, Board::Avro);
        assert_eq!(replayed.preview, translit::transliterate("ami"));
    }

    #[test]
    fn punctuation_stays_literal_in_every_preview_and_commit_contract() {
        let avro_expected = translit::transliterate("ami,");
        let cases = [
            (Board::English, "hello,", "hello,".to_string()),
            (Board::Avro, "ami,", avro_expected),
            (Board::UniBijoy, "dj,", "\u{0995}\u{09bf},".to_string()),
            (Board::UniBijoyOld, "xj,", "\u{0995}\u{09cb},".to_string()),
        ];
        for (board, raw, expected) in cases {
            let mut state = new_state(Some(board));
            let snapshot = type_keys(&mut state, raw);
            assert_eq!(snapshot.board, board, "raw {raw}");
            assert_eq!(snapshot.preview, expected, "raw {raw}");
            assert!(snapshot.preview.contains(','));
        }
    }

    #[test]
    fn common_avro_words_are_recognised_without_a_session() {
        for raw in ["ache", "kothay", "dhaka", "biryani", "hoy"] {
            let mut state = new_state(None);
            let snapshot = type_keys(&mut state, raw);
            assert_eq!(snapshot.board, Board::Avro, "raw {raw}");
            assert_eq!(snapshot.preview, translit::transliterate(raw), "raw {raw}");
        }
    }
}
