use std::collections::{HashMap, HashSet};

use crate::model::SuggestionKind;
use crate::tokenizer::{self, Script};

#[derive(Debug, Clone, Default)]
pub struct Counts {
    pub words: HashMap<String, u32>,
    pub bigrams: HashMap<(String, String), u32>,
    pub trigrams: HashMap<(String, String, String), u32>,
    pub phrases: HashMap<String, u32>,
}

#[derive(Debug, Clone)]
pub struct Candidate {
    pub text: String,
    pub score: f32,
    pub kind: SuggestionKind,
}

const COMMON_WORDS: &[&str] = &[
    "the",
    "of",
    "and",
    "to",
    "in",
    "is",
    "you",
    "that",
    "it",
    "he",
    "was",
    "for",
    "on",
    "are",
    "as",
    "with",
    "his",
    "they",
    "i",
    "at",
    "be",
    "this",
    "have",
    "from",
    "or",
    "one",
    "had",
    "by",
    "but",
    "not",
    "what",
    "all",
    "were",
    "we",
    "when",
    "your",
    "can",
    "said",
    "there",
    "use",
    "an",
    "each",
    "which",
    "she",
    "do",
    "how",
    "their",
    "if",
    "will",
    "up",
    "other",
    "about",
    "out",
    "many",
    "then",
    "them",
    "these",
    "so",
    "some",
    "her",
    "would",
    "make",
    "like",
    "him",
    "into",
    "time",
    "has",
    "look",
    "two",
    "more",
    "write",
    "go",
    "see",
    "number",
    "no",
    "way",
    "could",
    "people",
    "my",
    "than",
    "first",
    "water",
    "been",
    "call",
    "who",
    "its",
    "now",
    "find",
    "long",
    "down",
    "day",
    "did",
    "get",
    "come",
    "made",
    "may",
    "part",
    "please",
    "receive",
    "package",
    "thank",
    "thanks",
    "morning",
    "afternoon",
    "tomorrow",
    "today",
    "message",
    "meeting",
    "report",
    "document",
    "questions",
    "help",
    "regards",
    "hello",
    "dear",
    "team",
    "week",
    "friday",
    "name",
    "want",
    "need",
    "know",
    "think",
    "send",
    "sent",
    "call",
    "work",
    "working",
    "good",
    "well",
    "great",
    "okay",
    "sorry",
    "very",
    "much",
    "best",
    "file",
    "files",
    "email",
    "mail",
    "today",
    "tonight",
    "morning",
    "evening",
    "friend",
    "office",
    "home",
    "update",
    "details",
    "information",
    "available",
    "confirm",
    "check",
    "attached",
];

