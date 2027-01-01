//! Physical-keyboard Bengali/English input for the visible Lekhok surfaces.
//!
//! A temporary low-level keyboard hook exists only while Auto or a Bengali
//! layout is selected and a Lekhok surface is visible (policy exceptions
//! B.2/B.3). It converts or detects physical keys through the same shared Rust
//! layout, transliteration and automatic-layout tables as the editor and
//! on-screen keyboard, sends only committed words/delimiters with explicit
//! `SendInput`, ignores injected events, passes shortcuts and own-window keys
//! through, and removes itself on selection change/hide/quit. It never logs,
//! learns, or persists key content.

use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Mutex;

use tauri::Emitter;

use lekhok_core::auto_layout::{AutoLayoutState, AutoSnapshot, MAX_AUTO_STROKES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyboardLayout {
    English,
    Avro,
    UniBijoy,
    UniBijoyOld,
    Auto,
}

impl KeyboardLayout {
    pub(crate) fn from_settings(language: &str, bengali_input: &str) -> Self {
        match language {
            "auto" => Self::Auto,
            "bengali" => match bengali_input {
                "unibijoy" => Self::UniBijoy,
                "unibijoy_old" => Self::UniBijoyOld,
                _ => Self::Avro,
            },
            _ => Self::English,
        }
    }

    fn code(self) -> u8 {
        match self {
            Self::English => 0,
            Self::Avro => 1,
            Self::UniBijoy => 2,
            Self::UniBijoyOld => 3,
            Self::Auto => 4,
        }
    }

    fn from_code(code: u8) -> Self {
        match code {
            1 => Self::Avro,
            2 => Self::UniBijoy,
            3 => Self::UniBijoyOld,
            4 => Self::Auto,
            _ => Self::English,
        }
    }

    fn uses_altgr(self) -> bool {
        matches!(self, Self::UniBijoyOld | Self::Auto)
    }
}

#[derive(Debug)]
enum HookOutput {
    Preview {
        preview: String,
        board: Option<String>,
        message: Option<String>,
        error: bool,
    },
    SendText {
        text: String,
    },
    SendTextKey {
        text: String,
        key: &'static str,
    },
    /// Re-emit the compose overlay after the hook cycled the selected chip.
    ComposeSelection {
        preview: String,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Modifiers {
    shift: bool,
    ctrl: bool,
    alt: bool,
    left_alt: bool,
    win: bool,
}

/// Layout-independent physical key identity. Printable keys come from US
/// Set-1 scan-code positions, so a host OS layout (QWERTY, AZERTY, Bangla,
/// Dvorak, ...) cannot change what a physical position types in Lekhok.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ComposeKey {
    Char(char),
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    Delete,
    Function(u8),
    Space,
    Enter,
    Tab,
    Backspace,
    Escape,
    CapsLock,
    RightAlt,
    Modifier,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ComposeChordKey {
    Char(char),
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    Delete,
    Function(u8),
    Space,
    Enter,
    Tab,
    Backspace,
    Escape,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ComposeAcceptChord {
    ctrl: bool,
    alt: bool,
    shift: bool,
    win: bool,
    key: ComposeChordKey,
}

const DEFAULT_COMPOSE_ACCEPT: ComposeAcceptChord = ComposeAcceptChord {
    ctrl: false,
    alt: false,
    shift: true,
    win: false,
    key: ComposeChordKey::Space,
};

struct ComposeState {
    latin: String,
    strokes: Vec<(char, bool, bool)>,
    auto: Option<AutoLayoutState>,
    altgr: bool,
    right_alt_down: bool,
    right_alt_used: bool,
    target_fg: isize,
    target_focus: isize,
    swallowed: Vec<u32>,
}

impl ComposeState {
    const fn new() -> Self {
        Self {
            latin: String::new(),
            strokes: Vec::new(),
            auto: None,
            altgr: false,
            right_alt_down: false,
            right_alt_used: false,
            target_fg: 0,
            target_focus: 0,
            swallowed: Vec::new(),
        }
    }

    fn clear_word(&mut self) -> bool {
        let auto_had_word = self.auto.as_ref().is_some_and(|auto| !auto.is_empty());
        let had = !self.latin.is_empty()
            || !self.strokes.is_empty()
            || auto_had_word
            || self.altgr
            || self.right_alt_down
            || self.right_alt_used;
        self.latin.clear();
        self.strokes.clear();
        if let Some(auto) = self.auto.as_mut() {
            auto.clear_word();
        }
        self.altgr = false;
        self.right_alt_down = false;
        self.right_alt_used = false;
        had
    }

    fn clear_auto_session(&mut self) {
        if let Some(auto) = self.auto.as_mut() {
            auto.clear_all();
        }
    }

    fn word_is_empty(&self) -> bool {
        self.latin.is_empty()
            && self.strokes.is_empty()
            && self.auto.as_ref().is_none_or(AutoLayoutState::is_empty)
    }

    fn swallow(&mut self, key_id: u32) {
        if !self.swallowed.contains(&key_id) {
            self.swallowed.push(key_id);
        }
    }

    fn is_swallowed(&self, key_id: u32) -> bool {
        self.swallowed.contains(&key_id)
    }

    fn release_swallow(&mut self, key_id: u32) -> bool {
        if let Some(index) = self.swallowed.iter().position(|value| *value == key_id) {
            self.swallowed.swap_remove(index);
            true
        } else {
            false
        }
    }
}

static LAYOUT: AtomicU8 = AtomicU8::new(0);
static ACTIVE: AtomicBool = AtomicBool::new(false);
static GENERATION: AtomicU64 = AtomicU64::new(0);
static SENDER: Mutex<Option<Sender<HookOutput>>> = Mutex::new(None);
static COMPOSE: Mutex<ComposeState> = Mutex::new(ComposeState::new());
static COMPOSE_ACCEPT: Mutex<ComposeAcceptChord> = Mutex::new(DEFAULT_COMPOSE_ACCEPT);
static GATE_ALLOWED: AtomicBool = AtomicBool::new(false);
static GATE_FG: AtomicIsize = AtomicIsize::new(0);
static GATE_FOCUS: AtomicIsize = AtomicIsize::new(0);

#[cfg(windows)]
static HOOK: AtomicIsize = AtomicIsize::new(0);
#[cfg(windows)]
static HOOK_THREAD: AtomicU32 = AtomicU32::new(0);
#[cfg(windows)]
static HOOK_HANDLE: Mutex<Option<std::thread::JoinHandle<()>>> = Mutex::new(None);

fn lock_compose() -> std::sync::MutexGuard<'static, ComposeState> {
    COMPOSE.lock().unwrap_or_else(|error| error.into_inner())
}

fn parse_compose_chord_key(token: &str) -> Option<ComposeChordKey> {
    Some(match token {
        "space" => ComposeChordKey::Space,
        "enter" => ComposeChordKey::Enter,
        "tab" => ComposeChordKey::Tab,
        "esc" => ComposeChordKey::Escape,
        "backspace" => ComposeChordKey::Backspace,
        "left" => ComposeChordKey::ArrowLeft,
        "right" => ComposeChordKey::ArrowRight,
        "up" => ComposeChordKey::ArrowUp,
        "down" => ComposeChordKey::ArrowDown,
        "home" => ComposeChordKey::Home,
        "end" => ComposeChordKey::End,
        "pageup" => ComposeChordKey::PageUp,
        "pagedown" => ComposeChordKey::PageDown,
        "insert" => ComposeChordKey::Insert,
        "delete" => ComposeChordKey::Delete,
        "backtick" => ComposeChordKey::Char('`'),
        "minus" => ComposeChordKey::Char('-'),
        "equal" => ComposeChordKey::Char('='),
        "comma" => ComposeChordKey::Char(','),
        "period" => ComposeChordKey::Char('.'),
        "slash" => ComposeChordKey::Char('/'),
        "semicolon" => ComposeChordKey::Char(';'),
        "quote" => ComposeChordKey::Char('\''),
        "bracketleft" => ComposeChordKey::Char('['),
        "bracketright" => ComposeChordKey::Char(']'),
        "backslash" => ComposeChordKey::Char('\\'),
        _ if token.len() == 1 => {
            let ch = token.chars().next()?;
            if !ch.is_ascii_alphanumeric() {
                return None;
            }
            ComposeChordKey::Char(ch.to_ascii_lowercase())
        }
        _ if token.starts_with('f') => {
            let number: u8 = token[1..].parse().ok()?;
            if !(1..=12).contains(&number) {
                return None;
            }
            ComposeChordKey::Function(number)
        }
        _ => return None,
    })
}

fn parse_compose_chord(raw: &str) -> Option<ComposeAcceptChord> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() || trimmed == "none" {
        return None;
    }
    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;
    let mut win = false;
    let mut key = None;
    for part in trimmed.split('+') {
        let token = part.trim();
        if token.is_empty() {
            continue;
        }
        match token {
            "ctrl" => ctrl = true,
            "alt" => alt = true,
            "shift" => shift = true,
            "win" => win = true,
            _ => {
                if key.is_some() {
                    return None;
                }
                key = Some(parse_compose_chord_key(token)?);
            }
        }
    }
    let key = key?;
    if !ctrl && !alt && !shift && !win && key == ComposeChordKey::Space {
        // Plain Space always keeps the raw-preview commit.
        return None;
    }
    Some(ComposeAcceptChord {
        ctrl,
        alt,
        shift,
        win,
        key,
    })
}

/// Apply the canonical `compose.accept_chip` shortcut from Settings. Invalid
/// or reserved values fail closed to the default Shift+Space chord.
pub(crate) fn bind_compose_accept(raw: &str) {
    let chord = parse_compose_chord(raw).unwrap_or(DEFAULT_COMPOSE_ACCEPT);
    let mut slot = COMPOSE_ACCEPT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    *slot = chord;
}

fn current_compose_accept() -> ComposeAcceptChord {
    *COMPOSE_ACCEPT
        .lock()
        .unwrap_or_else(|error| error.into_inner())
}

fn compose_chord_key(key: ComposeKey) -> Option<ComposeChordKey> {
    Some(match key {
        ComposeKey::Char(ch) => ComposeChordKey::Char(ch.to_ascii_lowercase()),
        ComposeKey::ArrowLeft => ComposeChordKey::ArrowLeft,
        ComposeKey::ArrowRight => ComposeChordKey::ArrowRight,
        ComposeKey::ArrowUp => ComposeChordKey::ArrowUp,
        ComposeKey::ArrowDown => ComposeChordKey::ArrowDown,
        ComposeKey::Home => ComposeChordKey::Home,
        ComposeKey::End => ComposeChordKey::End,
        ComposeKey::PageUp => ComposeChordKey::PageUp,
        ComposeKey::PageDown => ComposeChordKey::PageDown,
        ComposeKey::Insert => ComposeChordKey::Insert,
        ComposeKey::Delete => ComposeChordKey::Delete,
        ComposeKey::Function(number) => ComposeChordKey::Function(number),
        ComposeKey::Space => ComposeChordKey::Space,
        ComposeKey::Enter => ComposeChordKey::Enter,
        ComposeKey::Tab => ComposeChordKey::Tab,
        ComposeKey::Backspace => ComposeChordKey::Backspace,
        ComposeKey::Escape => ComposeChordKey::Escape,
        ComposeKey::CapsLock | ComposeKey::RightAlt | ComposeKey::Modifier | ComposeKey::Other => {
            return None
        }
    })
}

fn compose_accept_matches(key: ComposeKey, mods: Modifiers) -> bool {
    let Some(chord_key) = compose_chord_key(key) else {
        return false;
    };
    let chord = current_compose_accept();
    chord_key == chord.key
        && mods.ctrl == chord.ctrl
        && mods.alt == chord.alt
        && mods.shift == chord.shift
        && mods.win == chord.win
}

/// Plain number keys 1-4 select the matching visible suggestion chip while a
/// compose word is active. Modifier chords keep their normal meaning.
fn compose_number_slot(key: ComposeKey, mods: Modifiers) -> Option<usize> {
    if mods.ctrl || mods.alt || mods.shift || mods.win {
        return None;
    }
    match key {
        ComposeKey::Char(ch @ '1'..='4') => Some((ch as u8 - b'0') as usize),
        _ => None,
    }
}

fn enqueue(output: HookOutput) {
    if let Ok(slot) = SENDER.lock() {
        if let Some(sender) = slot.as_ref() {
            let _ = sender.send(output);
        }
    }
}

fn preview_update(preview: String, message: Option<String>, error: bool) -> HookOutput {
    HookOutput::Preview {
        preview,
        board: None,
        message,
        error,
    }
}

fn preview_update_auto(
    snapshot: &AutoSnapshot,
    message: Option<String>,
    error: bool,
) -> HookOutput {
    let board = if snapshot.preview.is_empty() {
        String::new()
    } else {
        snapshot.badge()
    };
    HookOutput::Preview {
        preview: snapshot.preview.clone(),
        board: (!board.is_empty()).then_some(board),
        message,
        error,
    }
}

fn preview_clear() -> HookOutput {
    preview_update(String::new(), None, false)
}

fn layout_key_exists(layout: KeyboardLayout, key: char) -> bool {
    match layout {
        KeyboardLayout::UniBijoyOld => lekhok_core::layout::old::lookup(key).is_some(),
        KeyboardLayout::UniBijoy => lekhok_core::layout::lookup(key).is_some(),
        _ => false,
    }
}

fn altgr_layer_supported(layout: KeyboardLayout, key: char, shift: bool) -> bool {
    if layout != KeyboardLayout::UniBijoyOld {
        return false;
    }
    lekhok_core::layout::old::lookup(key)
        .map(|entry| {
            !(if shift {
                entry.altgr_shift
            } else {
                entry.altgr
            })
            .is_empty()
        })
        .unwrap_or(false)
}

fn render_strokes(layout: KeyboardLayout, strokes: &[(char, bool, bool)]) -> String {
    if layout == KeyboardLayout::UniBijoyOld {
        lekhok_core::layout::old::render_keystrokes(strokes.iter().copied())
    } else {
        lekhok_core::layout::render_keystrokes(strokes.iter().map(|(key, shift, _)| (*key, *shift)))
    }
}

/// Single renderer shared by preview and commit so the shown text can never
/// drift from the text sent on Space/punctuation/Enter/Tab.
fn auto_snapshot(state: &ComposeState) -> AutoSnapshot {
    state
        .auto
        .as_ref()
        .map(AutoLayoutState::snapshot)
        .unwrap_or_else(AutoSnapshot::empty)
}

fn auto_state(state: &mut ComposeState) -> &mut AutoLayoutState {
    state
        .auto
        .get_or_insert_with(|| AutoLayoutState::new(None, None))
}

fn render_word(layout: KeyboardLayout, state: &ComposeState) -> String {
    match layout {
        KeyboardLayout::English => String::new(),
        KeyboardLayout::Avro => lekhok_core::transliterate(&state.latin),
        KeyboardLayout::UniBijoy | KeyboardLayout::UniBijoyOld => {
            render_strokes(layout, &state.strokes)
        }
        KeyboardLayout::Auto => auto_snapshot(state).preview,
    }
}

fn preview_for(layout: KeyboardLayout, state: &ComposeState) -> String {
    if layout == KeyboardLayout::English || state.word_is_empty() {
        String::new()
    } else {
        render_word(layout, state)
    }
}

fn commit_auto_word(state: &mut ComposeState) -> String {
    let snapshot = auto_snapshot(state);
    if let Some(auto) = state.auto.as_mut() {
        auto.set_session(Some(snapshot.board));
    }
    snapshot.preview
}

/// US Set-1 scan codes for the 47 printable keys shared by every Lekhok board.
const US_SCAN_KEYS: &[(u32, char)] = &[
    (0x29, '`'),
    (0x02, '1'),
    (0x03, '2'),
    (0x04, '3'),
    (0x05, '4'),
    (0x06, '5'),
    (0x07, '6'),
    (0x08, '7'),
    (0x09, '8'),
    (0x0A, '9'),
    (0x0B, '0'),
    (0x0C, '-'),
    (0x0D, '='),
    (0x10, 'q'),
    (0x11, 'w'),
    (0x12, 'e'),
    (0x13, 'r'),
    (0x14, 't'),
    (0x15, 'y'),
    (0x16, 'u'),
    (0x17, 'i'),
    (0x18, 'o'),
    (0x19, 'p'),
    (0x1A, '['),
    (0x1B, ']'),
    (0x1E, 'a'),
    (0x1F, 's'),
    (0x20, 'd'),
    (0x21, 'f'),
    (0x22, 'g'),
    (0x23, 'h'),
    (0x24, 'j'),
    (0x25, 'k'),
    (0x26, 'l'),
    (0x27, ';'),
    (0x28, '\''),
    (0x2B, '\\'),
    (0x2C, 'z'),
    (0x2D, 'x'),
    (0x2E, 'c'),
    (0x2F, 'v'),
    (0x30, 'b'),
    (0x31, 'n'),
    (0x32, 'm'),
    (0x33, ','),
    (0x34, '.'),
    (0x35, '/'),
];

fn scan_to_base_key(scan: u32) -> Option<char> {
    US_SCAN_KEYS
        .iter()
        .find(|(code, _)| *code == scan)
        .map(|(_, key)| *key)
}

/// Fallback only for events that carry no scan code (some virtual input
/// drivers). Real hardware and SendInput test seams use the scan-code table.
fn vk_to_base_key(vk: u32) -> Option<char> {
    Some(match vk {
        0x30..=0x39 => (b'0' + (vk - 0x30) as u8) as char,
        0x41..=0x5A => (b'a' + (vk - 0x41) as u8) as char,
        0xBA => ';',
        0xBB => '=',
        0xBC => ',',
        0xBD => '-',
        0xBE => '.',
        0xBF => '/',
        0xC0 => '`',
        0xDB => '[',
        0xDC => '\\',
        0xDD => ']',
        0xDE => '\'',
        _ => return None,
    })
}

fn key_id(vk: u32, scan: u32, extended: bool) -> u32 {
    if scan == 0 {
        0x200 | (vk & 0xFF)
    } else {
        (scan & 0xFF) | if extended { 0x100 } else { 0 }
    }
}

fn classify_key(vk: u32, scan: u32, extended: bool) -> ComposeKey {
    if vk == 0xA5 || (scan == 0x38 && extended) {
        return ComposeKey::RightAlt;
    }
    match vk {
        0x08 => return ComposeKey::Backspace,
        0x09 => return ComposeKey::Tab,
        0x0D if !extended => return ComposeKey::Enter,
        0x20 => return ComposeKey::Space,
        0x1B => return ComposeKey::Escape,
        0x14 => return ComposeKey::CapsLock,
        0x25 if extended => return ComposeKey::ArrowLeft,
        0x26 if extended => return ComposeKey::ArrowUp,
        0x27 if extended => return ComposeKey::ArrowRight,
        0x28 if extended => return ComposeKey::ArrowDown,
        0x21 if extended => return ComposeKey::PageUp,
        0x22 if extended => return ComposeKey::PageDown,
        0x23 if extended => return ComposeKey::End,
        0x24 if extended => return ComposeKey::Home,
        0x2D if extended => return ComposeKey::Insert,
        0x2E if extended => return ComposeKey::Delete,
        0x70..=0x7B => return ComposeKey::Function((vk - 0x6F) as u8),
        0x10 | 0x11 | 0x12 | 0x5B | 0x5C | 0xA0..=0xA4 => return ComposeKey::Modifier,
        _ => {}
    }
    if extended {
        return ComposeKey::Other;
    }
    let mapped = if scan == 0 {
        vk_to_base_key(vk)
    } else {
        scan_to_base_key(scan)
    };
    mapped.map(ComposeKey::Char).unwrap_or(ComposeKey::Other)
}

fn shifted_key(key: char) -> char {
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

/// Avro word characters match the shared transliterer's in-word controls:
/// letters/digits, `+` hasant, apostrophe, backtick controls, `:` visarga,
/// `^` chandrabindu and `$` taka. Ordinary punctuation still commits the word.
fn is_avro_word_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, '+' | '\'' | '`' | ':' | '^' | '$')
}

fn process_keydown(
    state: &mut ComposeState,
    layout: KeyboardLayout,
    key: ComposeKey,
    key_id: u32,
    target_fg: isize,
    target_focus: isize,
    allowed: bool,
    mods: Modifiers,
) -> (bool, Vec<HookOutput>) {
    let mut actions = Vec::new();
    if layout == KeyboardLayout::English {
        if state.clear_word() {
            actions.push(preview_clear());
        }
        state.release_swallow(key_id);
        return (false, actions);
    }
    if matches!(key, ComposeKey::Modifier | ComposeKey::CapsLock) {
        state.release_swallow(key_id);
        return (false, actions);
    }
    if key == ComposeKey::RightAlt && !layout.uses_altgr() {
        state.release_swallow(key_id);
        return (false, actions);
    }
    // Never compose across a target/field change or while the privacy gate is
    // not confirmed for the current foreground app.
    if state.target_fg != target_fg || state.target_focus != target_focus {
        state.target_fg = target_fg;
        state.target_focus = target_focus;
        let had = state.clear_word();
        state.clear_auto_session();
        if had {
            actions.push(preview_clear());
        }
    }
    if !allowed {
        let had = state.clear_word();
        state.clear_auto_session();
        if had {
            actions.push(preview_clear());
        }
        state.release_swallow(key_id);
        return (false, actions);
    }
    // UniBijoy Old: right Alt is AltGr. A tap toggles the one-shot layer
    // (matching the on-screen AltGr key) and holding it applies AltGr while
    // held. Standard left Alt/Ctrl/Win shortcuts pass through.
    if key == ComposeKey::RightAlt {
        if state.right_alt_down || state.is_swallowed(key_id) {
            // Auto-repeat while held (including after a target change) must
            // not retoggle the layer.
            return (true, actions);
        }
        if mods.ctrl || mods.win || mods.left_alt {
            state.release_swallow(key_id);
            return (false, actions);
        }
        state.right_alt_down = true;
        state.right_alt_used = false;
        state.swallow(key_id);
        return (true, actions);
    }
    if state.right_alt_down {
        state.right_alt_used = true;
    }
    let altgr_held =
        layout.uses_altgr() && state.right_alt_down && !mods.ctrl && !mods.left_alt && !mods.win;
    let swallow = |state: &mut ComposeState, key_id: u32| {
        state.swallow(key_id);
        true
    };
    if compose_accept_matches(key, mods) {
        if state.word_is_empty() {
            state.release_swallow(key_id);
            return (false, actions);
        }
        let preview = preview_for(layout, state);
        let rendered = if let Some(chip) = crate::compose_suggest::selected_text_for(&preview) {
            if layout == KeyboardLayout::Auto {
                let _ = commit_auto_word(state);
            }
            chip
        } else if layout == KeyboardLayout::Auto {
            commit_auto_word(state)
        } else {
            render_word(layout, state)
        };
        state.clear_word();
        actions.push(preview_clear());
        actions.push(HookOutput::SendText {
            text: format!("{rendered} "),
        });
        return (swallow(state, key_id), actions);
    }
    if mods.ctrl || mods.win || mods.left_alt || (mods.alt && !altgr_held) {
        let had = state.clear_word();
        state.clear_auto_session();
        if had {
            actions.push(preview_clear());
        }
        state.release_swallow(key_id);
        return (false, actions);
    }

    if let Some(slot) = compose_number_slot(key, mods) {
        if !state.word_is_empty() && !altgr_held && !state.altgr {
            let preview = preview_for(layout, state);
            if let Some(chip) = crate::compose_suggest::numbered_text_for(&preview, slot) {
                if layout == KeyboardLayout::Auto {
                    let _ = commit_auto_word(state);
                }
                state.clear_word();
                actions.push(preview_clear());
                actions.push(HookOutput::SendText {
                    text: format!("{chip} "),
                });
                return (swallow(state, key_id), actions);
            }
        }
    }

    match key {
        ComposeKey::Backspace => {
            // Backspace edits the local compose buffer first.
            if state.word_is_empty() {
                state.altgr = false;
                state.release_swallow(key_id);
                return (false, actions);
            }
            if layout == KeyboardLayout::Auto {
                let snapshot = auto_state(state).backspace();
                state.altgr = false;
                if snapshot.preview.is_empty() {
                    actions.push(preview_clear());
                } else {
                    actions.push(preview_update_auto(&snapshot, None, false));
                }
                return (swallow(state, key_id), actions);
            }
            if !state.latin.is_empty() {
                state.latin.pop();
            } else {
                state.strokes.pop();
            }
            state.altgr = false;
            let preview = preview_for(layout, state);
            actions.push(preview_update(preview, None, false));
            return (swallow(state, key_id), actions);
        }
        ComposeKey::Space => {
            // Plain Space always keeps the existing raw-preview commit. The
            // configured compose-accept shortcut (default Shift+Space) is
            // handled above and accepts the selected chip when current.
            if state.word_is_empty() {
                state.altgr = false;
                state.release_swallow(key_id);
                return (false, actions);
            }
            let rendered = if layout == KeyboardLayout::Auto {
                commit_auto_word(state)
            } else {
                render_word(layout, state)
            };
            state.clear_word();
            actions.push(preview_clear());
            actions.push(HookOutput::SendText {
                text: format!("{rendered} "),
            });
            return (swallow(state, key_id), actions);
        }
        ComposeKey::ArrowLeft | ComposeKey::ArrowRight => {
            let delta = if key == ComposeKey::ArrowLeft { -1 } else { 1 };
            if !mods.shift && !state.word_is_empty() {
                let preview = preview_for(layout, state);
                if !preview.is_empty()
                    && crate::compose_suggest::cycle_for(&preview, delta).is_some()
                {
                    actions.push(HookOutput::ComposeSelection { preview });
                    return (swallow(state, key_id), actions);
                }
            }
            // Arrows without a chip alternative navigate normally and drop the
            // unfinished word/session.
            let had = state.clear_word();
            state.clear_auto_session();
            if had {
                actions.push(preview_clear());
            }
            state.release_swallow(key_id);
            return (false, actions);
        }
        ComposeKey::Enter => {
            if state.word_is_empty() {
                state.altgr = false;
                state.release_swallow(key_id);
                return (false, actions);
            }
            let rendered = if layout == KeyboardLayout::Auto {
                commit_auto_word(state)
            } else {
                render_word(layout, state)
            };
            state.clear_word();
            actions.push(preview_clear());
            actions.push(HookOutput::SendTextKey {
                text: rendered,
                key: "Enter",
            });
            return (swallow(state, key_id), actions);
        }
        ComposeKey::Tab if !mods.shift => {
            if state.word_is_empty() {
                state.altgr = false;
                state.release_swallow(key_id);
                return (false, actions);
            }
            let rendered = if layout == KeyboardLayout::Auto {
                commit_auto_word(state)
            } else {
                render_word(layout, state)
            };
            state.clear_word();
            actions.push(preview_clear());
            actions.push(HookOutput::SendTextKey {
                text: rendered,
                key: "Tab",
            });
            return (swallow(state, key_id), actions);
        }
        ComposeKey::Tab
        | ComposeKey::Escape
        | ComposeKey::ArrowUp
        | ComposeKey::ArrowDown
        | ComposeKey::Home
        | ComposeKey::End
        | ComposeKey::PageUp
        | ComposeKey::PageDown
        | ComposeKey::Insert
        | ComposeKey::Delete
        | ComposeKey::Function(_)
        | ComposeKey::Other => {
            // Shift+Tab (back-tab) and navigation/function keys pass through
            // and drop an unfinished word/session instead of committing it.
            let had = state.clear_word();
            state.clear_auto_session();
            if had {
                actions.push(preview_clear());
            }
            state.release_swallow(key_id);
            return (false, actions);
        }
        ComposeKey::RightAlt | ComposeKey::Modifier | ComposeKey::CapsLock => {
            state.release_swallow(key_id);
            return (false, actions);
        }
        ComposeKey::Char(base) => {
            let key_char = if mods.shift { shifted_key(base) } else { base };
            if layout == KeyboardLayout::Auto {
                let altgr_active = state.altgr || altgr_held;
                // Bound the in-memory word. At the cap the already visible
                // preview is committed verbatim before the next segment starts.
                if auto_snapshot(state).word_len >= MAX_AUTO_STROKES {
                    let rendered = commit_auto_word(state);
                    state.clear_word();
                    actions.push(preview_clear());
                    if !rendered.is_empty() {
                        actions.push(HookOutput::SendText { text: rendered });
                    }
                }
                let snapshot = auto_state(state).push(base, mods.shift, altgr_active);
                state.altgr = false;
                if snapshot.preview.is_empty() {
                    actions.push(preview_clear());
                } else {
                    actions.push(preview_update_auto(&snapshot, None, false));
                }
                return (swallow(state, key_id), actions);
            }
            if layout == KeyboardLayout::Avro {
                if is_avro_word_char(key_char) {
                    state.latin.push(key_char);
                    state.altgr = false;
                    let preview = preview_for(layout, state);
                    actions.push(preview_update(preview, None, false));
                    return (swallow(state, key_id), actions);
                }
                let rendered = if state.latin.is_empty() {
                    String::new()
                } else {
                    render_word(layout, state)
                };
                state.clear_word();
                actions.push(preview_clear());
                actions.push(HookOutput::SendText {
                    text: format!("{rendered}{key_char}"),
                });
                return (swallow(state, key_id), actions);
            }

            if layout_key_exists(layout, base) {
                let altgr_active =
                    layout == KeyboardLayout::UniBijoyOld && (state.altgr || altgr_held);
                if altgr_active && !altgr_layer_supported(layout, base, mods.shift) {
                    let preview = preview_for(layout, state);
                    actions.push(preview_update(
                        preview,
                        Some(
                            "AltGr layer is only on a, s, d, f, x and c (AltGr+Shift on s, d, f, x, c)."
                                .to_string(),
                        ),
                        true,
                    ));
                    return (swallow(state, key_id), actions);
                }
                state.strokes.push((base, mods.shift, altgr_active));
                state.altgr = false;
                let preview = preview_for(layout, state);
                actions.push(preview_update(preview, None, false));
                return (swallow(state, key_id), actions);
            }

            let rendered = if state.word_is_empty() {
                String::new()
            } else {
                render_word(layout, state)
            };
            state.clear_word();
            actions.push(preview_clear());
            actions.push(HookOutput::SendText {
                text: format!("{rendered}{key_char}"),
            });
            (swallow(state, key_id), actions)
        }
    }
}

/// Right Alt on UniBijoy Old toggles the one-shot AltGr layer when tapped
/// without a composed key. Holding it applies AltGr to keys while held.
fn process_keyup(
    state: &mut ComposeState,
    layout: KeyboardLayout,
    key: ComposeKey,
) -> Option<HookOutput> {
    if !layout.uses_altgr() || key != ComposeKey::RightAlt || !state.right_alt_down {
        return None;
    }
    state.right_alt_down = false;
    let used = std::mem::take(&mut state.right_alt_used);
    if used {
        return None;
    }
    state.altgr = !state.altgr;
    let message = if state.altgr {
        "AltGr on: independent vowels on a, s, d, f, x, c."
    } else {
        "AltGr off."
    };
    let (preview, board) = if layout == KeyboardLayout::Auto {
        let snapshot = auto_snapshot(state);
        let board = if snapshot.preview.is_empty() {
            None
        } else {
            Some(snapshot.badge())
        };
        (snapshot.preview, board)
    } else {
        (preview_for(layout, state), None)
    };
    Some(HookOutput::Preview {
        preview,
        board,
        message: Some(message.to_string()),
        error: false,
    })
}

fn emit_preview(
    app: &tauri::AppHandle,
    preview: &str,
    board: Option<&str>,
    message: Option<&str>,
    error: bool,
) {
    let _ = app.emit(
        "lekhok-keyboard-physical",
        serde_json::json!({
            "preview": preview,
            "board": board.unwrap_or(""),
            "message": message.unwrap_or(""),
            "error": error,
        }),
    );
}

fn worker_loop(app: tauri::AppHandle, receiver: mpsc::Receiver<HookOutput>, generation: u64) {
    while let Ok(output) = receiver.recv() {
        if !ACTIVE.load(Ordering::SeqCst) || GENERATION.load(Ordering::SeqCst) != generation {
            continue;
        }
        match output {
            HookOutput::Preview {
                preview,
                board,
                message,
                error,
            } => {
                emit_preview(&app, &preview, board.as_deref(), message.as_deref(), error);
                crate::compose_suggest::update_preview(&app, &preview, board.as_deref(), error);
            }
            HookOutput::ComposeSelection { preview } => {
                crate::compose_suggest::publish_selection(&app, &preview);
            }
            HookOutput::SendText { text } => {
                crate::compose_suggest::clear(&app);
                if text.is_empty() {
                    continue;
                }
                if let Err(message) = crate::insert_keyboard_text_to_target(&app, &text) {
                    crate::compose_suggest::clear(&app);
                    emit_preview(&app, "", None, Some(&message), true);
                }
            }
            HookOutput::SendTextKey { text, key } => {
                crate::compose_suggest::clear(&app);
                if !text.is_empty() {
                    if let Err(message) = crate::insert_keyboard_text_to_target(&app, &text) {
                        crate::compose_suggest::clear(&app);
                        emit_preview(&app, "", None, Some(&message), true);
                        continue;
                    }
                }
                if let Err(message) = crate::insert_keyboard_key_to_target(&app, key) {
                    crate::compose_suggest::clear(&app);
                    emit_preview(&app, "", None, Some(&message), true);
                }
            }
        }
    }
}

pub(crate) fn gate_snapshot() -> Option<(isize, isize)> {
    if !GATE_ALLOWED.load(Ordering::SeqCst) {
        return None;
    }
    let foreground = GATE_FG.load(Ordering::SeqCst);
    let focus = GATE_FOCUS.load(Ordering::SeqCst);
    (foreground != 0).then_some((foreground, focus))
}

/// Clear the in-memory word when the overlay sees the target/caret/gate change.
pub(crate) fn discard_for_overlay(app: &tauri::AppHandle) {
    let mut state = lock_compose();
    let had = state.clear_word();
    state.clear_auto_session();
    drop(state);
    crate::compose_suggest::clear(app);
    if had {
        emit_preview(app, "", None, None, false);
    }
}

/// Keep the physical hook in step with the visible Lekhok surfaces and the
/// active writing language. Bengali with any Lekhok surface visible owns the
/// hook; English/Auto or a hidden app releases it immediately.
pub(crate) fn sync(app: &tauri::AppHandle, layout: KeyboardLayout, surface_visible: bool) {
    let should_run = surface_visible && layout != KeyboardLayout::English;
    if !should_run {
        if ACTIVE.load(Ordering::SeqCst) {
            crate::compose_suggest::clear(app);
            emit_preview(app, "", None, None, false);
            stop();
        } else {
            LAYOUT.store(layout.code(), Ordering::SeqCst);
            let mut state = lock_compose();
            state.clear_word();
            state.clear_auto_session();
            state.swallowed.clear();
            state.target_fg = 0;
            state.target_focus = 0;
        }
        return;
    }
    if ACTIVE.load(Ordering::SeqCst) {
        let previous = KeyboardLayout::from_code(LAYOUT.swap(layout.code(), Ordering::SeqCst));
        if previous != layout {
            let mut state = lock_compose();
            let had = state.clear_word();
            state.clear_auto_session();
            drop(state);
            if had {
                crate::compose_suggest::clear(app);
                enqueue(preview_clear());
            }
        }
        return;
    }
    start(app.clone(), layout);
}

pub(crate) fn reset_compose() {
    let mut state = lock_compose();
    state.clear_word();
    state.clear_auto_session();
}

pub(crate) fn cancel(app: &tauri::AppHandle) {
    reset_compose();
    crate::compose_suggest::clear(app);
    if ACTIVE.load(Ordering::SeqCst) {
        emit_preview(app, "", None, None, false);
    }
}

pub(crate) fn shutdown(app: &tauri::AppHandle) {
    cancel(app);
    stop();
}

pub(crate) fn is_active() -> bool {
    #[cfg(windows)]
    {
        ACTIVE.load(Ordering::SeqCst) && HOOK.load(Ordering::SeqCst) != 0
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub(crate) fn start(app: tauri::AppHandle, layout: KeyboardLayout) {
    crate::compose_suggest::clear(&app);
    LAYOUT.store(layout.code(), Ordering::SeqCst);
    {
        let mut state = lock_compose();
        state.clear_word();
        state.clear_auto_session();
        state.swallowed.clear();
        state.target_fg = 0;
        state.target_focus = 0;
    }
    if ACTIVE.swap(true, Ordering::SeqCst) {
        enqueue(preview_clear());
        return;
    }
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    GATE_ALLOWED.store(false, Ordering::SeqCst);
    GATE_FG.store(0, Ordering::SeqCst);
    GATE_FOCUS.store(0, Ordering::SeqCst);

    let (sender, receiver) = mpsc::channel();
    if let Ok(mut slot) = SENDER.lock() {
        *slot = Some(sender);
    }
    let worker_app = app.clone();
    std::thread::spawn(move || worker_loop(worker_app, receiver, generation));

    #[cfg(windows)]
    {
        let gate_app = app;
        std::thread::spawn(move || gate_loop(gate_app, generation));
        let handle = std::thread::spawn(move || hook_thread(generation));
        if let Ok(mut slot) = HOOK_HANDLE.lock() {
            *slot = Some(handle);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        ACTIVE.store(false, Ordering::SeqCst);
    }
}

pub(crate) fn stop() {
    ACTIVE.store(false, Ordering::SeqCst);
    GENERATION.fetch_add(1, Ordering::SeqCst);
    GATE_ALLOWED.store(false, Ordering::SeqCst);
    GATE_FG.store(0, Ordering::SeqCst);
    GATE_FOCUS.store(0, Ordering::SeqCst);
    if let Ok(mut slot) = SENDER.lock() {
        *slot = None;
    }
    {
        let mut state = lock_compose();
        state.clear_word();
        state.clear_auto_session();
        state.swallowed.clear();
        state.target_fg = 0;
        state.target_focus = 0;
    }
    #[cfg(windows)]
    {
        let thread = HOOK_THREAD.swap(0, Ordering::SeqCst);
        if thread != 0 {
            unsafe {
                use windows::Win32::Foundation::{LPARAM, WPARAM};
                use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
                let _ = PostThreadMessageW(thread, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
        let handle = HOOK_HANDLE.lock().ok().and_then(|mut slot| slot.take());
        if let Some(handle) = handle {
            let _ = handle.join();
        }
    }
}

#[cfg(windows)]
fn focused_hwnd(foreground: windows::Win32::Foundation::HWND) -> isize {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetGUIThreadInfo, GetWindowThreadProcessId, GUITHREADINFO,
    };
    unsafe {
        let thread = GetWindowThreadProcessId(foreground, None);
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(thread, &mut info).is_ok() && !info.hwndFocus.0.is_null() {
            info.hwndFocus.0 as isize
        } else {
            0
        }
    }
}

#[cfg(windows)]
fn gate_loop(app: tauri::AppHandle, generation: u64) {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    while ACTIVE.load(Ordering::SeqCst) && GENERATION.load(Ordering::SeqCst) == generation {
        let foreground = unsafe { GetForegroundWindow() };
        let mut pid = 0u32;
        if !foreground.0.is_null() {
            unsafe {
                GetWindowThreadProcessId(foreground, Some(&mut pid));
            }
        }
        let focus = if !foreground.0.is_null() {
            focused_hwnd(foreground)
        } else {
            0
        };
        let allowed = !foreground.0.is_null()
            && pid != 0
            && pid != std::process::id()
            && crate::assist::keyboard_target_allowed(&app).is_ok();
        if ACTIVE.load(Ordering::SeqCst) && GENERATION.load(Ordering::SeqCst) == generation {
            if allowed {
                GATE_FG.store(foreground.0 as isize, Ordering::SeqCst);
                GATE_FOCUS.store(focus, Ordering::SeqCst);
                GATE_ALLOWED.store(true, Ordering::SeqCst);
            } else {
                GATE_ALLOWED.store(false, Ordering::SeqCst);
                GATE_FG.store(0, Ordering::SeqCst);
                GATE_FOCUS.store(0, Ordering::SeqCst);
            }
        }
        for _ in 0..3 {
            if !ACTIVE.load(Ordering::SeqCst) || GENERATION.load(Ordering::SeqCst) != generation {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }
}

#[cfg(windows)]
fn hook_thread(generation: u64) {
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx,
        MSG, WH_KEYBOARD_LL,
    };
    unsafe {
        let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), None, 0) {
            Ok(hook) => hook,
            Err(_) => {
                ACTIVE.store(false, Ordering::SeqCst);
                if let Ok(mut slot) = SENDER.lock() {
                    *slot = None;
                }
                return;
            }
        };
        let thread_id = GetCurrentThreadId();
        HOOK.store(hook.0 as isize, Ordering::SeqCst);
        HOOK_THREAD.store(thread_id, Ordering::SeqCst);
        if !ACTIVE.load(Ordering::SeqCst) || GENERATION.load(Ordering::SeqCst) != generation {
            let _ = UnhookWindowsHookEx(hook);
            let _ = HOOK.compare_exchange(hook.0 as isize, 0, Ordering::SeqCst, Ordering::SeqCst);
            let _ = HOOK_THREAD.compare_exchange(thread_id, 0, Ordering::SeqCst, Ordering::SeqCst);
            return;
        }
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        let _ = UnhookWindowsHookEx(hook);
        let _ = HOOK.compare_exchange(hook.0 as isize, 0, Ordering::SeqCst, Ordering::SeqCst);
        let _ = HOOK_THREAD.compare_exchange(thread_id, 0, Ordering::SeqCst, Ordering::SeqCst);
    }
}

#[cfg(windows)]
unsafe extern "system" fn keyboard_hook(
    code: i32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, GetForegroundWindow, GetWindowThreadProcessId, KBDLLHOOKSTRUCT,
        LLKHF_EXTENDED, LLKHF_INJECTED, LLKHF_LOWER_IL_INJECTED, WM_KEYDOWN, WM_KEYUP,
        WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    let next = || CallNextHookEx(None, code, wparam, lparam);
    if code < 0 || !ACTIVE.load(Ordering::SeqCst) {
        return next();
    }
    let event = wparam.0 as u32;
    let is_down = event == WM_KEYDOWN || event == WM_SYSKEYDOWN;
    let is_up = event == WM_KEYUP || event == WM_SYSKEYUP;
    if !is_down && !is_up {
        return next();
    }
    let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
    if info.flags.0 & (LLKHF_INJECTED.0 | LLKHF_LOWER_IL_INJECTED.0) != 0 {
        return next();
    }
    let vk = info.vkCode;
    let extended = info.flags.0 & LLKHF_EXTENDED.0 != 0;
    let id = key_id(vk, info.scanCode, extended);
    if is_up {
        let layout = KeyboardLayout::from_code(LAYOUT.load(Ordering::SeqCst));
        let (swallowed, output) = {
            let mut state = lock_compose();
            if state.release_swallow(id) {
                let key = classify_key(vk, info.scanCode, extended);
                (true, process_keyup(&mut state, layout, key))
            } else {
                (false, None)
            }
        };
        if let Some(output) = output {
            enqueue(output);
        }
        return if swallowed { LRESULT(1) } else { next() };
    }

    let foreground = GetForegroundWindow();
    if foreground.0.is_null() {
        return next();
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(foreground, Some(&mut pid));
    if pid == 0 || pid == std::process::id() {
        return next();
    }
    let fg_isize = foreground.0 as isize;
    let focus = focused_hwnd(foreground);
    let allowed = GATE_ALLOWED.load(Ordering::SeqCst)
        && GATE_FG.load(Ordering::SeqCst) == fg_isize
        && GATE_FOCUS.load(Ordering::SeqCst) == focus;
    let down = |key: i32| (GetAsyncKeyState(key) as u16 & 0x8000) != 0;
    let mods = Modifiers {
        shift: down(0x10) || down(0xA0) || down(0xA1),
        ctrl: down(0x11) || down(0xA2) || down(0xA3),
        alt: down(0x12) || down(0xA4) || down(0xA5),
        left_alt: down(0xA4),
        win: down(0x5B) || down(0x5C),
    };
    let key = classify_key(vk, info.scanCode, extended);
    let layout = KeyboardLayout::from_code(LAYOUT.load(Ordering::SeqCst));

    let (swallow, actions) = {
        let mut state = lock_compose();
        process_keydown(&mut state, layout, key, id, fg_isize, focus, allowed, mods)
    };
    for action in actions {
        enqueue(action);
    }
    if swallow {
        LRESULT(1)
    } else {
        next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TARGET_FG: isize = 1;
    const TARGET_FOCUS: isize = 2;
    const RIGHT_ALT_ID: u32 = 0x138;

    fn mods(shift: bool) -> Modifiers {
        Modifiers {
            shift,
            ..Modifiers::default()
        }
    }

    /// US physical character -> (base key, shift), matching scan-code mapping.
    fn physical_char(ch: char) -> (char, bool) {
        match ch {
            'A'..='Z' => (ch.to_ascii_lowercase(), true),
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
            other => (other, false),
        }
    }

    fn keydown(
        state: &mut ComposeState,
        layout: KeyboardLayout,
        key: ComposeKey,
        key_id: u32,
        mods: Modifiers,
    ) -> (bool, Vec<HookOutput>) {
        process_keydown(
            state,
            layout,
            key,
            key_id,
            TARGET_FG,
            TARGET_FOCUS,
            true,
            mods,
        )
    }

    fn press_char(
        state: &mut ComposeState,
        layout: KeyboardLayout,
        ch: char,
    ) -> (bool, Vec<HookOutput>) {
        let (base, shift) = physical_char(ch);
        let id = 0x1000 + base as u32 + if shift { 0x100 } else { 0 };
        keydown(state, layout, ComposeKey::Char(base), id, mods(shift))
    }

    fn press_base(
        state: &mut ComposeState,
        layout: KeyboardLayout,
        base: char,
        shift: bool,
    ) -> (bool, Vec<HookOutput>) {
        keydown(
            state,
            layout,
            ComposeKey::Char(base),
            base as u32,
            mods(shift),
        )
    }

    fn press_special(
        state: &mut ComposeState,
        layout: KeyboardLayout,
        key: ComposeKey,
        shift: bool,
    ) -> (bool, Vec<HookOutput>) {
        let id = match key {
            ComposeKey::Space => 0x139,
            ComposeKey::Enter => 0x11C,
            ComposeKey::Tab => 0x10F,
            ComposeKey::Backspace => 0x10E,
            ComposeKey::Escape => 0x101,
            ComposeKey::CapsLock => 0x13A,
            ComposeKey::RightAlt => RIGHT_ALT_ID,
            _ => 0x1FF,
        };
        keydown(state, layout, key, id, mods(shift))
    }

    fn type_text(state: &mut ComposeState, layout: KeyboardLayout, text: &str) -> Vec<String> {
        let mut previews = Vec::new();
        for ch in text.chars() {
            let (swallow, actions) = press_char(state, layout, ch);
            assert!(swallow, "key {ch:?} should be swallowed in {layout:?}");
            previews.push(preview_of(&actions).unwrap_or("").to_string());
        }
        previews
    }

    fn release_right_alt(state: &mut ComposeState, layout: KeyboardLayout) -> Option<HookOutput> {
        state.release_swallow(RIGHT_ALT_ID);
        process_keyup(state, layout, ComposeKey::RightAlt)
    }

    fn preview_of(actions: &[HookOutput]) -> Option<&str> {
        actions.iter().rev().find_map(|action| match action {
            HookOutput::Preview { preview, .. } => Some(preview.as_str()),
            _ => None,
        })
    }

    fn sent_text(actions: &[HookOutput]) -> String {
        actions
            .iter()
            .filter_map(|action| match action {
                HookOutput::SendText { text } => Some(text.clone()),
                HookOutput::SendTextKey { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("")
    }

    fn sent_key(actions: &[HookOutput]) -> Option<&'static str> {
        actions.iter().rev().find_map(|action| match action {
            HookOutput::SendTextKey { key, .. } => Some(*key),
            _ => None,
        })
    }

    #[test]
    fn scan_code_table_maps_all_printable_keys_without_layout_vk() {
        let keys = "`1234567890-=qwertyuiop[]\\asdfghjkl;'zxcvbnm,./";
        assert_eq!(US_SCAN_KEYS.len(), 47);
        assert_eq!(keys.chars().count(), 47);
        let mut scans: Vec<u32> = US_SCAN_KEYS.iter().map(|(scan, _)| *scan).collect();
        scans.sort_unstable();
        scans.dedup();
        assert_eq!(scans.len(), 47);
        for ch in keys.chars() {
            let scan = US_SCAN_KEYS
                .iter()
                .find(|(_, key)| *key == ch)
                .map(|(scan, _)| *scan)
                .expect("scan entry for US key");
            assert_eq!(scan_to_base_key(scan), Some(ch));
            // A host layout may report a different VK for the same physical
            // position; the scan-code position still selects the US key.
            assert_eq!(
                classify_key(0xE2, scan, false),
                ComposeKey::Char(ch),
                "scan {scan:#04x} for {ch:?}"
            );
        }
        assert_eq!(classify_key(0x51, 0x1E, false), ComposeKey::Char('a'));
        assert_eq!(classify_key(0x41, 0x10, false), ComposeKey::Char('q'));
        assert_eq!(classify_key(0xBF, 0x135, true), ComposeKey::Other);
        assert_eq!(classify_key(0x0D, 0x1C, true), ComposeKey::Other);
        assert_eq!(classify_key(0xA5, 0x38, true), ComposeKey::RightAlt);
        assert_eq!(classify_key(0x20, 0x39, false), ComposeKey::Space);
        assert_eq!(classify_key(0x08, 0x0E, false), ComposeKey::Backspace);
        assert_eq!(classify_key(0x09, 0x0F, false), ComposeKey::Tab);
        assert_eq!(classify_key(0x0D, 0x1C, false), ComposeKey::Enter);
        assert_eq!(classify_key(0x1B, 0x01, false), ComposeKey::Escape);
        assert_eq!(classify_key(0x14, 0x3A, false), ComposeKey::CapsLock);
        assert_eq!(classify_key(0xA0, 0x2A, false), ComposeKey::Modifier);
        assert_eq!(classify_key(0x25, 0x14B, true), ComposeKey::ArrowLeft);
        assert_eq!(classify_key(0x27, 0x14D, true), ComposeKey::ArrowRight);
        assert_eq!(classify_key(0x26, 0x148, true), ComposeKey::ArrowUp);
        assert_eq!(classify_key(0x28, 0x150, true), ComposeKey::ArrowDown);
        assert_eq!(classify_key(0x24, 0x147, true), ComposeKey::Home);
        assert_eq!(classify_key(0x23, 0x14F, true), ComposeKey::End);
        assert_eq!(classify_key(0x70, 0x3B, false), ComposeKey::Function(1));
        assert_eq!(classify_key(0x7B, 0x58, false), ComposeKey::Function(12));
        assert_eq!(classify_key(0x25, 0x14B, false), ComposeKey::Other);
        assert_eq!(key_id(0, 0x38, true), RIGHT_ALT_ID);
    }

    #[test]
    fn avro_physical_keys_buffer_preview_and_commit() {
        let mut state = ComposeState::new();
        let previews = type_text(&mut state, KeyboardLayout::Avro, "ami");
        assert_eq!(previews.last().map(String::as_str), Some("আমি"));
        let (swallow, actions) =
            press_special(&mut state, KeyboardLayout::Avro, ComposeKey::Space, false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), "আমি ");
        assert!(state.word_is_empty());
    }

    #[test]
    fn avro_special_rules_match_shared_transliterator() {
        let cases = [
            "ami",
            "bhalo",
            "k+sh",
            "kk",
            "2026",
            "du:kho",
            "ca^d",
            "$500",
            "t``",
            "ek`i",
            "aZDmin",
            "hoThat``",
            "OIrabot",
            "rriju",
            "aZrOmeTik",
            "bishwo",
            "prosonno",
            "ami's",
        ];
        for latin in cases {
            let mut state = ComposeState::new();
            let previews = type_text(&mut state, KeyboardLayout::Avro, latin);
            let mut prefix = String::new();
            for (ch, preview) in latin.chars().zip(previews.iter()) {
                prefix.push(ch);
                let expected_prefix = lekhok_core::transliterate(&prefix);
                assert_eq!(
                    preview, &expected_prefix,
                    "Avro preview after {prefix:?} ({latin:?})"
                );
            }
            let expected = lekhok_core::transliterate(latin);
            assert_eq!(preview_for(KeyboardLayout::Avro, &state), expected);
            let (swallow, actions) =
                press_special(&mut state, KeyboardLayout::Avro, ComposeKey::Space, false);
            assert!(swallow);
            assert_eq!(sent_text(&actions), format!("{expected} "));
            assert!(state.word_is_empty());
        }
    }

    #[test]
    fn avro_punctuation_commits_word_and_delimiter_literally() {
        for (latin, delimiter, expected) in [
            ("ami", ',', "আমি,"),
            ("ami", '.', "আমি."),
            ("ami", '?', "আমি?"),
            ("bhalo", '!', "ভালো!"),
            ("2026", ';', "২০২৬;"),
            ("k+sh", ',', "ক্শ,"),
        ] {
            let mut state = ComposeState::new();
            type_text(&mut state, KeyboardLayout::Avro, latin);
            let (swallow, actions) = press_char(&mut state, KeyboardLayout::Avro, delimiter);
            assert!(swallow);
            assert_eq!(sent_text(&actions), expected, "{latin} + {delimiter}");
            assert!(preview_of(&actions).is_some_and(str::is_empty));
            assert!(state.word_is_empty());
        }
    }

    #[test]
    fn unibijoy_and_old_physical_keys_compose_with_shared_core() {
        let mut new_state = ComposeState::new();
        type_text(&mut new_state, KeyboardLayout::UniBijoy, "dj");
        assert_eq!(preview_for(KeyboardLayout::UniBijoy, &new_state), "কি");
        let (_, new_actions) = press_special(
            &mut new_state,
            KeyboardLayout::UniBijoy,
            ComposeKey::Space,
            false,
        );
        assert_eq!(sent_text(&new_actions), "কি ");

        let mut old_state = ComposeState::new();
        type_text(&mut old_state, KeyboardLayout::UniBijoyOld, "jd");
        assert_eq!(preview_for(KeyboardLayout::UniBijoyOld, &old_state), "কি");
        let (_, old_actions) = press_special(
            &mut old_state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::Space,
            false,
        );
        assert_eq!(sent_text(&old_actions), "কি ");
    }

    #[test]
    fn screenshot_unibijoy_physical_words_commit_amar_son() {
        let mut state = ComposeState::new();
        type_text(&mut state, KeyboardLayout::UniBijoy, "gfmfv");
        let (_, first) = press_special(
            &mut state,
            KeyboardLayout::UniBijoy,
            ComposeKey::Space,
            false,
        );
        assert_eq!(sent_text(&first), "আমার ");
        type_text(&mut state, KeyboardLayout::UniBijoy, "cnfb");
        let (_, second) = press_special(
            &mut state,
            KeyboardLayout::UniBijoy,
            ComposeKey::Space,
            false,
        );
        assert_eq!(sent_text(&second), "সোন ");
    }

    #[test]
    fn every_positional_key_and_layer_matches_shared_core() {
        let keys = "`1234567890-=qwertyuiop[]\\asdfghjkl;'zxcvbnm,./";
        for layout in [KeyboardLayout::UniBijoy, KeyboardLayout::UniBijoyOld] {
            for base in keys.chars() {
                for shift in [false, true] {
                    let mut state = ComposeState::new();
                    let (swallow, actions) = press_base(&mut state, layout, base, shift);
                    assert!(swallow, "{layout:?} {base:?} shift={shift}");
                    let expected = if layout == KeyboardLayout::UniBijoyOld {
                        lekhok_core::layout::old::render_keystrokes([(base, shift, false)])
                    } else {
                        lekhok_core::layout::render_keystrokes([(base, shift)])
                    };
                    assert_eq!(
                        preview_of(&actions).unwrap_or(""),
                        expected,
                        "{layout:?} {base:?} shift={shift}"
                    );
                    assert_eq!(preview_for(layout, &state), expected);
                    let (swallow, commit) =
                        press_special(&mut state, layout, ComposeKey::Space, false);
                    assert!(swallow);
                    assert_eq!(
                        sent_text(&commit),
                        format!("{expected} "),
                        "{layout:?} {base:?} shift={shift} commit"
                    );
                }
                if layout != KeyboardLayout::UniBijoyOld {
                    continue;
                }
                for shift in [false, true] {
                    let mut state = ComposeState::new();
                    let (swallow, _) =
                        press_special(&mut state, layout, ComposeKey::RightAlt, false);
                    assert!(swallow);
                    let (swallow, actions) = press_base(&mut state, layout, base, shift);
                    assert!(swallow);
                    if altgr_layer_supported(layout, base, shift) {
                        let expected =
                            lekhok_core::layout::old::render_keystrokes([(base, shift, true)]);
                        assert_eq!(
                            preview_of(&actions).unwrap_or(""),
                            expected,
                            "Old AltGr {base:?} shift={shift}"
                        );
                    } else {
                        assert!(
                            matches!(
                                actions.last(),
                                Some(HookOutput::Preview { error: true, .. })
                            ),
                            "Old AltGr {base:?} shift={shift} should report an undefined layer"
                        );
                        assert_eq!(preview_for(layout, &state), "");
                    }
                    let _ = release_right_alt(&mut state, layout);
                    assert!(!state.altgr, "held AltGr must not latch after release");
                }
            }
        }
    }

    #[test]
    fn old_altgr_layer_is_one_shot_and_reports_only_supported_keys() {
        for key in "asdfxc".chars() {
            assert!(altgr_layer_supported(
                KeyboardLayout::UniBijoyOld,
                key,
                false
            ));
        }
        for key in "sdfxc".chars() {
            assert!(altgr_layer_supported(
                KeyboardLayout::UniBijoyOld,
                key,
                true
            ));
        }
        assert!(altgr_layer_supported(
            KeyboardLayout::UniBijoyOld,
            'a',
            false
        ));
        assert!(!altgr_layer_supported(
            KeyboardLayout::UniBijoyOld,
            'a',
            true
        ));
        assert!(!altgr_layer_supported(
            KeyboardLayout::UniBijoyOld,
            'q',
            false
        ));
        assert!(!altgr_layer_supported(KeyboardLayout::UniBijoy, 's', false));

        let mut state = ComposeState::new();
        let (swallow, actions) = press_special(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
            false,
        );
        assert!(swallow);
        assert!(actions.is_empty());
        assert!(!state.altgr);
        assert!(state.right_alt_down);
        let toggled = process_keyup(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
        )
        .expect("tap toggles AltGr on key up");
        assert!(state.altgr);
        assert!(matches!(toggled, HookOutput::Preview { error: false, .. }));
        state.release_swallow(RIGHT_ALT_ID);

        let (swallow, actions) = press_base(&mut state, KeyboardLayout::UniBijoyOld, 'a', false);
        assert!(swallow);
        assert_eq!(preview_of(&actions), Some("ঋ"));
        assert!(!state.altgr);

        let (swallow, _) = press_base(&mut state, KeyboardLayout::UniBijoyOld, 's', false);
        assert!(swallow);
        assert_eq!(preview_for(KeyboardLayout::UniBijoyOld, &state), "ঋু");

        press_special(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::Backspace,
            false,
        );
        press_special(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
            false,
        );
        let _ = process_keyup(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
        );
        state.release_swallow(RIGHT_ALT_ID);
        assert!(state.altgr);
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::UniBijoyOld, 'q', false);
        assert!(swallow);
        assert!(matches!(
            actions.last(),
            Some(HookOutput::Preview { error: true, .. })
        ));
        assert!(state.altgr, "unsupported key keeps the tapped AltGr latch");

        let (_, actions) = press_base(&mut state, KeyboardLayout::UniBijoyOld, 'a', true);
        assert!(matches!(
            actions.last(),
            Some(HookOutput::Preview { error: true, .. })
        ));
        assert!(state.altgr, "AltGr+Shift on a is an undefined layer");

        // Tapping right Alt again turns the latch off.
        press_special(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
            false,
        );
        let off = process_keyup(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
        )
        .expect("second tap toggles AltGr off");
        assert!(!state.altgr);
        assert!(matches!(
            off,
            HookOutput::Preview {
                message: Some(message),
                ..
            } if message == "AltGr off."
        ));
    }

    #[test]
    fn old_altgr_hold_applies_layer_without_latching_or_toggling_on_repeat() {
        let mut state = ComposeState::new();
        let (swallow, _) = press_special(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
            false,
        );
        assert!(swallow);
        // Auto-repeat of the held modifier must not flip the latch.
        let (swallow, actions) = press_special(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
            false,
        );
        assert!(swallow);
        assert!(actions.is_empty());
        assert!(!state.altgr);

        let (swallow, actions) = press_base(&mut state, KeyboardLayout::UniBijoyOld, 's', false);
        assert!(swallow);
        assert_eq!(preview_of(&actions), Some("উ"));
        assert!(!state.altgr);
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::UniBijoyOld, 's', false);
        assert!(swallow);
        assert_eq!(preview_of(&actions), Some("উউ"));
        assert!(!state.altgr);

        assert!(release_right_alt(&mut state, KeyboardLayout::UniBijoyOld).is_none());
        assert!(!state.altgr, "hold release must not turn the latch on");
        let (_, actions) = press_base(&mut state, KeyboardLayout::UniBijoyOld, 's', false);
        assert_eq!(preview_of(&actions), Some("উউু"));

        // AltGr+Shift on a (empty layer) while held errors and does not latch.
        let mut state = ComposeState::new();
        press_special(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
            false,
        );
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::UniBijoyOld, 'a', true);
        assert!(swallow);
        assert!(matches!(
            actions.last(),
            Some(HookOutput::Preview { error: true, .. })
        ));
        assert!(!state.altgr);
        assert!(release_right_alt(&mut state, KeyboardLayout::UniBijoyOld).is_none());
        assert!(!state.altgr);
        let (_, actions) = press_base(&mut state, KeyboardLayout::UniBijoyOld, 'a', false);
        assert_eq!(preview_of(&actions), Some("ৃ"));

        // AltGr+Shift on supported keys uses the altgr_shift layer.
        let mut state = ComposeState::new();
        press_special(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
            false,
        );
        let (_, actions) = press_base(&mut state, KeyboardLayout::UniBijoyOld, 's', true);
        assert_eq!(preview_of(&actions), Some("ঊ"));
        let _ = release_right_alt(&mut state, KeyboardLayout::UniBijoyOld);
    }

    #[test]
    fn old_altgr_hold_respects_shortcuts_and_passes_left_alt_right_alt_chords() {
        let mut state = ComposeState::new();
        type_text(&mut state, KeyboardLayout::UniBijoyOld, "j");
        press_special(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
            false,
        );
        let (swallow, actions) = keydown(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::Char('b'),
            0x130,
            Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
        );
        assert!(!swallow);
        assert!(preview_of(&actions).is_some_and(str::is_empty));
        assert!(state.word_is_empty());
        assert!(release_right_alt(&mut state, KeyboardLayout::UniBijoyOld).is_none());
        assert!(
            !state.altgr,
            "used chord must not toggle the latch on release"
        );

        let mut state = ComposeState::new();
        let (swallow, _) = keydown(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
            RIGHT_ALT_ID,
            Modifiers {
                left_alt: true,
                alt: true,
                ..Modifiers::default()
            },
        );
        assert!(!swallow);
        assert!(!state.right_alt_down);
        assert!(!state.altgr);
    }

    #[test]
    fn right_alt_passes_through_on_non_old_boards_and_preserves_word() {
        for layout in [KeyboardLayout::Avro, KeyboardLayout::UniBijoy] {
            let mut state = ComposeState::new();
            type_text(&mut state, layout, "a");
            let before = preview_for(layout, &state);
            let (swallow, actions) = press_special(&mut state, layout, ComposeKey::RightAlt, false);
            assert!(!swallow);
            assert!(actions.is_empty());
            assert_eq!(preview_for(layout, &state), before);
            assert!(!state.altgr);
        }
    }

    #[test]
    fn shift_tab_and_navigation_drop_word_while_tab_enter_commit() {
        let mut state = ComposeState::new();
        type_text(&mut state, KeyboardLayout::Avro, "ami");
        let (swallow, actions) =
            press_special(&mut state, KeyboardLayout::Avro, ComposeKey::Tab, true);
        assert!(!swallow, "Shift+Tab must pass through");
        assert!(sent_text(&actions).is_empty());
        assert!(preview_of(&actions).is_some_and(str::is_empty));
        assert!(state.word_is_empty());

        type_text(&mut state, KeyboardLayout::Avro, "ami");
        let (swallow, actions) =
            press_special(&mut state, KeyboardLayout::Avro, ComposeKey::Tab, false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), "আমি");
        assert_eq!(sent_key(&actions), Some("Tab"));
        assert!(state.word_is_empty());

        type_text(&mut state, KeyboardLayout::Avro, "bhalo");
        let (swallow, actions) =
            press_special(&mut state, KeyboardLayout::Avro, ComposeKey::Enter, false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), "ভালো");
        assert_eq!(sent_key(&actions), Some("Enter"));
        assert!(state.word_is_empty());

        type_text(&mut state, KeyboardLayout::Avro, "ami");
        let (swallow, actions) =
            press_special(&mut state, KeyboardLayout::Avro, ComposeKey::Escape, false);
        assert!(!swallow);
        assert!(actions.iter().any(|action| matches!(
            action,
            HookOutput::Preview { preview, .. } if preview.is_empty()
        )));
        assert!(state.word_is_empty());
    }

    #[test]
    fn caps_lock_and_pure_modifiers_keep_pending_composition() {
        let mut state = ComposeState::new();
        type_text(&mut state, KeyboardLayout::Avro, "a");
        for key in [ComposeKey::CapsLock, ComposeKey::Modifier] {
            let (swallow, actions) = press_special(&mut state, KeyboardLayout::Avro, key, false);
            assert!(!swallow);
            assert!(actions.is_empty());
            assert_eq!(preview_for(KeyboardLayout::Avro, &state), "আ");
        }
        type_text(&mut state, KeyboardLayout::Avro, "mi");
        let (_, actions) =
            press_special(&mut state, KeyboardLayout::Avro, ComposeKey::Space, false);
        assert_eq!(sent_text(&actions), "আমি ");

        let mut state = ComposeState::new();
        type_text(&mut state, KeyboardLayout::UniBijoy, "d");
        let (swallow, actions) = press_special(
            &mut state,
            KeyboardLayout::UniBijoy,
            ComposeKey::CapsLock,
            false,
        );
        assert!(!swallow);
        assert!(actions.is_empty());
        type_text(&mut state, KeyboardLayout::UniBijoy, "j");
        assert_eq!(preview_for(KeyboardLayout::UniBijoy, &state), "কি");
    }

    #[test]
    fn backspace_edits_buffer_until_empty_then_passes_through() {
        let mut state = ComposeState::new();
        type_text(&mut state, KeyboardLayout::Avro, "am");
        let (swallow, actions) = press_special(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::Backspace,
            false,
        );
        assert!(swallow);
        assert_eq!(preview_of(&actions), Some("আ"));
        let (swallow, _) = press_special(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::Backspace,
            false,
        );
        assert!(swallow);
        let (swallow, _) = press_special(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::Backspace,
            false,
        );
        assert!(!swallow);
    }

    #[test]
    fn denied_target_and_shortcuts_pass_through_without_composing() {
        let mut state = ComposeState::new();
        let (swallow, actions) = process_keydown(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::Char('a'),
            0x11E,
            TARGET_FG,
            TARGET_FOCUS,
            false,
            Modifiers::default(),
        );
        assert!(!swallow);
        assert!(actions.is_empty());
        assert!(state.word_is_empty());

        let (swallow, actions) = process_keydown(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::Char('a'),
            0x11E,
            TARGET_FG,
            TARGET_FOCUS,
            true,
            Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
        );
        assert!(!swallow);
        assert!(actions.is_empty());

        type_text(&mut state, KeyboardLayout::Avro, "a");
        let (swallow, actions) = keydown(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::Char('b'),
            0x130,
            Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
        );
        assert!(!swallow);
        assert!(preview_of(&actions).is_some_and(str::is_empty));
        assert!(state.word_is_empty());
    }

    #[test]
    fn switch_away_clears_pending_composition_and_chord() {
        let mut state = ComposeState::new();
        type_text(&mut state, KeyboardLayout::Avro, "a");
        let (swallow, actions) = process_keydown(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::Other,
            0x148,
            9,
            9,
            true,
            Modifiers::default(),
        );
        assert!(!swallow);
        assert!(preview_of(&actions).is_some_and(str::is_empty));
        assert!(state.word_is_empty());

        let mut state = ComposeState::new();
        press_special(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::RightAlt,
            false,
        );
        assert!(state.right_alt_down);
        let (swallow, actions) = process_keydown(
            &mut state,
            KeyboardLayout::UniBijoyOld,
            ComposeKey::Char('j'),
            0x124,
            9,
            9,
            true,
            Modifiers::default(),
        );
        assert!(swallow);
        assert!(!state.right_alt_down);
        assert!(!state.altgr);
        assert_eq!(preview_of(&actions), Some("ক"));
    }

    #[test]
    fn auto_layout_detects_and_commits_all_four_boards() {
        let cases = [
            ("hello", "hello ", "English"),
            ("ami", "আমি ", "Avro"),
            ("dj", "কি ", "UniBijoy"),
            ("xj", "কো ", "UniBijoy Old"),
        ];
        for (text, expected, board) in cases {
            let mut state = ComposeState::new();
            let mut last_board = String::new();
            for ch in text.chars() {
                let (swallow, actions) = press_char(&mut state, KeyboardLayout::Auto, ch);
                assert!(swallow);
                if let Some(label) = preview_board(&actions) {
                    last_board = label;
                }
            }
            assert!(
                last_board.contains(board),
                "text {text} board {last_board:?}"
            );
            assert_eq!(
                preview_for(KeyboardLayout::Auto, &state),
                expected.trim_end()
            );
            let (swallow, actions) =
                press_special(&mut state, KeyboardLayout::Auto, ComposeKey::Space, false);
            assert!(swallow);
            assert_eq!(sent_text(&actions), expected);
            assert!(state.word_is_empty());
        }

        // Right Alt AltGr selects the Old layer in Auto mode.
        let mut state = ComposeState::new();
        let (swallow, _) = press_special(
            &mut state,
            KeyboardLayout::Auto,
            ComposeKey::RightAlt,
            false,
        );
        assert!(swallow);
        let toggled = process_keyup(&mut state, KeyboardLayout::Auto, ComposeKey::RightAlt)
            .expect("AltGr tap toggles in Auto");
        assert!(matches!(toggled, HookOutput::Preview { error: false, .. }));
        state.release_swallow(RIGHT_ALT_ID);
        let (_, actions) = press_base(&mut state, KeyboardLayout::Auto, 's', false);
        assert_eq!(preview_of(&actions), Some("উ"));
        assert!(preview_board(&actions).is_some_and(|board| board.contains("UniBijoy Old")));

        // Backspace edits the auto word buffer.
        let mut state = ComposeState::new();
        type_text(&mut state, KeyboardLayout::Auto, "hello");
        let (swallow, actions) = press_special(
            &mut state,
            KeyboardLayout::Auto,
            ComposeKey::Backspace,
            false,
        );
        assert!(swallow);
        assert_eq!(preview_of(&actions), Some("hell"));
        assert_eq!(state.word_is_empty(), false);
    }

    fn preview_board(actions: &[HookOutput]) -> Option<String> {
        actions.iter().rev().find_map(|action| match action {
            HookOutput::Preview { board, .. } => board.clone(),
            _ => None,
        })
    }

    #[test]
    fn auto_layout_punctuation_altgr_cap_and_session_lifecycle() {
        // Punctuation stays in the exact preview and commit contract.
        let mut state = ComposeState::new();
        let previews = type_text(&mut state, KeyboardLayout::Auto, "dj,");
        let preview = previews.last().expect("punctuation preview").clone();
        assert!(preview.contains(','), "preview {preview:?}");
        let (swallow, actions) =
            press_special(&mut state, KeyboardLayout::Auto, ComposeKey::Space, false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), format!("{preview} "));
        assert_eq!(
            state.auto.as_ref().and_then(AutoLayoutState::session_board),
            Some(lekhok_core::auto_layout::Board::UniBijoy)
        );

        // Releasing right Alt after a held Auto AltGr stroke must not toggle
        // a second one-shot layer, and the held layer selects Old.
        let mut state = ComposeState::new();
        let (swallow, _) = press_special(
            &mut state,
            KeyboardLayout::Auto,
            ComposeKey::RightAlt,
            false,
        );
        assert!(swallow);
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::Auto, 's', false);
        assert!(swallow);
        assert_eq!(preview_of(&actions), Some("\u{0989}"));
        assert!(preview_board(&actions).is_some_and(|board| board.contains("UniBijoy Old")));
        state.release_swallow(RIGHT_ALT_ID);
        assert!(release_right_alt(&mut state, KeyboardLayout::Auto).is_none());
        assert!(!state.altgr);

        // Blocked/sensitive targets and target changes clear the word and
        // session board without ever sending text.
        type_text(&mut state, KeyboardLayout::Auto, "hello");
        let (swallow, actions) = process_keydown(
            &mut state,
            KeyboardLayout::Auto,
            ComposeKey::Char('x'),
            0x12D,
            TARGET_FG,
            TARGET_FOCUS,
            false,
            Modifiers::default(),
        );
        assert!(!swallow);
        assert!(sent_text(&actions).is_empty());
        assert!(preview_of(&actions).is_some_and(str::is_empty));
        assert!(state.word_is_empty());
        assert_eq!(
            state.auto.as_ref().and_then(AutoLayoutState::session_board),
            None
        );

        type_text(&mut state, KeyboardLayout::Auto, "hello");
        let (_, actions) =
            press_special(&mut state, KeyboardLayout::Auto, ComposeKey::Space, false);
        assert!(!sent_text(&actions).is_empty());
        assert_eq!(
            state.auto.as_ref().and_then(AutoLayoutState::session_board),
            Some(lekhok_core::auto_layout::Board::English)
        );
        let (swallow, actions) = process_keydown(
            &mut state,
            KeyboardLayout::Auto,
            ComposeKey::Char('w'),
            0x11D,
            TARGET_FG + 1,
            TARGET_FOCUS + 1,
            true,
            Modifiers::default(),
        );
        assert!(swallow);
        assert!(preview_of(&actions).is_some_and(|preview| preview.starts_with('w')));
        assert_eq!(
            state.auto.as_ref().and_then(AutoLayoutState::session_board),
            None,
            "target change must clear session memory before composing"
        );

        // The bounded word cap commits the visible preview verbatim and starts
        // a fresh bounded segment instead of dropping the next key.
        let mut state = ComposeState::new();
        for _ in 0..MAX_AUTO_STROKES {
            let (swallow, _) = press_char(&mut state, KeyboardLayout::Auto, 'a');
            assert!(swallow);
        }
        let before_cap = preview_for(KeyboardLayout::Auto, &state);
        assert_eq!(auto_snapshot(&state).word_len, MAX_AUTO_STROKES);
        let (swallow, actions) = press_char(&mut state, KeyboardLayout::Auto, 'b');
        assert!(swallow);
        let sent = sent_text(&actions);
        assert_eq!(sent, before_cap);
        assert_eq!(auto_snapshot(&state).word_len, 1);
        assert!(preview_of(&actions).is_some());
    }

    #[test]
    fn auto_layout_code_and_altgr_map_round_trip() {
        assert_eq!(
            KeyboardLayout::from_code(KeyboardLayout::Auto.code()),
            KeyboardLayout::Auto
        );
        assert!(KeyboardLayout::Auto.uses_altgr());
        assert!(!KeyboardLayout::Avro.uses_altgr());
        assert_eq!(
            KeyboardLayout::from_settings("auto", "unibijoy"),
            KeyboardLayout::Auto,
            "Auto is the single automatic layout mode"
        );
        assert_eq!(
            KeyboardLayout::from_settings("english", "unibijoy"),
            KeyboardLayout::English
        );
        assert_eq!(
            KeyboardLayout::from_settings("bengali", "unibijoy_old"),
            KeyboardLayout::UniBijoyOld
        );
    }

    #[test]
    fn preview_and_commit_use_the_same_renderer() {
        for (layout, text) in [
            (KeyboardLayout::Avro, "ami"),
            (KeyboardLayout::UniBijoy, "HfVhfdn"),
            (KeyboardLayout::UniBijoyOld, "iWcYc"),
        ] {
            let mut state = ComposeState::new();
            type_text(&mut state, layout, text);
            let preview = preview_for(layout, &state);
            assert!(!preview.is_empty());
            let (_, actions) = press_special(&mut state, layout, ComposeKey::Space, false);
            assert_eq!(sent_text(&actions), format!("{preview} "));
        }

        // A lone pre-base sign renders empty in both preview and commit.
        let mut state = ComposeState::new();
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::UniBijoy, 'd', false);
        assert!(swallow);
        assert_eq!(preview_of(&actions), Some(""));
        assert_eq!(preview_for(KeyboardLayout::UniBijoy, &state), "");
        let (swallow, actions) = press_special(
            &mut state,
            KeyboardLayout::UniBijoy,
            ComposeKey::Enter,
            false,
        );
        assert!(swallow);
        assert_eq!(sent_text(&actions), "");
        assert_eq!(sent_key(&actions), Some("Enter"));
    }

    #[test]
    fn compose_chips_cycle_with_arrows_and_shift_space_accepts_the_selected_chip() {
        let _guard = crate::compose_suggest::test_guard();
        crate::compose_suggest::test_clear();
        let mut state = ComposeState::new();
        state.target_fg = TARGET_FG;
        state.target_focus = TARGET_FOCUS;
        state.latin = "amar".into();
        let preview = preview_for(KeyboardLayout::Avro, &state);
        assert_eq!(preview, "আমার");
        let chips = vec![
            crate::compose_overlay::ComposeChip {
                text: "chip-one".into(),
                kind: "completion".into(),
                source: "local".into(),
            },
            crate::compose_overlay::ComposeChip {
                text: "chip-two".into(),
                kind: "continuation".into(),
                source: "local".into(),
            },
        ];
        crate::compose_suggest::set_test_chips(&preview, chips);

        let (swallow, actions) = keydown(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::ArrowRight,
            0x14D,
            mods(false),
        );
        assert!(swallow);
        assert!(matches!(
            actions.last(),
            Some(HookOutput::ComposeSelection { preview: selected })
                if selected == &preview
        ));
        assert_eq!(
            crate::compose_suggest::selected_text_for(&preview),
            Some("chip-two".to_string())
        );
        let (swallow, _) = keydown(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::ArrowLeft,
            0x14B,
            mods(false),
        );
        assert!(swallow);
        assert_eq!(
            crate::compose_suggest::selected_text_for(&preview),
            Some("chip-one".to_string())
        );

        // Plain Space keeps the existing raw-preview commit even while a chip
        // is visibly selected.
        let (swallow, actions) =
            press_special(&mut state, KeyboardLayout::Avro, ComposeKey::Space, false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), format!("{preview} "));
        assert_ne!(sent_text(&actions), "chip-one ");
        assert!(state.word_is_empty());
        assert!(actions.iter().any(|action| matches!(
            action,
            HookOutput::Preview { preview, .. } if preview.is_empty()
        )));

        // Shift+Space accepts the selected chip exact text plus trailing space.
        let mut state = ComposeState::new();
        state.target_fg = TARGET_FG;
        state.target_focus = TARGET_FOCUS;
        state.latin = "amar".into();
        crate::compose_suggest::set_test_chips(
            &preview,
            vec![
                crate::compose_overlay::ComposeChip {
                    text: "chip-one".into(),
                    kind: "completion".into(),
                    source: "local".into(),
                },
                crate::compose_overlay::ComposeChip {
                    text: "chip-two".into(),
                    kind: "continuation".into(),
                    source: "local".into(),
                },
            ],
        );
        let (swallow, _) = keydown(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::ArrowRight,
            0x14D,
            mods(false),
        );
        assert!(swallow);
        let (swallow, actions) =
            press_special(&mut state, KeyboardLayout::Avro, ComposeKey::Space, true);
        assert!(swallow);
        assert_eq!(sent_text(&actions), "chip-two ");
        assert!(state.word_is_empty());
        crate::compose_suggest::test_clear();
    }

    #[test]
    fn shift_space_without_a_current_chip_falls_back_to_raw_preview() {
        let _guard = crate::compose_suggest::test_guard();
        crate::compose_suggest::test_clear();
        let mut state = ComposeState::new();
        state.target_fg = TARGET_FG;
        state.target_focus = TARGET_FOCUS;
        state.latin = "amar".into();
        let preview = preview_for(KeyboardLayout::Avro, &state);
        let (swallow, actions) =
            press_special(&mut state, KeyboardLayout::Avro, ComposeKey::Space, true);
        assert!(swallow);
        assert_eq!(sent_text(&actions), format!("{preview} "));
        assert!(state.word_is_empty());

        // A chip for a different preview is stale and must not be accepted.
        let mut state = ComposeState::new();
        state.target_fg = TARGET_FG;
        state.target_focus = TARGET_FOCUS;
        state.latin = "ami".into();
        let other_preview = preview_for(KeyboardLayout::Avro, &state);
        crate::compose_suggest::set_test_chips(
            &preview,
            vec![crate::compose_overlay::ComposeChip {
                text: "stale-chip".into(),
                kind: "completion".into(),
                source: "local".into(),
            }],
        );
        let (swallow, actions) =
            press_special(&mut state, KeyboardLayout::Avro, ComposeKey::Space, true);
        assert!(swallow);
        assert_eq!(sent_text(&actions), format!("{other_preview} "));
        crate::compose_suggest::test_clear();
    }

    #[test]
    fn compose_number_keys_accept_the_numbered_chip_independent_of_selection() {
        let _guard = crate::compose_suggest::test_guard();
        crate::compose_suggest::test_clear();
        assert_eq!(
            compose_number_slot(ComposeKey::Char('4'), Modifiers::default()),
            Some(4)
        );
        assert_eq!(
            compose_number_slot(ComposeKey::Char('5'), Modifiers::default()),
            None
        );
        assert_eq!(compose_number_slot(ComposeKey::Char('1'), mods(true)), None);

        let chips = || {
            vec![
                crate::compose_overlay::ComposeChip {
                    text: "chip-one".into(),
                    kind: "completion".into(),
                    source: "local".into(),
                },
                crate::compose_overlay::ComposeChip {
                    text: "chip-two".into(),
                    kind: "continuation".into(),
                    source: "local".into(),
                },
                crate::compose_overlay::ComposeChip {
                    text: "chip-three".into(),
                    kind: "continuation".into(),
                    source: "ai".into(),
                },
                crate::compose_overlay::ComposeChip {
                    text: "chip-four".into(),
                    kind: "continuation".into(),
                    source: "ai".into(),
                },
            ]
        };
        let setup = || {
            let mut state = ComposeState::new();
            state.target_fg = TARGET_FG;
            state.target_focus = TARGET_FOCUS;
            state.latin = "amar".into();
            state
        };
        let preview = preview_for(KeyboardLayout::Avro, &setup());

        // Chip 1 is selected; pressing 2 accepts chip 2, not the selected one.
        let mut state = setup();
        crate::compose_suggest::set_test_chips(&preview, chips());
        assert_eq!(
            crate::compose_suggest::selected_text_for(&preview),
            Some("chip-one".to_string())
        );
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::Avro, '2', false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), "chip-two ");
        assert!(state.word_is_empty());
        assert!(actions.iter().any(|action| matches!(
            action,
            HookOutput::Preview { preview, .. } if preview.is_empty()
        )));

        // With chip 2 selected, pressing 1 accepts chip 1.
        let mut state = setup();
        crate::compose_suggest::set_test_chips(&preview, chips());
        let (swallow, _) = keydown(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::ArrowRight,
            0x14D,
            mods(false),
        );
        assert!(swallow);
        assert_eq!(
            crate::compose_suggest::selected_text_for(&preview),
            Some("chip-two".to_string())
        );
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::Avro, '1', false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), "chip-one ");

        // Pressing 4 accepts the fourth chip while chip 1 stays selected.
        let mut state = setup();
        crate::compose_suggest::set_test_chips(&preview, chips());
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::Avro, '4', false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), "chip-four ");
        assert!(state.word_is_empty());

        // A number with no matching visible chip types normally and sends nothing.
        let mut state = ComposeState::new();
        state.target_fg = TARGET_FG;
        state.target_focus = TARGET_FOCUS;
        let (_, _) = press_base(&mut state, KeyboardLayout::Auto, 'a', false);
        let auto_preview = preview_for(KeyboardLayout::Auto, &state);
        crate::compose_suggest::set_test_chips(
            &auto_preview,
            chips().into_iter().take(2).collect(),
        );
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::Auto, '3', false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), "");
        assert!(!state.word_is_empty());
        assert!(preview_of(&actions).is_some_and(|value| value.contains('3')));

        // Stale chips for a different preview never accept.
        let mut state = setup();
        state.latin = "ami".into();
        let other_preview = preview_for(KeyboardLayout::Avro, &state);
        crate::compose_suggest::set_test_chips(&preview, chips());
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::Avro, '1', false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), "");
        assert_ne!(other_preview, preview);
        assert!(!state.word_is_empty());

        // Shift+digit stays shifted punctuation/typing, not chip acceptance.
        let mut state = setup();
        crate::compose_suggest::set_test_chips(&preview, chips());
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::Avro, '1', true);
        assert!(swallow);
        assert_eq!(sent_text(&actions), format!("{preview}!"));
        assert_ne!(sent_text(&actions), "chip-one ");

        // Ctrl/Alt combinations pass through as shortcuts instead of accepting.
        for custom_mods in [
            Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
            Modifiers {
                alt: true,
                ..Modifiers::default()
            },
        ] {
            let mut state = setup();
            crate::compose_suggest::set_test_chips(&preview, chips());
            let (swallow, actions) = keydown(
                &mut state,
                KeyboardLayout::Avro,
                ComposeKey::Char('1'),
                0x102,
                custom_mods,
            );
            assert!(!swallow);
            assert_eq!(sent_text(&actions), "");
        }

        // AltGr one-shot state never turns a number key into chip acceptance.
        let mut state = ComposeState::new();
        state.target_fg = TARGET_FG;
        state.target_focus = TARGET_FOCUS;
        let (_, _) = press_base(&mut state, KeyboardLayout::Auto, 'a', false);
        let auto_preview = preview_for(KeyboardLayout::Auto, &state);
        crate::compose_suggest::set_test_chips(&auto_preview, chips());
        state.altgr = true;
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::Auto, '1', false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), "");
        assert!(!state.word_is_empty());

        // Empty compose word passes through to normal typing.
        let mut state = ComposeState::new();
        state.target_fg = TARGET_FG;
        state.target_focus = TARGET_FOCUS;
        crate::compose_suggest::set_test_chips(&preview, chips());
        let (swallow, actions) = press_base(&mut state, KeyboardLayout::Auto, '2', false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), "");
        assert!(!state.word_is_empty());
        crate::compose_suggest::test_clear();
    }

    #[test]
    fn compose_accept_shortcut_is_configurable_and_plain_space_stays_raw() {
        let _guard = crate::compose_suggest::test_guard();
        crate::compose_suggest::test_clear();
        assert!(parse_compose_chord("space").is_none());
        assert!(parse_compose_chord("none").is_none());
        assert_eq!(
            parse_compose_chord("shift+space"),
            Some(DEFAULT_COMPOSE_ACCEPT)
        );
        assert_eq!(
            parse_compose_chord("ctrl+alt+y").map(|chord| chord.key),
            Some(ComposeChordKey::Char('y'))
        );
        assert_eq!(
            parse_compose_chord("ctrl+shift+f12").map(|chord| chord.key),
            Some(ComposeChordKey::Function(12))
        );
        assert_eq!(
            parse_compose_chord("alt+bracketleft").map(|chord| chord.key),
            Some(ComposeChordKey::Char('['))
        );
        assert_eq!(
            parse_compose_chord("right").map(|chord| chord.key),
            Some(ComposeChordKey::ArrowRight)
        );

        bind_compose_accept("ctrl+alt+y");
        let mut state = ComposeState::new();
        state.target_fg = TARGET_FG;
        state.target_focus = TARGET_FOCUS;
        state.latin = "amar".into();
        let preview = preview_for(KeyboardLayout::Avro, &state);
        let chips = || {
            vec![
                crate::compose_overlay::ComposeChip {
                    text: "chip-one".into(),
                    kind: "completion".into(),
                    source: "local".into(),
                },
                crate::compose_overlay::ComposeChip {
                    text: "chip-two".into(),
                    kind: "continuation".into(),
                    source: "local".into(),
                },
            ]
        };
        crate::compose_suggest::set_test_chips(&preview, chips());
        // The old Shift+Space chord no longer accepts chips after rebinding.
        let (swallow, actions) =
            press_special(&mut state, KeyboardLayout::Avro, ComposeKey::Space, true);
        assert!(swallow);
        assert_eq!(sent_text(&actions), format!("{preview} "));
        assert_ne!(sent_text(&actions), "chip-one ");

        let mut state = ComposeState::new();
        state.target_fg = TARGET_FG;
        state.target_focus = TARGET_FOCUS;
        state.latin = "amar".into();
        crate::compose_suggest::set_test_chips(&preview, chips());
        let custom_mods = Modifiers {
            ctrl: true,
            alt: true,
            ..Modifiers::default()
        };
        let (swallow, actions) = keydown(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::Char('y'),
            0x115,
            custom_mods,
        );
        assert!(swallow);
        assert_eq!(sent_text(&actions), "chip-one ");

        bind_compose_accept("f2");
        let mut state = ComposeState::new();
        state.target_fg = TARGET_FG;
        state.target_focus = TARGET_FOCUS;
        state.latin = "amar".into();
        crate::compose_suggest::set_test_chips(&preview, chips());
        let (swallow, actions) = keydown(
            &mut state,
            KeyboardLayout::Avro,
            ComposeKey::Function(2),
            0x13C,
            Modifiers::default(),
        );
        assert!(swallow);
        assert_eq!(sent_text(&actions), "chip-one ");

        // Invalid/reserved values fail closed to the default Shift+Space.
        bind_compose_accept("space");
        assert_eq!(current_compose_accept(), DEFAULT_COMPOSE_ACCEPT);
        bind_compose_accept("shift+space");
        crate::compose_suggest::test_clear();
    }
}
