//! Physical-keyboard Bengali input for the explicit Lekhok Keyboard window.
//!
//! A temporary low-level keyboard hook exists only while `lekhok-keyboard` is
//! visible. It converts physical keys through the same shared Rust layout and
//! transliteration tables as the editor and on-screen keyboard, sends only
//! committed words/delimiters with explicit `SendInput`, ignores injected
//! events, passes shortcuts and own-window keys through, and removes itself on
//! close/hide/quit. It never logs, learns, or persists key content.

use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Mutex;

use tauri::Emitter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyboardLayout {
    English,
    Avro,
    UniBijoy,
    UniBijoyOld,
}

impl KeyboardLayout {
    pub(crate) fn from_settings(language: &str, bengali_input: &str) -> Self {
        if language == "bengali" {
            match bengali_input {
                "unibijoy" => Self::UniBijoy,
                "unibijoy_old" => Self::UniBijoyOld,
                _ => Self::Avro,
            }
        } else {
            Self::English
        }
    }

    fn code(self) -> u8 {
        match self {
            Self::English => 0,
            Self::Avro => 1,
            Self::UniBijoy => 2,
            Self::UniBijoyOld => 3,
        }
    }

    fn from_code(code: u8) -> Self {
        match code {
            1 => Self::Avro,
            2 => Self::UniBijoy,
            3 => Self::UniBijoyOld,
            _ => Self::English,
        }
    }
}

#[derive(Debug)]
enum HookOutput {
    Preview {
        preview: String,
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
}

struct ComposeState {
    latin: String,
    strokes: Vec<(char, bool, bool)>,
    altgr: bool,
    target_fg: isize,
    target_focus: isize,
    swallowed: Vec<u32>,
}

impl ComposeState {
    const fn new() -> Self {
        Self {
            latin: String::new(),
            strokes: Vec::new(),
            altgr: false,
            target_fg: 0,
            target_focus: 0,
            swallowed: Vec::new(),
        }
    }

    fn clear_word(&mut self) -> bool {
        let had = !self.latin.is_empty() || !self.strokes.is_empty() || self.altgr;
        self.latin.clear();
        self.strokes.clear();
        self.altgr = false;
        had
    }

    fn word_is_empty(&self) -> bool {
        self.latin.is_empty() && self.strokes.is_empty()
    }

    fn swallow(&mut self, vk: u32) {
        if !self.swallowed.contains(&vk) {
            self.swallowed.push(vk);
        }
    }