/// Everyday English outside the email/business seed above. These are the words
/// a spelling fix can reach on a fresh profile, so a typo such as "markt" has a
/// real correction to find before the writer has ever typed "market".
const EXTRA_WORDS: &[&str] = &[
    "market",
    "shop",
    "store",
    "price",
    "sale",
    "buy",
    "bought",
    "sell",
    "sold",
    "pay",
    "paid",
    "cost",
    "money",
    "cash",
    "card",
    "order",
    "product",
    "service",
    "company",
    "business",
    "customer",
    "client",
    "manager",
    "project",
    "task",
    "deadline",
    "schedule",
    "plan",
    "idea",
    "reason",
    "result",
    "problem",
    "question",
    "answer",
    "show",
    "shortly",
    "soon",
    "later",
    "early",
    "late",
    "always",
    "never",
    "sometimes",
    "often",
    "again",
    "still",
    "already",
    "only",
    "also",
    "too",
    "really",
    "quite",
    "almost",
    "enough",
    "least",
    "few",
    "little",
    "big",
    "small",
    "large",
    "short",
    "high",
    "low",
    "bad",
    "better",
    "worse",
    "new",
    "old",
    "young",
    "last",
    "next",
    "same",
    "different",
    "easy",
    "hard",
    "right",
    "wrong",
    "true",
    "false",
    "sure",
    "possible",
    "important",
    "ready",
    "free",
    "busy",
    "happy",
    "sad",
    "welcome",
    "goodbye",
    "yes",
    "maybe",
    "okay",
    "ok",
    "point",
    "change",
    "review",
    "attach",
    "cancel",
    "book",
    "invoice",
    "payment",
    "account",
    "address",
    "phone",
    "date",
    "place",
    "city",
    "country",
    "road",
    "street",
    "house",
    "room",
    "door",
    "car",
    "bus",
    "train",
    "flight",
    "hotel",
    "food",
    "coffee",
    "tea",
    "lunch",
    "dinner",
    "breakfast",
    "school",
    "college",
    "university",
    "student",
    "teacher",
    "doctor",
    "hospital",
    "health",
    "family",
    "mother",
    "father",
    "brother",
    "sister",
    "son",
    "daughter",
    "child",
    "children",
    "friend",
    "person",
    "man",
    "woman",
    "boy",
    "girl",
    "world",
    "life",
    "love",
    "hope",
    "mind",
    "heart",
    "body",
    "hand",
    "head",
    "eye",
    "face",
    "voice",
    "music",
    "movie",
    "story",
    "news",
    "photo",
    "video",
    "game",
    "sport",
    "weather",
    "rain",
    "sun",
    "hot",
    "cold",
    "warm",
    "wind",
    "snow",
    "summer",
    "winter",
    "spring",
    "autumn",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "saturday",
    "sunday",
    "keyboard",
    "shortcut",
    "computer",
    "laptop",
    "desktop",
    "mobile",
    "screen",
    "window",
    "button",
    "click",
    "type",
    "typing",
    "text",
    "word",
    "sentence",
    "paragraph",
    "language",
    "english",
    "bengali",
    "translate",
    "translation",
    "suggest",
    "suggestion",
    "correct",
    "correction",
    "grammar",
    "spelling",
    "meaning",
    "read",
    "reading",
    "speak",
    "speech",
    "browser",
    "website",
    "page",
    "link",
    "search",
    "download",
    "upload",
    "install",
    "setting",
    "settings",
    "password",
    "login",
    "logout",
    "profile",
    "image",
    "message",
    "chat",
    "reply",
    "forward",
    "delete",
    "copy",
    "paste",
    "edit",
    "save",
    "print",
    "share",
    "start",
    "started",
    "stop",
    "stopped",
    "finish",
    "finished",
    "open",
    "opened",
    "close",
    "closed",
    "give",
    "gave",
    "given",
    "take",
    "took",
    "taken",
    "came",
    "gone",
    "saw",
    "seen",
    "told",
    "asked",
    "answered",
    "worked",
    "needed",
    "wanted",
    "liked",
    "loved",
    "helped",
    "hour",
    "minute",
    "month",
    "year",
    "night",
    "yesterday",
    "while",
    "because",
    "before",
    "after",
    "between",
    "under",
    "over",
    "through",
    "around",
    "without",
    "within",
    "against",
    "during",
    "until",
    "since",
    "though",
    "however",
    "therefore",
    "example",
    "another",
    "every",
    "everyone",
    "something",
    "anything",
    "nothing",
    "everything",
    "someone",
    "anyone",
    "nobody",
    "where",
    "why",
    "who",
    "whose",
    "which",
    "whose",
    "whose",
    "important",
    "together",
    "away",
    "back",
    "here",
    "there",
    "everywhere",
    "please",
    "sorry",
    "thanks",
];

const BENGALI_WORDS: &[&str] = &[
    "আমি",
    "তুমি",
    "আপনি",
    "সে",
    "আমরা",
    "তোমরা",
    "তারা",
    "এবং",
    "কিন্তু",
    "অথবা",
    "যদি",
    "তাহলে",
    "কেন",
    "কী",
    "কি",
    "কোথায়",
    "কখন",
    "আজ",
    "কাল",
    "এখন",
    "পরে",
    "আগে",
    "ভালো",
    "খারাপ",
    "কাজ",
    "বাড়ি",
    "অফিস",
    "সময়",
    "মানুষ",
    "কথা",
    "বলে",
    "বলি",
    "করছি",
    "করব",
    "করেছি",
    "যাই",
    "যাব",
    "যাচ্ছি",
    "আসি",
    "আসব",
    "আসছি",
    "দেখি",
    "দেখব",
    "দেখছি",
    "খাই",
    "খাব",
    "পড়ি",
    "পড়ব",
    "লিখি",
    "লিখব",
    "শুনি",
    "শুনব",
    "জানি",
    "দরকার",
    "সাহায্য",
    "ধন্যবাদ",
    "ভালোবাসা",
    "সমস্যা",
    "প্রশ্ন",
    "উত্তর",
    "ইমেইল",
    "মেসেজ",
    "মিটিং",
    "রিপোর্ট",
    "ডকুমেন্ট",
    "সকাল",
    "দুপুর",
    "বিকেল",
    "রাত",
    "সপ্তাহ",
    "মাস",
    "বছর",
    "টাকা",
    "পরশু",
    "শুভেচ্ছা",
    "স্বাগতম",
    "বিদায়",
    "দেখা",
    "হবে",
    "হয়",
    "হয়েছে",
    "করছে",
    "বলছে",
    "যাচ্ছে",
    "আসছে",
    "খুব",
    "একটু",
    "অনেক",
    "আরও",
    "সব",
    "কিছু",
    "কোনো",
    "প্রথম",
    "শেষ",
    "নতুন",
    "পুরনো",
    "বড়",
    "ছোট",
    "সুন্দর",
    "সহজ",
    "কঠিন",
    "দয়া",
    "করে",
    "পাঠান",
    "পাঠিয়ে",
    "দিচ্ছি",
    "পেয়েছি",
    "বুঝেছি",
    "ঠিক",
    "আছে",
    "আছেন",
    "আছ",
    "ছিলাম",
    "হয়েছিল",
];

/// Mistakes that are unambiguous enough to fix without a large learned corpus.
/// The key is the lowercase typed form; the value is the normal spelling.
const HIGH_CONFIDENCE_FIXES: &[(&str, &str)] = &[
    ("teh", "the"),
    ("recieve", "receive"),
    ("thier", "their"),
    ("freind", "friend"),
    ("seperate", "separate"),
    ("definately", "definitely"),
    ("occured", "occurred"),
    ("becuase", "because"),
    ("wich", "which"),
    ("tomorow", "tomorrow"),
    ("mesage", "message"),
    ("metting", "meeting"),
    ("reponse", "response"),
    ("attachement", "attachment"),
    ("ধন্নবাদ", "ধন্যবাদ"),
    ("বাংলাদেস", "বাংলাদেশ"),
];

const SEED_LINES: &[&str] = &[
    "Thank you for your message.",
    "I will get back to you shortly.",
    "I will get back to you this afternoon.",
    "Please find the attached document.",
    "Looking forward to hearing from you.",
    "Let me know if you have any questions.",
    "See you tomorrow at 10.",
    "See you Friday at 8.",
    "I'll read it this afternoon.",
    "Yes, see you Friday at 8.",
    "The report is due on Friday.",
    "Could we schedule a meeting next week?",
    "Thanks again for your help.",
    "Best regards,",
    "Kind regards,",
    "Dear team,",
    "Please receive the package.",
    "SpaceX will launch an unmanned spacecraft to Mars.",
    "The quick brown fox jumps over the lazy dog.",
    "Let's meet at the office at 4.",
    "I am working on the report right now.",
    "I think we should talk about it.",
    "I think we should meet tomorrow.",
    "I think we can finish it today.",
    "I think it is a good idea.",
    "I think it will work.",
    "I think so too.",
    "The meeting is at 4.",
    "The meeting is at the office.",
    "The meeting is scheduled for tomorrow.",
    "The meeting is tomorrow morning.",
    "The report is ready.",
    "The report is on the shared drive.",
    "The document is attached.",
    "How are you doing today?",
    "How are you feeling?",
    "I am working on it now.",
    "I am working from home today.",
    "I will send you the file.",
    "I will send you the details.",
    "I will call you tomorrow.",
    "I will be there at 10.",
    "I will be available after lunch.",
    "I am available tomorrow afternoon.",
    "I am not sure about that.",
    "I am sorry for the delay.",
    "Please let me know what you think.",
    "Please let me know if that works.",
    "Please confirm the time.",
    "Please find the attached file.",
    "Please send me the details.",
    "Thank you so much for your help.",
    "Thanks for your message and help.",
    "Sorry for the late reply.",
    "Could you please send it again?",
    "Could you please check this?",
    "Can you please call me?",
    "Can we schedule a meeting tomorrow?",
    "We need to finish this today.",
    "We should talk about it tomorrow.",
    "Let me check and get back to you.",
    "Let me know if you need anything.",
    "Let us meet at the office.",
    "Do you have a minute?",
    "That sounds good to me.",
    "No problem at all.",
    "See you soon.",
    "Have a great day.",
    "Good morning everyone.",
    "Talk to you soon.",
    "I have attached the file.",
    "Here is the updated version.",
    "The meeting is at noon.",
    "We met at the market yesterday.",
    "The market is closed today.",
    "I bought it from the market.",
    "Please show me the report.",
    "Can you show me how it works?",
    "I will be there shortly.",
    "See you shortly.",
    "The keyboard shortcut is Ctrl and K.",
    "Press the shortcut to continue.",
    "The keyboard is not working.",
    "I will give a call tomorrow.",
    "Let me give a quick update.",
    "Give me a minute please.",
    "We should leave now.",
    "I am on my way.",
    "I will be there on time.",
    "Can we talk now?",
    "I have a question about the report.",
    "The file is in the shared folder.",
    "Please open the document.",
    "I sent you an email this morning.",
    "Let me know when you are free.",
    "I will check and let you know.",
    "That works for me.",
    "I agree with you.",
    "I am not available right now.",
    "Please call me back later.",
    "The weather is nice today.",
    "I am going home now.",
    "We need more time.",
    "The price is too high.",
    "I will think about it.",
    "আমি ভালো আছি।",
    "আমি আজ ব্যস্ত আছি।",
    "আপনাকে ধন্যবাদ।",
    "কাল দেখা হবে।",
    "আমি কাজ করছি।",
    "আপনি কেমন আছেন?",
    "আমি আজ অফিসে যাব।",
    "আমি কাল দেখা করব।",
    "আপনাকে অনেক ধন্যবাদ।",
    "দয়া করে একটা ইমেইল পাঠান।",
    "আমি এখন ব্যস্ত আছি।",
    "আমরা কাল মিটিং করব।",
    "আমি ভালো আছি, ধন্যবাদ।",
    "কাজটা কাল শেষ হবে।",
    "রিপোর্টটা পাঠিয়ে দিচ্ছি।",
    "কোনো সমস্যা নেই।",
    "ঠিক আছে, দেখা হবে।",
    "আমি বুঝেছি।",
    "একটু অপেক্ষা করুন।",
    "শুভ সকাল।",
    "শুভ রাত্রি।",
    "আমি সাহায্য করতে পারি।",
    "আপনার কী দরকার?",
    "আজ আবহাওয়া খুব ভালো।",
    "আমি অফিসে আছি।",
    "আপনি কখন আসবেন?",
    "আমরা দেখা করব।",
];