    fn release_swallow(&mut self, vk: u32) -> bool {
        if let Some(index) = self.swallowed.iter().position(|value| *value == vk) {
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

fn altgr_supported(layout: KeyboardLayout, key: char) -> bool {
    if layout != KeyboardLayout::UniBijoyOld {
        return false;
    }
    lekhok_core::layout::old::lookup(key)
        .map(|entry| !entry.altgr.is_empty() || !entry.altgr_shift.is_empty())
        .unwrap_or(false)
}

fn render_strokes(layout: KeyboardLayout, strokes: &[(char, bool, bool)]) -> String {
    if layout == KeyboardLayout::UniBijoyOld {
        lekhok_core::layout::old::render_keystrokes(strokes.iter().copied())
    } else {
        lekhok_core::layout::render_keystrokes(strokes.iter().map(|(key, shift, _)| (*key, *shift)))
    }
}

fn preview_for(layout: KeyboardLayout, state: &ComposeState) -> String {
    match layout {
        KeyboardLayout::English => String::new(),
        KeyboardLayout::Avro => {
            if state.latin.is_empty() {
                String::new()
            } else {
                lekhok_core::transliterate(&state.latin)
            }
        }
        KeyboardLayout::UniBijoy | KeyboardLayout::UniBijoyOld => {
            if state.strokes.is_empty() {
                String::new()
            } else {
                render_strokes(layout, &state.strokes)
            }
        }
    }
}

fn render_word(layout: KeyboardLayout, state: &ComposeState) -> String {
    match layout {
        KeyboardLayout::English => String::new(),
        KeyboardLayout::Avro => lekhok_core::transliterate(&state.latin),
        KeyboardLayout::UniBijoy | KeyboardLayout::UniBijoyOld => {
            render_strokes(layout, &state.strokes)
        }
    }
}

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

fn is_avro_word_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '+' || ch == '\''
}

fn is_pure_modifier(vk: u32) -> bool {
    matches!(vk, 0x10 | 0x11 | 0x12 | 0x5B | 0x5C | 0xA0..=0xA4)
}

fn process_keydown(
    state: &mut ComposeState,
    layout: KeyboardLayout,
    vk: u32,
    target_fg: isize,
    target_focus: isize,
    allowed: bool,
    shift: bool,
    ctrl: bool,
    alt: bool,
    left_alt: bool,
    win: bool,
) -> (bool, Vec<HookOutput>) {
    let mut actions = Vec::new();
    if layout == KeyboardLayout::English {
        if state.clear_word() {
            actions.push(preview_clear());
        }
        state.release_swallow(vk);
        return (false, actions);
    }
    if is_pure_modifier(vk) || (vk == 0xA5 && layout != KeyboardLayout::UniBijoyOld) {
        state.release_swallow(vk);
        return (false, actions);
    }
    // Never compose across a target/field change or while the privacy gate is
    // not confirmed for the current foreground app.
    if state.target_fg != target_fg || state.target_focus != target_focus {
        state.target_fg = target_fg;
        state.target_focus = target_focus;
        if state.clear_word() {
            actions.push(preview_clear());
        }
    }
    if !allowed {
        if state.clear_word() {
            actions.push(preview_clear());
        }
        state.release_swallow(vk);
        return (false, actions);
    }
    // UniBijoy Old: right Alt is the one-shot AltGr layer toggle, matching the
    // on-screen AltGr key. Standard left Alt/Ctrl/Win shortcuts pass through.
    if vk == 0xA5 && layout == KeyboardLayout::UniBijoyOld {
        if ctrl || win || left_alt {
            state.release_swallow(vk);
            return (false, actions);
        }
        state.altgr = !state.altgr;
        state.swallow(vk);
        let preview = preview_for(layout, state);
        let message = if state.altgr {
            "AltGr on: independent vowels on a, s, d, f, x, c."
        } else {
            "AltGr off."
        };
        actions.push(preview_update(preview, Some(message.to_string()), false));
        return (true, actions);
    }
    if ctrl || alt || win {
        if state.clear_word() {
            actions.push(preview_clear());
        }
        state.release_swallow(vk);
        return (false, actions);
    }

    let swallow = |state: &mut ComposeState, vk: u32| {
        state.swallow(vk);
        true
    };

    match vk {
        0x08 => {
            // Backspace edits the local compose buffer first.
            if state.word_is_empty() {
                state.altgr = false;
                state.release_swallow(vk);
                return (false, actions);
            }
            if !state.latin.is_empty() {
                state.latin.pop();
            } else {
                state.strokes.pop();
            }
            state.altgr = false;
            let preview = preview_for(layout, state);
            actions.push(preview_update(preview, None, false));
            return (swallow(state, vk), actions);
        }
        0x20 => {
            // Space commits the composed word plus the space delimiter.
            if state.word_is_empty() {
                state.altgr = false;
                state.release_swallow(vk);
                return (false, actions);
            }
            let rendered = render_word(layout, state);
            state.clear_word();
            actions.push(preview_clear());
            actions.push(HookOutput::SendText {
                text: format!("{rendered} "),
            });
            return (swallow(state, vk), actions);
        }
        0x0D | 0x09 => {
            if state.word_is_empty() {
                state.altgr = false;
                state.release_swallow(vk);
                return (false, actions);
            }
            let rendered = render_word(layout, state);
            state.clear_word();
            actions.push(preview_clear());
            actions.push(HookOutput::SendTextKey {
                text: rendered,
                key: if vk == 0x0D { "Enter" } else { "Tab" },
            });
            return (swallow(state, vk), actions);
        }
        _ => {}
    }

    let Some(base) = vk_to_base_key(vk) else {
        // Navigation/function keys pass through and drop an unfinished word.
        if state.clear_word() {
            actions.push(preview_clear());
        }
        state.release_swallow(vk);
        return (false, actions);
    };
    let key_char = if shift { shifted_key(base) } else { base };

    if layout == KeyboardLayout::Avro {
        if is_avro_word_char(key_char) {
            state.latin.push(key_char);
            state.altgr = false;
            let preview = preview_for(layout, state);
            actions.push(preview_update(preview, None, false));
            return (swallow(state, vk), actions);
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
        return (swallow(state, vk), actions);
    }

    if layout_key_exists(layout, base) {
        let altgr_active = layout == KeyboardLayout::UniBijoyOld && state.altgr;
        if altgr_active && !altgr_supported(layout, base) {
            let preview = preview_for(layout, state);
            actions.push(preview_update(
                preview,
                Some("AltGr layer is only on a, s, d, f, x and c.".to_string()),
                true,
            ));
            return (swallow(state, vk), actions);
        }
        state.strokes.push((base, shift, altgr_active));
        state.altgr = false;
        let preview = preview_for(layout, state);
        actions.push(preview_update(preview, None, false));
        return (swallow(state, vk), actions);
    }

    let rendered = if state.strokes.is_empty() {
        String::new()
    } else {
        render_word(layout, state)
    };
    state.clear_word();
    actions.push(preview_clear());
    actions.push(HookOutput::SendText {
        text: format!("{rendered}{key_char}"),
    });
    (swallow(state, vk), actions)
}

fn emit_preview(app: &tauri::AppHandle, preview: &str, message: Option<&str>, error: bool) {
    let _ = app.emit(
        "lekhok-keyboard-physical",
        serde_json::json!({
            "preview": preview,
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
                message,
                error,
            } => {
                emit_preview(&app, &preview, message.as_deref(), error);
                crate::compose_overlay::preview(&app, &preview);
            }
            HookOutput::SendText { text } => {
                if text.is_empty() {
                    continue;
                }
                if let Err(message) = crate::insert_keyboard_text_to_target(&app, &text) {
                    crate::compose_overlay::hide(&app);
                    emit_preview(&app, "", Some(&message), true);
                }
            }
            HookOutput::SendTextKey { text, key } => {
                if !text.is_empty() {
                    if let Err(message) = crate::insert_keyboard_text_to_target(&app, &text) {
                        crate::compose_overlay::hide(&app);
                        emit_preview(&app, "", Some(&message), true);
                        continue;
                    }
                }
                if let Err(message) = crate::insert_keyboard_key_to_target(&app, key) {
                    crate::compose_overlay::hide(&app);
                    emit_preview(&app, "", Some(&message), true);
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
    let had = lock_compose().clear_word();
    if had {
        emit_preview(app, "", None, false);
    }
}

/// Keep the physical hook in step with the visible Lekhok surfaces and the
/// active writing language. Bengali with any Lekhok surface visible owns the
/// hook; English/Auto or a hidden app releases it immediately.
pub(crate) fn sync(app: &tauri::AppHandle, layout: KeyboardLayout, surface_visible: bool) {
    let should_run = surface_visible && layout != KeyboardLayout::English;
    if !should_run {
        if ACTIVE.load(Ordering::SeqCst) {
            crate::compose_overlay::hide(app);
            emit_preview(app, "", None, false);
            stop();
        } else {
            LAYOUT.store(layout.code(), Ordering::SeqCst);
            let mut state = lock_compose();
            state.clear_word();
            state.swallowed.clear();
            state.target_fg = 0;
            state.target_focus = 0;
        }
        return;
    }
    if ACTIVE.load(Ordering::SeqCst) {
        let previous = KeyboardLayout::from_code(LAYOUT.swap(layout.code(), Ordering::SeqCst));
        if previous != layout {
            let had = lock_compose().clear_word();
            if had {
                crate::compose_overlay::hide(app);
                enqueue(preview_clear());
            }
        }
        return;
    }
    start(app.clone(), layout);
}

pub(crate) fn reset_compose() {
    lock_compose().clear_word();
}

pub(crate) fn cancel(app: &tauri::AppHandle) {
    reset_compose();
    crate::compose_overlay::hide(app);
    if ACTIVE.load(Ordering::SeqCst) {
        emit_preview(app, "", None, false);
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
    crate::compose_overlay::hide(&app);
    LAYOUT.store(layout.code(), Ordering::SeqCst);
    {
        let mut state = lock_compose();
        state.clear_word();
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
        LLKHF_INJECTED, LLKHF_LOWER_IL_INJECTED, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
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
    if is_up {
        let swallowed = lock_compose().release_swallow(vk);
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
    let shift = down(0x10);
    let ctrl = down(0x11);
    let alt = down(0x12);
    let left_alt = down(0xA4);
    let win = down(0x5B) || down(0x5C);
    let layout = KeyboardLayout::from_code(LAYOUT.load(Ordering::SeqCst));

    let (swallow, actions) = {
        let mut state = lock_compose();
        process_keydown(
            &mut state, layout, vk, fg_isize, focus, allowed, shift, ctrl, alt, left_alt, win,
        )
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

    fn press(
        state: &mut ComposeState,
        layout: KeyboardLayout,
        vk: u32,
        shift: bool,
    ) -> (bool, Vec<HookOutput>) {
        process_keydown(
            state, layout, vk, 1, 2, true, shift, false, false, false, false,
        )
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

    #[test]
    fn avro_physical_keys_buffer_preview_and_commit() {
        let mut state = ComposeState::new();
        let mut last_preview = String::new();
        for vk in [0x41, 0x4D, 0x49] {
            let (swallow, actions) = press(&mut state, KeyboardLayout::Avro, vk, false);
            assert!(swallow);
            last_preview = preview_of(&actions).unwrap_or("").to_string();
        }
        assert_eq!(last_preview, "আমি");
        let (swallow, actions) = press(&mut state, KeyboardLayout::Avro, 0x20, false);
        assert!(swallow);
        assert_eq!(sent_text(&actions), "আমি ");
        assert!(state.word_is_empty());
    }

    #[test]
    fn unibijoy_and_old_physical_keys_compose_with_shared_core() {
        let mut new_state = ComposeState::new();
        for vk in [0x44, 0x4A] {
            press(&mut new_state, KeyboardLayout::UniBijoy, vk, false);
        }
        let (_, new_actions) = press(&mut new_state, KeyboardLayout::UniBijoy, 0x20, false);
        assert_eq!(sent_text(&new_actions), "কি ");

        let mut old_state = ComposeState::new();
        for vk in [0x4A, 0x44] {
            press(&mut old_state, KeyboardLayout::UniBijoyOld, vk, false);
        }
        let (_, old_actions) = press(&mut old_state, KeyboardLayout::UniBijoyOld, 0x20, false);
        assert_eq!(sent_text(&old_actions), "কি ");
    }

    #[test]
    fn backspace_edits_buffer_until_empty_then_passes_through() {
        let mut state = ComposeState::new();
        for vk in [0x41, 0x4D] {
            press(&mut state, KeyboardLayout::Avro, vk, false);
        }
        let (swallow, actions) = press(&mut state, KeyboardLayout::Avro, 0x08, false);
        assert!(swallow);
        assert_eq!(preview_of(&actions), Some("আ"));
        let (swallow, _) = press(&mut state, KeyboardLayout::Avro, 0x08, false);
        assert!(swallow);
        let (swallow, _) = press(&mut state, KeyboardLayout::Avro, 0x08, false);
        assert!(!swallow);
    }

    #[test]
    fn denied_target_and_shortcuts_pass_through_without_composing() {
        let mut state = ComposeState::new();
        let (swallow, actions) = process_keydown(
            &mut state,
            KeyboardLayout::Avro,
            0x41,
            1,
            2,
            false,
            false,
            false,
            false,
            false,
            false,
        );
        assert!(!swallow);
        assert!(actions.is_empty());
        assert!(state.word_is_empty());

        let (swallow, actions) = process_keydown(
            &mut state,
            KeyboardLayout::Avro,
            0x41,
            1,
            2,
            true,
            false,
            true,
            false,
            false,
            false,
        );
        assert!(!swallow);
        assert!(actions.is_empty());
    }

    #[test]
    fn switch_away_clears_pending_composition() {
        let mut state = ComposeState::new();
        press(&mut state, KeyboardLayout::Avro, 0x41, false);
        let (_, actions) = process_keydown(
            &mut state,
            KeyboardLayout::Avro,
            0x25,
            9,
            9,
            true,
            false,
            false,
            false,
            false,
            false,
        );
        assert!(preview_of(&actions).is_some_and(|preview| preview.is_empty()));
        assert!(state.word_is_empty());
    }

    #[test]
    fn screenshot_unibijoy_physical_words_commit_amar_son() {
        let mut state = ComposeState::new();
        for vk in [0x47, 0x46, 0x4D, 0x46, 0x56] {
            press(&mut state, KeyboardLayout::UniBijoy, vk, false);
        }
        let (_, first) = press(&mut state, KeyboardLayout::UniBijoy, 0x20, false);
        assert_eq!(sent_text(&first), "আমার ");
        for vk in [0x43, 0x4E, 0x46, 0x42] {
            press(&mut state, KeyboardLayout::UniBijoy, vk, false);
        }
        let (_, second) = press(&mut state, KeyboardLayout::UniBijoy, 0x20, false);
        assert_eq!(sent_text(&second), "সোন ");
    }

    #[test]
    fn old_altgr_layer_is_one_shot_and_reports_only_supported_keys() {
        let mut state = ComposeState::new();
        let (swallow, actions) = press(&mut state, KeyboardLayout::UniBijoyOld, 0xA5, false);
        assert!(swallow);
        assert!(state.altgr);
        assert!(matches!(
            actions.last(),
            Some(HookOutput::Preview { error: false, .. })
        ));
        let (swallow, actions) = press(&mut state, KeyboardLayout::UniBijoyOld, 0x41, false);
        assert!(swallow);
        assert_eq!(preview_of(&actions), Some("ঋ"));
        assert!(!state.altgr);

        press(&mut state, KeyboardLayout::UniBijoyOld, 0x08, false);
        press(&mut state, KeyboardLayout::UniBijoyOld, 0xA5, false);
        let (swallow, actions) = press(&mut state, KeyboardLayout::UniBijoyOld, 0x51, false);
        assert!(swallow);
        assert!(matches!(
            actions.last(),
            Some(HookOutput::Preview { error: true, .. })
        ));
        assert!(state.altgr);
    }
}