pub struct Predictor {
    counts: Counts,
}

impl Default for Predictor {
    fn default() -> Self {
        Self::new()
    }
}

impl Predictor {
    pub fn new() -> Self {
        let mut predictor = Predictor {
            counts: Counts::default(),
        };
        predictor.seed();
        predictor
    }

    pub fn counts(&self) -> &Counts {
        &self.counts
    }

    pub fn counts_mut(&mut self) -> &mut Counts {
        &mut self.counts
    }

    pub fn replace_counts(&mut self, counts: Counts) {
        self.counts = counts;
    }

    fn seed(&mut self) {
        for word in COMMON_WORDS.iter().chain(EXTRA_WORDS.iter()) {
            *self.counts.words.entry((*word).to_string()).or_insert(0) += 50;
        }
        for word in BENGALI_WORDS {
            *self.counts.words.entry((*word).to_string()).or_insert(0) += 40;
        }
        let empty = HashSet::new();
        for line in SEED_LINES {
            self.observe(line, &empty);
        }
    }

    /// Add every seeded word and phrase that a loaded profile is missing, so a
    /// release with an expanded seed corpus reaches writers who already have a
    /// profile. Counts that are already present are left untouched.
    pub fn merge_seed(&mut self) {
        for word in COMMON_WORDS.iter().chain(EXTRA_WORDS.iter()) {
            self.counts.words.entry((*word).to_string()).or_insert(50);
        }
        for word in BENGALI_WORDS {
            self.counts.words.entry((*word).to_string()).or_insert(40);
        }
        for line in SEED_LINES {
            for sentence in tokenizer::sentences(line) {
                let words = tokenizer::words(&sentence);
                if words.is_empty() {
                    continue;
                }
                for word in &words {
                    self.counts.words.entry(word.clone()).or_insert(1);
                }
                for pair in words.windows(2) {
                    self.counts
                        .bigrams
                        .entry((pair[0].clone(), pair[1].clone()))
                        .or_insert(1);
                }
                for triple in words.windows(3) {
                    self.counts
                        .trigrams
                        .entry((triple[0].clone(), triple[1].clone(), triple[2].clone()))
                        .or_insert(1);
                }
                if words.len() >= 2 && words.len() <= 24 {
                    self.counts.phrases.entry(words.join(" ")).or_insert(1);
                }
            }
        }
    }

    /// Learn from committed text. Words in `skip` are never learned again.
    pub fn observe(&mut self, text: &str, skip: &HashSet<String>) {
        for sentence in tokenizer::sentences(text) {
            let words = tokenizer::words(&sentence);
            if words.is_empty() {
                continue;
            }
            for word in &words {
                if !skip.contains(word) {
                    *self.counts.words.entry(word.clone()).or_insert(0) += 1;
                }
            }
            for pair in words.windows(2) {
                if !skip.contains(&pair[0]) && !skip.contains(&pair[1]) {
                    *self
                        .counts
                        .bigrams
                        .entry((pair[0].clone(), pair[1].clone()))
                        .or_insert(0) += 1;
                }
            }
            for triple in words.windows(3) {
                if !skip.contains(&triple[0])
                    && !skip.contains(&triple[1])
                    && !skip.contains(&triple[2])
                {
                    *self
                        .counts
                        .trigrams
                        .entry((triple[0].clone(), triple[1].clone(), triple[2].clone()))
                        .or_insert(0) += 1;
                }
            }
            if words.len() >= 2 && words.len() <= 24 {
                *self.counts.phrases.entry(words.join(" ")).or_insert(0) += 1;
            }
        }
    }

    /// Word completion for the word under the caret (plan §5: after 2 chars).
    pub fn complete(&self, prefix: &str, context: &[String], limit: usize) -> Vec<Candidate> {
        let prefix_lc = prefix.to_lowercase();
        if prefix_lc.chars().count() < 2 {
            return Vec::new();
        }
        let previous = context.last();
        let target = tokenizer::script_of(&prefix_lc);
        let mut out = Vec::new();
        for (word, &count) in &self.counts.words {
            if word == &prefix_lc
                || !word.starts_with(&prefix_lc)
                || !script_compatible(word, target)
            {
                continue;
            }
            let mut score = count as f32;
            if let Some(prev) = previous {
                if let Some(&bigram) = self.counts.bigrams.get(&(prev.clone(), word.clone())) {
                    score += bigram as f32 * 8.0;
                }
            }
            out.push(Candidate {
                text: apply_case(prefix, word),
                score,
                kind: SuggestionKind::WordCompletion,
            });
        }
        out.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.text.cmp(&b.text))
        });
        out.truncate(limit);
        out
    }

    /// Phrase / next-word prediction. The first candidate is the most
    /// complete useful phrase; later candidates are single words.
    pub fn next(&self, context: &[String], max_words: usize, limit: usize) -> Vec<Candidate> {
        let Some(last) = context.last() else {
            return Vec::new();
        };
        self.next_for_target(context, max_words, limit, tokenizer::script_of(last), 1.0)
    }

    /// Next-word / phrase prediction that keeps the primary script first but
    /// also returns candidates in the other supported script when they exist.
    /// This is what language `Auto` uses, so a mixed English/Bengali document
    /// does not hard-lock the caret to whichever script appeared last.
    pub fn next_bilingual(
        &self,
        context: &[String],
        max_words: usize,
        limit: usize,
    ) -> Vec<Candidate> {
        let Some(last) = context.last() else {
            return Vec::new();
        };
        let primary = tokenizer::script_of(last);
        if primary == Script::Other {
            return self.next_for_target(context, max_words, limit, primary, 1.0);
        }
        let secondary = if primary == Script::Latin {
            Script::Bengali
        } else {
            Script::Latin
        };
        let secondary_scale = Self::secondary_script_scale(context, secondary);
        let mut out =
            self.next_for_target(context, max_words, limit.saturating_mul(2), primary, 1.0);
        let mut other = self.next_for_target(
            context,
            max_words,
            limit.saturating_mul(2),
            secondary,
            secondary_scale,
        );
        out.append(&mut other);
        out.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.text.cmp(&b.text))
        });
        let mut seen = HashSet::new();
        out.retain(|candidate| seen.insert(candidate.text.to_lowercase()));
        out.truncate(limit);
        out
    }

    /// Weight the non-caret script by how much of the recent context already
    /// uses it. A purely English line keeps Bengali alternatives quiet; a line
    /// that is already code-switching lets them compete.
    fn secondary_script_scale(context: &[String], secondary: Script) -> f32 {
        let recent: Vec<Script> = context
            .iter()
            .rev()
            .take(6)
            .map(|word| tokenizer::script_of(word))
            .filter(|script| *script != Script::Other)
            .collect();
        if recent.is_empty() {
            return 0.72;
        }
        let matches = recent.iter().filter(|script| **script == secondary).count();
        0.55 + 0.4 * (matches as f32 / recent.len() as f32)
    }

    fn next_for_target(
        &self,
        context: &[String],
        max_words: usize,
        limit: usize,
        target: Script,
        score_scale: f32,
    ) -> Vec<Candidate> {
        let max_words = max_words.clamp(1, 18);
        let mut out: Vec<Candidate> = Vec::new();

        if let Some((phrase, count)) = self.phrase_continuation(context, max_words, target) {
            let len = phrase.len();
            out.push(Candidate {
                text: phrase.join(" "),
                score: (count as f32 * 10.0 + len as f32) * score_scale,
                kind: if len >= 4 {
                    SuggestionKind::Sentence
                } else {
                    SuggestionKind::Phrase
                },
            });
        }

        if let Some((chain, score)) = self.chain(context, max_words, target) {
            let text = chain.join(" ");
            if !out.iter().any(|c| c.text == text) {
                let len = chain.len();
                out.push(Candidate {
                    text,
                    score: score * score_scale,
                    kind: if len >= 4 {
                        SuggestionKind::Sentence
                    } else {
                        SuggestionKind::Phrase
                    },
                });
            }
        }

        let mut singles = self.next_word_scores(context);
        singles.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        for (word, score) in singles.into_iter() {
            if !script_compatible(&word, target) {
                continue;
            }
            if !out.iter().any(|c| c.text == word) {
                out.push(Candidate {
                    text: word,
                    score: score * score_scale,
                    kind: SuggestionKind::NextWord,
                });
            }
        }
        out.truncate(limit);
        out
    }

    /// Spell correction only when the typed word is unknown and a much more
    /// frequent near-neighbour exists (plan §16).
    /// A finished word may only be rewritten for an explicit high-confidence
    /// typo. Edit-distance guessing is reserved for in-progress prefixes,
    /// where the writer's intent is still visible; applying it to a finished
    /// line turns valid words into different ones ("late" → "later").
    pub fn spellfix_high_confidence(&self, word: &str) -> Option<Candidate> {
        let lower = word.to_lowercase();
        HIGH_CONFIDENCE_FIXES
            .iter()
            .find(|(typo, _)| *typo == lower)
            .map(|(_, fixed)| Candidate {
                text: apply_case(word, fixed),
                score: 1_000.0,
                kind: SuggestionKind::Correction,
            })
    }

    pub fn spellfix(&self, word: &str, context: &[String]) -> Option<Candidate> {
        let lower = word.to_lowercase();
        let typed: Vec<char> = lower.chars().collect();
        if typed.len() < 3 || self.counts.words.contains_key(&lower) {
            return None;
        }
        if let Some((_, fixed)) = HIGH_CONFIDENCE_FIXES
            .iter()
            .find(|(typo, _)| *typo == lower)
        {
            return Some(Candidate {
                text: apply_case(word, fixed),
                score: 1_000.0,
                kind: SuggestionKind::Correction,
            });
        }
        let max_distance = if typed.len() >= 6 { 2 } else { 1 };
        let target = tokenizer::script_of(word);
        let previous = context.last();
        let mut best: Option<(String, f32, usize)> = None;
        for (candidate, &count) in &self.counts.words {
            if count < 10 || !script_compatible(candidate, target) {
                continue;
            }
            let cand: Vec<char> = candidate.chars().collect();
            if cand.len().abs_diff(typed.len()) > max_distance {
                continue;
            }
            let distance = levenshtein(&typed, &cand, max_distance);
            if distance == 0 || distance > max_distance {
                continue;
            }
            let context_boost = previous
                .and_then(|prev| self.counts.bigrams.get(&(prev.clone(), candidate.clone())))
                .copied()
                .unwrap_or(0) as f32
                * 12.0;
            let score = count as f32 + context_boost - distance as f32 * 8.0;
            let better = match &best {
                None => true,
                Some((best_text, best_score, best_distance)) => {
                    score > *best_score
                        || (score == *best_score
                            && (distance < *best_distance
                                || (distance == *best_distance && candidate < best_text)))
                }
            };
            if better {
                best = Some((candidate.clone(), score, distance));
            }
        }
        best.map(|(text, score, _)| Candidate {
            text: apply_case(word, &text),
            score,
            kind: SuggestionKind::Correction,
        })
    }

    fn phrase_continuation(
        &self,
        context: &[String],
        max_words: usize,
        target: Script,
    ) -> Option<(Vec<String>, u32)> {
        let max_k = context.len().min(6);
        for k in (1..=max_k).rev() {
            let suffix = &context[context.len() - k..];
            let mut best: Option<(Vec<String>, u32)> = None;
            for (phrase, &count) in &self.counts.phrases {
                let phrase_words: Vec<&str> = phrase.split(' ').collect();
                if phrase_words.len() <= k
                    || !phrase_words[..k]
                        .iter()
                        .zip(suffix)
                        .all(|(phrase_word, context_word)| phrase_word == context_word)
                    || !script_compatible(phrase_words[0], target)
                    || !phrase_words[k..]
                        .iter()
                        .all(|phrase_word| script_compatible(phrase_word, target))
                {
                    continue;
                }
                let rest: Vec<String> = phrase_words[k..]
                    .iter()
                    .map(|word| (*word).to_string())
                    .collect();
                if rest.len() > max_words {
                    continue;
                }
                let better = match &best {
                    None => true,
                    Some((best_rest, best_count)) => {
                        count > *best_count || (count == *best_count && rest < *best_rest)
                    }
                };
                if better {
                    best = Some((rest, count));
                }
            }
            if best.is_some() {
                return best;
            }
        }
        None
    }

    fn chain(
        &self,
        context: &[String],
        max_words: usize,
        target: Script,
    ) -> Option<(Vec<String>, f32)> {
        let mut history: Vec<String> = context.to_vec();
        let mut words: Vec<String> = Vec::new();
        let mut score = 0.0f32;
        for step in 0..max_words {
            let mut scores = self.next_word_scores(&history);
            if scores.is_empty() {
                break;
            }
            scores.sort_by(|a, b| {
                b.1.partial_cmp(&a.1)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.0.cmp(&b.0))
            });
            let (word, word_score) = scores.remove(0);
            if !script_compatible(&word, target) {
                break;
            }
            if step > 0 && word_score < 2.0 {
                break;
            }
            if words.last() == Some(&word) {
                break;
            }
            score = word_score;
            words.push(word.clone());
            history.push(word);
            if history.len() > 4 {
                history.remove(0);
            }
        }
        if words.is_empty() {
            None
        } else {
            Some((words, score))
        }
    }

    fn next_word_scores(&self, context: &[String]) -> Vec<(String, f32)> {
        let Some(previous) = context.last() else {
            return Vec::new();
        };
        let before_previous = if context.len() >= 2 {
            Some(&context[context.len() - 2])
        } else {
            None
        };
        let mut map: HashMap<String, f32> = HashMap::new();
        for ((a, b), count) in &self.counts.bigrams {
            if a == previous {
                *map.entry(b.clone()).or_insert(0.0) += *count as f32;
            }
        }
        if let Some(prev2) = before_previous {
            for ((a, b, c), count) in &self.counts.trigrams {
                if a == prev2 && b == previous {
                    *map.entry(c.clone()).or_insert(0.0) += *count as f32 * 2.0;
                }
            }
        }
        map.into_iter().collect()
    }

    pub fn forget(&mut self, word: &str) {
        let word = word.to_lowercase();
        self.counts.words.remove(&word);
        self.counts
            .bigrams
            .retain(|(a, b), _| a != &word && b != &word);
        self.counts
            .trigrams
            .retain(|(a, b, c), _| a != &word && b != &word && c != &word);
        self.counts
            .phrases
            .retain(|phrase, _| !phrase.split(' ').any(|part| part == word));
    }

    /// Most used learned phrases, for the learning panel. `min_count` hides
    /// the seeded corpus until the user has actually repeated a phrase.
    pub fn top_phrases(&self, limit: usize, min_count: u32) -> Vec<(String, u32)> {
        let mut phrases: Vec<(String, u32)> = self
            .counts
            .phrases
            .iter()
            .filter(|(_, count)| **count >= min_count)
            .map(|(phrase, count)| (phrase.clone(), *count))
            .collect();
        phrases.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        phrases.truncate(limit);
        phrases
    }
}

fn script_compatible(word: &str, target: Script) -> bool {
    target == Script::Other || tokenizer::script_of(word) == target
}

fn apply_case(typed: &str, word: &str) -> String {
    let mut chars = word.chars();
    match (typed.chars().next(), chars.next()) {
        (Some(typed_first), Some(word_first)) if typed_first.is_uppercase() => {
            word_first.to_uppercase().collect::<String>() + chars.as_str()
        }
        _ => word.to_string(),
    }
}

fn levenshtein(a: &[char], b: &[char], max: usize) -> usize {
    if a.len().abs_diff(b.len()) > max {
        return max + 1;
    }
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        current[0] = i;
        let mut row_min = current[0];
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            current[j] = (previous[j] + 1)
                .min(current[j - 1] + 1)
                .min(previous[j - 1] + cost);
            row_min = row_min.min(current[j]);
        }
        if row_min > max {
            return max + 1;
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        tokenizer::words(text)
    }

    #[test]
    fn merge_seed_fills_a_stale_profile() {
        let mut predictor = Predictor::new();
        predictor.replace_counts(Counts::default());
        predictor.merge_seed();
        assert!(predictor.counts().words.contains_key("meeting"));
        assert!(predictor
            .counts()
            .phrases
            .keys()
            .any(|phrase| phrase.contains("the meeting is")));
    }

    #[test]
    fn bengali_high_confidence_fix() {
        let predictor = Predictor::new();
        let fix = predictor
            .spellfix_high_confidence("ধন্নবাদ")
            .expect("a known Bengali typo");
        assert_eq!(fix.text, "ধন্যবাদ");
        assert!(predictor.spellfix_high_confidence("ধন্যবাদ").is_none());
    }

    #[test]
    fn predicts_next_word_from_seed_corpus() {
        let predictor = Predictor::new();
        let context = words("SpaceX will launch an unmanned");
        let out = predictor.next(&context, 18, 3);
        assert!(
            out.iter().any(|c| c.text.contains("spacecraft")),
            "got {out:?}"
        );
    }

    #[test]
    fn completes_word_after_two_letters() {
        let predictor = Predictor::new();
        let out = predictor.complete("ba", &words("i will get"), 3);
        assert!(out.iter().any(|c| c.text == "back"), "got {out:?}");
        assert!(predictor.complete("b", &[], 3).is_empty());
    }

    #[test]
    fn corrects_common_typo() {
        let predictor = Predictor::new();
        let fix = predictor.spellfix("recieve", &[]);
        assert_eq!(fix.map(|c| c.text), Some("receive".to_string()));
        let fix = predictor.spellfix("ধন্নবাদ", &[]);
        assert_eq!(fix.map(|c| c.text), Some("ধন্যবাদ".to_string()));
    }

    #[test]
    fn phrase_is_capped_at_eighteen_words() {
        let mut predictor = Predictor::new();
        let long = (1..=30)
            .map(|i| format!("word{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        predictor.observe(&long, &HashSet::new());
        let out = predictor.next(&["word1".to_string()], 18, 3);
        let best = out.first().expect("a suggestion");
        assert!(best.text.split_whitespace().count() <= 18);
    }

    #[test]
    fn learns_new_transitions() {
        let mut predictor = Predictor::new();
        for _ in 0..4 {
            predictor.observe("quantum widget assembly", &HashSet::new());
        }
        let out = predictor.next(&["quantum".to_string()], 18, 3);
        assert!(out.iter().any(|c| c.text.contains("widget")), "got {out:?}");
    }

    #[test]
    fn forgotten_words_are_not_learned() {
        let mut predictor = Predictor::new();
        let mut skip = HashSet::new();
        skip.insert("secretproject".to_string());
        predictor.observe("secretproject alpha", &skip);
        assert!(!predictor.counts().words.contains_key("secretproject"));
    }

    #[test]
    fn bengali_prediction_works() {
        let predictor = Predictor::new();
        let out = predictor.next(&words("আমি"), 18, 3);
        assert!(!out.is_empty(), "expected a Bengali continuation");
    }

    #[test]
    fn bengali_context_never_suggests_latin() {
        let predictor = Predictor::new();
        for context in [words("আমি"), words("আপনি"), words("আজ আমরা")] {
            let out = predictor.next(&context, 18, 5);
            for candidate in &out {
                assert_eq!(
                    tokenizer::script_of(&candidate.text),
                    Script::Bengali,
                    "latin candidate {:?} for context {:?}",
                    candidate.text,
                    context
                );
            }
        }
    }

    #[test]
    fn latin_context_never_suggests_bengali() {
        let predictor = Predictor::new();
        for context in [
            words("i will get"),
            words("please"),
            words("spacex will launch an unmanned"),
        ] {
            let out = predictor.next(&context, 18, 5);
            for candidate in &out {
                assert_eq!(
                    tokenizer::script_of(&candidate.text),
                    Script::Latin,
                    "bengali candidate {:?} for context {:?}",
                    candidate.text,
                    context
                );
            }
        }
    }

    #[test]
    fn bilingual_next_keeps_primary_script_and_offers_the_other() {
        let mut predictor = Predictor::new();
        let empty = HashSet::new();
        predictor.observe("hello world", &empty);
        predictor.observe("hello আমি", &empty);

        let latin = predictor.next(&words("hello"), 4, 4);
        assert!(
            latin.iter().any(|candidate| candidate.text == "world"),
            "got {latin:?}"
        );
        assert!(latin
            .iter()
            .all(|candidate| tokenizer::script_of(&candidate.text) == Script::Latin));

        let both = predictor.next_bilingual(&words("hello"), 4, 4);
        assert!(
            both.iter().any(|candidate| candidate.text == "world"),
            "got {both:?}"
        );
        assert!(
            both.iter().any(|candidate| candidate.text == "আমি"),
            "got {both:?}"
        );
        assert_eq!(
            tokenizer::script_of(&both[0].text),
            Script::Latin,
            "the caret script should stay first: {both:?}"
        );
    }

    #[test]
    fn mixed_context_raises_the_secondary_script_weight() {
        let english = words("hello there friend");
        assert!(
            Predictor::secondary_script_scale(&english, Script::Bengali) < 0.6,
            "a pure English line must not promote Bengali"
        );
        let mixed = vec!["hello".to_string(), "আমি".to_string(), "ভালো".to_string()];
        assert!(
            Predictor::secondary_script_scale(&mixed, Script::Bengali) > 0.7,
            "a line already using Bengali should let it compete"
        );
    }

    #[test]
    fn completions_stay_in_the_typed_script() {
        let predictor = Predictor::new();
        let bengali = predictor.complete("আম", &[], 8);
        assert!(!bengali.is_empty(), "expected Bengali completions");
        for candidate in &bengali {
            assert_eq!(tokenizer::script_of(&candidate.text), Script::Bengali);
        }

        let latin = predictor.complete("ba", &words("i will get"), 8);
        assert!(!latin.is_empty(), "expected Latin completions");
        for candidate in &latin {
            assert_eq!(tokenizer::script_of(&candidate.text), Script::Latin);
        }
    }
}
