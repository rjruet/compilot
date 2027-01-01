#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai_profiles;
mod assist;
mod backup;
mod compose_overlay;
mod compose_suggest;
mod dictionary;
mod drive_sync;
mod google_translate;
mod issue_report;
mod keyboard_input;
mod learning;
#[cfg(windows)]
mod legacy_word;
mod local_model;
mod shortcuts;
mod site_rules;
mod updater;
mod voice;

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use lekhok_core::ai::{self, AiAction, AiActionRequest, AiConfig, AiError, AiResult};
use lekhok_core::metrics::{LatencyHistogram, LatencySnapshot};
use lekhok_core::{
    Engine, FieldKind, Language, PredictRequest, Prediction, Preferences, Status, Suggestion,
    TextCorrection,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, State, WindowEvent,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};
#[cfg(windows)]
use windows_registry::{Type as RegistryType, CURRENT_USER};
#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

static QUITTING: AtomicBool = AtomicBool::new(false);
static LEARNED_REPAIR_PLAN: Mutex<Option<lekhok_core::repair::LearnedRepairPlan>> =
    Mutex::new(None);
static LEARNED_REPAIR_BACKUP: Mutex<Option<PathBuf>> = Mutex::new(None);
static MEANING_POPUP_GENERATION: AtomicU64 = AtomicU64::new(0);
/// Increments when a meaning lookup starts or is cancelled/closed. Each lookup
/// checks its generation between stages so a closed popup never triggers a
/// later network stage or stale result.
static MEANING_LOOKUP_GENERATION: AtomicU64 = AtomicU64::new(0);
/// Latest popup frame (loading/result/error). The popup page can pull this on
/// load so the first shortcut after launch/reload never loses the payload.
static MEANING_POPUP_PAYLOAD: Mutex<Option<serde_json::Value>> = Mutex::new(None);
/// A popup hides on the foreground move only after two consecutive watcher
/// polls (~400 ms); a single transient UIA focus handoff must not close it.
const MEANING_FOREGROUND_LOST_POLLS: u32 = 2;
/// True while the non-activating meaning popup is on screen. The temporary
/// Escape hook uses this to swallow only the dismissal key and uninstall on hide.
static MEANING_POPUP_OPEN: AtomicBool = AtomicBool::new(false);
static MEANING_APP: OnceLock<tauri::AppHandle> = OnceLock::new();
#[cfg(windows)]
static MEANING_ESC_HOOK: AtomicIsize = AtomicIsize::new(0);
#[cfg(windows)]
static MEANING_ESC_HOOK_THREAD: AtomicU32 = AtomicU32::new(0);
static MEANING_ESC_HOOK_STARTING: AtomicBool = AtomicBool::new(false);

fn store_meaning_payload(payload: &serde_json::Value) {
    if let Ok(mut slot) = MEANING_POPUP_PAYLOAD.lock() {
        *slot = Some(payload.clone());
    }
}

fn clear_meaning_payload() {
    if let Ok(mut slot) = MEANING_POPUP_PAYLOAD.lock() {
        *slot = None;
    }
}

#[tauri::command]
fn meaning_popup_state() -> Option<serde_json::Value> {
    MEANING_POPUP_PAYLOAD
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
}

fn begin_meaning_lookup() -> u64 {
    MEANING_LOOKUP_GENERATION.fetch_add(1, Ordering::SeqCst) + 1
}

fn meaning_lookup_stale(generation: u64) -> bool {
    MEANING_LOOKUP_GENERATION.load(Ordering::SeqCst) != generation
}

fn cancelled_definition(query: String) -> DefinitionResult {
    DefinitionResult {
        source: "none".into(),
        query,
        message: "Lookup cancelled.".into(),
        ..Default::default()
    }
}
/// The user-chosen accelerator that cycles Auto → English → বাংলা. Kept
/// separately from Ctrl+Alt+K so the global handler can tell them apart.
static LANGUAGE_SHORTCUT: Mutex<Option<Shortcut>> = Mutex::new(None);
const DEFAULT_LANGUAGE_SHORTCUT: &str = "Ctrl+Alt+L";
/// Global shortcut that switches to বাংলা and cycles UniBijoy → UniBijoy Old
/// → Avro. Kept separate from the language shortcut so the writer can reach a
/// specific Bengali board without walking through Auto and English.
const DEFAULT_LAYOUT_SHORTCUT: &str = "Ctrl+Alt+B";
static LAYOUT_SHORTCUT: Mutex<Option<Shortcut>> = Mutex::new(None);
/// Explicit "Suggest now" shortcut: paints the inline ghost immediately
/// instead of waiting for the assist loop's pause. Configurable in Settings.
const DEFAULT_FORCE_SHORTCUT: &str = "Ctrl+Space";
const DEFAULT_MEANING_SHORTCUT: &str = "Ctrl+Shift+`";
static FORCE_SHORTCUT: Mutex<Option<Shortcut>> = Mutex::new(None);
static MEANING_SHORTCUT: Mutex<Option<Shortcut>> = Mutex::new(None);

/// Global shortcut that opens or closes the caret action panel. It is separate
/// from the force-suggestion key so the panel is reachable without reading text.
fn caret_menu_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Space)
}

/// Explicit grammar and typo checks. In the main window they reach the
/// editor's inline bracket chips; in another app they show local inline fix
/// chips through the ghost overlay (never the caret action popup).
fn grammar_check_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyG)
}

fn typo_check_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyT)
}

/// Ctrl+Shift+` opens the explicit local dictionary meaning lookup (AI fallback
/// only on a local miss when AI is enabled).
fn meaning_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Backquote)
}

fn parse_meaning_shortcut(value: &str) -> Result<Shortcut, String> {
    let parsed = parse_global_shortcut(value, DEFAULT_MEANING_SHORTCUT)?;
    let reserved = [
        (
            "Ctrl+Alt+K",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyK),
            "opens the floating bar",
        ),
        (
            "Ctrl+Alt+P",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyP),
            "pauses the ghost line",
        ),
        (
            "Ctrl+Alt+A",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyA),
            "opens AI Assist",
        ),
        (
            "Ctrl+Alt+F",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyF),
            "reviews the focused line",
        ),
        (
            "Ctrl+Alt+L",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyL),
            "changes the suggestion language",
        ),
        (
            "Ctrl+Alt+B",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyB),
            "cycles the Bengali layout",
        ),
        (
            "Ctrl+Alt+G",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyG),
            "suggests now",
        ),
        (
            "Ctrl+Space",
            Shortcut::new(Some(Modifiers::CONTROL), Code::Space),
            "suggests now",
        ),
        (
            "Ctrl+Shift+Space",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Space),
            "opens the caret action panel",
        ),
    ];
    for (label, shortcut, purpose) in reserved {
        if parsed == shortcut {
            return Err(format!(
                "{label} already {purpose}. Pick another combination."
            ));
        }
    }
    Ok(parsed)
}

fn register_meaning_shortcut(app: &tauri::AppHandle, value: &str) -> Result<String, String> {
    let parsed = parse_meaning_shortcut(value)?;
    let label = accelerator_label(parsed);
    for (other, label_other, purpose) in [
        (
            &LANGUAGE_SHORTCUT,
            "language shortcut",
            "changes the suggestion language",
        ),
        (
            &LAYOUT_SHORTCUT,
            "layout shortcut",
            "cycles the Bengali layout",
        ),
        (&FORCE_SHORTCUT, "Suggest now shortcut", "suggests now"),
    ] {
        if other.lock().map(|slot| *slot).unwrap_or(None) == Some(parsed) {
            return Err(format!(
                "{label} already {purpose} ({label_other}). Pick another combination."
            ));
        }
    }
    let previous = MEANING_SHORTCUT.lock().map(|slot| *slot).unwrap_or(None);
    if previous == Some(parsed) {
        return Ok(label);
    }
    if app.global_shortcut().register(parsed).is_err() {
        if !app.global_shortcut().is_registered(parsed) {
            return Err(format!(
                "{label} is already in use by another application. Quit that app, or choose a different combination."
            ));
        }
    }
    if let Some(old) = previous {
        if old != parsed {
            let _ = app.global_shortcut().unregister(old);
        }
    }
    if let Ok(mut slot) = MEANING_SHORTCUT.lock() {
        *slot = Some(parsed);
    }
    Ok(label)
}

/// Explicit meaning lookup is available system-wide in every app; only the
/// privacy block list, sensitive field kinds and site rules may refuse it.
fn meaning_app_allowed(_app: &tauri::AppHandle, app_id: &str) -> bool {
    !lekhok_core::privacy::PrivacyPolicy::default().app_blocked(Some(app_id))
}

const MEANING_POPUP_WIDTH: f64 = 380.0;
const MEANING_POPUP_HEIGHT: f64 = 340.0;

fn create_meaning_popup(app: &tauri::AppHandle) -> tauri::Result<tauri::WebviewWindow> {
    if let Some(window) = app.get_webview_window("meaning-popup") {
        return Ok(window);
    }
    let window = tauri::WebviewWindowBuilder::new(
        app,
        "meaning-popup",
        tauri::WebviewUrl::App("meaning-popup.html".into()),
    )
    .title("Lekhok meaning")
    .inner_size(MEANING_POPUP_WIDTH, MEANING_POPUP_HEIGHT)
    .resizable(false)
    .maximizable(false)
    .minimizable(false)
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .focused(false)
    .visible(false)
    .build()?;
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        };
        let hwnd = window.hwnd()?;
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            style | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize,
        );
    }
    Ok(window)
}

fn place_meaning_popup(window: &tauri::WebviewWindow, anchor: Option<(i32, i32, i32, i32)>) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let width = (MEANING_POPUP_WIDTH * scale).round() as i32;
    let height = (MEANING_POPUP_HEIGHT * scale).round() as i32;
    let (mut x, mut y) = anchor
        .map(|(left, _top, _right, bottom)| (left - 8, bottom + 10))
        .unwrap_or((120, 120));
    let point = anchor
        .map(|(left, _top, _right, bottom)| (left as f64, bottom as f64))
        .unwrap_or((x as f64, y as f64));
    if let Ok(Some(monitor)) = window.monitor_from_point(point.0, point.1) {
        let work = monitor.work_area();
        let left = work.position.x;
        let top = work.position.y;
        let right = left + work.size.width as i32;
        let bottom = top + work.size.height as i32;
        x = x.clamp(left, (right - width).max(left));
        if y + height > bottom {
            y = anchor
                .map(|(_left, top, _right, _bottom)| top - height - 10)
                .unwrap_or(bottom - height - 10);
        }
        y = y.clamp(top, (bottom - height).max(top));
    }
    let _ = window.set_size(tauri::PhysicalSize::new(width as u32, height as u32));
    let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
}

fn meaning_theme(app: &tauri::AppHandle) -> String {
    app.try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| settings.theme.clone())
        })
        .unwrap_or_else(|| "dark".into())
}

#[cfg(windows)]
fn quick_meaning_anchor() -> Option<(i32, i32, i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut point = POINT { x: 0, y: 0 };
    if unsafe { GetCursorPos(&mut point) }.is_ok() {
        Some((point.x - 4, point.y - 12, point.x + 4, point.y + 12))
    } else {
        None
    }
}

#[cfg(not(windows))]
fn quick_meaning_anchor() -> Option<(i32, i32, i32, i32)> {
    None
}

fn meaning_foreground_lost(foreground: Option<u32>, owner_pid: Option<u32>) -> bool {
    matches!(
        (foreground, owner_pid),
        (Some(current), Some(owner))
            if current != owner && current != std::process::id()
    )
}

fn meaning_foreground_lost_confirmed(consecutive_lost_polls: u32) -> bool {
    consecutive_lost_polls >= MEANING_FOREGROUND_LOST_POLLS
}

fn start_meaning_watcher(app: &tauri::AppHandle, generation: u64, owner_pid: Option<u32>) {
    let watcher_app = app.clone();
    std::thread::spawn(move || {
        let mut lost_polls = 0u32;
        for _ in 0..300 {
            std::thread::sleep(Duration::from_millis(200));
            if MEANING_POPUP_GENERATION.load(Ordering::SeqCst) != generation {
                break;
            }
            let visible = watcher_app
                .get_webview_window("meaning-popup")
                .map(|window| meaning_popup_is_visible(&window))
                .unwrap_or(false);
            if !visible {
                MEANING_POPUP_OPEN.store(false, Ordering::SeqCst);
                uninstall_meaning_escape_hook();
                break;
            }
            if meaning_foreground_lost(assist::foreground_process_id(), owner_pid) {
                lost_polls = lost_polls.saturating_add(1);
                if !meaning_foreground_lost_confirmed(lost_polls) {
                    continue;
                }
                // Invalidate immediately on the watcher thread so an in-flight
                // capture or network stage can never emit a stale result while
                // the hide callback waits for the main thread.
                MEANING_POPUP_GENERATION.fetch_add(1, Ordering::SeqCst);
                MEANING_LOOKUP_GENERATION.fetch_add(1, Ordering::SeqCst);
                clear_meaning_payload();
                let app_for_main = watcher_app.clone();
                let _ = watcher_app.run_on_main_thread(move || {
                    hide_and_disarm_meaning_popup(&app_for_main);
                });
                break;
            } else {
                lost_polls = 0;
            }
        }
    });
}

fn meaning_loading_payload(
    query: &str,
    message: &str,
    theme: &str,
    generation: u64,
) -> serde_json::Value {
    serde_json::json!({
        "phase": "loading",
        "query": query,
        "fallbackQuery": query,
        "message": message,
        "theme": theme,
        "popupGeneration": generation,
    })
}

fn emit_meaning_payload(window: &tauri::WebviewWindow, payload: serde_json::Value) {
    store_meaning_payload(&payload);
    let _ = window.emit("lekhok-meaning-show", payload);
}

fn meaning_popup_is_visible(window: &tauri::WebviewWindow) -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
        if let Ok(hwnd) = window.hwnd() {
            return unsafe { IsWindowVisible(hwnd).as_bool() };
        }
    }
    window.is_visible().unwrap_or(false)
}

/// Hide the popup with raw Win32 ShowWindow. The popup is shown with raw
/// `SW_SHOWNOACTIVATE` rather than Tauri's activating `show()`, so Tauri/Tao's
/// cached visibility can remain false and `window.hide()` may skip ShowWindow.
fn hide_meaning_popup(window: &tauri::WebviewWindow) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
        if let Ok(hwnd) = window.hwnd() {
            let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
            return;
        }
    }
    let _ = window.hide();
}

#[cfg(windows)]
fn install_meaning_escape_hook(app: tauri::AppHandle) {
    if MEANING_ESC_HOOK.load(Ordering::SeqCst) != 0 {
        return;
    }
    if MEANING_ESC_HOOK_STARTING.swap(true, Ordering::SeqCst) {
        return;
    }
    let _ = MEANING_APP.set(app);
    std::thread::spawn(|| {
        use windows::Win32::System::Threading::GetCurrentThreadId;
        use windows::Win32::UI::WindowsAndMessaging::{
            DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage, MSG, WH_KEYBOARD_LL,
        };
        unsafe {
            let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(meaning_escape_hook), None, 0) {
                Ok(hook) => hook,
                Err(_) => {
                    MEANING_ESC_HOOK_STARTING.store(false, Ordering::SeqCst);
                    return;
                }
            };
            let thread_id = GetCurrentThreadId();
            MEANING_ESC_HOOK.store(hook.0 as isize, Ordering::SeqCst);
            MEANING_ESC_HOOK_THREAD.store(thread_id, Ordering::SeqCst);
            MEANING_ESC_HOOK_STARTING.store(false, Ordering::SeqCst);
            if !MEANING_POPUP_OPEN.load(Ordering::SeqCst) {
                uninstall_meaning_escape_hook();
            }
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            let _ = windows::Win32::UI::WindowsAndMessaging::UnhookWindowsHookEx(hook);
            let _ = MEANING_ESC_HOOK.compare_exchange(
                hook.0 as isize,
                0,
                Ordering::SeqCst,
                Ordering::SeqCst,
            );
            let _ = MEANING_ESC_HOOK_THREAD.compare_exchange(
                thread_id,
                0,
                Ordering::SeqCst,
                Ordering::SeqCst,
            );
        }
    });
}

#[cfg(not(windows))]
fn install_meaning_escape_hook(_app: tauri::AppHandle) {}

#[cfg(windows)]
fn uninstall_meaning_escape_hook() {
    use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
    let hook = MEANING_ESC_HOOK.swap(0, Ordering::SeqCst);
    let thread = MEANING_ESC_HOOK_THREAD.swap(0, Ordering::SeqCst);
    if hook != 0 && thread != 0 {
        unsafe {
            use windows::Win32::Foundation::{LPARAM, WPARAM};
            let _ = PostThreadMessageW(thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

#[cfg(not(windows))]
fn uninstall_meaning_escape_hook() {}

#[cfg(windows)]
unsafe extern "system" fn meaning_escape_hook(
    code: i32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, KBDLLHOOKSTRUCT, WM_KEYDOWN, WM_SYSKEYDOWN,
    };
    if code < 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    let event = wparam.0 as u32;
    if event != WM_KEYDOWN && event != WM_SYSKEYDOWN {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
    if info.vkCode != 0x1B {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    // Do not swallow modified Esc chords such as Ctrl+Shift+Esc.
    let modified = [0x10u8, 0x11, 0x12]
        .into_iter()
        .any(|vk| (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0);
    if modified || !MEANING_POPUP_OPEN.swap(false, Ordering::SeqCst) {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    if let Some(app) = MEANING_APP.get().cloned() {
        let app_for_close = app.clone();
        let _ = app.run_on_main_thread(move || {
            close_meaning_popup(&app_for_close);
        });
    }
    windows::Win32::Foundation::LRESULT(1)
}

fn hide_and_disarm_meaning_popup(app: &tauri::AppHandle) {
    MEANING_POPUP_OPEN.store(false, Ordering::SeqCst);
    uninstall_meaning_escape_hook();
    if let Some(window) = app.get_webview_window("meaning-popup") {
        hide_meaning_popup(&window);
    }
}

fn close_meaning_popup(app: &tauri::AppHandle) {
    MEANING_POPUP_GENERATION.fetch_add(1, Ordering::SeqCst);
    MEANING_LOOKUP_GENERATION.fetch_add(1, Ordering::SeqCst);
    clear_meaning_payload();
    hide_and_disarm_meaning_popup(app);
}

/// Show the meaning popup without activating it or taking foreground away
/// from the app the writer is selecting text in. Tauri's `show()` uses normal
/// activation even with WS_EX_NOACTIVATE; Win32 SW_SHOWNOACTIVATE keeps focus
/// on the source field so clipboard capture and synthetic Ctrl+C stay reliable.
fn show_meaning_popup(window: &tauri::WebviewWindow) {
    if meaning_popup_is_visible(window) {
        return;
    }
    MEANING_POPUP_OPEN.store(true, Ordering::SeqCst);
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};
        if let Ok(hwnd) = window.hwnd() {
            let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
            install_meaning_escape_hook(window.app_handle().clone());
            return;
        }
    }
    let _ = window.show();
    install_meaning_escape_hook(window.app_handle().clone());
}

/// Emit a loading frame and show the popup without reading the selection or
/// touching the network first. Returns the popup generation for cancellation.
fn show_meaning_loading(
    app: &tauri::AppHandle,
    query_hint: &str,
    message: &str,
    anchor: Option<(i32, i32, i32, i32)>,
    owner_pid: Option<u32>,
) -> Option<u64> {
    let window = create_meaning_popup(app).ok()?;
    let generation = MEANING_POPUP_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let theme = meaning_theme(app);
    place_meaning_popup(&window, anchor);
    emit_meaning_payload(
        &window,
        meaning_loading_payload(query_hint, message, &theme, generation),
    );
    show_meaning_popup(&window);
    start_meaning_watcher(app, generation, owner_pid);
    Some(generation)
}

fn update_meaning_loading(
    app: &tauri::AppHandle,
    generation: u64,
    query_hint: &str,
    message: &str,
    anchor: Option<(i32, i32, i32, i32)>,
) {
    if MEANING_POPUP_GENERATION.load(Ordering::SeqCst) != generation {
        return;
    }
    let Ok(window) = create_meaning_popup(app) else {
        return;
    };
    if let Some(anchor) = anchor {
        place_meaning_popup(&window, Some(anchor));
    }
    emit_meaning_payload(
        &window,
        meaning_loading_payload(query_hint, message, &meaning_theme(app), generation),
    );
    show_meaning_popup(&window);
}

fn show_meaning_popup_state(
    app: &tauri::AppHandle,
    result: &DefinitionResult,
    query: &str,
    generation: u64,
    phase: &str,
) {
    if MEANING_POPUP_GENERATION.load(Ordering::SeqCst) != generation {
        return;
    }
    let Ok(window) = create_meaning_popup(app) else {
        return;
    };
    let mut payload = serde_json::to_value(result).unwrap_or_default();
    if let Some(object) = payload.as_object_mut() {
        object.insert("theme".into(), serde_json::json!(meaning_theme(app)));
        object.insert("fallbackQuery".into(), serde_json::json!(query));
        object.insert("phase".into(), serde_json::json!(phase));
        object.insert("popupGeneration".into(), serde_json::json!(generation));
    }
    emit_meaning_payload(&window, payload);
    show_meaning_popup(&window);
}

fn show_meaning_error(app: &tauri::AppHandle, generation: u64, query: &str, message: &str) {
    let result = DefinitionResult {
        source: "none".into(),
        query: query.to_string(),
        message: message.to_string(),
        ..Default::default()
    };
    show_meaning_popup_state(app, &result, query, generation, "result");
}

#[tauri::command]
fn meaning_popup_close(app: tauri::AppHandle) {
    close_meaning_popup(&app);
}

fn trigger_external_meaning(app: &tauri::AppHandle) {
    // Open the loading frame immediately, before the potentially slow UIA /
    // clipboard capture and before any network stage.
    let owner_pid = assist::foreground_process_id();
    let generation = begin_meaning_lookup();
    let Some(popup_generation) = show_meaning_loading(
        app,
        "",
        "Reading selection…",
        quick_meaning_anchor(),
        owner_pid,
    ) else {
        return;
    };
    let app_for = app.clone();
    tauri::async_runtime::spawn(async move {
        let captured = tauri::async_runtime::spawn_blocking(assist::read_meaning_surface)
            .await
            .ok()
            .flatten();
        if MEANING_POPUP_GENERATION.load(Ordering::SeqCst) != popup_generation
            || meaning_lookup_stale(generation)
        {
            return;
        }
        let Some(surface) = captured else {
            show_meaning_error(
                &app_for,
                popup_generation,
                "",
                "Select a word or place the caret on a word in another app (sensitive and blocked fields stay off).",
            );
            return;
        };
        if !meaning_app_allowed(&app_for, &surface.app_id) {
            show_meaning_error(
                &app_for,
                popup_generation,
                &surface.query,
                "Meaning lookup is off for this app.",
            );
            return;
        }
        let query = surface.query.clone();
        update_meaning_loading(
            &app_for,
            popup_generation,
            &query,
            "Looking up…",
            surface.anchor,
        );
        let clean = match validate_meaning_query(&surface.query) {
            Ok(clean) => clean,
            Err(message) => {
                show_meaning_error(&app_for, popup_generation, &query, &message);
                return;
            }
        };
        let result = match compute_definition(
            &app_for,
            &clean,
            surface.field_kind,
            &surface.app_id,
            generation,
        )
        .await
        {
            Ok(result) => result,
            Err(message) => DefinitionResult {
                source: "none".into(),
                query: clean,
                message,
                ..Default::default()
            },
        };
        if MEANING_POPUP_GENERATION.load(Ordering::SeqCst) != popup_generation
            || meaning_lookup_stale(generation)
        {
            return;
        }
        show_meaning_popup_state(&app_for, &result, &query, popup_generation, "result");
    });
}

fn trigger_meaning_shortcut(app: &tauri::AppHandle) {
    let main_focused = app
        .get_webview_window("main")
        .map(|window| window.is_focused().unwrap_or(false) && window.is_visible().unwrap_or(false))
        .unwrap_or(false);
    if main_focused {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.emit("lekhok-meaning-shortcut", ());
        }
    } else {
        trigger_external_meaning(app);
    }
}

fn trigger_inline_check(app: &tauri::AppHandle, mode: &str) {
    let main_focused = app
        .get_webview_window("main")
        .map(|window| window.is_focused().unwrap_or(false) && window.is_visible().unwrap_or(false))
        .unwrap_or(false);
    if main_focused {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.emit(
                "lekhok-inline-shortcut",
                serde_json::json!({ "mode": mode }),
            );
        }
    } else {
        assist::force_check(app, mode);
    }
}
/// Why the last Save kept the shortcut that was already active. Settings reads
/// it once and shows it beside the Save button; a shortcut owned by another
/// application must never throw the rest of the settings away.
static SHORTCUT_WARNING: Mutex<Option<String>> = Mutex::new(None);
/// Window that was in front before the bar opened. Text composed in the bar is
/// sent there with synthetic Unicode keystrokes.
static PREVIOUS_FOREGROUND: AtomicIsize = AtomicIsize::new(0);

struct AppState {
    engine: Mutex<Engine>,
    paint: PaintState,
}

/// Phase 0 paint telemetry. The webview reports a real `requestAnimationFrame`
/// delta; the native shell reports the keystroke timestamp. No text is stored.
struct PaintState {
    keystroke_to_paint: Mutex<LatencyHistogram>,
    paint: Mutex<LatencyHistogram>,
}

impl Default for PaintState {
    fn default() -> Self {
        Self {
            keystroke_to_paint: Mutex::new(LatencyHistogram::new(20_000)),
            paint: Mutex::new(LatencyHistogram::new(20_000)),
        }
    }
}

/// Automatic Google Drive sync runs while Lekhok is open or in the tray and
/// catches up shortly after startup. Intervals are fixed presets so settings
/// stay bounded and readable.
const DRIVE_SYNC_INTERVAL_CHOICES: [u64; 4] = [60, 300, 900, 1800];
const DEFAULT_DRIVE_SYNC_INTERVAL_SECS: u64 = 300;
/// Desktop settings schema. Version 4 adds the first-run Setup Helper state.
const DESKTOP_SETTINGS_VERSION: u32 = 4;
/// Poll cadence for automatic sync/prerequisite checks; gives a startup
/// catch-up within a few seconds without busy-looping.
const AUTO_SYNC_POLL_SECS: u64 = 5;

fn default_drive_sync_interval_secs() -> u64 {
    DEFAULT_DRIVE_SYNC_INTERVAL_SECS
}

/// Snap a stored/requested interval to one of the supported presets.
fn normalize_drive_sync_interval(value: u64) -> u64 {
    if DRIVE_SYNC_INTERVAL_CHOICES.contains(&value) {
        return value;
    }
    if value == 0 {
        return DEFAULT_DRIVE_SYNC_INTERVAL_SECS;
    }
    *DRIVE_SYNC_INTERVAL_CHOICES
        .iter()
        .min_by_key(|choice| choice.abs_diff(value))
        .unwrap_or(&DEFAULT_DRIVE_SYNC_INTERVAL_SECS)
}

/// Bounded retry delay after a transient automatic-sync failure. The delay
/// grows from 15 s and never exceeds the selected sync interval.
fn auto_sync_retry_delay(interval_secs: u64, failures: u32) -> u64 {
    let interval = normalize_drive_sync_interval(interval_secs);
    let shift = failures.saturating_sub(1).min(10);
    let base = 15u64.saturating_mul(1u64 << shift);
    base.min(interval)
}

/// Desktop-only shell preferences. Input preferences (timing, length) live in
/// the core profile; these are things the core does not need to know about.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct DesktopSettings {
    start_with_windows: bool,
    start_minimized: bool,
    theme: String,
    ui_language: String,
    suggestion_language: String,
    language_shortcut: String,
    /// Type Latin keys as Bengali words (`ami` → আমি) while বাংলা is selected.
    phonetic_typing: bool,
    /// How the Latin keyboard is read while বাংলা is selected: "phonetic"
    /// (Avro-style, `ami` → আমি), "unibijoy" (sign-first Classic, `dj` → কি),
    /// or "unibijoy_old" (historical four-layer board, `jd` → কি).
    bengali_input: String,
    /// Global shortcut that switches to বাংলা and cycles the three boards.
    layout_shortcut: String,
    /// Opt-in OS-wide ghost suggestions. Off by default.
    assist_enabled: bool,
    /// Let the configured model correct and continue the current line while
    /// assisting. Only reachable when `assist_enabled` is on. When on, it also
    /// runs automatic grammar/typo fix chips after an idle pause.
    assist_ai: bool,
    /// Show a small AI entry icon beside editable carets. Metadata-only; it
    /// never reads field text until the user opens the assistant.
    floating_ai_enabled: bool,
    /// Opt-in: show local dictionary meanings in the explicit meaning popup
    /// triggered by Ctrl+Shift+`. Off by default.
    dictionary_meanings: bool,
    /// Opt-in: let the open dictionary pack add explicit typo fix chips.
    /// Off by default; existing learned/grammar/high-confidence rules remain.
    dictionary_typos: bool,
    /// Opt-in: try the free Google Translate web dictionary on a local
    /// dictionary miss. Experimental consumer endpoint; off by default.
    #[serde(default)]
    google_translate_web_enabled: bool,
    /// Independent AI source for word meaning/translation fallback after the
    /// dictionaries and Google miss: "off", "local" (currently active verified
    /// local pack) or "cloud" (Cloud AI/BYOK endpoint). Decoupled from the
    /// ghost/autocomplete `assist_ai_source`; off by default for fresh installs.
    meaning_ai_source: String,
    /// Ghost appearance and pacing. Defaults preserve the previous behaviour:
    /// full-strength grey, medium length, a 520 ms pause before a model call.
    assist_opacity: f64,
    assist_bold: bool,
    /// `auto` or one of the seven color-blind-safe palette names.
    assist_ghost_color: String,
    /// `short` | `medium` | `long`.
    assist_length: String,
    /// `instant` | `balanced` | `pause`.
    assist_delay: String,
    /// Suppresses every model call and local pack inference. Tier 0 still runs.
    assist_incognito: bool,
    /// Opt-in: learn the writer's finished sentences from enabled Write-anywhere
    /// apps into the local profile. Off by default; never runs in incognito or
    /// sensitive fields, and never leaves this computer.
    assist_learning: bool,
    /// Opt-in: send only words/phrases missing from the local dictionary to
    /// the configured AI model for spelling correction before learning. Off by
    /// default; local dictionary first, validated spelling-only output.
    learning_ai_spelling: bool,
    /// Opt-in: send the visible text of the focused control as read-only context.
    /// Off by default; used only for explicit caret-menu AI actions and never
    /// read in incognito, sensitive fields or disabled apps. Automatic ghost and
    /// proofread calls exclude it so page repaints never cancel or stall them.
    assist_window_context: bool,
    /// Opt-in: run automatic AI grammar/typo proofread beside local corrections.
    /// Local fixes stay primary and AI only adds non-overlapping alternates.
    /// Off by default; preserves the local-first hierarchy.
    assist_parallel_proofread: bool,
    /// Try the Vulkan llama.cpp runtime and offload layers. Falls back to CPU
    /// when the runtime or device is unavailable.
    gpu_offload: bool,
    /// Per-app ghost tone. Only non-neutral entries are stored.
    assist_styles: BTreeMap<String, String>,
    /// `remote` (configured endpoint) or `local` (verified `.lekhokmodel` pack).
    assist_ai_source: String,
    /// Keyboard hook bindings while a ghost is visible.
    accept_key: String,
    word_key: String,
    dismiss_key: String,
    /// Cycles through the ranked suggestions while a ghost is visible.
    cycle_key: String,
    /// Global shortcut that forces the inline ghost/autocomplete immediately.
    force_key: String,
    /// Global shortcut that opens local word-meaning lookup in the editor.
    meaning_shortcut: String,
    /// Canonical keyboard-shortcut catalog bindings (action id -> chord).
    #[serde(default)]
    shortcut_bindings: BTreeMap<String, String>,
    /// Persisted Force metadata for explicit conflict overrides.
    #[serde(default)]
    shortcut_forced: BTreeMap<String, String>,
    #[serde(default)]
    shortcut_catalog_version: u32,
    /// Apps the writer explicitly enabled for Write anywhere. Used only when
    /// `suggest_all_apps` is off. The engine's own disabled list can still veto
    /// one. This is what makes the explicit-mode promise "only these apps"
    /// true instead of relying on the engine's legacy blocklist.
    enabled_apps: Vec<String>,
    /// Settings schema. Version 2 introduced the all-apps master switch. A
    /// missing field means a schema-1 file, not the current default.
    #[serde(default = "legacy_settings_version")]
    settings_version: u32,
    /// Default-on master switch for the installed desktop preview: suggest in
    /// every eligible app. Sensitive apps and fields are still blocked by the
    /// privacy gate. Turning this off returns to the explicit `enabled_apps`
    /// list.
    suggest_all_apps: bool,
    /// Per-app opt-outs while `suggest_all_apps` is on. Kept separate from
    /// `enabled_apps` so switching modes never overwrites the other choice.
    disabled_apps: Vec<String>,
    /// Manual HTTP proxy for networks that require one. Off by default; the
    /// proxy host/port are used only when this is true.
    use_proxy: bool,
    proxy_host: String,
    proxy_port: u16,
    /// Automatic download and install of verified preview updates. Off by
    /// default; update metadata checks still notify when a newer build exists.
    auto_update: bool,
    /// Non-secret Google OAuth desktop client ID override for opt-in Drive
    /// backup. Empty uses the built-in Lekhok desktop OAuth client.
    #[serde(default)]
    drive_client_id: String,
    /// Opt-in in-session auto-sync while the unlock passphrase is in memory
    /// or remembered on this PC.
    #[serde(default)]
    drive_auto_sync: bool,
    /// Automatic sync interval in seconds (60, 300, 900 or 1800). Machine-local.
    #[serde(default = "default_drive_sync_interval_secs")]
    drive_sync_interval_secs: u64,
    /// Opt-in: keep the sync passphrase in Windows Credential Manager so
    /// automatic sync resumes after a restart. Machine-local; never portable.
    #[serde(default)]
    drive_remember_passphrase: bool,
    /// Setup Helper state. Fresh profiles start incomplete so the first-run
    /// helper appears once; existing profiles migrate to completed. Machine-local
    /// and never included in portable backups.
    #[serde(default)]
    setup_helper_completed: bool,
    /// Show the Setup Helper at every startup (first launch shows it regardless).
    #[serde(default)]
    show_setup_on_startup: bool,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            // Enabled by default only in an installed release build; running
            // from `target/` (dev or a local build) must not touch startup.
            start_with_windows: !cfg!(debug_assertions) && is_installed_build(),
            start_minimized: false,
            theme: "light".into(),
            ui_language: "en".into(),
            suggestion_language: "english".into(),
            language_shortcut: DEFAULT_LANGUAGE_SHORTCUT.into(),
            phonetic_typing: true,
            bengali_input: "phonetic".into(),
            layout_shortcut: DEFAULT_LAYOUT_SHORTCUT.into(),
            assist_enabled: false,
            // A separate opt-in. Enabling Write anywhere must not silently
            // start sending the focused text to a model.
            assist_ai: false,
            floating_ai_enabled: false,
            dictionary_meanings: false,
            dictionary_typos: false,
            google_translate_web_enabled: false,
            meaning_ai_source: "off".into(),
            assist_opacity: 1.0,
            assist_bold: false,
            assist_ghost_color: "auto".into(),
            assist_length: "medium".into(),
            assist_delay: "balanced".into(),
            assist_incognito: false,
            assist_learning: false,
            learning_ai_spelling: false,
            assist_window_context: false,
            assist_parallel_proofread: false,
            gpu_offload: false,
            assist_styles: BTreeMap::new(),
            assist_ai_source: "remote".into(),
            accept_key: "tab".into(),
            word_key: "right".into(),
            dismiss_key: "esc".into(),
            cycle_key: "alt+right".into(),
            force_key: DEFAULT_FORCE_SHORTCUT.into(),
            meaning_shortcut: DEFAULT_MEANING_SHORTCUT.into(),
            shortcut_bindings: BTreeMap::new(),
            shortcut_forced: BTreeMap::new(),
            shortcut_catalog_version: 0,
            enabled_apps: Vec::new(),
            settings_version: DESKTOP_SETTINGS_VERSION,
            suggest_all_apps: true,
            disabled_apps: Vec::new(),
            use_proxy: false,
            proxy_host: String::new(),
            proxy_port: 0,
            auto_update: false,
            drive_client_id: String::new(),
            drive_auto_sync: false,
            drive_sync_interval_secs: DEFAULT_DRIVE_SYNC_INTERVAL_SECS,
            drive_remember_passphrase: false,
            setup_helper_completed: false,
            show_setup_on_startup: false,
        }
    }
}

fn is_installed_build() -> bool {
    std::env::current_exe()
        .map(|path| !path.to_string_lossy().contains("target"))
        .unwrap_or(false)
}

fn legacy_settings_version() -> u32 {
    1
}

struct DesktopState {
    settings: Mutex<DesktopSettings>,
}

/// One actionable failure shown to the writer. Contains no field text, window
/// title, key, or proxy password.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DesktopIssue {
    #[serde(default)]
    id: String,
    code: String,
    severity: String,
    message: String,
    action: String,
    app_id: String,
    at_unix: u64,
    #[serde(default)]
    app_version: String,
    #[serde(default)]
    build: String,
}

static ISSUES: Mutex<Vec<DesktopIssue>> = Mutex::new(Vec::new());
static ISSUE_LAST: Mutex<BTreeMap<String, Instant>> = Mutex::new(BTreeMap::new());
static ISSUE_TOAST_GENERATION: AtomicU64 = AtomicU64::new(0);
static ISSUE_ID_COUNTER: AtomicU64 = AtomicU64::new(0);
static ISSUE_TOAST_BUSY: AtomicBool = AtomicBool::new(false);

fn new_issue_id() -> String {
    let seq = ISSUE_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0);
    format!("i-{millis}-{seq}")
}

fn legacy_issue_id(issue: &DesktopIssue) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for part in [
        issue.code.as_str(),
        issue.severity.as_str(),
        issue.message.as_str(),
        issue.action.as_str(),
        issue.app_id.as_str(),
    ] {
        for byte in part.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let stamp = issue.at_unix.to_string();
    for byte in stamp.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("legacy-{hash:016x}")
}

fn normalize_issue(mut issue: DesktopIssue) -> DesktopIssue {
    let cleaned: String = issue
        .id
        .trim()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
        .take(64)
        .collect();
    issue.id = if cleaned.is_empty() {
        legacy_issue_id(&issue)
    } else {
        cleaned
    };
    issue
}

/// Informational notices and `details` guidance stay in the transient toast or
/// status; they never enter the persisted/reportable issue ring. This also
/// prunes legacy info/details entries loaded from older builds.
fn issue_is_actionable(severity: &str, action: &str) -> bool {
    !severity.eq_ignore_ascii_case("info") && !action.eq_ignore_ascii_case("details")
}

/// Record an actionable issue and show a non-activating toast. Throttled per
/// code+app so a failing request cannot spam the writer.
pub(crate) fn report_issue(
    app: &tauri::AppHandle,
    code: &str,
    severity: &str,
    message: &str,
    action: &str,
    app_id: &str,
) {
    if !issue_is_actionable(severity, action) {
        show_notice_toast(app, code, severity, message, action);
        return;
    }
    let key = format!("{code}:{app_id}");
    let throttle = if code.starts_with("ai.") {
        Duration::from_secs(900)
    } else {
        Duration::from_secs(60)
    };
    if let Ok(mut last) = ISSUE_LAST.lock() {
        if last.get(&key).is_some_and(|at| at.elapsed() < throttle) {
            return;
        }
        last.insert(key, Instant::now());
    }
    let issue = DesktopIssue {
        id: new_issue_id(),
        code: code.to_string(),
        severity: severity.to_string(),
        message: message.chars().take(220).collect(),
        action: action.to_string(),
        app_id: app_id.to_string(),
        at_unix: unix_now(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        build: if cfg!(debug_assertions) {
            "debug".to_string()
        } else {
            "release".to_string()
        },
    };
    if let Ok(mut list) = ISSUES.lock() {
        list.insert(0, issue.clone());
        list.truncate(20);
    }
    persist_desktop_issue(app, &issue);
    let app = app.clone();
    let app_for_thread = app.clone();
    let _ = app.run_on_main_thread(move || {
        show_issue_toast(&app_for_thread, &issue);
    });
}

/// Show the transient update/info toast without adding a reportable entry to
/// the local issue ring or the GitHub report list. Used for update notices.
pub(crate) fn show_notice_toast(
    app: &tauri::AppHandle,
    code: &str,
    severity: &str,
    message: &str,
    action: &str,
) {
    let issue = DesktopIssue {
        id: String::new(),
        code: code.to_string(),
        severity: severity.to_string(),
        message: message.chars().take(220).collect(),
        action: action.to_string(),
        app_id: String::new(),
        at_unix: unix_now(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        build: if cfg!(debug_assertions) {
            "debug".to_string()
        } else {
            "release".to_string()
        },
    };
    let app_for_thread = app.clone();
    let _ = app.run_on_main_thread(move || {
        show_issue_toast(&app_for_thread, &issue);
    });
}

fn ensure_issue_toast(app: &tauri::AppHandle) -> Option<tauri::WebviewWindow> {
    if let Some(window) = app.get_webview_window("issue-toast") {
        return Some(window);
    }
    let window = tauri::WebviewWindowBuilder::new(
        app,
        "issue-toast",
        tauri::WebviewUrl::App("issue-toast.html".into()),
    )
    .title("Lekhok notice")
    .inner_size(430.0, 132.0)
    .resizable(false)
    .maximizable(false)
    .minimizable(false)
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .focused(false)
    .visible(false)
    .build()
    .ok()?;

    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        };
        let hwnd = window.hwnd().ok()?;
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            style | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize,
        );
    }
    Some(window)
}

fn show_issue_toast(app: &tauri::AppHandle, issue: &DesktopIssue) {
    let Some(window) = ensure_issue_toast(app) else {
        return;
    };
    ISSUE_TOAST_BUSY.store(false, Ordering::SeqCst);
    let _ = window.emit("lekhok-issue-toast", issue.clone());
    if let Ok(Some(monitor)) = window.current_monitor() {
        let scale = window.scale_factor().unwrap_or(1.0);
        let work = monitor.work_area();
        let width = (430.0 * scale) as i32;
        let height = (132.0 * scale) as i32;
        let x = work.position.x + work.size.width as i32 - width - 20;
        let y = work.position.y + work.size.height as i32 - height - 20;
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    }
    let _ = window.show();
    let generation = ISSUE_TOAST_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    std::thread::spawn(move || {
        for _ in 0..8 {
            std::thread::sleep(Duration::from_secs(8));
            if !ISSUE_TOAST_BUSY.load(Ordering::SeqCst) {
                break;
            }
        }
        let app_for_thread = app.clone();
        let _ = app.run_on_main_thread(move || {
            if ISSUE_TOAST_GENERATION.load(Ordering::SeqCst) == generation {
                if let Some(window) = app_for_thread.get_webview_window("issue-toast") {
                    let _ = window.hide();
                }
            }
        });
    });
}

#[tauri::command]
fn predict(state: State<'_, AppState>, request: PredictRequest) -> Prediction {
    state.engine.lock().unwrap().predict(&request)
}

/// Local inline corrections (learned correction memory, deterministic grammar
/// and high-confidence typo rules) for the editor's square-bracket chips.
pub(crate) fn collect_inline_corrections_with(
    state: &AppState,
    typos_enabled: bool,
    dictionary: Option<&dictionary::DictionaryState>,
    text: &str,
    context: Option<&str>,
    field_kind: FieldKind,
    app_id: Option<&str>,
) -> Vec<TextCorrection> {
    let (mut corrections, allowed) = {
        let Ok(engine) = state.engine.lock() else {
            return Vec::new();
        };
        let allowed = engine.gate(field_kind, app_id, text).is_none()
            && !lekhok_core::privacy::PrivacyPolicy::default().contains_secret(text);
        if allowed {
            (
                engine.inline_corrections(text, context, field_kind, app_id),
                true,
            )
        } else {
            (Vec::new(), false)
        }
    };
    if allowed && typos_enabled {
        if let Some(dictionary) = dictionary {
            for fix in dictionary.typo_fixes(text) {
                if corrections
                    .iter()
                    .any(|existing| fix.start < existing.end && existing.start < fix.end)
                {
                    continue;
                }
                corrections.push(TextCorrection {
                    start: fix.start,
                    end: fix.end,
                    original: fix.original,
                    replacement: fix.replacement,
                    source: "dictionary".into(),
                });
            }
        }
    }
    corrections
}

pub(crate) fn collect_inline_corrections(
    app: &tauri::AppHandle,
    text: &str,
    context: Option<&str>,
    field_kind: FieldKind,
    app_id: Option<&str>,
) -> Vec<TextCorrection> {
    let Some(state) = app.try_state::<AppState>() else {
        return Vec::new();
    };
    let typos_enabled = app
        .try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| settings.dictionary_typos)
        })
        .unwrap_or(false);
    let dictionary = app.try_state::<dictionary::DictionaryState>();
    collect_inline_corrections_with(
        &state,
        typos_enabled,
        dictionary.as_deref(),
        text,
        context,
        field_kind,
        app_id,
    )
}

#[tauri::command]
async fn inline_corrections(
    state: State<'_, AppState>,
    desktop: State<'_, DesktopState>,
    dictionary: State<'_, dictionary::DictionaryState>,
    text: String,
    context: Option<String>,
    field_kind: FieldKind,
    app_id: Option<String>,
) -> Result<Vec<TextCorrection>, String> {
    let typos_enabled = desktop
        .settings
        .lock()
        .map(|settings| settings.dictionary_typos)
        .unwrap_or(false);
    Ok(collect_inline_corrections_with(
        &state,
        typos_enabled,
        Some(&dictionary),
        &text,
        context.as_deref(),
        field_kind,
        app_id.as_deref(),
    ))
}

/// Remember an explicitly accepted local correction chip. AI-origin chips are
/// never recorded here (only learned/local-origin accepts may feed memory).
#[tauri::command]
fn record_correction(state: State<'_, AppState>, original: String, replacement: String) {
    state
        .engine
        .lock()
        .unwrap()
        .record_correction(&original, &replacement);
}

/// Auto/explicit AI grammar+typo pass for the editor. Returns the corrected
/// text; the webview aligns it into span chips labeled AI. Never called for
/// blocked/sensitive fields, incognito, or when AI is not explicitly enabled.
#[tauri::command]
async fn inline_ai_grammar(
    app: tauri::AppHandle,
    desktop: State<'_, DesktopState>,
    text: String,
    context: Option<String>,
    field_kind: FieldKind,
    local: bool,
) -> Result<String, String> {
    let incognito = desktop
        .settings
        .lock()
        .ok()
        .map(|settings| settings.assist_incognito)
        .unwrap_or(true);
    if incognito {
        return Err("Incognito is on.".into());
    }
    if text.trim().is_empty() || text.chars().count() > ai::MAX_INPUT_CHARS {
        return Err("Text is empty or longer than the allowed limit.".into());
    }
    let policy = lekhok_core::privacy::PrivacyPolicy::default();
    if policy
        .check(field_kind, Some("app.lekhok.desktop"), &text, true)
        .is_some()
        || policy.contains_secret(&text)
    {
        return Err("This field or text is private.".into());
    }
    let request = AiActionRequest {
        action: AiAction::Grammar,
        text,
        context,
        instruction: None,
    };
    // Same fast bounded proofread lane as Write-anywhere: 512 tokens, 5 s,
    // streaming cancellation, and the shared ghost model fallback chain.
    tauri::async_runtime::spawn_blocking(move || {
        let cancel = AtomicBool::new(false);
        crate::assist::run_proofread_ai(&app, &request, local, &cancel)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("AI task failed: {error}"))?
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct InlineAiAssist {
    corrected: String,
    continuation: String,
}

/// Automatic AI pass for the editor: correct clear spelling/grammar errors and
/// return the continuation for the corrected tail in one bounded request. The
/// webview aligns `corrected` into span chips and previews `continuation` only
/// once the editor text matches the corrected form.
#[tauri::command]
async fn inline_ai_assist(
    app: tauri::AppHandle,
    desktop: State<'_, DesktopState>,
    text: String,
    context: Option<String>,
    field_kind: FieldKind,
    local: bool,
) -> Result<InlineAiAssist, String> {
    let incognito = desktop
        .settings
        .lock()
        .ok()
        .map(|settings| settings.assist_incognito)
        .unwrap_or(true);
    if incognito {
        return Err("Incognito is on.".into());
    }
    if text.trim().is_empty() || text.chars().count() > ai::MAX_INPUT_CHARS {
        return Err("Text is empty or longer than the allowed limit.".into());
    }
    let policy = lekhok_core::privacy::PrivacyPolicy::default();
    if policy
        .check(field_kind, Some("app.lekhok.desktop"), &text, true)
        .is_some()
        || policy.contains_secret(&text)
    {
        return Err("This field or text is private.".into());
    }
    let base = text.clone();
    let request = AiActionRequest {
        action: AiAction::Assist,
        text,
        context,
        instruction: None,
    };
    tauri::async_runtime::spawn_blocking(move || {
        let cancel = AtomicBool::new(false);
        let raw = crate::assist::run_proofread_ai(&app, &request, local, &cancel)
            .map_err(|error| error.to_string())?;
        let analysis = crate::assist::analyze_assist(&base, &raw)
            .ok_or_else(|| "No suggestion.".to_string())?;
        Ok(InlineAiAssist {
            corrected: analysis.corrected_base,
            continuation: analysis.continuation,
        })
    })
    .await
    .map_err(|error| format!("AI task failed: {error}"))?
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct DefinitionResult {
    /// `local`, `shared`, `google_translate`, `ai` or `none`.
    source: String,
    query: String,
    entries: Vec<lekhok_core::lexicon::DictionaryEntry>,
    /// Translation/AI text when source is `google_translate` or `ai`.
    text: String,
    /// Model/source label shown by the popup.
    model: String,
    /// Pronunciation/phonetic hint from the Google web dictionary.
    phonetic: String,
    source_language: String,
    target_language: String,
    /// POS-grouped dictionary terms from the Google web dictionary.
    dictionary_groups: Vec<google_translate::DefinitionGroupView>,
    license: String,
    attribution: String,
    message: String,
}

const DICTIONARY_PROMPT: &str = "Give a concise dictionary-style meaning for the selected word or words. Include the part of speech if known. If the word is English, give Bangla meaning(s) and a short English definition; if it is Bengali, give a short Bengali explanation and an English gloss. Return only the definition text, with no preamble, quotes, markdown or unrelated commentary.";

fn validate_meaning_query(query: &str) -> Result<String, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Err("Select a word or place the caret on a word.".into());
    }
    if trimmed.chars().count() > lekhok_core::lexicon::MAX_LOOKUP_CHARS
        || trimmed.split_whitespace().count() > lekhok_core::lexicon::MAX_LOOKUP_WORDS
    {
        return Err("Select a shorter word or phrase (up to 8 words / 160 characters).".into());
    }
    if trimmed.contains("://") || trimmed.contains('@') {
        return Err("Select a word or short phrase, not a URL or email address.".into());
    }
    Ok(trimmed.to_string())
}

#[tauri::command]
fn dictionary_status(
    state: State<'_, dictionary::DictionaryState>,
) -> dictionary::DictionaryStatus {
    state.status()
}

#[tauri::command]
fn dictionary_catalog(
    state: State<'_, dictionary::DictionaryState>,
) -> Vec<dictionary::DictionaryCatalogEntry> {
    state.catalog()
}

fn enable_dictionary_meanings(app: &tauri::AppHandle) {
    let Some(desktop) = app.try_state::<DesktopState>() else {
        return;
    };
    let snapshot = {
        let Ok(mut settings) = desktop.settings.lock() else {
            return;
        };
        if settings.dictionary_meanings && settings.dictionary_typos {
            return;
        }
        settings.dictionary_meanings = true;
        settings.dictionary_typos = true;
        settings.clone()
    };
    let _ = save_desktop_settings(app, &snapshot);
}

#[tauri::command]
fn dictionary_open_release(id: String) -> Result<(), String> {
    let entry = dictionary::catalog_entry(&id)
        .ok_or_else(|| "That dictionary pack is not in the available list.".to_string())?;
    let url = entry.release_url;
    #[cfg(windows)]
    {
        hidden_command(Path::new("cmd.exe"))
            .args(["/C", "start", "", url])
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Could not open the dictionary release page: {error}"))
    }
    #[cfg(not(windows))]
    {
        let program = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        Command::new(program)
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Could not open the dictionary release page: {error}"))
    }
}

fn developer_url(kind: &str) -> Result<&'static str, String> {
    match kind {
        "website" => Ok("https://rjruet.github.io/"),
        "github" => Ok("https://github.com/rjruet"),
        "linkedin" => Ok("https://www.linkedin.com/in/md-rabiul-alam-6382a833/"),
        _ => Err("Unknown developer link.".into()),
    }
}

#[tauri::command]
fn open_developer_link(kind: String) -> Result<(), String> {
    let url = developer_url(&kind)?;
    #[cfg(windows)]
    {
        hidden_command(Path::new("cmd.exe"))
            .args(["/C", "start", "", url])
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Could not open the developer page: {error}"))
    }
    #[cfg(not(windows))]
    {
        let program = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        Command::new(program)
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Could not open the developer page: {error}"))
    }
}

#[tauri::command]
fn dictionary_pick(window: tauri::Window) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    window
        .dialog()
        .file()
        .add_filter("Lekhok dictionary pack", &["lekhokdict"])
        .blocking_pick_file()
        .and_then(|path| path.into_path().ok())
        .map(|path| path.to_string_lossy().into_owned())
}

#[tauri::command]
async fn dictionary_install(
    app: tauri::AppHandle,
    path: String,
) -> Result<dictionary::DictionaryStatus, String> {
    let app_for = app.clone();
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        let state = app_for.state::<dictionary::DictionaryState>();
        state.install_from_path(&app_for, Path::new(&path))
    })
    .await
    .map_err(|error| format!("Dictionary task failed: {error}"))?;
    if outcome.is_ok() {
        enable_dictionary_meanings(&app);
    }
    outcome
}

#[tauri::command]
async fn dictionary_download_install(
    app: tauri::AppHandle,
    id: String,
) -> Result<dictionary::DictionaryStatus, String> {
    let app_for = app.clone();
    let task_id = id.clone();
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        let state = app_for.state::<dictionary::DictionaryState>();
        state.download_and_install(&app_for, &task_id)
    })
    .await
    .map_err(|error| format!("Dictionary download task failed: {error}"))?;
    if let Err(error) = &outcome {
        let _ = app.emit(
            "lekhok-dictionary-download",
            serde_json::json!({
                "id": id,
                "phase": "error",
                "message": error,
            }),
        );
    }
    if outcome.is_ok() {
        enable_dictionary_meanings(&app);
    }
    outcome
}

#[tauri::command]
async fn dictionary_reverify(
    app: tauri::AppHandle,
) -> Result<dictionary::DictionaryStatus, String> {
    let app_for = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_for.state::<dictionary::DictionaryState>();
        state.reverify_existing(&app_for)
    })
    .await
    .map_err(|error| format!("Dictionary task failed: {error}"))?
}

#[tauri::command]
async fn dictionary_remove(app: tauri::AppHandle) -> Result<dictionary::DictionaryStatus, String> {
    let app_for = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_for.state::<dictionary::DictionaryState>();
        state.remove(&app_for)
    })
    .await
    .map_err(|error| format!("Dictionary task failed: {error}"))?
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SharedDictionaryInfo {
    installed: bool,
    id: String,
    version: String,
    available_version: String,
    license: String,
    source: String,
    attribution: String,
    entry_count: usize,
    valid_word_count: usize,
    sha256: String,
    path: String,
    release_url: String,
    bytes: u64,
}

fn shared_dictionary_info(state: &dictionary::DictionaryState) -> SharedDictionaryInfo {
    let status = state.shared_status();
    let entry = dictionary::shared_catalog_entry();
    SharedDictionaryInfo {
        installed: status.installed,
        id: if status.id.is_empty() {
            entry.id.to_string()
        } else {
            status.id
        },
        version: status.version,
        available_version: entry.version.to_string(),
        license: if status.license.is_empty() {
            entry.license.to_string()
        } else {
            status.license
        },
        source: if status.source.is_empty() {
            entry.source.to_string()
        } else {
            status.source
        },
        attribution: if status.attribution.is_empty() {
            entry.attribution.to_string()
        } else {
            status.attribution
        },
        entry_count: status.entry_count,
        valid_word_count: status.valid_word_count,
        sha256: status.sha256,
        path: status.path,
        release_url: entry.release_url.to_string(),
        bytes: entry.bytes,
    }
}

#[tauri::command]
fn shared_dictionary_status(state: State<'_, dictionary::DictionaryState>) -> SharedDictionaryInfo {
    shared_dictionary_info(&state)
}

fn enable_shared_dictionary_meanings(app: &tauri::AppHandle) {
    let Some(desktop) = app.try_state::<DesktopState>() else {
        return;
    };
    let snapshot = {
        let Ok(mut settings) = desktop.settings.lock() else {
            return;
        };
        if settings.dictionary_meanings {
            return;
        }
        settings.dictionary_meanings = true;
        settings.clone()
    };
    let _ = save_desktop_settings(app, &snapshot);
}

#[tauri::command]
async fn shared_dictionary_sync(app: tauri::AppHandle) -> Result<SharedDictionaryInfo, String> {
    let app_for = app.clone();
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        let state = app_for.state::<dictionary::DictionaryState>();
        state.shared_sync(&app_for)
    })
    .await
    .map_err(|error| format!("Dictionary sync task failed: {error}"))?;
    outcome?;
    enable_shared_dictionary_meanings(&app);
    let state = app.state::<dictionary::DictionaryState>();
    Ok(shared_dictionary_info(&state))
}

#[tauri::command]
fn shared_dictionary_open_release() -> Result<(), String> {
    let url = dictionary::shared_catalog_entry().release_url;
    #[cfg(windows)]
    {
        hidden_command(Path::new("cmd.exe"))
            .args(["/C", "start", "", url])
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Could not open the shared dictionary release page: {error}"))
    }
    #[cfg(not(windows))]
    {
        let program = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        Command::new(program)
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Could not open the shared dictionary release page: {error}"))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SharedDictionarySuggestion {
    #[serde(default)]
    query: String,
    #[serde(default)]
    language: String,
    #[serde(default)]
    pos: String,
    #[serde(default)]
    meanings: Vec<String>,
    #[serde(default)]
    translations: Vec<String>,
    #[serde(default)]
    source: String,
    #[serde(default)]
    attribution: String,
    #[serde(default)]
    license: String,
    #[serde(default)]
    created_unix: u64,
}

const SHARED_SUGGESTIONS_FILE: &str = "shared-dictionary-suggestions.json";

fn shared_suggestions_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map(|dir| dir.join(SHARED_SUGGESTIONS_FILE))
        .map_err(|error| format!("No app data folder: {error}"))
}

fn load_shared_suggestions(app: &tauri::AppHandle) -> Vec<SharedDictionarySuggestion> {
    let Ok(path) = shared_suggestions_path(app) else {
        return Vec::new();
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<SharedDictionarySuggestion>>(&text).unwrap_or_default()
}

fn save_shared_suggestions(
    app: &tauri::AppHandle,
    suggestions: &[SharedDictionarySuggestion],
) -> Result<(), String> {
    let path = shared_suggestions_path(app)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string_pretty(suggestions).map_err(|error| error.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|error| error.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|error| {
        let _ = std::fs::remove_file(&tmp);
        error.to_string()
    })
}

fn clean_suggestion_text(value: &str, max_chars: usize) -> String {
    value
        .chars()
        .filter(|ch| !ch.is_control())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max_chars)
        .collect::<String>()
        .trim()
        .to_string()
}

fn clean_suggestion_list(
    items: Vec<String>,
    policy: &lekhok_core::privacy::PrivacyPolicy,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for item in items {
        let text = clean_suggestion_text(&item, 240);
        if text.is_empty() {
            continue;
        }
        if text.contains("://") || text.contains('@') || policy.contains_secret(&text) {
            return Err("Suggestions cannot contain links, identifiers or secrets.".into());
        }
        if !out.contains(&text) {
            out.push(text);
        }
        if out.len() >= 8 {
            break;
        }
    }
    Ok(out)
}

/// Sanitize an explicit contribution payload: only the selected word/phrase,
/// language/POS, meanings/translations and attribution/license metadata. It
/// never carries field text, app/window names, tokens or secrets, and it is
/// only stored in the local pending queue for later review/export.
fn sanitize_shared_suggestion(
    raw: SharedDictionarySuggestion,
) -> Result<SharedDictionarySuggestion, String> {
    let query = validate_meaning_query(&raw.query)?;
    let policy = lekhok_core::privacy::PrivacyPolicy::default();
    if policy.contains_secret(&query) {
        return Err("That text looks sensitive and is never suggested.".into());
    }
    let language = {
        let cleaned = clean_suggestion_text(&raw.language, 16).to_lowercase();
        if cleaned.is_empty() {
            if query
                .chars()
                .any(|ch| ('\u{0980}'..='\u{09FF}').contains(&ch))
            {
                "bn".to_string()
            } else {
                "en".to_string()
            }
        } else {
            cleaned
        }
    };
    let pos = clean_suggestion_text(&raw.pos, 40);
    let meanings = clean_suggestion_list(raw.meanings, &policy)?;
    let translations = clean_suggestion_list(raw.translations, &policy)?;
    if meanings.is_empty() && translations.is_empty() {
        return Err("Add at least one meaning or translation before suggesting.".into());
    }
    let source = {
        let cleaned = clean_suggestion_text(&raw.source, 400);
        if cleaned.is_empty() {
            "Lekhok user suggestion (pending review)".to_string()
        } else {
            cleaned
        }
    };
    let attribution = {
        let cleaned = clean_suggestion_text(&raw.attribution, 400);
        if cleaned.is_empty() {
            "Lekhok contributor (pending review)".to_string()
        } else {
            cleaned
        }
    };
    let license = {
        let cleaned = clean_suggestion_text(&raw.license, 120);
        if cleaned.is_empty() {
            "CC0-1.0".to_string()
        } else {
            cleaned
        }
    };
    if policy.contains_secret(&source)
        || policy.contains_secret(&attribution)
        || policy.contains_secret(&license)
    {
        return Err("Attribution fields cannot contain secrets.".into());
    }
    Ok(SharedDictionarySuggestion {
        query,
        language,
        pos,
        meanings,
        translations,
        source,
        attribution,
        license,
        created_unix: unix_now(),
    })
}

#[tauri::command]
fn shared_dictionary_suggest(
    app: tauri::AppHandle,
    suggestion: SharedDictionarySuggestion,
) -> Result<Vec<SharedDictionarySuggestion>, String> {
    let clean = sanitize_shared_suggestion(suggestion)?;
    let mut list = load_shared_suggestions(&app);
    if let Some(existing) = list.iter_mut().find(|item| {
        item.query.eq_ignore_ascii_case(&clean.query)
            && item.language.eq_ignore_ascii_case(&clean.language)
    }) {
        for meaning in clean.meanings {
            if !existing.meanings.contains(&meaning) {
                existing.meanings.push(meaning);
            }
        }
        for translation in clean.translations {
            if !existing.translations.contains(&translation) {
                existing.translations.push(translation);
            }
        }
        existing.meanings.truncate(8);
        existing.translations.truncate(8);
        if existing.pos.is_empty() {
            existing.pos = clean.pos;
        }
        existing.source = clean.source;
        existing.attribution = clean.attribution;
        existing.license = clean.license;
        existing.created_unix = clean.created_unix;
    } else {
        list.push(clean);
    }
    if list.len() > 200 {
        let drop = list.len() - 200;
        list.drain(..drop);
    }
    save_shared_suggestions(&app, &list)?;
    Ok(list)
}

#[tauri::command]
fn shared_dictionary_suggestions(app: tauri::AppHandle) -> Vec<SharedDictionarySuggestion> {
    load_shared_suggestions(&app)
}

#[tauri::command]
fn shared_dictionary_suggestions_clear(app: tauri::AppHandle) -> Result<(), String> {
    save_shared_suggestions(&app, &[])
}

#[tauri::command]
fn shared_dictionary_suggestions_export(
    app: tauri::AppHandle,
    window: tauri::Window,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let Some(path) = window
        .dialog()
        .file()
        .add_filter("Shared dictionary suggestions", &["json"])
        .set_file_name("lekhok-shared-dictionary-suggestions.json")
        .blocking_save_file()
        .and_then(|path| path.into_path().ok())
    else {
        return Ok(None);
    };
    let list = load_shared_suggestions(&app);
    let text = serde_json::to_string_pretty(&list).map_err(|error| error.to_string())?;
    std::fs::write(&path, text).map_err(|error| error.to_string())?;
    Ok(Some(path.to_string_lossy().into_owned()))
}

fn meaning_ai_model_label(app: &tauri::AppHandle, source: &str) -> Result<String, String> {
    match normalize_meaning_ai_source(source) {
        "local" => {
            let runtime = app
                .try_state::<Arc<local_model::LocalModelRuntime>>()
                .ok_or_else(|| "Local model runtime is unavailable.".to_string())?;
            if !runtime.has_active_pack() {
                return Err(
                    "No active verified local model pack is installed. Install/select one in Local AI Model, or choose Cloud endpoint/Off in Settings -> Offline Dictionary -> Meaning & translation AI."
                        .into(),
                );
            }
            let pack = runtime
                .active_pack_label()
                .unwrap_or_else(|| "active pack".into());
            Ok(format!("Local model pack · {pack}"))
        }
        "cloud" => {
            let config = load_ai_config(app);
            if !config.enabled || config.active_model().trim().is_empty() {
                return Err(
                    "Cloud endpoint is not configured. Set a provider and model in Cloud AI Model and BYOK, or choose Local model pack/Off in Settings -> Offline Dictionary -> Meaning & translation AI."
                        .into(),
                );
            }
            Ok(format!(
                "Cloud endpoint · {}",
                config.active_model().trim()
            ))
        }
        _ => Err(
            "AI-assisted meaning is off. Enable Local model pack or Cloud endpoint in Settings -> Offline Dictionary -> Meaning & translation AI."
                .into(),
        ),
    }
}

async fn compute_definition(
    app: &tauri::AppHandle,
    query: &str,
    field_kind: FieldKind,
    owner_app_id: &str,
    generation: u64,
) -> Result<DefinitionResult, String> {
    let query = query.to_string();
    let policy = lekhok_core::privacy::PrivacyPolicy::default();
    if policy
        .check(field_kind, Some(owner_app_id), &query, true)
        .is_some()
    {
        return Err("Lookup is disabled in this field type.".into());
    }
    if policy.contains_secret(&query) {
        return Err("Sensitive text is never looked up.".into());
    }
    if policy.app_blocked(Some(owner_app_id)) {
        return Err("Lookup is disabled for this app.".into());
    }
    let (meanings_enabled, incognito, meaning_ai_source, google_enabled) = {
        let desktop = app.state::<DesktopState>();
        let settings = desktop
            .settings
            .lock()
            .map_err(|_| "Settings unavailable.".to_string())?;
        (
            settings.dictionary_meanings,
            settings.assist_incognito,
            settings.meaning_ai_source.clone(),
            settings.google_translate_web_enabled,
        )
    };
    if !meanings_enabled && !google_enabled {
        assist::trace_meaning("stage=disabled");
        return Ok(DefinitionResult {
            source: "none".into(),
            query,
            message:
                "Offline dictionary meanings is off. Turn it on in Settings -> Offline Dictionary, or enable the Google Translate web dictionary."
                    .into(),
            ..Default::default()
        });
    }
    if meaning_lookup_stale(generation) {
        assist::trace_meaning("stage=cancelled");
        return Ok(cancelled_definition(query));
    }

    // 1. Installed offline pack, then the synced shared side dictionary cache;
    // neither touches AI/network.
    let local = {
        let dictionary = app.state::<dictionary::DictionaryState>();
        dictionary.lookup(&query)
    };
    if let Some((status, entries)) = local {
        assist::trace_meaning("stage=local");
        return Ok(DefinitionResult {
            source: "local".into(),
            query,
            entries,
            license: status.license,
            attribution: status.attribution,
            ..Default::default()
        });
    }
    let shared = {
        let dictionary = app.state::<dictionary::DictionaryState>();
        dictionary.shared_lookup(&query)
    };
    if let Some((status, entries)) = shared {
        assist::trace_meaning("stage=shared");
        return Ok(DefinitionResult {
            source: "shared".into(),
            query,
            entries,
            license: status.license,
            attribution: status.attribution,
            ..Default::default()
        });
    }

    if incognito {
        assist::trace_meaning("stage=incognito");
        return Ok(DefinitionResult {
            source: "none".into(),
            query,
            message:
                "Not in the local dictionary. Incognito is on, so online translation and AI lookup are unavailable."
                    .into(),
            ..Default::default()
        });
    }

    // 2. Explicit Google Translate web dictionary (experimental consumer
    // endpoint). Any disabled/network/rate-limit/parse failure falls through
    // to step 3.
    if google_enabled {
        if meaning_lookup_stale(generation) {
            assist::trace_meaning("stage=cancelled");
            return Ok(cancelled_definition(query));
        }
        let query_for_translate = query.clone();
        let translated = tauri::async_runtime::spawn_blocking(move || {
            google_translate::translate_web(&query_for_translate)
        })
        .await;
        if meaning_lookup_stale(generation) {
            assist::trace_meaning("stage=cancelled");
            return Ok(cancelled_definition(query));
        }
        if let Ok(Ok(output)) = translated {
            if !output.translation.trim().is_empty() {
                assist::trace_meaning("stage=google-ok");
                return Ok(DefinitionResult {
                    source: "google_translate".into(),
                    query,
                    text: output.translation,
                    model: google_translate::PROVIDER.into(),
                    phonetic: output.phonetic,
                    source_language: output.source_language,
                    target_language: output.target_language,
                    dictionary_groups: output.groups,
                    ..Default::default()
                });
            }
        }
        assist::trace_meaning("stage=google-failed");
    }
    if meaning_lookup_stale(generation) {
        assist::trace_meaning("stage=cancelled");
        return Ok(cancelled_definition(query));
    }

    // 3. Independent meaning/translation AI source, decoupled from the ghost's
    // `assistAiSource`: local uses the active verified pack, cloud uses the
    // configured Cloud AI/BYOK endpoint, off skips the AI stage.
    let ai_source = normalize_meaning_ai_source(&meaning_ai_source).to_string();
    if ai_source == "off" {
        assist::trace_meaning("stage=ai-source-off");
        return Ok(DefinitionResult {
            source: "none".into(),
            query,
            message: "Not in the local or shared dictionary, and Google Translate did not return a result. AI-assisted meaning is off. Enable Local model pack or Cloud endpoint in Settings -> Offline Dictionary -> Meaning & translation AI, or enable Google Translate.".into(),
            ..Default::default()
        });
    }
    let model_label = match meaning_ai_model_label(app, &ai_source) {
        Ok(label) => label,
        Err(message) => {
            assist::trace_meaning("stage=ai-source-unavailable");
            return Ok(DefinitionResult {
                source: "none".into(),
                query,
                message: format!("Not in the local or shared dictionary. {message}"),
                ..Default::default()
            });
        }
    };
    if meaning_lookup_stale(generation) {
        assist::trace_meaning("stage=cancelled");
        return Ok(cancelled_definition(query));
    }
    let source_tag = if ai_source == "local" {
        "ai-local"
    } else {
        "ai-cloud"
    };
    assist::trace_meaning(format!("stage={source_tag}-request"));
    let request = AiActionRequest {
        action: AiAction::Custom,
        text: query.clone(),
        context: None,
        instruction: Some(DICTIONARY_PROMPT.to_string()),
    };
    let app_for = app.clone();
    let source_for_call = ai_source;
    let result = tauri::async_runtime::spawn_blocking(move || {
        assist::run_meaning_ai(&app_for, &request, &source_for_call)
    })
    .await
    .map_err(|error| format!("AI task failed: {error}"))?;
    if meaning_lookup_stale(generation) {
        assist::trace_meaning("stage=cancelled");
        return Ok(cancelled_definition(query));
    }
    match result {
        Ok(text) if !text.trim().is_empty() => {
            assist::trace_meaning(format!("stage={source_tag}-ok"));
            Ok(DefinitionResult {
                source: "ai".into(),
                query,
                text: text.trim().to_string(),
                model: model_label,
                ..Default::default()
            })
        }
        Ok(_) => {
            assist::trace_meaning(format!("stage={source_tag}-empty"));
            Ok(DefinitionResult {
                source: "none".into(),
                query,
                message: format!("{model_label} returned no definition."),
                ..Default::default()
            })
        }
        Err(error) => {
            assist::trace_meaning(format!("stage={source_tag}-failed"));
            Ok(DefinitionResult {
                source: "none".into(),
                query,
                message: format!(
                    "Not in the local or shared dictionary, and {model_label} failed: {error}"
                ),
                ..Default::default()
            })
        }
    }
}

#[tauri::command]
fn meaning_lookup_cancel() {
    MEANING_LOOKUP_GENERATION.fetch_add(1, Ordering::SeqCst);
}

#[tauri::command]
async fn dictionary_lookup(
    app: tauri::AppHandle,
    query: String,
    field_kind: Option<FieldKind>,
) -> Result<DefinitionResult, String> {
    let query = validate_meaning_query(&query)?;
    let generation = begin_meaning_lookup();
    compute_definition(
        &app,
        &query,
        field_kind.unwrap_or(FieldKind::Normal),
        "app.lekhok.desktop",
        generation,
    )
    .await
}

/// Explicit AI-only Bengali explanation request from the meaning popup when a
/// local entry exists but has no Bengali-script definition. Same privacy,
/// meanings-toggle, incognito and configuration gates as AI fallback on miss.
#[tauri::command]
async fn dictionary_ai_explain(
    app: tauri::AppHandle,
    query: String,
    field_kind: Option<FieldKind>,
) -> Result<DefinitionResult, String> {
    let query = validate_meaning_query(&query)?;
    let field_kind = field_kind.unwrap_or(FieldKind::Normal);
    let policy = lekhok_core::privacy::PrivacyPolicy::default();
    if policy
        .check(field_kind, Some("app.lekhok.desktop"), &query, true)
        .is_some()
    {
        return Err("Lookup is disabled in this field type.".into());
    }
    if policy.contains_secret(&query) {
        return Err("Sensitive text is never looked up.".into());
    }
    let (meanings_enabled, incognito, meaning_ai_source) = {
        let desktop = app.state::<DesktopState>();
        let settings = desktop
            .settings
            .lock()
            .map_err(|_| "Settings unavailable.".to_string())?;
        (
            settings.dictionary_meanings,
            settings.assist_incognito,
            settings.meaning_ai_source.clone(),
        )
    };
    if !meanings_enabled {
        return Ok(DefinitionResult {
            source: "none".into(),
            query,
            message:
                "Offline dictionary meanings is off. Turn it on in Settings -> Offline Dictionary."
                    .into(),
            ..Default::default()
        });
    }
    if incognito {
        return Ok(DefinitionResult {
            source: "none".into(),
            query,
            message: "Incognito is on, so AI explanation is unavailable.".into(),
            ..Default::default()
        });
    }
    let ai_source = normalize_meaning_ai_source(&meaning_ai_source).to_string();
    let model_label = match meaning_ai_model_label(&app, &ai_source) {
        Ok(label) => label,
        Err(message) => {
            return Ok(DefinitionResult {
                source: "none".into(),
                query,
                message,
                ..Default::default()
            });
        }
    };
    let prompt = "Give a concise Bengali dictionary-style explanation of the selected word in Bengali script. Include the part of speech if known. It is okay to include a short English gloss in parentheses. Return only the explanation, with no preamble, quotes, markdown or unrelated commentary.";
    let request = AiActionRequest {
        action: AiAction::Custom,
        text: query.clone(),
        context: None,
        instruction: Some(prompt.to_string()),
    };
    let app_for = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        assist::run_meaning_ai(&app_for, &request, &ai_source)
    })
    .await
    .map_err(|error| format!("AI task failed: {error}"))?;
    match result {
        Ok(text) if !text.trim().is_empty() => Ok(DefinitionResult {
            source: "ai".into(),
            query,
            text: text.trim().to_string(),
            model: model_label,
            ..Default::default()
        }),
        Ok(_) => Ok(DefinitionResult {
            source: "none".into(),
            query,
            message: format!("{model_label} returned no explanation."),
            ..Default::default()
        }),
        Err(error) => Ok(DefinitionResult {
            source: "none".into(),
            query,
            message: format!("{model_label} explanation failed: {error}"),
            ..Default::default()
        }),
    }
}

#[tauri::command]
fn learned_data_snapshot(
    state: State<'_, AppState>,
    query: Option<String>,
    limit: Option<usize>,
) -> lekhok_core::engine::LearnedDataView {
    state
        .engine
        .lock()
        .map(|engine| engine.learned_data(query.as_deref().unwrap_or(""), limit.unwrap_or(200)))
        .unwrap_or_default()
}

#[tauri::command]
fn learned_word_update(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    original: String,
    word: String,
    count: u32,
) -> Result<(), String> {
    let result = {
        let mut engine = state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        engine.update_learned_word(&original, &word, count)
    };
    if result.is_ok() {
        learning::clear_pending();
        assist::refresh(&app);
    }
    result
}

#[tauri::command]
fn learned_word_remove(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    word: String,
    forget_permanently: Option<bool>,
) -> Result<(), String> {
    let result = {
        let mut engine = state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        engine.remove_learned_word(&word, forget_permanently.unwrap_or(false))
    };
    if result.is_ok() {
        learning::clear_pending();
        assist::refresh(&app);
    }
    result
}

#[tauri::command]
fn learned_phrase_update(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    original: String,
    phrase: String,
    count: u32,
) -> Result<(), String> {
    let result = {
        let mut engine = state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        engine.update_learned_phrase(&original, &phrase, count)
    };
    if result.is_ok() {
        learning::clear_pending();
        assist::refresh(&app);
    }
    result
}

#[tauri::command]
fn learned_phrase_remove(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    phrase: String,
) -> Result<(), String> {
    let result = {
        let mut engine = state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        engine.remove_learned_phrase(&phrase)
    };
    if result.is_ok() {
        learning::clear_pending();
        assist::refresh(&app);
    }
    result
}

#[tauri::command]
fn learned_correction_update(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    original: String,
    typed: String,
    replacement: String,
) -> Result<(), String> {
    let result = {
        let mut engine = state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        engine.update_learned_correction(&original, &typed, &replacement)
    };
    if result.is_ok() {
        learning::clear_pending();
        assist::refresh(&app);
    }
    result
}

#[tauri::command]
fn learned_correction_remove(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    typed: String,
) -> Result<(), String> {
    let result = {
        let mut engine = state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        engine.remove_learned_correction(&typed)
    };
    if result.is_ok() {
        learning::clear_pending();
        assist::refresh(&app);
    }
    result
}

#[tauri::command]
fn learned_data_clear(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    kind: String,
) -> Result<(), String> {
    let result = {
        let mut engine = state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        engine.clear_learned_data(&kind)
    };
    if result.is_ok() {
        learning::clear_pending();
        assist::refresh(&app);
    }
    result
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LearnedRepairApplyView {
    result: lekhok_core::repair::LearnedRepairResult,
    backup_path: String,
    restore_available: bool,
}

fn prune_profile_backups(dir: &Path, prefix: &str, keep: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(prefix))
        })
        .collect();
    files.sort();
    let remove = files.len().saturating_sub(keep);
    for path in files.into_iter().take(remove) {
        let _ = std::fs::remove_file(path);
    }
}

#[tauri::command]
fn learned_data_repair_preview(
    state: State<'_, AppState>,
    dictionary: State<'_, dictionary::DictionaryState>,
) -> Result<lekhok_core::repair::LearnedRepairPlan, String> {
    let has_dictionary = dictionary.lexicon().is_some();
    let plan = {
        let engine = state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        if has_dictionary {
            let validator = |word: &str| dictionary.is_valid_word(word);
            let corrector =
                |typed: &str, fixed: &str| dictionary.better_suffix_correction(typed, fixed);
            engine.preview_learned_repair_with(Some(&validator), Some(&corrector))
        } else {
            engine.preview_learned_repair()
        }
    };
    *LEARNED_REPAIR_PLAN
        .lock()
        .map_err(|_| "repair lock poisoned".to_string())? = Some(plan.clone());
    Ok(plan)
}

#[tauri::command]
fn learned_data_repair_apply(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<LearnedRepairApplyView, String> {
    let plan = LEARNED_REPAIR_PLAN
        .lock()
        .map_err(|_| "repair lock poisoned".to_string())?
        .take()
        .ok_or_else(|| "Run Clean & correct learned data first.".to_string())?;
    if plan.is_empty() {
        return Ok(LearnedRepairApplyView {
            result: Default::default(),
            backup_path: String::new(),
            restore_available: false,
        });
    }
    learning::clear_pending();
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let path = dir.join("lekhok-profile.json");
    let mut backup_path = String::new();
    let mut restore_available = false;
    if path.exists() {
        let backup = dir.join(format!("lekhok-profile.repair-backup-{}.json", unix_now()));
        std::fs::copy(&path, &backup)
            .map_err(|error| format!("Could not back up the learned profile: {error}"))?;
        backup_path = backup.display().to_string();
        restore_available = true;
        prune_profile_backups(&dir, "lekhok-profile.repair-backup-", 3);
        *LEARNED_REPAIR_BACKUP
            .lock()
            .map_err(|_| "repair lock poisoned".to_string())? = Some(backup);
    }
    let result = {
        let mut engine = state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        engine.apply_learned_repair(&plan)?
    };
    assist::refresh(&app);
    Ok(LearnedRepairApplyView {
        result,
        backup_path,
        restore_available,
    })
}

#[tauri::command]
fn learned_data_repair_restore(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    desktop: State<'_, DesktopState>,
) -> Result<String, String> {
    let backup = LEARNED_REPAIR_BACKUP
        .lock()
        .map_err(|_| "repair lock poisoned".to_string())?
        .clone()
        .ok_or_else(|| "No learned-data repair backup is available.".to_string())?;
    if !backup.exists() {
        return Err("The learned-data repair backup no longer exists.".to_string());
    }
    learning::clear_pending();
    let bytes = std::fs::read(&backup).map_err(|error| error.to_string())?;
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    let path = dir.join("lekhok-profile.json");
    lekhok_core::profile::write_atomic_bytes(&path, &bytes).map_err(|error| error.to_string())?;
    let settings = desktop
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();
    let mut engine = engine_with_profile(Some(path));
    let mut preferences = engine.preferences().clone();
    preferences.language = language_from(&settings.suggestion_language);
    engine.set_preferences(preferences);
    sync_app_gate(&mut engine, &settings);
    *state
        .engine
        .lock()
        .map_err(|_| "engine lock poisoned".to_string())? = engine;
    *LEARNED_REPAIR_BACKUP
        .lock()
        .map_err(|_| "repair lock poisoned".to_string())? = None;
    assist::refresh(&app);
    Ok("Previous learned data restored.".to_string())
}

#[tauri::command]
fn accept(
    state: State<'_, AppState>,
    suggestion: Suggestion,
    first_word_only: Option<bool>,
) -> Status {
    state
        .engine
        .lock()
        .unwrap()
        .accept(&suggestion, first_word_only.unwrap_or(false))
}

#[tauri::command]
fn observe(state: State<'_, AppState>, desktop: State<'_, DesktopState>, text: String) {
    // The editor's learning path must apply the same secret/link/identifier,
    // pause and incognito guards as the external assist path before persisting
    // anything to the profile.
    if state
        .engine
        .lock()
        .map(|engine| engine.is_paused())
        .unwrap_or(true)
    {
        return;
    }
    let incognito = desktop
        .settings
        .lock()
        .ok()
        .map(|settings| settings.assist_incognito)
        .unwrap_or(true);
    if incognito
        || text.trim().is_empty()
        || text.chars().count() > 2000
        || !assist::is_learnable_text(&text)
    {
        return;
    }
    // Queue off the UI/keystroke path so local-first spelling correction and
    // optional AI fallback never block typing or profile saves.
    learning::submit(text);
}

#[tauri::command]
fn record_keystroke(state: State<'_, AppState>) {
    state.engine.lock().unwrap().record_keystroke();
}

#[tauri::command]
fn set_preferences(state: State<'_, AppState>, preferences: Preferences) {
    state.engine.lock().unwrap().set_preferences(preferences);
}

#[tauri::command]
fn pause(state: State<'_, AppState>, minutes: u64) {
    state.engine.lock().unwrap().pause_minutes(minutes);
}

#[tauri::command]
fn resume(state: State<'_, AppState>) {
    state.engine.lock().unwrap().resume();
}

#[tauri::command]
fn forget(state: State<'_, AppState>, word: String) {
    state.engine.lock().unwrap().forget(&word);
    learning::clear_pending();
}

#[tauri::command]
fn status(state: State<'_, AppState>) -> Status {
    state.engine.lock().unwrap().status()
}

/// Record one real keystroke→paint sample. `keystroke_to_paint_ms` comes from
/// the native input timestamp; `paint_ms` is the webview's rAF delta. Values
/// are bounded and non-finite samples are ignored by the histogram.
#[tauri::command]
fn record_paint(state: State<'_, AppState>, keystroke_to_paint_ms: f64, paint_ms: f64) {
    if let Ok(mut histogram) = state.paint.keystroke_to_paint.lock() {
        histogram.record(keystroke_to_paint_ms);
    }
    if let Ok(mut histogram) = state.paint.paint.lock() {
        histogram.record(paint_ms);
    }
}

/// Read the Phase 0 paint dashboard. An empty trace reports count 0; it never
/// fabricates a passing p95.
#[tauri::command]
fn paint_metrics(state: State<'_, AppState>) -> serde_json::Value {
    let keystroke_to_paint: LatencySnapshot = state
        .paint
        .keystroke_to_paint
        .lock()
        .map(|histogram| histogram.snapshot())
        .unwrap_or_default();
    let paint: LatencySnapshot = state
        .paint
        .paint
        .lock()
        .map(|histogram| histogram.snapshot())
        .unwrap_or_default();
    serde_json::json!({
        "keystrokeToPaint": keystroke_to_paint,
        "paint": paint,
        "budgetMs": 40.0,
        "passes": keystroke_to_paint.count > 0 && keystroke_to_paint.p95_ms <= 40.0,
    })
}

// --- BYOK AI actions -------------------------------------------------------
// The key lives in one Windows Credential Manager account shared by OpenCode
// Zen/Go and the other presets. It is never written to the config file,
// returned to the webview, or logged.

fn ai_store(app: &tauri::AppHandle) -> Result<ai_profiles::AiProfileStore, String> {
    ai_profiles::AiProfileStore::in_app_data(app)
}

fn load_ai_config(app: &tauri::AppHandle) -> AiConfig {
    match ai_store(app) {
        Ok(store) => store.load().unwrap_or_else(|error| {
            eprintln!("AI configuration unavailable: {error}");
            AiConfig::default()
        }),
        Err(error) => {
            eprintln!("AI configuration unavailable: {error}");
            AiConfig::default()
        }
    }
}

fn save_ai_config(app: &tauri::AppHandle, config: &AiConfig) -> Result<(), String> {
    ai_store(app)?.save_config(config)
}

/// Credential manager first, environment variable second (handy for CI).
fn read_ai_key() -> Option<String> {
    ai_profiles::AiProfileStore::shared_credentials().read_key()
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

#[tauri::command]
fn ai_get_config(app: tauri::AppHandle) -> Result<AiConfig, String> {
    let store = ai_store(&app)?;
    Ok(store.with_key_state(store.load()?))
}

#[tauri::command]
fn ai_save_config(
    app: tauri::AppHandle,
    mut config: AiConfig,
    api_key: Option<String>,
) -> Result<AiConfig, String> {
    config.normalize();
    let store = ai_store(&app)?;
    if let Some(key) = api_key.as_deref() {
        store.save_key(key)?;
    }
    let config = store.with_key_state(config);
    store.save_config(&config)?;
    assist::clear_ai_ghost_blocks();
    Ok(config)
}

#[tauri::command]
fn ai_clear_key(app: tauri::AppHandle) -> Result<AiConfig, String> {
    let store = ai_store(&app)?;
    store.clear_key()?;
    assist::clear_ai_ghost_blocks();
    Ok(store.with_key_state(store.load()?))
}

/// Ask the active provider/lane which models it serves. Works without a key for
/// local servers, so local model setup is one click plus one pick.
#[tauri::command]
async fn ai_list_models(app: tauri::AppHandle) -> Result<Vec<ai::ModelInfo>, String> {
    let store = ai_store(&app)?;
    let config = store.load()?;
    let key = store.read_key().unwrap_or_default();
    let session = config.opencode_session_id.clone();
    tauri::async_runtime::spawn_blocking(move || {
        ai::list_models_with_session(&config, &key, &session)
    })
    .await
    .map_err(|error| format!("Model lookup failed: {error}"))?
    .map_err(|error| error.to_string())
}

#[tauri::command]
async fn ai_run(app: tauri::AppHandle, request: AiActionRequest) -> Result<AiResult, String> {
    let store = ai_store(&app)?;
    let mut config = store.load()?;
    if !config.enabled {
        return Err(AiError::Disabled.to_string());
    }
    let key = store.read_key().unwrap_or_default();
    let session = config.opencode_session_id.clone();

    // Validate before spending budget.
    ai::prepare_with_session(&config, &key, &request, &session)
        .map_err(|error| error.to_string())?;
    config
        .begin_request(unix_now())
        .map_err(|error| error.to_string())?;

    let config_for_call = config.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        ai::execute_with_session(&config_for_call, &key, &request, &session)
    })
    .await
    .map_err(|error| format!("AI task failed: {error}"))?;

    // Persist the request count whether the call succeeded or not.
    store.save_config(&config)?;
    result.map_err(|error| error.to_string())
}

// --- Desktop shell: settings, tray, autostart, window modes -----------------

const BAR_COLLAPSED_WIDTH: f64 = 200.0;
const BAR_COLLAPSED_HEIGHT: f64 = 40.0;
const BAR_EXPANDED_WIDTH: f64 = 560.0;
const BAR_EXPANDED_HEIGHT: f64 = 56.0;

fn settings_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("No app data folder: {error}"))?;
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    Ok(dir.join("desktop-settings.json"))
}

/// Schema 2 turns every existing install into "all eligible apps" for the
/// preview, under policy Appendix B.1. The old explicit list is preserved for
/// the day the writer switches back to allow-list mode; it is not used as an
/// opt-out list.
///
/// Schema 3 separates the historical UniBijoy board from the sign-first
/// Classic composer. v0.1.9 exposed only the sign-first board under the
/// `unibijoy` value; an existing positional writer asked for the historical
/// board, so migrate that one persisted choice to `unibijoy_old`. The fixed
/// sign-first board remains selectable as `unibijoy`.
fn normalize_meaning_ai_source(value: &str) -> &'static str {
    match value.trim().to_ascii_lowercase().as_str() {
        "local" => "local",
        "cloud" => "cloud",
        _ => "off",
    }
}

fn legacy_meaning_ai_source(settings: &DesktopSettings) -> String {
    if settings.assist_ai_source.eq_ignore_ascii_case("local") {
        "local".into()
    } else {
        "cloud".into()
    }
}

fn migrate_desktop_settings(mut settings: DesktopSettings) -> DesktopSettings {
    if settings.settings_version < 2 {
        settings.suggest_all_apps = true;
        settings.disabled_apps.clear();
        settings.settings_version = 2;
    }
    if settings.settings_version < 3 {
        if settings.bengali_input == "unibijoy" {
            settings.bengali_input = "unibijoy_old".into();
        }
        settings.settings_version = 3;
    }
    if settings.settings_version < DESKTOP_SETTINGS_VERSION {
        settings.settings_version = DESKTOP_SETTINGS_VERSION;
    }
    if settings.layout_shortcut.trim().is_empty() {
        settings.layout_shortcut = DEFAULT_LAYOUT_SHORTCUT.into();
    }
    if settings.meaning_shortcut.trim().is_empty() {
        settings.meaning_shortcut = DEFAULT_MEANING_SHORTCUT.into();
    }
    shortcuts::ensure_migrated(&mut settings);
    settings.meaning_ai_source =
        normalize_meaning_ai_source(&settings.meaning_ai_source).to_string();
    settings.drive_client_id = settings.drive_client_id.trim().chars().take(256).collect();
    settings.drive_sync_interval_secs =
        normalize_drive_sync_interval(settings.drive_sync_interval_secs);
    settings
}

fn parse_desktop_settings(text: &str) -> Option<DesktopSettings> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let had_meaning_ai_source = value.get("meaningAiSource").is_some();
    // Existing profiles upgrading to schema 4 must not get a surprise first-run
    // Setup Helper popup; only fresh profiles without the field stay incomplete.
    let had_setup_helper_state = value.get("setupHelperCompleted").is_some();
    let mut settings: DesktopSettings = serde_json::from_value(value).ok()?;
    if !had_meaning_ai_source {
        settings.meaning_ai_source = legacy_meaning_ai_source(&settings);
    }
    if !had_setup_helper_state {
        settings.setup_helper_completed = true;
        settings.show_setup_on_startup = false;
    }
    Some(migrate_desktop_settings(settings))
}

fn setup_helper_due(settings: &DesktopSettings) -> bool {
    !settings.setup_helper_completed || settings.show_setup_on_startup
}

fn load_desktop_settings(app: &tauri::AppHandle) -> DesktopSettings {
    let Ok(path) = settings_path(app) else {
        return DesktopSettings::default();
    };
    let settings = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| parse_desktop_settings(&text))
        .unwrap_or_default();
    // Persist the migration so the UI and the next launch see the same schema.
    let _ = save_desktop_settings(app, &settings);
    settings
}

/// A proxy host is a bare hostname or IP. Reject schemes, paths and spaces so
/// the value cannot smuggle a different URL into the HTTP client.
fn valid_proxy_host(host: &str) -> bool {
    let host = host.trim();
    !host.is_empty()
        && host.len() <= 255
        && !host.contains("://")
        && !host.contains('/')
        && !host.contains('\\')
        && !host.chars().any(char::is_whitespace)
        && host
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_' | ':' | '[' | ']'))
}

fn proxy_config(settings: &DesktopSettings) -> Option<lekhok_core::ai::ProxyConfig> {
    if !settings.use_proxy {
        return None;
    }
    let host = settings.proxy_host.trim();
    if !valid_proxy_host(host) || settings.proxy_port == 0 {
        return None;
    }
    Some(lekhok_core::ai::ProxyConfig::new(host, settings.proxy_port))
}

fn apply_proxy(settings: &DesktopSettings) {
    lekhok_core::ai::set_proxy(proxy_config(settings));
}

/// One gate for the ghost, the caret icon and the click path. In all-apps mode
/// an app is eligible unless it is an explicit opt-out; in explicit mode only
/// the saved allow-list is eligible. Privacy rules still run on every path.
pub(crate) fn app_enabled_in_settings(settings: &DesktopSettings, app_id: &str) -> bool {
    let id = app_id.trim().to_lowercase();
    if id.is_empty() {
        return false;
    }
    if settings.suggest_all_apps {
        !settings
            .disabled_apps
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(&id))
    } else {
        settings
            .enabled_apps
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(&id))
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StartupStatus {
    enabled: bool,
    registered: bool,
    approved: bool,
    message: String,
}

#[cfg(windows)]
const STARTUP_RUN_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const STARTUP_APPROVED_KEY: &str =
    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
#[cfg(windows)]
const STARTUP_VALUE: &str = "Lekhok";
#[cfg(windows)]
const LEGACY_STARTUP_VALUE: &str = "lekhok-desktop";
#[cfg(windows)]
const STARTUP_ENABLED_BYTES: [u8; 12] = [0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

fn startup_command_line(exe: &Path) -> String {
    format!("\"{}\" --minimized", exe.display())
}

#[cfg(windows)]
fn read_startup_status() -> StartupStatus {
    let expected = std::env::current_exe()
        .map(|exe| startup_command_line(&exe))
        .unwrap_or_default();
    let registered_value = CURRENT_USER
        .open(STARTUP_RUN_KEY)
        .and_then(|key| key.get_string(STARTUP_VALUE))
        .ok();
    let registered = !expected.is_empty() && registered_value.as_deref() == Some(expected.as_str());
    let approved = CURRENT_USER
        .open(STARTUP_APPROVED_KEY)
        .and_then(|key| key.get_value(STARTUP_VALUE))
        .ok()
        .map(|value| {
            let bytes: &[u8] = value.as_ref();
            bytes.len() < 8 || bytes[bytes.len() - 8..].iter().all(|byte| *byte == 0)
        })
        .unwrap_or(true);
    let enabled = registered && approved;
    let message = if !registered {
        "Not registered to start with Windows.".to_string()
    } else if !approved {
        "Registered, but disabled in Windows Startup Apps. Turn it on again or use Repair startup."
            .to_string()
    } else {
        "Starts with Windows, hidden in the tray.".to_string()
    };
    StartupStatus {
        enabled,
        registered,
        approved,
        message,
    }
}

#[cfg(not(windows))]
fn read_startup_status() -> StartupStatus {
    StartupStatus {
        enabled: false,
        registered: false,
        approved: true,
        message: "Start with Windows is supported on Windows only.".into(),
    }
}

#[cfg(windows)]
fn apply_startup(enabled: bool) -> Result<StartupStatus, String> {
    let exe = std::env::current_exe()
        .map_err(|error| format!("Could not locate the app executable: {error}"))?;
    let run = CURRENT_USER
        .create(STARTUP_RUN_KEY)
        .map_err(|error| format!("Could not open the Windows startup registry: {error}"))?;
    let _ = run.remove_value(LEGACY_STARTUP_VALUE);
    if enabled {
        run.set_string(STARTUP_VALUE, startup_command_line(&exe))
            .map_err(|error| format!("Could not register Start with Windows: {error}"))?;
        // Re-enable a value previously disabled in Task Manager / Startup Apps.
        if let Ok(approved) = CURRENT_USER.create(STARTUP_APPROVED_KEY) {
            let _ = approved.set_bytes(STARTUP_VALUE, RegistryType::Bytes, &STARTUP_ENABLED_BYTES);
        }
    } else {
        let _ = run.remove_value(STARTUP_VALUE);
    }
    let status = read_startup_status();
    if enabled && !status.enabled {
        return Err("Windows did not keep the startup registration.".into());
    }
    Ok(status)
}

#[cfg(not(windows))]
fn apply_startup(_enabled: bool) -> Result<StartupStatus, String> {
    Err("Start with Windows is supported on Windows only.".into())
}

/// A saved gate must reach the engine, not only the desktop settings. A new or
/// cleaned profile starts with the verified apps disabled; without this sync
/// the writer sees no ghost even though Settings lists the app.
fn sync_app_gate(engine: &mut lekhok_core::Engine, settings: &DesktopSettings) {
    let apps = if settings.suggest_all_apps {
        &settings.disabled_apps
    } else {
        &settings.enabled_apps
    };
    engine.set_app_gate(settings.suggest_all_apps, apps);
}

// --- Encrypted backup, Drive sync and DPAPI profile helpers ----------------

struct BackupState {
    app_data_dir: PathBuf,
    /// Backup/sync passphrase kept only in memory for the current session when
    /// the writer opts in. Never written to settings, logs or the profile.
    passphrase: Mutex<Option<String>>,
    syncing: AtomicBool,
    last_error: Mutex<Option<String>>,
    /// Next scheduled automatic sync attempt, or None while waiting for the
    /// interval to be armed or for connection/folder/passphrase prerequisites.
    auto_sync_next_due: Mutex<Option<u64>>,
    auto_sync_failures: AtomicU32,
}

impl BackupState {
    fn new(app_data_dir: PathBuf) -> Self {
        Self {
            app_data_dir,
            passphrase: Mutex::new(None),
            syncing: AtomicBool::new(false),
            last_error: Mutex::new(None),
            auto_sync_next_due: Mutex::new(None),
            auto_sync_failures: AtomicU32::new(0),
        }
    }

    fn sync_state_path(&self) -> PathBuf {
        drive_sync::state_path(&self.app_data_dir)
    }

    fn session_passphrase(&self) -> Option<String> {
        self.passphrase.lock().ok().and_then(|slot| slot.clone())
    }

    fn set_passphrase(&self, value: Option<&str>) {
        if let Ok(mut slot) = self.passphrase.lock() {
            *slot = value.map(str::to_string);
        }
    }

    fn last_error(&self) -> Option<String> {
        self.last_error.lock().ok().and_then(|slot| slot.clone())
    }

    fn set_last_error(&self, value: Option<String>) {
        if let Ok(mut slot) = self.last_error.lock() {
            *slot = value;
        }
    }

    fn next_auto_sync(&self) -> Option<u64> {
        self.auto_sync_next_due.lock().ok().and_then(|slot| *slot)
    }

    fn set_next_auto_sync(&self, value: Option<u64>) {
        if let Ok(mut slot) = self.auto_sync_next_due.lock() {
            *slot = value;
        }
    }

    fn reset_auto_sync_schedule(&self) {
        self.auto_sync_failures.store(0, Ordering::SeqCst);
        self.set_next_auto_sync(None);
    }

    fn note_auto_sync_success(&self, settings: &DesktopSettings, now: u64) {
        self.auto_sync_failures.store(0, Ordering::SeqCst);
        if settings.drive_auto_sync {
            let interval = normalize_drive_sync_interval(settings.drive_sync_interval_secs);
            self.set_next_auto_sync(Some(now.saturating_add(interval)));
        } else {
            self.set_next_auto_sync(None);
        }
    }

    fn note_auto_sync_failure(&self, settings: &DesktopSettings, now: u64, needs_reconnect: bool) {
        if !settings.drive_auto_sync || needs_reconnect {
            if !settings.drive_auto_sync {
                self.auto_sync_failures.store(0, Ordering::SeqCst);
            } else {
                self.auto_sync_failures.fetch_add(1, Ordering::SeqCst);
            }
            self.set_next_auto_sync(None);
            return;
        }
        let failures = self.auto_sync_failures.fetch_add(1, Ordering::SeqCst) + 1;
        let delay = auto_sync_retry_delay(settings.drive_sync_interval_secs, failures);
        self.set_next_auto_sync(Some(now.saturating_add(delay)));
    }

    fn begin_sync(&self) -> Result<SyncGuard<'_>, String> {
        if self
            .syncing
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err("A sync is already in progress.".into());
        }
        Ok(SyncGuard(&self.syncing))
    }
}

struct SyncGuard<'a>(&'a AtomicBool);

impl Drop for SyncGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupStatus {
    drive: backup::DriveStatus,
    local_profile_protected: bool,
    passphrase_in_memory: bool,
    passphrase_remembered: bool,
    auto_sync: bool,
    auto_sync_interval_secs: u64,
    auto_sync_ready: bool,
    next_auto_sync_unix: Option<u64>,
    last_error: Option<String>,
    scope: String,
    needs_reconnect: bool,
    account_key: Option<String>,
    account_label: Option<String>,
    root_folder_name: String,
    root_folder_id: Option<String>,
    shared_file_name: String,
    shared_file_id: Option<String>,
    folder_confirmed: bool,
    folder_confirmed_at_unix: Option<u64>,
    last_sync_unix: Option<u64>,
    last_sync_summary: Option<String>,
    device_id_short: String,
    sync_state_schema: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SyncRunResult {
    message: String,
    changed_settings: bool,
    changed_profile: bool,
    changed_ai_config: bool,
    uploaded: bool,
    words: usize,
    phrases: usize,
    corrections: usize,
    status: BackupStatus,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupRestoreResult {
    message: String,
    words: usize,
    phrases: usize,
    corrections: usize,
    settings_applied: bool,
}

fn dpapi_cipher() -> Option<Arc<dyn lekhok_core::engine::ProfileCipher>> {
    #[cfg(windows)]
    {
        Some(Arc::new(backup::DpapiProfileCipher))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Open the shared profile through the shell's at-rest cipher. On Windows the
/// existing plaintext profile is migrated to DPAPI on the first save.
fn engine_with_profile(path: Option<PathBuf>) -> Engine {
    Engine::with_profile_cipher(path, dpapi_cipher())
}

fn backup_profile_path(state: &BackupState) -> PathBuf {
    state.app_data_dir.join("lekhok-profile.json")
}

fn current_desktop_settings(app: &tauri::AppHandle) -> Result<DesktopSettings, String> {
    let desktop = app
        .try_state::<DesktopState>()
        .ok_or_else(|| "Settings unavailable.".to_string())?;
    let guard = desktop
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?;
    Ok(guard.clone())
}

fn backup_status_view(state: &BackupState, settings: &DesktopSettings) -> BackupStatus {
    let device_id = backup::device_id(&state.app_data_dir);
    let local = drive_sync::load_state(&state.sync_state_path(), &device_id);
    let connected = backup::load_refresh_token().is_some();
    let client_id_configured = !settings.drive_client_id.trim().is_empty()
        || !backup::default_google_client_id().is_empty();
    let needs_reconnect = local.needs_reconnect
        || (connected && local.scope != drive_sync::DRIVE_SCOPE && local.account_key.is_none());
    let folder_confirmed = local.root_folder_id.is_some()
        && local.confirmed_folder_id == local.root_folder_id
        && local.account_key.is_some();
    let drive_message = if !connected {
        if client_id_configured {
            "Not connected. Click Sync to sign in with Google Drive.".to_string()
        } else {
            "Enter a Google OAuth desktop client ID under Advanced, then click Sync.".to_string()
        }
    } else if needs_reconnect {
        "Reconnect Google Drive to grant drive.file access to the shared app.lekhok.desktop folder."
            .to_string()
    } else if folder_confirmed {
        "Connected to the shared app.lekhok.desktop folder.".to_string()
    } else {
        "Connected. Confirm the shared app.lekhok.desktop folder before syncing.".to_string()
    };
    let drive = backup::DriveStatus {
        client_id_configured,
        client_secret_stored: backup::load_client_secret().is_some(),
        connected,
        file_id: local.shared_file_id.clone(),
        last_sync_unix: local.last_sync_unix,
        last_hash: None,
        last_content_hash: local.last_remote_etag.clone(),
        message: drive_message,
    };
    let passphrase_in_memory = state.session_passphrase().is_some();
    let passphrase_remembered = settings.drive_remember_passphrase && backup::has_sync_passphrase();
    let auto_sync_interval_secs = normalize_drive_sync_interval(settings.drive_sync_interval_secs);
    let auto_sync_ready = settings.drive_auto_sync
        && connected
        && !needs_reconnect
        && folder_confirmed
        && (passphrase_in_memory || passphrase_remembered);
    BackupStatus {
        drive,
        local_profile_protected: backup::profile_is_protected(&backup_profile_path(state)),
        passphrase_in_memory,
        passphrase_remembered,
        auto_sync: settings.drive_auto_sync,
        auto_sync_interval_secs,
        auto_sync_ready,
        next_auto_sync_unix: if auto_sync_ready {
            state.next_auto_sync()
        } else {
            None
        },
        last_error: state.last_error().or(local.last_error.clone()),
        scope: drive_sync::DRIVE_SCOPE.to_string(),
        needs_reconnect,
        account_key: local.account_key.clone(),
        account_label: local.account_label.clone(),
        root_folder_name: drive_sync::ROOT_FOLDER_NAME.to_string(),
        root_folder_id: local.root_folder_id.clone(),
        shared_file_name: drive_sync::SHARED_FILE_NAME.to_string(),
        shared_file_id: local.shared_file_id.clone(),
        folder_confirmed,
        folder_confirmed_at_unix: local.confirmed_at_unix,
        last_sync_unix: local.last_sync_unix,
        last_sync_summary: local.last_sync_summary.clone(),
        device_id_short: drive_sync::device_short_id(&device_id),
        sync_state_schema: drive_sync::STATE_SCHEMA,
    }
}

/// Whitelisted, non-secret settings snapshot placed inside the encrypted
/// backup payload. AI keys, OAuth identifiers/tokens, proxy settings and
/// machine-specific startup choices are never included.
fn backup_settings_snapshot(settings: &DesktopSettings) -> serde_json::Value {
    serde_json::json!({
        "theme": &settings.theme,
        "uiLanguage": &settings.ui_language,
        "suggestionLanguage": &settings.suggestion_language,
        "bengaliInput": &settings.bengali_input,
        "phoneticTyping": settings.phonetic_typing,
        "assistEnabled": settings.assist_enabled,
        "assistAi": settings.assist_ai,
        "assistAiSource": &settings.assist_ai_source,
        "assistDelay": &settings.assist_delay,
        "assistLength": &settings.assist_length,
        "assistOpacity": settings.assist_opacity,
        "assistGhostColor": &settings.assist_ghost_color,
        "assistBold": settings.assist_bold,
        "assistIncognito": settings.assist_incognito,
        "assistLearning": settings.assist_learning,
        "learningAiSpelling": settings.learning_ai_spelling,
        "assistWindowContext": settings.assist_window_context,
        "assistParallelProofread": settings.assist_parallel_proofread,
        "assistStyles": &settings.assist_styles,
        "floatingAiEnabled": settings.floating_ai_enabled,
        "acceptKey": &settings.accept_key,
        "wordKey": &settings.word_key,
        "dismissKey": &settings.dismiss_key,
        "cycleKey": &settings.cycle_key,
        "forceKey": &settings.force_key,
        "meaningShortcut": &settings.meaning_shortcut,
        "languageShortcut": &settings.language_shortcut,
        "layoutShortcut": &settings.layout_shortcut,
        "shortcutBindings": &settings.shortcut_bindings,
        "shortcutForced": &settings.shortcut_forced,
        "shortcutCatalogVersion": settings.shortcut_catalog_version,
        "suggestAllApps": settings.suggest_all_apps,
        "enabledApps": &settings.enabled_apps,
        "disabledApps": &settings.disabled_apps,
        "dictionaryMeanings": settings.dictionary_meanings,
        "dictionaryTypos": settings.dictionary_typos,
        "googleTranslateWebEnabled": settings.google_translate_web_enabled,
        "meaningAiSource": normalize_meaning_ai_source(&settings.meaning_ai_source),
    })
}

/// Apply only known, compatible settings from an encrypted backup. Unknown
/// keys, keys, tokens and machine-specific options are ignored.
fn merge_backup_settings(settings: &mut DesktopSettings, value: &serde_json::Value) -> bool {
    let Some(obj) = value.as_object() else {
        return false;
    };
    let mut changed = false;

    macro_rules! set_bool {
        ($field:ident, $key:literal) => {
            if let Some(next) = obj.get($key).and_then(|value| value.as_bool()) {
                if settings.$field != next {
                    settings.$field = next;
                    changed = true;
                }
            }
        };
    }
    macro_rules! set_enum {
        ($field:ident, $key:literal, $allowed:expr) => {
            if let Some(next) = obj.get($key).and_then(|value| value.as_str()) {
                if $allowed.contains(&next) && settings.$field != next {
                    settings.$field = next.to_string();
                    changed = true;
                }
            }
        };
    }
    macro_rules! set_shortcut {
        ($field:ident, $key:literal, $parser:ident) => {
            if let Some(next) = obj.get($key).and_then(|value| value.as_str()) {
                let next = next.trim();
                if !next.is_empty() && $parser(next).is_ok() && settings.$field != next {
                    settings.$field = next.to_string();
                    changed = true;
                }
            }
        };
    }

    set_enum!(
        theme,
        "theme",
        ["dark", "light", "colorful", "midnight", "emerald", "sunrise"]
    );
    set_enum!(ui_language, "uiLanguage", ["en", "bn"]);
    set_enum!(
        suggestion_language,
        "suggestionLanguage",
        ["auto", "english", "bengali"]
    );
    set_enum!(
        bengali_input,
        "bengaliInput",
        ["phonetic", "unibijoy", "unibijoy_old"]
    );
    set_bool!(phonetic_typing, "phoneticTyping");
    set_bool!(assist_enabled, "assistEnabled");
    set_bool!(assist_ai, "assistAi");
    set_enum!(assist_ai_source, "assistAiSource", ["remote", "local"]);
    set_enum!(
        assist_delay,
        "assistDelay",
        ["instant", "balanced", "pause"]
    );
    set_enum!(assist_length, "assistLength", ["short", "medium", "long"]);
    if let Some(opacity) = obj.get("assistOpacity").and_then(|value| value.as_f64()) {
        if opacity.is_finite() {
            let clamped = opacity.clamp(0.35, 1.0);
            if (settings.assist_opacity - clamped).abs() > f64::EPSILON {
                settings.assist_opacity = clamped;
                changed = true;
            }
        }
    }
    set_enum!(
        assist_ghost_color,
        "assistGhostColor",
        ["auto", "slate", "blue", "teal", "green", "amber", "violet", "rose"]
    );
    set_bool!(assist_bold, "assistBold");
    set_bool!(assist_incognito, "assistIncognito");
    set_bool!(assist_learning, "assistLearning");
    set_bool!(learning_ai_spelling, "learningAiSpelling");
    set_bool!(assist_window_context, "assistWindowContext");
    set_bool!(assist_parallel_proofread, "assistParallelProofread");
    set_bool!(floating_ai_enabled, "floatingAiEnabled");
    let legacy_before = (
        settings.language_shortcut.clone(),
        settings.layout_shortcut.clone(),
        settings.force_key.clone(),
        settings.meaning_shortcut.clone(),
        settings.accept_key.clone(),
        settings.word_key.clone(),
        settings.dismiss_key.clone(),
        settings.cycle_key.clone(),
    );
    set_enum!(
        accept_key,
        "acceptKey",
        ["tab", "enter", "shift+tab", "ctrl+enter", "backtick"]
    );
    set_enum!(
        word_key,
        "wordKey",
        ["right", "ctrl+right", "backtick", "none"]
    );
    set_enum!(
        dismiss_key,
        "dismissKey",
        ["esc", "shift+esc", "backtick", "none"]
    );
    set_enum!(
        cycle_key,
        "cycleKey",
        ["alt+right", "ctrl+right", "backtick", "none"]
    );
    set_shortcut!(
        language_shortcut,
        "languageShortcut",
        parse_language_shortcut
    );
    set_shortcut!(layout_shortcut, "layoutShortcut", parse_layout_shortcut);
    set_shortcut!(force_key, "forceKey", parse_force_shortcut);
    set_shortcut!(meaning_shortcut, "meaningShortcut", parse_meaning_shortcut);
    let had_shortcut_map = obj.contains_key("shortcutBindings");
    let legacy_changed = legacy_before
        != (
            settings.language_shortcut.clone(),
            settings.layout_shortcut.clone(),
            settings.force_key.clone(),
            settings.meaning_shortcut.clone(),
            settings.accept_key.clone(),
            settings.word_key.clone(),
            settings.dismiss_key.clone(),
            settings.cycle_key.clone(),
        );
    if had_shortcut_map {
        if let Some(map) = obj.get("shortcutBindings").and_then(|value| {
            serde_json::from_value::<BTreeMap<String, String>>(value.clone()).ok()
        }) {
            if settings.shortcut_bindings != map {
                settings.shortcut_bindings = map;
                changed = true;
            }
            settings.shortcut_catalog_version = obj
                .get("shortcutCatalogVersion")
                .and_then(|value| value.as_u64())
                .unwrap_or(1) as u32;
            if let Some(forced) = obj.get("shortcutForced").and_then(|value| {
                serde_json::from_value::<BTreeMap<String, String>>(value.clone()).ok()
            }) {
                settings.shortcut_forced = forced;
            }
        }
    } else if legacy_changed && settings.shortcut_catalog_version > 0 {
        settings.shortcut_catalog_version = 0;
        settings.shortcut_bindings.clear();
        changed = true;
    }
    shortcuts::ensure_migrated(settings);
    set_bool!(suggest_all_apps, "suggestAllApps");
    set_bool!(dictionary_meanings, "dictionaryMeanings");
    set_bool!(dictionary_typos, "dictionaryTypos");
    set_bool!(google_translate_web_enabled, "googleTranslateWebEnabled");
    set_enum!(
        meaning_ai_source,
        "meaningAiSource",
        ["off", "local", "cloud"]
    );

    if let Some(apps) = obj.get("enabledApps").and_then(|value| value.as_array()) {
        let apps: Vec<String> = normalize_enabled_apps(
            apps.iter()
                .filter_map(|value| value.as_str().map(str::to_string))
                .collect::<Vec<_>>(),
        );
        if settings.enabled_apps != apps {
            settings.enabled_apps = apps;
            changed = true;
        }
    }
    if let Some(apps) = obj.get("disabledApps").and_then(|value| value.as_array()) {
        let apps: Vec<String> = normalize_enabled_apps(
            apps.iter()
                .filter_map(|value| value.as_str().map(str::to_string))
                .collect::<Vec<_>>(),
        );
        if settings.disabled_apps != apps {
            settings.disabled_apps = apps;
            changed = true;
        }
    }
    if let Some(styles) = obj.get("assistStyles").and_then(|value| value.as_object()) {
        let mut next: BTreeMap<String, String> = BTreeMap::new();
        for (app, style) in styles {
            let app = app.trim().to_ascii_lowercase();
            let style = match style.as_str().unwrap_or("neutral") {
                "professional" | "friendly" | "concise" | "warm" | "direct" => {
                    style.as_str().unwrap_or("neutral")
                }
                _ => continue,
            };
            if valid_app_id(&app) && next.len() < 64 {
                next.insert(app, style.to_string());
            }
        }
        if settings.assist_styles != next {
            settings.assist_styles = next;
            changed = true;
        }
    }
    changed
}

/// Non-secret AI endpoint settings eligible for sync/backup. The API key,
/// masked hint, enabled opt-in, session id and usage counters stay local.
fn portable_ai_config_value(config: &AiConfig) -> Value {
    let mut value = serde_json::to_value(config).unwrap_or(Value::Null);
    if let Some(object) = value.as_object_mut() {
        for key in [
            "enabled",
            "requestsThisMonth",
            "periodStartUnix",
            "keyHint",
            "keyPresent",
            "opencodeSessionId",
        ] {
            object.remove(key);
        }
    }
    value
}

fn apply_portable_ai_config(app: &tauri::AppHandle, value: &Value) -> Result<bool, String> {
    let Some(source) = value.as_object() else {
        return Ok(false);
    };
    let store = ai_store(app)?;
    let current = store.load()?;
    let current_portable = portable_ai_config_value(&current);
    if &current_portable == value {
        return Ok(false);
    }
    let mut base = serde_json::to_value(&current).map_err(|error| error.to_string())?;
    let Some(base_object) = base.as_object_mut() else {
        return Ok(false);
    };
    for key in [
        "schemaVersion",
        "provider",
        "format",
        "baseUrl",
        "model",
        "opencodeLane",
        "opencodeZenBaseUrl",
        "opencodeZenModel",
        "opencodeGoBaseUrl",
        "opencodeGoModel",
        "maxTokens",
        "temperature",
        "timeoutSecs",
        "monthlyRequestLimit",
    ] {
        if let Some(next) = source.get(key) {
            base_object.insert(key.to_string(), next.clone());
        }
    }
    let mut next = AiConfig::from_json(&base.to_string()).map_err(|error| error.to_string())?;
    // Keep device-local/auth-sensitive state untouched.
    next.enabled = current.enabled;
    next.opencode_session_id = current.opencode_session_id.clone();
    next.requests_this_month = current.requests_this_month;
    next.period_start_unix = current.period_start_unix;
    next.key_hint = current.key_hint.clone();
    next.key_present = current.key_present;
    next.normalize();
    if portable_ai_config_value(&next) == current_portable {
        return Ok(false);
    }
    store.save_config(&next)?;
    Ok(true)
}

fn dictionary_sync_metadata(app: &tauri::AppHandle) -> BTreeMap<String, Value> {
    let Some(state) = app.try_state::<dictionary::DictionaryState>() else {
        return BTreeMap::new();
    };
    let status = state.status();
    if !status.installed || status.id.trim().is_empty() {
        return BTreeMap::new();
    }
    let mut map = BTreeMap::new();
    map.insert(
        status.id.clone(),
        json!({
            "id": status.id,
            "version": status.version,
            "license": status.license,
            "source": status.source,
            "attribution": status.attribution,
            "entryCount": status.entry_count,
            "validWordCount": status.valid_word_count,
            "sha256": status.sha256,
        }),
    );
    map
}

/// Portable local data for shared Drive sync/local backup. Machine-local
/// settings, credentials, logs, caches and pack/model binaries are excluded.
fn portable_data_from(
    app: &tauri::AppHandle,
    settings: &DesktopSettings,
) -> drive_sync::PortableData {
    let snapshot = backup_settings_snapshot(settings);
    let mut scalar = BTreeMap::new();
    if let Some(object) = snapshot.as_object() {
        for (key, value) in object {
            if !matches!(
                key.as_str(),
                "enabledApps" | "disabledApps" | "assistStyles"
            ) {
                scalar.insert(key.clone(), value.clone());
            }
        }
    }
    let app_enabled = settings
        .enabled_apps
        .iter()
        .cloned()
        .map(|app| (app, true))
        .collect();
    let app_disabled = settings
        .disabled_apps
        .iter()
        .cloned()
        .map(|app| (app, true))
        .collect();
    let app_styles = settings
        .assist_styles
        .iter()
        .map(|(app, style)| (app.clone(), Some(style.clone())))
        .collect();
    drive_sync::PortableData {
        settings: scalar,
        app_enabled,
        app_disabled,
        app_styles,
        ai_config: Some(portable_ai_config_value(&load_ai_config(app))),
        dictionary_packs: dictionary_sync_metadata(app),
    }
}

fn apply_portable_settings(
    app: &tauri::AppHandle,
    state: &AppState,
    desktop: &DesktopState,
    runtime: &Arc<local_model::LocalModelRuntime>,
    portable: &drive_sync::PortableData,
) -> Result<bool, String> {
    let mut value = serde_json::Map::new();
    for (key, setting) in &portable.settings {
        value.insert(key.clone(), setting.clone());
    }
    let enabled: Vec<String> = portable
        .app_enabled
        .iter()
        .filter(|(_, enabled)| **enabled)
        .map(|(app, _)| app.clone())
        .collect();
    let disabled: Vec<String> = portable
        .app_disabled
        .iter()
        .filter(|(_, disabled)| **disabled)
        .map(|(app, _)| app.clone())
        .collect();
    let mut styles = serde_json::Map::new();
    for (app, style) in &portable.app_styles {
        if let Some(style) = style {
            styles.insert(app.clone(), json!(style));
        }
    }
    value.insert("enabledApps".into(), json!(enabled));
    value.insert("disabledApps".into(), json!(disabled));
    value.insert("assistStyles".into(), Value::Object(styles));
    let mut settings = desktop
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();
    if merge_backup_settings(&mut settings, &Value::Object(value)) {
        apply_desktop_settings(app, state, desktop, runtime, settings)?;
        Ok(true)
    } else {
        Ok(false)
    }
}

fn build_backup_payload(
    engine: &Engine,
    settings: &DesktopSettings,
    app_data_dir: &Path,
) -> backup::BackupPayload {
    backup::BackupPayload {
        schema: backup::BACKUP_SCHEMA,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        exported_at_unix: unix_now(),
        device_id: backup::device_id(app_data_dir),
        profile: engine.to_profile(),
        settings: backup_settings_snapshot(settings),
    }
}

/// Explicit remember-on-PC setting: saves a supplied/entered sync passphrase
/// only in Windows Credential Manager after the user opted in. The passphrase
/// itself never enters settings, backups, Drive payloads or logs.
fn remember_sync_passphrase_if_enabled(
    settings: &DesktopSettings,
    passphrase: &str,
) -> Result<(), String> {
    if settings.drive_remember_passphrase {
        backup::store_sync_passphrase(passphrase)?;
    }
    Ok(())
}

fn resolve_backup_passphrase(
    backup: &BackupState,
    input: &str,
    remember: bool,
) -> Result<String, String> {
    let passphrase = if input.is_empty() {
        backup
            .session_passphrase()
            .or_else(backup::load_sync_passphrase)
            .ok_or_else(|| "Enter the backup passphrase first.".to_string())?
    } else {
        input.to_string()
    };
    if passphrase.trim().is_empty() {
        return Err("Enter a backup passphrase.".into());
    }
    if remember {
        backup.set_passphrase(Some(&passphrase));
    }
    Ok(passphrase)
}

fn write_backup_file(path: &Path, contents: &str) -> Result<(), String> {
    std::fs::write(path, contents)
        .map_err(|error| format!("Could not save the encrypted backup: {error}"))
}

fn read_backup_file(path: &Path) -> Result<String, String> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| format!("Could not read the backup file: {error}"))?;
    if metadata.len() > backup::MAX_BACKUP_BYTES {
        return Err("Backup file exceeds the allowed size.".into());
    }
    std::fs::read_to_string(path)
        .map_err(|_| "The selected file is not a Lekhok encrypted backup.".to_string())
}

fn apply_restored_payload(
    app: &tauri::AppHandle,
    state: &AppState,
    desktop: &DesktopState,
    runtime: &Arc<local_model::LocalModelRuntime>,
    payload: &backup::BackupPayload,
) -> Result<BackupRestoreResult, String> {
    let profile_changed = {
        let mut engine = state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        let mut local = engine.to_profile();
        let changed = backup::merge_profile(&mut local, &payload.profile);
        if changed {
            engine.import_profile(local);
            engine
                .save()
                .map_err(|error| format!("Could not save the restored profile: {error}"))?;
        }
        changed
    };
    let mut restored_settings = desktop
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();
    let settings_changed = merge_backup_settings(&mut restored_settings, &payload.settings);
    let settings_applied = if settings_changed {
        apply_desktop_settings(app, state, desktop, runtime, restored_settings)?;
        true
    } else {
        false
    };
    let ai_applied = payload
        .settings
        .get("aiConfig")
        .map(|value| apply_portable_ai_config(app, value))
        .transpose()?
        .unwrap_or(false);
    assist::refresh(app);
    let words = payload.profile.words.len();
    let phrases = payload.profile.phrases.len();
    let corrections = payload.profile.corrections.len();
    let message = if profile_changed || settings_applied || ai_applied {
        format!(
            "Backup merged: {words} words, {phrases} phrases, {corrections} corrections{}.",
            if settings_applied || ai_applied {
                "; portable settings applied"
            } else {
                ""
            }
        )
    } else {
        "Backup already matched this computer; nothing changed.".to_string()
    };
    Ok(BackupRestoreResult {
        message,
        words,
        phrases,
        corrections,
        settings_applied: settings_applied || ai_applied,
    })
}

fn apply_pending_legacy(app: &tauri::AppHandle, passphrase: &str) -> Result<(), String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    let pending = dir.join("legacy-pending.lekbackup");
    if !pending.exists() {
        return Ok(());
    }
    let envelope = std::fs::read_to_string(&pending)
        .map_err(|_| "Could not read the pending legacy Drive backup.".to_string())?;
    let payload = backup::open_payload(&envelope, passphrase).map_err(|_| {
        "Could not decrypt the pending legacy Drive backup with this passphrase.".to_string()
    })?;
    let app_state = app
        .try_state::<AppState>()
        .ok_or_else(|| "Engine unavailable.".to_string())?;
    let desktop_state = app
        .try_state::<DesktopState>()
        .ok_or_else(|| "Settings unavailable.".to_string())?;
    let runtime = app
        .try_state::<Arc<local_model::LocalModelRuntime>>()
        .ok_or_else(|| "Runtime unavailable.".to_string())?;
    apply_restored_payload(
        app,
        app_state.inner(),
        desktop_state.inner(),
        runtime.inner(),
        &payload,
    )?;
    let _ = std::fs::remove_file(&pending);
    Ok(())
}

/// Run one explicit or scheduled sync, hold the single-sync guard across the
/// operation, remember the passphrase only when opted in, and refresh the
/// automatic schedule from the outcome (success resets failures; transient
/// failures back off; auth/reconnect failures wait for the user).
async fn perform_sync(
    app: tauri::AppHandle,
    input_passphrase: String,
    remember: bool,
) -> Result<SyncRunResult, String> {
    let backup = app
        .try_state::<Arc<BackupState>>()
        .map(|state| state.inner().clone())
        .ok_or_else(|| "Backup state unavailable.".to_string())?;
    let settings = current_desktop_settings(&app)?;
    let input_provided = !input_passphrase.trim().is_empty();
    let effective_remember = remember || settings.drive_remember_passphrase;
    let passphrase = match resolve_backup_passphrase(&backup, &input_passphrase, effective_remember)
    {
        Ok(passphrase) => passphrase,
        Err(error) => {
            backup.note_auto_sync_failure(&settings, unix_now(), false);
            return Err(error);
        }
    };
    if input_provided || !backup::has_sync_passphrase() {
        if let Err(error) = remember_sync_passphrase_if_enabled(&settings, &passphrase) {
            backup.note_auto_sync_failure(&settings, unix_now(), false);
            return Err(error);
        }
    }
    let guard = backup.begin_sync()?;
    let result = perform_sync_inner(app.clone(), backup.clone(), passphrase, 0).await;
    let latest_settings = current_desktop_settings(&app).unwrap_or(settings);
    match &result {
        Ok(_) => backup.note_auto_sync_success(&latest_settings, unix_now()),
        Err(error) if error.contains("already in progress") => {}
        Err(error) => {
            let device_id = backup::device_id(&backup.app_data_dir);
            let state = drive_sync::load_state(&backup.sync_state_path(), &device_id);
            let lower = error.to_lowercase();
            let reconnect = state.needs_reconnect
                || error.contains("Reconnect Google Drive")
                || error.contains("Connect Google Drive first")
                || lower.contains("expired or revoked")
                || lower.contains("invalid_grant");
            backup.note_auto_sync_failure(&latest_settings, unix_now(), reconnect);
        }
    }
    drop(guard);
    let status = backup_status_view(&backup, &latest_settings);
    let _ = app.emit("lekhok-backup-status", status);
    result
}

async fn perform_sync_inner(
    app: tauri::AppHandle,
    backup: Arc<BackupState>,
    passphrase: String,
    attempt: u32,
) -> Result<SyncRunResult, String> {
    let settings = current_desktop_settings(&app)?;
    let oauth = backup::resolve_oauth_client(&settings.drive_client_id, None)?;
    let client_id = oauth.client_id;
    let client_secret = oauth.client_secret;
    if backup::load_refresh_token().is_none() {
        return Err("Connect Google Drive first.".into());
    }
    let device_id = backup::device_id(&backup.app_data_dir);
    let state_path = backup.sync_state_path();
    let state = drive_sync::load_state(&state_path, &device_id);
    if state.scope != drive_sync::DRIVE_SCOPE
        || state.account_key.is_none()
        || state.needs_reconnect
    {
        return Err(
            "Reconnect Google Drive to grant drive.file access to the shared app.lekhok.desktop folder."
                .into(),
        );
    }
    if state.confirmed_folder_id.is_none() || state.confirmed_folder_id != state.root_folder_id {
        return Err("Confirm the shared app.lekhok.desktop folder before syncing.".into());
    }
    if let Err(error) = apply_pending_legacy(&app, &passphrase) {
        return Err(error);
    }
    let settings = current_desktop_settings(&app)?;
    let portable = portable_data_from(&app, &settings);
    let profile = {
        let app_state = app
            .try_state::<AppState>()
            .ok_or_else(|| "Engine unavailable.".to_string())?;
        let engine = app_state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        engine.to_profile()
    };
    let input_settings_fingerprint = serde_json::to_string(&portable).unwrap_or_default();
    let input_profile_fingerprint = drive_sync::canonical_profile_fingerprint(&profile);
    let app_version = env!("CARGO_PKG_VERSION").to_string();
    let now = unix_now();
    let profile_for_compare = profile.clone();
    let pass_clone = passphrase.clone();
    let client_id_clone = client_id.clone();
    let client_secret_clone = client_secret.clone();
    let state_for_sync = state.clone();
    let result = tauri::async_runtime::spawn_blocking(
        move || -> Result<(drive_sync::SyncOutcome, drive_sync::LocalSyncState), String> {
            let client = drive_sync::SharedDriveClient::new(
                &client_id_clone,
                Some(client_secret_clone.as_str()),
            )?;
            drive_sync::synchronize_remote(
                &client,
                state_for_sync,
                &portable,
                profile,
                &app_version,
                &pass_clone,
                now,
            )
        },
    )
    .await
    .map_err(|error| format!("Sync task failed: {error}"))?;
    let (outcome, new_state) = match result {
        Ok(pair) => pair,
        Err(error) => {
            let mut failed = drive_sync::load_state(&state_path, &device_id);
            if failed.last_known.is_none() {
                failed.last_known = state.last_known.clone();
                failed.clocks = state.clocks.clone();
                failed.last_seen_max_clock = state.last_seen_max_clock;
            }
            let lower = error.to_lowercase();
            if error.contains("authorization failed")
                || lower.contains("expired or revoked")
                || lower.contains("invalid_grant")
            {
                failed.needs_reconnect = true;
            }
            let truncated: String = error.chars().take(240).collect();
            failed.last_error = Some(truncated.clone());
            let _ = drive_sync::save_state(&state_path, &failed);
            backup.set_last_error(Some(truncated));
            let status = backup_status_view(&backup, &settings);
            let _ = app.emit("lekhok-backup-status", status);
            return Err(error);
        }
    };

    // If settings or learned data changed while the network sync was in
    // flight, applying the older merged snapshot could overwrite them.
    // Re-run against the uploaded/current shared snapshot (bounded).
    let changed_during_sync = {
        let current_settings = current_desktop_settings(&app).unwrap_or_else(|_| settings.clone());
        let current_portable = portable_data_from(&app, &current_settings);
        let current_profile = app
            .try_state::<AppState>()
            .and_then(|app_state| {
                app_state
                    .engine
                    .lock()
                    .ok()
                    .map(|engine| engine.to_profile())
            })
            .unwrap_or_else(|| profile_for_compare.clone());
        serde_json::to_string(&current_portable).unwrap_or_default() != input_settings_fingerprint
            || drive_sync::canonical_profile_fingerprint(&current_profile)
                != input_profile_fingerprint
    };
    if changed_during_sync && attempt < 2 {
        return Box::pin(perform_sync_inner(app, backup, passphrase, attempt + 1)).await;
    }

    let (changed_settings, changed_profile, changed_ai) = {
        let app_state = app
            .try_state::<AppState>()
            .ok_or_else(|| "Engine unavailable.".to_string())?;
        let desktop_state = app
            .try_state::<DesktopState>()
            .ok_or_else(|| "Settings unavailable.".to_string())?;
        let runtime = app
            .try_state::<Arc<local_model::LocalModelRuntime>>()
            .ok_or_else(|| "Runtime unavailable.".to_string())?;
        let changed_settings = apply_portable_settings(
            &app,
            app_state.inner(),
            desktop_state.inner(),
            runtime.inner(),
            &outcome.portable,
        )?;
        let changed_ai = match outcome.portable.ai_config.as_ref() {
            Some(value) => apply_portable_ai_config(&app, value)?,
            None => false,
        };
        let mut engine = app_state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        let mut local = engine.to_profile();
        // Drive tombstone clears are authoritative for synced profiles:
        // applying only the union would resurrect words/phrases/corrections
        // another device deliberately cleared. Learned entries still merge.
        local.forgotten = outcome.profile.forgotten.clone();
        local.removed_phrases = outcome.profile.removed_phrases.clone();
        local.removed_corrections = outcome.profile.removed_corrections.clone();
        let changed_profile = backup::merge_profile(&mut local, &outcome.profile);
        if changed_profile {
            engine.import_profile(local);
            engine
                .save()
                .map_err(|error| format!("Could not save the synced profile: {error}"))?;
        }
        (changed_settings, changed_profile, changed_ai)
    };
    assist::refresh(&app);
    drive_sync::save_state(&state_path, &new_state)?;
    backup.set_last_error(None);
    let latest_settings = app
        .try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| settings.clone())
        })
        .unwrap_or(settings);
    let status = backup_status_view(&backup, &latest_settings);
    let _ = app.emit("lekhok-backup-status", status.clone());
    Ok(SyncRunResult {
        message: outcome.message,
        changed_settings,
        changed_profile,
        changed_ai_config: changed_ai,
        uploaded: outcome.uploaded,
        words: outcome.profile.words.len(),
        phrases: outcome.profile.phrases.len(),
        corrections: outcome.profile.corrections.len(),
        status,
    })
}

/// Opt-in automatic backup while the writer enabled auto-sync. Runs while the
/// app is open or minimized to the tray, catches up shortly after startup when
/// connected, folder-confirmed and unlocked (session memory or Credential
/// Manager), uses the selected 1 / 5 / 15 / 30-minute interval, and backs off
/// on transient failures. Never runs implicitly on a fresh install.
fn spawn_backup_auto_sync(app: tauri::AppHandle, backup: Arc<BackupState>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(AUTO_SYNC_POLL_SECS));
        if QUITTING.load(Ordering::SeqCst) {
            break;
        }
        let Some(desktop) = app.try_state::<DesktopState>() else {
            continue;
        };
        let settings = match desktop.settings.lock() {
            Ok(settings) => settings.clone(),
            Err(_) => continue,
        };
        if !settings.drive_auto_sync {
            backup.reset_auto_sync_schedule();
            continue;
        }
        let passphrase = backup.session_passphrase().or_else(|| {
            if settings.drive_remember_passphrase {
                backup::load_sync_passphrase()
            } else {
                None
            }
        });
        let Some(passphrase) = passphrase else {
            backup.set_next_auto_sync(None);
            continue;
        };
        if backup::load_refresh_token().is_none() {
            backup.set_next_auto_sync(None);
            continue;
        }
        let device_id = backup::device_id(&backup.app_data_dir);
        let state = drive_sync::load_state(&backup.sync_state_path(), &device_id);
        let ready = state.scope == drive_sync::DRIVE_SCOPE
            && state.account_key.is_some()
            && !state.needs_reconnect
            && state.confirmed_folder_id.is_some()
            && state.confirmed_folder_id == state.root_folder_id;
        if !ready {
            backup.set_next_auto_sync(None);
            continue;
        }
        if backup.session_passphrase().is_none() {
            backup.set_passphrase(Some(&passphrase));
        }
        let now = unix_now();
        let due = match backup.next_auto_sync() {
            Some(due) => due,
            None => {
                // Ready for the first time (startup catch-up or after settings
                // changed): run on this poll instead of waiting a full interval.
                backup.set_next_auto_sync(Some(now));
                now
            }
        };
        if now < due || backup.syncing.load(Ordering::SeqCst) {
            continue;
        }
        let _ = tauri::async_runtime::block_on(perform_sync(app.clone(), passphrase, false));
    });
}

#[tauri::command]
fn backup_status(
    backup: State<'_, Arc<BackupState>>,
    desktop: State<'_, DesktopState>,
) -> BackupStatus {
    let settings = desktop
        .settings
        .lock()
        .map(|settings| settings.clone())
        .unwrap_or_default();
    backup_status_view(backup.inner().as_ref(), &settings)
}

#[tauri::command]
fn backup_lock(
    app: tauri::AppHandle,
    backup: State<'_, Arc<BackupState>>,
    desktop: State<'_, DesktopState>,
) -> BackupStatus {
    backup.set_passphrase(None);
    backup.reset_auto_sync_schedule();
    if let Err(error) = backup::clear_sync_passphrase() {
        backup.set_last_error(Some(error));
    }
    let settings = desktop
        .settings
        .lock()
        .map(|settings| settings.clone())
        .unwrap_or_default();
    let status = backup_status_view(backup.inner().as_ref(), &settings);
    let _ = app.emit("lekhok-backup-status", status.clone());
    status
}

#[tauri::command]
fn backup_export(
    app: tauri::AppHandle,
    window: tauri::Window,
    state: State<'_, AppState>,
    desktop: State<'_, DesktopState>,
    backup: State<'_, Arc<BackupState>>,
    passphrase: String,
    remember: bool,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let input_provided = !passphrase.trim().is_empty();
    let passphrase = resolve_backup_passphrase(backup.inner().as_ref(), &passphrase, remember)?;
    let settings = desktop
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();
    if input_provided || !backup::has_sync_passphrase() {
        remember_sync_passphrase_if_enabled(&settings, &passphrase)?;
    }
    let mut payload = {
        let engine = state
            .engine
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        build_backup_payload(&engine, &settings, &backup.app_data_dir)
    };
    if let Some(object) = payload.settings.as_object_mut() {
        object.insert(
            "aiConfig".into(),
            portable_ai_config_value(&load_ai_config(&app)),
        );
        object.insert(
            "dictionaryPacks".into(),
            json!(dictionary_sync_metadata(&app)),
        );
    }
    let sealed = backup::seal_payload(&payload, &passphrase)?;
    let file_name = format!("Lekhok-backup-{}.lekbackup", unix_now());
    let Some(target) = window
        .dialog()
        .file()
        .add_filter("Lekhok encrypted backup", &["lekbackup"])
        .set_file_name(file_name.as_str())
        .blocking_save_file()
        .and_then(|path| path.into_path().ok())
    else {
        return Ok(None);
    };
    write_backup_file(&target, &sealed)?;
    Ok(Some(
        "Encrypted backup saved. Keep the passphrase safe; it cannot be recovered.".into(),
    ))
}

#[tauri::command]
fn backup_import(
    window: tauri::Window,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    desktop: State<'_, DesktopState>,
    runtime: State<'_, Arc<local_model::LocalModelRuntime>>,
    backup: State<'_, Arc<BackupState>>,
    passphrase: String,
    remember: bool,
) -> Result<Option<BackupRestoreResult>, String> {
    use tauri_plugin_dialog::DialogExt;
    let input_provided = !passphrase.trim().is_empty();
    let passphrase = resolve_backup_passphrase(backup.inner().as_ref(), &passphrase, remember)?;
    let settings = desktop
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();
    if input_provided || !backup::has_sync_passphrase() {
        remember_sync_passphrase_if_enabled(&settings, &passphrase)?;
    }
    let Some(source) = window
        .dialog()
        .file()
        .add_filter("Lekhok encrypted backup", &["lekbackup"])
        .blocking_pick_file()
        .and_then(|path| path.into_path().ok())
    else {
        return Ok(None);
    };
    let envelope = read_backup_file(&source)?;
    let payload = backup::open_payload(&envelope, &passphrase)?;
    let result = apply_restored_payload(
        &app,
        state.inner(),
        desktop.inner(),
        runtime.inner(),
        &payload,
    )?;
    Ok(Some(result))
}

#[tauri::command]
async fn drive_connect(
    app: tauri::AppHandle,
    client_id: String,
    client_secret: Option<String>,
) -> Result<BackupStatus, String> {
    let override_client_id = client_id.trim().to_string();
    let provided_secret = client_secret
        .as_deref()
        .map(str::trim)
        .filter(|secret| !secret.is_empty())
        .map(str::to_string);
    let resolved = backup::resolve_oauth_client(&override_client_id, provided_secret.as_deref())?;
    let effective_client_id = resolved.client_id;
    let effective_secret = resolved.client_secret;
    let secret_to_store = resolved.secret_to_store;
    let uses_embedded_secret = resolved.uses_embedded_secret;
    let backup = app
        .try_state::<Arc<BackupState>>()
        .map(|state| state.inner().clone())
        .ok_or_else(|| "Backup state unavailable.".to_string())?;
    let desktop = app
        .try_state::<DesktopState>()
        .ok_or_else(|| "Settings unavailable.".to_string())?;
    let device_id = backup::device_id(&backup.app_data_dir);
    let state_path = backup.sync_state_path();
    let _guard = backup.begin_sync()?;
    let mut local_state = drive_sync::load_state(&state_path, &device_id);
    let legacy_checked = local_state.legacy_checked;
    let expected_account_key = local_state.account_key.clone();
    let app_data_dir = backup.app_data_dir.clone();
    let client_id_for = effective_client_id.clone();
    let secret_for = effective_secret.clone();
    let prepared = tauri::async_runtime::spawn_blocking(
        move || -> Result<drive_sync::PreparedAccount, String> {
            if !legacy_checked {
                if let Ok(Some(envelope)) =
                    backup::read_legacy_hidden_backup(&client_id_for, Some(&secret_for))
                {
                    let pending = app_data_dir.join("legacy-pending.lekbackup");
                    let _ = std::fs::write(&pending, envelope);
                }
            }
            backup::clear_oauth_token_cache();
            let legacy_client = backup::DriveClient::new(app_data_dir.clone());
            legacy_client.connect(&client_id_for, Some(&secret_for))?;
            if let Some(secret) = secret_to_store.as_deref() {
                backup::store_client_secret_for(&client_id_for, secret)?;
            } else if uses_embedded_secret {
                let _ = backup::clear_client_secret();
            }
            backup::clear_oauth_token_cache();
            let client = drive_sync::SharedDriveClient::new(&client_id_for, Some(&secret_for))?;
            client.prepare_account(expected_account_key.as_deref(), None)
        },
    )
    .await
    .map_err(|error| format!("Google Drive sign-in task failed: {error}"))??;
    if let Some(existing) = local_state.account_key.as_deref() {
        if existing != prepared.account_key {
            let _ = backup::clear_refresh_token();
            let _ = backup::clear_sync_passphrase();
            backup.set_passphrase(None);
            backup.reset_auto_sync_schedule();
            backup::clear_oauth_token_cache();
            return Err(
                "This device is linked to a different Google account. Disconnect first, then connect the intended account."
                    .into(),
            );
        }
    }
    local_state.schema = drive_sync::STATE_SCHEMA;
    local_state.scope = drive_sync::DRIVE_SCOPE.to_string();
    local_state.account_key = Some(prepared.account_key.clone());
    local_state.account_label = Some(prepared.account_label.clone());
    let root_changed = local_state.root_folder_id.as_deref() != Some(prepared.root.id.as_str());
    local_state.root_folder_id = Some(prepared.root.id.clone());
    local_state.shared_file_id = prepared.shared_files.first().map(|file| file.id.clone());
    if root_changed {
        local_state.confirmed_folder_id = None;
        local_state.confirmed_at_unix = None;
        local_state.last_remote_etag = None;
    }
    local_state.legacy_checked = true;
    local_state.needs_reconnect = false;
    local_state.last_error = None;
    drive_sync::save_state(&state_path, &local_state)?;
    let settings = {
        let mut settings = desktop
            .settings
            .lock()
            .map_err(|_| "settings lock poisoned".to_string())?;
        // Keep only an explicit override. Blank means the built-in client, so
        // a future build's default can replace the public client ID cleanly.
        settings.drive_client_id = override_client_id;
        let snapshot = settings.clone();
        save_desktop_settings(&app, &snapshot)?;
        snapshot
    };
    backup.set_last_error(None);
    let status = backup_status_view(&backup, &settings);
    let _ = app.emit("lekhok-backup-status", status.clone());
    Ok(status)
}

#[tauri::command]
async fn drive_confirm_folder(app: tauri::AppHandle) -> Result<BackupStatus, String> {
    let backup = app
        .try_state::<Arc<BackupState>>()
        .map(|state| state.inner().clone())
        .ok_or_else(|| "Backup state unavailable.".to_string())?;
    let desktop = app
        .try_state::<DesktopState>()
        .ok_or_else(|| "Settings unavailable.".to_string())?;
    let settings = desktop
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();
    let oauth = backup::resolve_oauth_client(&settings.drive_client_id, None)?;
    if backup::load_refresh_token().is_none() {
        return Err("Connect Google Drive first.".into());
    }
    let _guard = backup.begin_sync()?;
    let device_id = backup::device_id(&backup.app_data_dir);
    let state_path = backup.sync_state_path();
    let mut local = drive_sync::load_state(&state_path, &device_id);
    let expected_account_key = local.account_key.clone();
    let known_root_folder_id = local.root_folder_id.clone();
    let prepared = tauri::async_runtime::spawn_blocking(
        move || -> Result<drive_sync::PreparedAccount, String> {
            let client = drive_sync::SharedDriveClient::new(
                &oauth.client_id,
                Some(oauth.client_secret.as_str()),
            )?;
            client.prepare_account(
                expected_account_key.as_deref(),
                known_root_folder_id.as_deref(),
            )
        },
    )
    .await
    .map_err(|error| format!("Google Drive folder check failed: {error}"))??;
    let root_changed = local.root_folder_id.as_deref() != Some(prepared.root.id.as_str());
    local.schema = drive_sync::STATE_SCHEMA;
    local.scope = drive_sync::DRIVE_SCOPE.to_string();
    local.account_key = Some(prepared.account_key);
    local.account_label = Some(prepared.account_label);
    local.root_folder_id = Some(prepared.root.id.clone());
    local.shared_file_id = prepared.shared_files.first().map(|file| file.id.clone());
    if root_changed {
        local.last_remote_etag = None;
    }
    local.confirmed_folder_id = Some(prepared.root.id);
    local.confirmed_at_unix = Some(unix_now());
    local.needs_reconnect = false;
    local.last_error = None;
    drive_sync::save_state(&state_path, &local)?;
    backup.reset_auto_sync_schedule();
    backup.set_last_error(None);
    let status = backup_status_view(&backup, &settings);
    let _ = app.emit("lekhok-backup-status", status.clone());
    Ok(status)
}

#[tauri::command]
async fn drive_check_folder(app: tauri::AppHandle) -> Result<BackupStatus, String> {
    let backup = app
        .try_state::<Arc<BackupState>>()
        .map(|state| state.inner().clone())
        .ok_or_else(|| "Backup state unavailable.".to_string())?;
    let desktop = app
        .try_state::<DesktopState>()
        .ok_or_else(|| "Settings unavailable.".to_string())?;
    let settings = desktop
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();
    let oauth = backup::resolve_oauth_client(&settings.drive_client_id, None)?;
    if backup::load_refresh_token().is_none() {
        return Err("Connect Google Drive first.".into());
    }
    let _guard = backup.begin_sync()?;
    let device_id = backup::device_id(&backup.app_data_dir);
    let state_path = backup.sync_state_path();
    let mut local = drive_sync::load_state(&state_path, &device_id);
    let expected_account_key = local.account_key.clone();
    let known_root_folder_id = local.root_folder_id.clone();
    let prepared = tauri::async_runtime::spawn_blocking(
        move || -> Result<drive_sync::PreparedAccount, String> {
            let client = drive_sync::SharedDriveClient::new(
                &oauth.client_id,
                Some(oauth.client_secret.as_str()),
            )?;
            client.prepare_account(
                expected_account_key.as_deref(),
                known_root_folder_id.as_deref(),
            )
        },
    )
    .await
    .map_err(|error| format!("Google Drive folder check failed: {error}"))??;
    let root_changed = local.root_folder_id.as_deref() != Some(prepared.root.id.as_str());
    local.schema = drive_sync::STATE_SCHEMA;
    local.scope = drive_sync::DRIVE_SCOPE.to_string();
    local.account_key = Some(prepared.account_key);
    local.account_label = Some(prepared.account_label);
    local.root_folder_id = Some(prepared.root.id.clone());
    local.shared_file_id = prepared.shared_files.first().map(|file| file.id.clone());
    if root_changed {
        local.confirmed_folder_id = None;
        local.confirmed_at_unix = None;
        local.last_remote_etag = None;
    }
    local.needs_reconnect = false;
    local.last_error = None;
    drive_sync::save_state(&state_path, &local)?;
    backup.reset_auto_sync_schedule();
    backup.set_last_error(None);
    let status = backup_status_view(&backup, &settings);
    let _ = app.emit("lekhok-backup-status", status.clone());
    Ok(status)
}

#[tauri::command]
async fn drive_disconnect(app: tauri::AppHandle) -> Result<BackupStatus, String> {
    let backup = app
        .try_state::<Arc<BackupState>>()
        .map(|state| state.inner().clone())
        .ok_or_else(|| "Backup state unavailable.".to_string())?;
    let desktop = app
        .try_state::<DesktopState>()
        .ok_or_else(|| "Settings unavailable.".to_string())?;
    let settings = desktop
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();
    let _guard = backup.begin_sync()?;
    let override_client_id = settings.drive_client_id.trim().to_string();
    let resolved = backup::resolve_oauth_client(&override_client_id, None).ok();
    let (client_id, secret) = match resolved {
        Some(oauth) => (oauth.client_id, Some(oauth.client_secret)),
        None => (override_client_id, backup::load_client_secret()),
    };
    let app_data_dir = backup.app_data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let client = backup::DriveClient::new(app_data_dir);
        client.disconnect(&client_id, secret.as_deref())?;
        backup::clear_oauth_token_cache();
        Ok(())
    })
    .await
    .map_err(|error| format!("Google Drive disconnect task failed: {error}"))??;
    backup.set_passphrase(None);
    backup.reset_auto_sync_schedule();
    let clear_remembered = backup::clear_sync_passphrase();
    let device_id = backup::device_id(&backup.app_data_dir);
    let state_path = backup.sync_state_path();
    let mut local = drive_sync::load_state(&state_path, &device_id);
    local.reset_account_binding();
    drive_sync::save_state(&state_path, &local)?;
    clear_remembered?;
    backup.set_last_error(None);
    let status = backup_status_view(&backup, &settings);
    let _ = app.emit("lekhok-backup-status", status.clone());
    Ok(status)
}

#[tauri::command]
async fn drive_sync_now(
    app: tauri::AppHandle,
    passphrase: String,
    remember: bool,
) -> Result<SyncRunResult, String> {
    perform_sync(app, passphrase, remember).await
}

#[tauri::command]
async fn drive_backup(
    app: tauri::AppHandle,
    passphrase: String,
    remember: bool,
) -> Result<BackupStatus, String> {
    Ok(perform_sync(app, passphrase, remember).await?.status)
}

#[tauri::command]
async fn drive_restore(
    app: tauri::AppHandle,
    passphrase: String,
    remember: bool,
) -> Result<BackupRestoreResult, String> {
    let result = perform_sync(app, passphrase, remember).await?;
    Ok(BackupRestoreResult {
        message: result.message,
        words: result.words,
        phrases: result.phrases,
        corrections: result.corrections,
        settings_applied: result.changed_settings || result.changed_ai_config,
    })
}

#[tauri::command]
fn open_google_api_disclosure() -> Result<(), String> {
    backup::open_external_url(drive_sync::GOOGLE_API_DISCLOSURE_URL)
}

fn save_desktop_settings(app: &tauri::AppHandle, settings: &DesktopSettings) -> Result<(), String> {
    let path = settings_path(app)?;
    let mut normalized = settings.clone();
    normalized.meaning_ai_source =
        normalize_meaning_ai_source(&normalized.meaning_ai_source).to_string();
    let text = serde_json::to_string_pretty(&normalized).map_err(|error| error.to_string())?;
    std::fs::write(path, text).map_err(|error| error.to_string())
}

fn language_from(value: &str) -> Language {
    match value {
        "english" | "en" => Language::English,
        "bengali" | "bn" => Language::Bengali,
        _ => Language::Auto,
    }
}

fn bengali_scheme_from(value: &str) -> lekhok_core::BengaliScheme {
    match value {
        "unibijoy" => lekhok_core::BengaliScheme::UniBijoy,
        "unibijoy_old" => lekhok_core::BengaliScheme::UniBijoyOld,
        _ => lekhok_core::BengaliScheme::Avro,
    }
}

/// Parse a user accelerator into a global-hotkey entry. At least one modifier
/// is required so normal typing is never captured.
fn parse_global_shortcut(value: &str, example: &str) -> Result<Shortcut, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(format!("Choose a shortcut such as {example}."));
    }
    let parsed: Shortcut = trimmed.parse().map_err(|_| {
        format!("“{trimmed}” is not a shortcut. Use a key plus Ctrl, Alt, Shift or Win.")
    })?;
    let mods = parsed.mods;
    let has_modifier = mods.contains(Modifiers::CONTROL)
        || mods.contains(Modifiers::ALT)
        || mods.contains(Modifiers::SHIFT)
        || mods.contains(Modifiers::SUPER);
    if !has_modifier {
        return Err("Include Ctrl, Alt, Shift or Win so normal typing is not captured.".into());
    }
    if parsed == grammar_check_shortcut() || parsed == typo_check_shortcut() {
        return Err(
            "Ctrl+Shift+G and Ctrl+Shift+T check grammar and typos. Pick another combination."
                .into(),
        );
    }
    Ok(parsed)
}

fn parse_language_shortcut(value: &str) -> Result<Shortcut, String> {
    let parsed = parse_global_shortcut(value, "Ctrl+Alt+L")?;
    if parsed == meaning_shortcut() {
        return Err("Ctrl+Shift+` opens word meaning. Pick another combination.".into());
    }
    let toggle = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyK);
    if parsed == toggle {
        return Err("Ctrl+Alt+K already opens the floating bar. Pick another combination.".into());
    }
    if parsed == Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyP) {
        return Err("Ctrl+Alt+P already pauses the ghost line. Pick another combination.".into());
    }
    if parsed == Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyA) {
        return Err("Ctrl+Alt+A already opens AI Assist. Pick another combination.".into());
    }
    if parsed == Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyF) {
        return Err(
            "Ctrl+Alt+F already reviews the focused line. Pick another combination.".into(),
        );
    }
    if parsed == Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyG) {
        return Err("Ctrl+Alt+G already suggests now. Pick another combination.".into());
    }
    if parsed == Shortcut::new(Some(Modifiers::CONTROL), Code::Space) {
        return Err("Ctrl+Space suggests now. Pick another combination.".into());
    }
    if parsed == Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyB) {
        return Err("Ctrl+Alt+B cycles the Bengali layout. Pick another combination.".into());
    }
    if parsed == Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Space) {
        return Err(
            "Ctrl+Shift+Space opens the caret action panel. Pick another combination.".into(),
        );
    }
    Ok(parsed)
}

fn parse_force_shortcut(value: &str) -> Result<Shortcut, String> {
    let parsed = parse_global_shortcut(value, "Ctrl+Space")?;
    if parsed == meaning_shortcut() {
        return Err("Ctrl+Shift+` opens word meaning. Pick another combination.".into());
    }
    let reserved = [
        (
            "Ctrl+Alt+K",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyK),
            "opens the floating bar",
        ),
        (
            "Ctrl+Alt+P",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyP),
            "pauses the ghost line",
        ),
        (
            "Ctrl+Alt+A",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyA),
            "opens AI Assist",
        ),
        (
            "Ctrl+Alt+F",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyF),
            "reviews the focused line",
        ),
        (
            "Ctrl+Alt+L",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyL),
            "changes the suggestion language",
        ),
        (
            "Ctrl+Alt+B",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyB),
            "cycles the Bengali layout",
        ),
        (
            "Ctrl+Shift+Space",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Space),
            "opens the caret action panel",
        ),
    ];
    for (label, shortcut, purpose) in reserved {
        if parsed == shortcut {
            return Err(format!(
                "{label} already {purpose}. Pick another combination."
            ));
        }
    }
    Ok(parsed)
}

fn parse_layout_shortcut(value: &str) -> Result<Shortcut, String> {
    let parsed = parse_global_shortcut(value, "Ctrl+Alt+B")?;
    if parsed == meaning_shortcut() {
        return Err("Ctrl+Shift+` opens word meaning. Pick another combination.".into());
    }
    let reserved = [
        (
            "Ctrl+Alt+K",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyK),
            "opens the floating bar",
        ),
        (
            "Ctrl+Alt+P",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyP),
            "pauses the ghost line",
        ),
        (
            "Ctrl+Alt+A",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyA),
            "opens AI Assist",
        ),
        (
            "Ctrl+Alt+F",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyF),
            "reviews the focused line",
        ),
        (
            "Ctrl+Alt+G",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyG),
            "suggests now",
        ),
        (
            "Ctrl+Alt+L",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyL),
            "changes the suggestion language",
        ),
        (
            "Ctrl+Space",
            Shortcut::new(Some(Modifiers::CONTROL), Code::Space),
            "suggests now",
        ),
        (
            "Ctrl+Shift+Space",
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Space),
            "opens the caret action panel",
        ),
    ];
    for (label, shortcut, purpose) in reserved {
        if parsed == shortcut {
            return Err(format!(
                "{label} already {purpose}. Pick another combination."
            ));
        }
    }
    Ok(parsed)
}

/// Human-readable accelerator label ("Ctrl+Alt+L"), independent of the
/// library's lower-case serialization.
fn accelerator_label(shortcut: Shortcut) -> String {
    let mut parts: Vec<String> = Vec::new();
    if shortcut.mods.contains(Modifiers::CONTROL) {
        parts.push("Ctrl".into());
    }
    if shortcut.mods.contains(Modifiers::ALT) {
        parts.push("Alt".into());
    }
    if shortcut.mods.contains(Modifiers::SHIFT) {
        parts.push("Shift".into());
    }
    if shortcut.mods.contains(Modifiers::SUPER) {
        parts.push("Win".into());
    }
    let raw = format!("{:?}", shortcut.key);
    if raw == "Backquote" {
        parts.push("`".into());
        return parts.join("+");
    }
    let key = raw
        .strip_prefix("Key")
        .or_else(|| raw.strip_prefix("Digit"))
        .unwrap_or(&raw)
        .to_string();
    parts.push(key);
    parts.join("+")
}

fn register_language_shortcut(app: &tauri::AppHandle, value: &str) -> Result<String, String> {
    let parsed = parse_language_shortcut(value)?;
    let label = accelerator_label(parsed);
    if LAYOUT_SHORTCUT.lock().map(|slot| *slot).unwrap_or(None) == Some(parsed) {
        return Err(format!(
            "{label} already cycles the Bengali layout. Pick another combination."
        ));
    }
    if MEANING_SHORTCUT.lock().map(|slot| *slot).unwrap_or(None) == Some(parsed) {
        return Err(format!(
            "{label} already opens word meaning. Pick another combination."
        ));
    }
    let previous = LANGUAGE_SHORTCUT.lock().map(|slot| *slot).unwrap_or(None);
    if previous == Some(parsed) {
        return Ok(label);
    }
    if app.global_shortcut().register(parsed).is_err() {
        // The plugin's own map is the source of truth. When this process
        // already owns the accelerator (a repeated save, or the startup
        // fallback racing the sheet) adopt it instead of calling it taken.
        if !app.global_shortcut().is_registered(parsed) {
            return Err(format!(
                "{label} is already in use by another application. Quit that app, or choose a different combination."
            ));
        }
    }
    if let Some(old) = previous {
        if old != parsed {
            let _ = app.global_shortcut().unregister(old);
        }
    }
    if let Ok(mut slot) = LANGUAGE_SHORTCUT.lock() {
        *slot = Some(parsed);
    }
    Ok(label)
}

fn register_force_shortcut(app: &tauri::AppHandle, value: &str) -> Result<String, String> {
    let parsed = parse_force_shortcut(value)?;
    let label = accelerator_label(parsed);
    if LAYOUT_SHORTCUT.lock().map(|slot| *slot).unwrap_or(None) == Some(parsed) {
        return Err(format!(
            "{label} already cycles the Bengali layout. Pick another combination."
        ));
    }
    if MEANING_SHORTCUT.lock().map(|slot| *slot).unwrap_or(None) == Some(parsed) {
        return Err(format!(
            "{label} already opens word meaning. Pick another combination."
        ));
    }
    let previous = FORCE_SHORTCUT.lock().map(|slot| *slot).unwrap_or(None);
    if previous == Some(parsed) {
        return Ok(label);
    }
    if app.global_shortcut().register(parsed).is_err() {
        if !app.global_shortcut().is_registered(parsed) {
            return Err(format!(
                "{label} is already in use by another application. Quit that app, or choose a different combination."
            ));
        }
    }
    if let Some(old) = previous {
        if old != parsed {
            let _ = app.global_shortcut().unregister(old);
        }
    }
    if let Ok(mut slot) = FORCE_SHORTCUT.lock() {
        *slot = Some(parsed);
    }
    Ok(label)
}

fn register_layout_shortcut(app: &tauri::AppHandle, value: &str) -> Result<String, String> {
    let parsed = parse_layout_shortcut(value)?;
    let label = accelerator_label(parsed);
    if LANGUAGE_SHORTCUT.lock().map(|slot| *slot).unwrap_or(None) == Some(parsed) {
        return Err(format!(
            "{label} already changes the suggestion language. Pick another combination."
        ));
    }
    if FORCE_SHORTCUT.lock().map(|slot| *slot).unwrap_or(None) == Some(parsed) {
        return Err(format!(
            "{label} already suggests now. Pick another combination."
        ));
    }
    if MEANING_SHORTCUT.lock().map(|slot| *slot).unwrap_or(None) == Some(parsed) {
        return Err(format!(
            "{label} already opens word meaning. Pick another combination."
        ));
    }
    let previous = LAYOUT_SHORTCUT.lock().map(|slot| *slot).unwrap_or(None);
    if previous == Some(parsed) {
        return Ok(label);
    }
    if app.global_shortcut().register(parsed).is_err() {
        if !app.global_shortcut().is_registered(parsed) {
            return Err(format!(
                "{label} is already in use by another application. Quit that app, or choose a different combination."
            ));
        }
    }
    if let Some(old) = previous {
        if old != parsed {
            let _ = app.global_shortcut().unregister(old);
        }
    }
    if let Ok(mut slot) = LAYOUT_SHORTCUT.lock() {
        *slot = Some(parsed);
    }
    Ok(label)
}

fn remember_shortcut_warning(message: String) {
    if let Ok(mut slot) = SHORTCUT_WARNING.lock() {
        *slot = Some(message);
    }
}

fn window_is_visible(app: &tauri::AppHandle, label: &str) -> bool {
    let Some(window) = app.get_webview_window(label) else {
        return false;
    };
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
        if let Ok(hwnd) = window.hwnd() {
            return unsafe { IsWindowVisible(hwnd).as_bool() };
        }
    }
    window.is_visible().unwrap_or(false)
}

fn sync_keyboard_input_layout(app: &tauri::AppHandle) {
    let Some(desktop) = app.try_state::<DesktopState>() else {
        return;
    };
    let Some((language, bengali_input)) = desktop.settings.lock().ok().map(|settings| {
        (
            settings.suggestion_language.clone(),
            settings.bengali_input.clone(),
        )
    }) else {
        return;
    };
    let layout = keyboard_input::KeyboardLayout::from_settings(&language, &bengali_input);
    let surface_visible = window_is_visible(app, "lekhok-keyboard")
        || window_is_visible(app, "lekhok-bar")
        || window_is_visible(app, "main");
    keyboard_input::sync(app, layout, surface_visible);
}

/// Apply and persist a writing-language change coming from the floating bar,
/// settings or the language shortcut, and let every window follow it.
fn apply_suggestion_language(app: &tauri::AppHandle, value: &str) -> String {
    let next = match value {
        "english" => "english",
        "bengali" => "bengali",
        _ => "auto",
    }
    .to_string();

    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut engine) = state.engine.lock() {
            let mut preferences = engine.preferences().clone();
            preferences.language = language_from(&next);
            engine.set_preferences(preferences);
        }
    }

    let snapshot = app.try_state::<DesktopState>().and_then(|desktop| {
        let mut settings = desktop.settings.lock().ok()?;
        settings.suggestion_language = next.clone();
        Some(settings.clone())
    });
    if let Some(settings) = snapshot {
        let _ = save_desktop_settings(app, &settings);
    }

    sync_keyboard_input_layout(app);
    let _ = app.emit("lekhok-language", next.clone());
    next
}

/// Toggle the OS-wide ghost line from anywhere, without opening Settings.
/// Ctrl+Alt+P is the pause switch the writer can hit mid-sentence.
fn toggle_assist(app: &tauri::AppHandle) {
    let Some(desktop) = app.try_state::<DesktopState>() else {
        return;
    };
    let snapshot = {
        let Ok(mut settings) = desktop.settings.lock() else {
            return;
        };
        settings.assist_enabled = !settings.assist_enabled;
        settings.clone()
    };
    let _ = save_desktop_settings(app, &snapshot);
    let _ = app.emit("lekhok-assist-enabled", snapshot.assist_enabled);
    assist::refresh(app);
}

fn cycle_language(app: &tauri::AppHandle) {
    let current = app
        .try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| settings.suggestion_language.clone())
        })
        .unwrap_or_else(|| "auto".into());
    let next = match current.as_str() {
        "auto" => "english",
        "english" => "bengali",
        _ => "auto",
    };
    apply_suggestion_language(app, next);
}

/// Set বাংলা plus one of the three boards from the floating bar, settings, or
/// the global layout shortcut. Persists immediately and tells every window.
fn apply_bengali_layout(app: &tauri::AppHandle, value: &str) -> String {
    let next = match value {
        "unibijoy" => "unibijoy",
        "unibijoy_old" => "unibijoy_old",
        _ => "phonetic",
    }
    .to_string();

    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut engine) = state.engine.lock() {
            let mut preferences = engine.preferences().clone();
            preferences.language = Language::Bengali;
            preferences.bengali_scheme = bengali_scheme_from(&next);
            engine.set_preferences(preferences);
        }
    }

    let snapshot = app.try_state::<DesktopState>().and_then(|desktop| {
        let mut settings = desktop.settings.lock().ok()?;
        settings.suggestion_language = "bengali".into();
        settings.bengali_input = next.clone();
        // Avro only converts when the phonetic pass is on. The layout shortcut
        // must not leave the writer with a checked Avro board that does nothing.
        if next == "phonetic" {
            settings.phonetic_typing = true;
        }
        Some(settings.clone())
    });
    if let Some(settings) = snapshot {
        let _ = save_desktop_settings(app, &settings);
    }

    sync_keyboard_input_layout(app);
    let _ = app.emit("lekhok-language", "bengali".to_string());
    let _ = app.emit("lekhok-bengali-layout", next.clone());
    assist::refresh(app);
    next
}

fn cycle_bengali_layout(app: &tauri::AppHandle) {
    let (language, current) = app
        .try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop.settings.lock().ok().map(|settings| {
                (
                    settings.suggestion_language.clone(),
                    settings.bengali_input.clone(),
                )
            })
        })
        .unwrap_or_else(|| ("auto".into(), "phonetic".into()));
    // The first press only switches to বাংলা and keeps the writer's saved
    // board. Later presses cycle the three boards.
    let next = if language == "bengali" {
        match current.as_str() {
            "unibijoy" => "unibijoy_old",
            "unibijoy_old" => "phonetic",
            _ => "unibijoy",
        }
    } else {
        match current.as_str() {
            "unibijoy" | "unibijoy_old" => current.as_str(),
            _ => "phonetic",
        }
    };
    apply_bengali_layout(app, next);
}

/// Fit the full window inside the current monitor's work area. The default
/// 1120x800 window is taller than a 1366x768 screen once the title bar and
/// taskbar are counted; clamp before centering so the settings footer stays
/// reachable.
fn clamp_window_to_work_area(window: &tauri::WebviewWindow) {
    let Ok(Some(monitor)) = window.current_monitor() else {
        return;
    };
    let scale = window.scale_factor().unwrap_or(1.0);
    let work = monitor.work_area();
    let work_w = work.size.width as f64 / scale;
    let work_h = work.size.height as f64 / scale;
    let width = (work_w - 32.0).clamp(640.0, 1120.0);
    let height = (work_h - 48.0).clamp(520.0, 800.0);
    let _ = window.set_size(tauri::LogicalSize::new(width, height));
    let _ = window.center();
}

/// Anchor a resized floating bar on its fixed left/bottom corner. Expanding
/// grows rightward/upward from the collapsed pill's fixed left and bottom
/// edges; collapsing returns toward the left/bottom, clamped to the monitor
/// work area. Pure geometry so DPI and edge cases are unit-tested without
/// creating a window.
fn bar_target_rect(
    old: (i32, i32, i32, i32),
    expanded: bool,
    scale: f64,
    insets: (i32, i32),
    work: Option<(i32, i32, i32, i32)>,
) -> (i32, i32, i32, i32) {
    let (logical_w, logical_h) = if expanded {
        (BAR_EXPANDED_WIDTH, BAR_EXPANDED_HEIGHT)
    } else {
        (BAR_COLLAPSED_WIDTH, BAR_COLLAPSED_HEIGHT)
    };
    let width = (logical_w * scale).round() as i32 + insets.0.max(0);
    let height = (logical_h * scale).round() as i32 + insets.1.max(0);
    let (old_x, old_y, _old_w, old_h) = old;
    let mut x = old_x;
    let mut y = old_y + old_h - height;
    if let Some((work_x, work_y, work_w, work_h)) = work {
        if width <= work_w {
            x = x.clamp(work_x, work_x + work_w - width);
        } else {
            x = work_x;
        }
        if height <= work_h {
            y = y.clamp(work_y, work_y + work_h - height);
        } else {
            y = work_y;
        }
    }
    (x, y, width, height)
}

#[cfg(windows)]
fn bar_window_metrics(window: &tauri::WebviewWindow) -> Option<((i32, i32), f64)> {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, GetWindowRect};
    let hwnd = window.hwnd().ok()?;
    unsafe {
        let mut outer = RECT::default();
        let mut client = RECT::default();
        GetWindowRect(hwnd, &mut outer).ok()?;
        GetClientRect(hwnd, &mut client).ok()?;
        let dx = ((outer.right - outer.left) - (client.right - client.left)).max(0);
        let dy = ((outer.bottom - outer.top) - (client.bottom - client.top)).max(0);
        let dpi = GetDpiForWindow(hwnd);
        let scale = if dpi > 0 {
            dpi as f64 / 96.0
        } else {
            window.scale_factor().unwrap_or(1.0)
        };
        Some(((dx, dy), scale))
    }
}

#[cfg(windows)]
fn bar_work_area_for_hwnd(hwnd: windows::Win32::Foundation::HWND) -> Option<(i32, i32, i32, i32)> {
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if monitor.is_invalid() {
            return None;
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return None;
        }
        Some((
            info.rcWork.left,
            info.rcWork.top,
            info.rcWork.right - info.rcWork.left,
            info.rcWork.bottom - info.rcWork.top,
        ))
    }
}

fn resize_bar_window(window: &tauri::WebviewWindow, expanded: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::RECT;
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowRect, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE,
        };
        if let Ok(hwnd) = window.hwnd() {
            let mut outer = RECT::default();
            if unsafe { GetWindowRect(hwnd, &mut outer) }.is_ok() {
                if let Some((insets, scale)) = bar_window_metrics(window) {
                    let old = (
                        outer.left,
                        outer.top,
                        outer.right - outer.left,
                        outer.bottom - outer.top,
                    );
                    let (x, y, width, height) =
                        bar_target_rect(old, expanded, scale, insets, bar_work_area_for_hwnd(hwnd));
                    if old != (x, y, width, height) {
                        unsafe {
                            let _ = SetWindowPos(
                                hwnd,
                                Some(HWND_TOPMOST),
                                x,
                                y,
                                width,
                                height,
                                SWP_NOACTIVATE,
                            );
                        }
                    }
                    return Ok(());
                }
            }
        }
    }
    let position = window.outer_position().map_err(|error| error.to_string())?;
    let size = window.outer_size().map_err(|error| error.to_string())?;
    let scale = window.scale_factor().unwrap_or(1.0);
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten());
    let work = monitor.map(|monitor| {
        let area = monitor.work_area();
        (
            area.position.x,
            area.position.y,
            area.size.width as i32,
            area.size.height as i32,
        )
    });
    let old = (
        position.x,
        position.y,
        size.width as i32,
        size.height as i32,
    );
    let (x, y, width, height) = bar_target_rect(old, expanded, scale, (0, 0), work);
    if old == (x, y, width, height) {
        return Ok(());
    }
    let (logical_w, logical_h) = if expanded {
        (BAR_EXPANDED_WIDTH, BAR_EXPANDED_HEIGHT)
    } else {
        (BAR_COLLAPSED_WIDTH, BAR_COLLAPSED_HEIGHT)
    };
    window
        .set_size(tauri::LogicalSize::new(logical_w, logical_h))
        .map_err(|error| error.to_string())?;
    window
        .set_position(tauri::PhysicalPosition::new(x, y))
        .map_err(|error| error.to_string())?;
    Ok(())
}

fn position_bar_window(window: &tauri::WebviewWindow) {
    // A hidden new window can report the secondary monitor as its current
    // monitor; anchor the always-on bar on the primary display instead.
    let monitor = window
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| window.current_monitor().ok().flatten());
    if let Some(monitor) = monitor {
        let scale = window.scale_factor().unwrap_or(1.0);
        let work = monitor.work_area();
        #[cfg(windows)]
        let (insets, scale) = bar_window_metrics(window).unwrap_or(((0, 0), scale));
        #[cfg(not(windows))]
        let insets = (0, 0);
        let width = (BAR_COLLAPSED_WIDTH * scale).round() as i32 + insets.0.max(0);
        let height = (BAR_COLLAPSED_HEIGHT * scale).round() as i32 + insets.1.max(0);
        let x = work.position.x + (work.size.width as i32 - width) / 2;
        let y = work.position.y + work.size.height as i32 - height - (32.0 * scale) as i32;
        #[cfg(windows)]
        {
            use windows::Win32::UI::WindowsAndMessaging::{
                SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE,
            };
            if let Ok(hwnd) = window.hwnd() {
                unsafe {
                    let _ = SetWindowPos(
                        hwnd,
                        Some(HWND_TOPMOST),
                        x,
                        y,
                        width,
                        height,
                        SWP_NOACTIVATE,
                    );
                }
                return;
            }
        }
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    }
}

fn ensure_bar_window(app: &tauri::AppHandle) -> Result<tauri::WebviewWindow, String> {
    if let Some(window) = app.get_webview_window("lekhok-bar") {
        return Ok(window);
    }
    let window = tauri::WebviewWindowBuilder::new(
        app,
        "lekhok-bar",
        tauri::WebviewUrl::App("bar.html".into()),
    )
    .title("Lekhok Floating Bar")
    .inner_size(BAR_COLLAPSED_WIDTH, BAR_COLLAPSED_HEIGHT)
    .resizable(false)
    .maximizable(false)
    .minimizable(false)
    .decorations(false)
    .shadow(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .focused(false)
    .visible(false)
    .build()
    .map_err(|error| error.to_string())?;
    #[cfg(windows)]
    unsafe {
        // Clicking the bar's controls must never take foreground away from the
        // editor, Settings or the external app the writer is typing into.
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        };
        let hwnd = window.hwnd().map_err(|error| error.to_string())?;
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            style | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize,
        );
    }
    position_bar_window(&window);
    Ok(window)
}

/// Show the separate floating bar without activating it or stealing focus from
/// the editor, Settings or the app being typed into. It stays on top and
/// remains visible independently of the main window's size or visibility.
/// Every show resets it to the collapsed layout-name pill.
fn show_bar_window(app: &tauri::AppHandle) -> Result<(), String> {
    let window = ensure_bar_window(app)?;
    let _ = resize_bar_window(&window, false);
    let _ = app.emit("lekhok-bar-shown", ());
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
            SWP_SHOWWINDOW, SW_SHOWNOACTIVATE,
        };
        if let Ok(hwnd) = window.hwnd() {
            unsafe {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
            sync_keyboard_input_layout(app);
            return Ok(());
        }
    }
    window.show().map_err(|error| error.to_string())?;
    sync_keyboard_input_layout(app);
    Ok(())
}

fn hide_bar_window(app: &tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("lekhok-bar") {
        #[cfg(windows)]
        {
            use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
            if let Ok(hwnd) = window.hwnd() {
                unsafe {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
            }
        }
        window.hide().map_err(|error| error.to_string())?;
        sync_keyboard_input_layout(app);
    }
    Ok(())
}

fn bar_window_is_visible(app: &tauri::AppHandle) -> bool {
    let Some(window) = app.get_webview_window("lekhok-bar") else {
        return false;
    };
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
        if let Ok(hwnd) = window.hwnd() {
            return unsafe { IsWindowVisible(hwnd).as_bool() };
        }
    }
    window.is_visible().unwrap_or(false)
}

fn apply_window_mode(app: &tauri::AppHandle, mode: &str) -> Result<(), String> {
    match mode {
        // The floating bar is its own always-on-top window; showing it never
        // resizes, hides or changes the main editor/settings window.
        "bar" => {
            show_bar_window(app)?;
            let _ = app.emit("lekhok-window-mode", "bar");
        }
        // Full mode keeps the main window in its normal editor/settings form
        // and ensures the floating bar stays visible alongside it.
        "full" => {
            let window = app
                .get_webview_window("main")
                .ok_or_else(|| "Main window not found".to_string())?;
            clamp_window_to_work_area(&window);
            window.show().map_err(|error| error.to_string())?;
            window.set_focus().map_err(|error| error.to_string())?;
            let _ = show_bar_window(app);
            let _ = app.emit("lekhok-window-mode", "full");
        }
        "tray" => {
            if let Some(window) = app.get_webview_window("main") {
                window.hide().map_err(|error| error.to_string())?;
            }
            hide_bar_window(app)?;
        }
        other => return Err(format!("Unknown window mode: {other}")),
    }
    Ok(())
}

fn build_tray(app: &tauri::AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Show Lekhok", true, None::<&str>)?;
    let bar = MenuItem::with_id(app, "bar", "Floating bar", true, None::<&str>)?;
    let keyboard = MenuItem::with_id(app, "keyboard", "Lekhok Keyboard", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let details = MenuItem::with_id(app, "details", "Show details", true, None::<&str>)?;
    let pause = MenuItem::with_id(
        app,
        "pause",
        "Pause / Resume suggestions",
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", "Quit Lekhok", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(
        app,
        &[
            &open, &bar, &keyboard, &settings, &details, &separator, &pause, &quit,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id("lekhok-tray")
        .tooltip("Lekhok - click for the floating bar")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => {
                let _ = apply_window_mode(app, "full");
            }
            "bar" => {
                let _ = apply_window_mode(app, "bar");
            }
            "keyboard" => {
                let _ = keyboard_open(app.clone());
            }
            "settings" => {
                let _ = apply_window_mode(app, "full");
                let _ = app.emit("lekhok-open-settings", "appearance");
            }
            "details" => {
                let _ = apply_window_mode(app, "full");
                let _ = app.emit("lekhok-open-settings", "about");
            }
            "pause" => {
                if let Ok(mut engine) = app.state::<AppState>().engine.lock() {
                    if engine.is_paused() {
                        engine.resume();
                    } else {
                        engine.pause_minutes(30);
                    }
                }
                let _ = app.emit("lekhok-refresh", ());
            }
            "quit" => {
                keyboard_input::shutdown(app);
                QUITTING.store(true, Ordering::SeqCst);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if bar_window_is_visible(app) {
                    let _ = apply_window_mode(app, "full");
                } else {
                    let _ = show_bar_window(app);
                }
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Apps the writer has switched suggestions off for. Enforced by the OS-wide
/// assist path through `PredictRequest.app_id`, not only by the editor.
#[tauri::command]
fn disabled_apps(state: State<'_, AppState>) -> Vec<String> {
    state
        .engine
        .lock()
        .map(|engine| engine.disabled_apps())
        .unwrap_or_default()
}

#[tauri::command]
fn enabled_apps(desktop: State<'_, DesktopState>) -> Vec<String> {
    desktop
        .settings
        .lock()
        .map(|settings| settings.enabled_apps.clone())
        .unwrap_or_default()
}

#[tauri::command]
fn suggest_all_apps(desktop: State<'_, DesktopState>) -> bool {
    desktop
        .settings
        .lock()
        .map(|settings| settings.suggest_all_apps)
        .unwrap_or(false)
}

#[tauri::command]
fn set_suggest_all_apps(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    desktop: State<'_, DesktopState>,
    enabled: bool,
) -> bool {
    let snapshot = match desktop.settings.lock() {
        Ok(mut settings) => {
            settings.suggest_all_apps = enabled;
            if !enabled && settings.enabled_apps.is_empty() {
                // Turning the master switch off must not silently disable every
                // app. Seed the explicit list with apps already seen on this PC.
                let seen: Vec<String> = assist::detected_apps()
                    .into_iter()
                    .map(|detected| detected.app_id)
                    .collect();
                settings.enabled_apps = normalize_enabled_apps(seen);
            }
            settings.settings_version = DESKTOP_SETTINGS_VERSION;
            settings.clone()
        }
        Err(_) => return false,
    };
    let _ = save_desktop_settings(&app, &snapshot);
    if let Ok(mut engine) = state.engine.lock() {
        sync_app_gate(&mut engine, &snapshot);
    }
    assist::refresh(&app);
    snapshot.suggest_all_apps
}

#[tauri::command]
fn set_app_enabled(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    desktop: State<'_, DesktopState>,
    app_id: String,
    enabled: bool,
) -> Vec<String> {
    let app_id = app_id.trim().to_ascii_lowercase();
    if app_id.is_empty() || !valid_app_id(&app_id) {
        return Vec::new();
    }
    let snapshot = match desktop.settings.lock() {
        Ok(mut settings) => {
            if settings.suggest_all_apps {
                settings
                    .disabled_apps
                    .retain(|existing| existing != &app_id);
                if !enabled {
                    settings.disabled_apps.push(app_id.clone());
                }
            } else if enabled {
                if !settings
                    .enabled_apps
                    .iter()
                    .any(|existing| existing == &app_id)
                    && settings.enabled_apps.len() < 64
                {
                    settings.enabled_apps.push(app_id.clone());
                }
            } else {
                settings.enabled_apps.retain(|existing| existing != &app_id);
            }
            settings.settings_version = DESKTOP_SETTINGS_VERSION;
            settings.clone()
        }
        Err(_) => return Vec::new(),
    };
    let _ = save_desktop_settings(&app, &snapshot);
    if let Ok(mut engine) = state.engine.lock() {
        sync_app_gate(&mut engine, &snapshot);
    }
    assist::refresh(&app);
    state
        .engine
        .lock()
        .map(|engine| engine.disabled_apps())
        .unwrap_or_default()
}

/// Delete the learned word/phrase profile while keeping settings, apps and the
/// AI credential. The old profile is backed up beside the new one first.
#[tauri::command]
fn clean_learned_words(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    desktop: State<'_, DesktopState>,
) -> Result<(), String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    let path = dir.join("lekhok-profile.json");
    learning::clear_pending();
    if path.exists() {
        let backup = dir.join(format!("lekhok-profile.backup-{}.json", unix_now()));
        std::fs::copy(&path, &backup).map_err(|error| error.to_string())?;
        prune_profile_backups(&dir, "lekhok-profile.backup-", 3);
        std::fs::remove_file(&path).map_err(|error| error.to_string())?;
    }
    let settings = desktop
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();
    let mut engine = engine_with_profile(Some(path));
    let mut preferences = engine.preferences().clone();
    preferences.language = language_from(&settings.suggestion_language);
    engine.set_preferences(preferences);
    sync_app_gate(&mut engine, &settings);
    *state
        .engine
        .lock()
        .map_err(|_| "engine lock poisoned".to_string())? = engine;
    assist::refresh(&app);
    Ok(())
}

/// Map the dropdown label to the existing style and length settings.
fn ghost_mode_target(mode: &str) -> (&'static str, &'static str) {
    match mode {
        "formal" => ("professional", "medium"),
        "friendly" => ("friendly", "medium"),
        "extended" => ("neutral", "long"),
        "concise" => ("concise", "short"),
        _ => ("neutral", "medium"),
    }
}

/// Set how the next inline suggestions should read. This changes the style and
/// length of the ghost, not the typed text; it never rewrites the line.
#[tauri::command]
fn set_ghost_mode(
    app: tauri::AppHandle,
    desktop: State<'_, DesktopState>,
    app_id: String,
    mode: String,
) -> Result<String, String> {
    let (style, length) = ghost_mode_target(&mode);
    let mut settings = desktop
        .settings
        .lock()
        .map_err(|_| "settings lock poisoned".to_string())?;
    settings.assist_length = length.to_string();
    let app_id = app_id.trim().to_ascii_lowercase();
    if !app_id.is_empty() {
        if style == "neutral" {
            settings.assist_styles.remove(&app_id);
        } else {
            settings.assist_styles.insert(app_id, style.to_string());
        }
    }
    let snapshot = settings.clone();
    drop(settings);
    save_desktop_settings(&app, &snapshot)?;
    assist::refresh(&app);
    Ok(mode)
}

/// Apps Write anywhere has seen while reading an editable field. IDs and
/// display names only; no text and no window titles leave this process.
#[tauri::command]
fn assist_detected_apps() -> Vec<assist::DetectedApp> {
    assist::detected_apps()
}

/// What the floating bar should say about the surface it is reading.
#[tauri::command]
fn assist_current_context() -> Option<assist::AssistContext> {
    assist::current_context()
}

/// Metadata-only diagnostics for Settings; never includes field text.
#[tauri::command]
fn assist_diagnostics(app: tauri::AppHandle) -> assist::WriteAnywhereDiagnostics {
    assist::diagnostics(&app)
}

#[tauri::command]
fn assist_preview_context() -> Option<String> {
    assist::preview_context()
}

#[tauri::command]
fn assist_metrics() -> assist::GhostMetricsView {
    assist::metrics_snapshot()
}

#[tauri::command]
fn assist_metrics_reset() -> assist::GhostMetricsView {
    assist::reset_metrics();
    assist::metrics_snapshot()
}

#[tauri::command]
fn caret_run(
    app: tauri::AppHandle,
    mode: String,
    use_clipboard: bool,
    prompt: Option<String>,
) -> Result<(), String> {
    assist::caret_run(app, mode, use_clipboard, prompt);
    Ok(())
}

#[tauri::command]
fn caret_apply(app: tauri::AppHandle) -> Result<String, String> {
    assist::caret_apply(&app)
}

#[tauri::command]
fn caret_copy() -> Result<String, String> {
    assist::caret_copy()
}

#[tauri::command]
fn caret_menu_context(app: tauri::AppHandle) -> serde_json::Value {
    assist::caret_menu_context(&app)
}

#[tauri::command]
fn caret_menu_list_open(open: bool) {
    assist::set_caret_menu_list_open(open);
}

#[tauri::command]
fn caret_menu_prompt_editing(app: tauri::AppHandle, active: bool) -> Result<(), String> {
    assist::set_caret_menu_prompt_editing(&app, active)
}

#[tauri::command]
fn caret_close(app: tauri::AppHandle) {
    assist::close_caret_menu(&app);
}

#[tauri::command]
fn desktop_get_settings(_app: tauri::AppHandle, state: State<'_, DesktopState>) -> DesktopSettings {
    let mut settings = state
        .settings
        .lock()
        .map(|settings| settings.clone())
        .unwrap_or_default();
    // The Windows registry is the source of truth for whether startup is
    // registered and enabled in Windows Startup Apps.
    let startup = read_startup_status();
    if settings.start_with_windows || startup.registered {
        settings.start_with_windows = startup.enabled;
    }
    settings
}

/// A process-image stem is a plain settings key, not a path. Windows stems may
/// contain `+` (Notepad++), `-`, `.` and `_`; rejecting `+` silently removed
/// Notepad++ from the allow-list on every settings save.
fn valid_app_id(app: &str) -> bool {
    !app.is_empty()
        && app.len() <= 64
        && app
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '.' | '_' | ' ' | '+'))
}

fn normalize_enabled_apps(apps: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut enabled = Vec::new();
    for app in apps {
        let app = app.trim().to_ascii_lowercase();
        if valid_app_id(&app) && !enabled.contains(&app) && enabled.len() < 64 {
            enabled.push(app);
        }
    }
    enabled
}

fn apply_desktop_settings(
    app: &tauri::AppHandle,
    state: &AppState,
    desktop: &DesktopState,
    runtime: &Arc<local_model::LocalModelRuntime>,
    settings: DesktopSettings,
) -> Result<DesktopSettings, String> {
    let mut settings = settings;
    settings.theme = match settings.theme.as_str() {
        "light" => "light".into(),
        "colorful" => "colorful".into(),
        "midnight" => "midnight".into(),
        "emerald" => "emerald".into(),
        "sunrise" => "sunrise".into(),
        _ => "dark".into(),
    };
    settings.ui_language = match settings.ui_language.as_str() {
        "bn" | "bengali" => "bn".into(),
        _ => "en".into(),
    };
    settings.suggestion_language = match settings.suggestion_language.as_str() {
        "english" | "bengali" => settings.suggestion_language.clone(),
        _ => "auto".into(),
    };
    settings.bengali_input = match settings.bengali_input.as_str() {
        "unibijoy" => "unibijoy".into(),
        "unibijoy_old" => "unibijoy_old".into(),
        _ => "phonetic".into(),
    };
    settings.layout_shortcut = settings.layout_shortcut.trim().to_string();
    settings.assist_opacity = if settings.assist_opacity.is_finite() {
        settings.assist_opacity.clamp(0.35, 1.0)
    } else {
        1.0
    };
    settings.assist_length = match settings.assist_length.as_str() {
        "short" => "short".into(),
        "long" => "long".into(),
        _ => "medium".into(),
    };
    settings.assist_delay = match settings.assist_delay.as_str() {
        "instant" => "instant".into(),
        "pause" => "pause".into(),
        _ => "balanced".into(),
    };
    settings.assist_ghost_color = match settings.assist_ghost_color.as_str() {
        "slate" | "blue" | "teal" | "green" | "amber" | "violet" | "rose" => {
            settings.assist_ghost_color.clone()
        }
        _ => "auto".into(),
    };
    settings.assist_ai_source = match settings.assist_ai_source.as_str() {
        "local" => "local".into(),
        _ => "remote".into(),
    };
    settings.meaning_ai_source =
        normalize_meaning_ai_source(&settings.meaning_ai_source).to_string();
    // Shortcut bindings are validated and registered together below; retain
    // the legacy fields but stop independently mutating them here.
    shortcuts::ensure_migrated(&mut settings);
    // A manual proxy is opt-in. Validate only when the toggle is on; the saved
    // host/port are kept when it is off so the next toggle does not lose them.
    settings.proxy_host = settings.proxy_host.trim().to_string();
    if settings.use_proxy {
        if !valid_proxy_host(&settings.proxy_host) {
            return Err("Enter a valid proxy host or IP (no http://).".to_string());
        }
        if settings.proxy_port == 0 {
            return Err("Enter a proxy port between 1 and 65535.".to_string());
        }
    }
    // Normalise the explicit allow-list and the all-apps opt-out list. The
    // desktop shell blocks every app that is not eligible, so a malformed or
    // duplicated id must not become a back door. Cap the lists: a settings file
    // is not an app inventory.
    settings.enabled_apps = normalize_enabled_apps(settings.enabled_apps);
    settings.disabled_apps = normalize_enabled_apps(settings.disabled_apps);
    settings.drive_client_id = settings.drive_client_id.trim().chars().take(256).collect();
    settings.drive_sync_interval_secs =
        normalize_drive_sync_interval(settings.drive_sync_interval_secs);
    settings.settings_version = DESKTOP_SETTINGS_VERSION;
    // Per-app tone: keep only known styles for a valid app id. Neutral is the
    // default and is not stored.
    let mut styles: BTreeMap<String, String> = BTreeMap::new();
    for (app, style) in settings.assist_styles {
        let app = app.trim().to_ascii_lowercase();
        let style = match style.as_str() {
            "professional" | "friendly" | "concise" | "warm" | "direct" => style,
            _ => "neutral".to_string(),
        };
        if valid_app_id(&app) && style != "neutral" && styles.len() < 64 {
            styles.insert(app, style);
        }
    }
    settings.assist_styles = styles;
    // Validate conflicts, apply Force overrides and register every global
    // shortcut through the dedicated catalog registry.
    let shortcut_warnings = shortcuts::apply_shortcuts(app, &mut settings)?;
    if !shortcut_warnings.is_empty() {
        remember_shortcut_warning(shortcut_warnings.join(" "));
    }

    let previous_startup = desktop
        .settings
        .lock()
        .map(|current| current.start_with_windows)
        .unwrap_or(false);
    let current_status = read_startup_status();
    if settings.start_with_windows != previous_startup
        || (settings.start_with_windows && !current_status.enabled)
    {
        let status = apply_startup(settings.start_with_windows)?;
        if settings.start_with_windows && !status.enabled {
            return Err(status.message);
        }
    }

    if let Ok(mut engine) = state.engine.lock() {
        let mut preferences = engine.preferences().clone();
        preferences.language = language_from(&settings.suggestion_language);
        preferences.bengali_scheme = bengali_scheme_from(&settings.bengali_input);
        engine.set_preferences(preferences);
        sync_app_gate(&mut engine, &settings);
    }

    let previous_gpu = desktop
        .settings
        .lock()
        .map(|current| current.gpu_offload)
        .unwrap_or(false);
    if settings.gpu_offload != previous_gpu {
        runtime.set_gpu_enabled(settings.gpu_offload);
    }
    let previous_drive = desktop
        .settings
        .lock()
        .map(|current| {
            (
                current.drive_remember_passphrase,
                current.drive_auto_sync,
                current.drive_sync_interval_secs,
            )
        })
        .ok();
    if let Some((previous_remember, previous_auto, previous_interval)) = previous_drive {
        if previous_remember && !settings.drive_remember_passphrase {
            backup::clear_sync_passphrase()?;
            if let Some(backup_state) = app.try_state::<Arc<BackupState>>() {
                backup_state.set_passphrase(None);
            }
        }
        if let Some(backup_state) = app.try_state::<Arc<BackupState>>() {
            if previous_auto != settings.drive_auto_sync
                || previous_interval != settings.drive_sync_interval_secs
            {
                backup_state.reset_auto_sync_schedule();
            }
        }
    }
    if let Ok(mut current) = desktop.settings.lock() {
        *current = settings.clone();
    }
    save_desktop_settings(app, &settings)?;
    apply_proxy(&settings);
    assist::bind_keys(
        &settings.accept_key,
        &settings.word_key,
        &settings.dismiss_key,
        &settings.cycle_key,
        &settings.force_key,
    );
    assist::set_window_context(settings.assist_window_context);
    sync_keyboard_input_layout(app);
    let _ = app.emit("lekhok-language", settings.suggestion_language.clone());
    let _ = app.emit("lekhok-bengali-layout", settings.bengali_input.clone());
    let _ = app.emit("lekhok-theme", settings.theme.clone());
    assist::refresh(app);
    Ok(settings)
}

#[tauri::command]
fn desktop_save_settings(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    desktop: State<'_, DesktopState>,
    runtime: State<'_, Arc<local_model::LocalModelRuntime>>,
    settings: DesktopSettings,
) -> Result<DesktopSettings, String> {
    apply_desktop_settings(
        &app,
        state.inner(),
        desktop.inner(),
        runtime.inner(),
        settings,
    )
}

/// Persist only the Setup Helper completion/show-on-startup flags. Used when
/// the writer skips or closes the wizard without applying other edits.
#[tauri::command]
fn desktop_set_setup_helper_state(
    app: tauri::AppHandle,
    desktop: State<'_, DesktopState>,
    completed: bool,
    show_on_startup: bool,
) -> Result<DesktopSettings, String> {
    let mut stored = desktop
        .settings
        .lock()
        .map_err(|_| "Settings unavailable.".to_string())?;
    let mut updated = stored.clone();
    updated.setup_helper_completed = completed;
    updated.show_setup_on_startup = show_on_startup;
    save_desktop_settings(&app, &updated)?;
    *stored = updated.clone();
    Ok(updated)
}

/// Selecting a local pack makes it the persisted AI source for the ghost and
/// caret actions (meaning/translation AI has its own selector). Only the source
/// field changes, so a Use/Install click never commits unrelated unsaved
/// Settings edits.
fn select_local_ai_source(settings: &mut DesktopSettings) -> bool {
    if settings.assist_ai_source == "local" {
        false
    } else {
        settings.assist_ai_source = "local".into();
        true
    }
}

#[tauri::command]
fn desktop_set_local_ai_source(
    app: tauri::AppHandle,
    desktop: State<'_, DesktopState>,
    runtime: State<'_, Arc<local_model::LocalModelRuntime>>,
) -> Result<DesktopSettings, String> {
    let has_active = runtime
        .status()
        .map_err(|error| error.to_string())?
        .packs
        .iter()
        .any(|pack| pack.active);
    if !has_active {
        return Err(
            "No verified local model pack is active. Install or select one in Local AI Model."
                .to_string(),
        );
    }
    let mut stored = desktop
        .settings
        .lock()
        .map_err(|_| "Settings unavailable.".to_string())?;
    let mut updated = stored.clone();
    select_local_ai_source(&mut updated);
    save_desktop_settings(&app, &updated)?;
    *stored = updated.clone();
    drop(stored);
    assist::refresh(&app);
    Ok(updated)
}

/// Bengali phonetic typing for a Latin keyboard: `ami` → আমি. Pure and local.
#[tauri::command]
fn desktop_transliterate(text: String) -> String {
    lekhok_core::transliterate(&text)
}

/// Bengali for a finished Latin word under the chosen input scheme:
/// `ami` → আমি phonetically, `dj` → কি in sign-first UniBijoy, and
/// `jd` → কি on the historical UniBijoy Old board. Pure and local.
#[tauri::command]
fn desktop_bengali_convert(text: String, scheme: String) -> String {
    match scheme.as_str() {
        "unibijoy" => lekhok_core::layout::convert(&text),
        "unibijoy_old" => lekhok_core::layout::old::convert(&text),
        _ => lekhok_core::transliterate(&text),
    }
}

/// Replay physical Bengali keystrokes. The editor and Lekhok Keyboard keep the
/// raw key/modifier sequence so Backspace and pending pre-base vowels recompute
/// through the shared pure core composer. UniBijoy Old also consumes the AltGr
/// layer; sign-first UniBijoy ignores it.
#[tauri::command]
fn desktop_bengali_render(keys: Vec<(String, bool, bool)>, scheme: String) -> String {
    let keys = keys
        .into_iter()
        .filter_map(|(key, shift, altgr)| key.chars().next().map(|key| (key, shift, altgr)));
    if scheme == "unibijoy_old" {
        lekhok_core::layout::old::render_keystrokes(keys)
    } else {
        lekhok_core::layout::render_keystrokes(keys.map(|(key, shift, _)| (key, shift)))
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct AutoLayoutView {
    board: String,
    board_label: String,
    preview: String,
    confidence: String,
    ambiguous: bool,
    badge: String,
    word_len: usize,
}

/// Stateless automatic-layout evaluator for the editor and on-screen keyboard.
/// The caller keeps only the in-memory stroke list and the session board; the
/// shared core detector computes the visible preview and badge.
#[tauri::command]
fn desktop_auto_layout(
    app: tauri::AppHandle,
    keys: Vec<(String, bool, bool)>,
    session: Option<String>,
) -> AutoLayoutView {
    let preferred =
        app.try_state::<DesktopState>()
            .and_then(|desktop| {
                desktop.settings.lock().ok().map(|settings| {
                    lekhok_core::auto_layout::Board::from_code(&settings.bengali_input)
                })
            })
            .flatten();
    let session = session
        .as_deref()
        .and_then(lekhok_core::auto_layout::Board::from_code);
    let strokes = keys
        .into_iter()
        .filter_map(|(key, shift, altgr)| key.chars().next().map(|base| (base, shift, altgr)));
    let snapshot = lekhok_core::auto_layout::AutoLayoutState::replay(preferred, session, strokes);
    let badge = snapshot.badge();
    AutoLayoutView {
        board: snapshot.board.code().to_string(),
        board_label: snapshot.board.label().to_string(),
        preview: snapshot.preview,
        confidence: snapshot.confidence.label().to_string(),
        ambiguous: snapshot.ambiguous,
        badge,
        word_len: snapshot.word_len,
    }
}

/// The key table for the selected board, fetched once at startup so the editor
/// can type Bengali without a round-trip on every keystroke. Rows are
/// `[key, normal, shift, altgr, altgrShift]`.
#[tauri::command]
fn desktop_bengali_layout(scheme: String) -> Vec<(String, String, String, String, String)> {
    "`1234567890-=qwertyuiop[]\\asdfghjkl;'zxcvbnm,./"
        .chars()
        .filter_map(|key| {
            if scheme == "unibijoy_old" {
                let entry = lekhok_core::layout::old::lookup(key)?;
                Some((
                    key.to_string(),
                    entry.normal.to_string(),
                    entry.shift.to_string(),
                    entry.altgr.to_string(),
                    entry.altgr_shift.to_string(),
                ))
            } else {
                let entry = lekhok_core::layout::lookup(key)?;
                Some((
                    key.to_string(),
                    entry.normal.to_string(),
                    entry.shift.to_string(),
                    entry.altgr.to_string(),
                    entry.altgr_shift.to_string(),
                ))
            }
        })
        .collect()
}

/// The composition rules (`্` + `া` → আ, র + ্য → র‍্য), in forcing order.
#[tauri::command]
fn desktop_bengali_compose(scheme: String) -> Vec<(String, String)> {
    let rules = if scheme == "unibijoy_old" {
        lekhok_core::layout::old::compose_rules()
    } else {
        lekhok_core::layout::compose_rules()
    };
    rules
        .iter()
        .map(|(sequence, replacement)| (sequence.to_string(), replacement.to_string()))
        .collect()
}

/// Diagnostic: the accelerators the global-shortcut plugin actually holds.
/// Returns labels only; it never exposes a key, token, or user text.
#[tauri::command]
fn desktop_shortcut_catalog(state: State<'_, DesktopState>) -> shortcuts::ShortcutCatalogView {
    let settings = state
        .settings
        .lock()
        .map(|settings| settings.clone())
        .unwrap_or_default();
    shortcuts::catalog_view(&settings)
}

#[tauri::command]
fn desktop_shortcut_state() -> Vec<String> {
    fn label(slot: &Mutex<Option<Shortcut>>) -> String {
        slot.lock()
            .ok()
            .and_then(|value| *value)
            .map(accelerator_label)
            .unwrap_or_else(|| "none".to_string())
    }
    vec![
        format!("language={}", label(&LANGUAGE_SHORTCUT)),
        format!("layout={}", label(&LAYOUT_SHORTCUT)),
        format!("force={}", label(&FORCE_SHORTCUT)),
        format!("meaning={}", label(&MEANING_SHORTCUT)),
        "toggle=Ctrl+Alt+K".to_string(),
        "pause=Ctrl+Alt+P".to_string(),
        "review=Ctrl+Alt+F".to_string(),
        "assist=Ctrl+Alt+A".to_string(),
        "caret=Ctrl+Shift+Space".to_string(),
        "grammar=Ctrl+Shift+G".to_string(),
        "typo=Ctrl+Shift+T".to_string(),
    ]
}

/// One-shot read of why the last Save kept the previous language shortcut.
/// Settings shows it beside the Save button, then it is gone.
#[tauri::command]
fn desktop_take_shortcut_warning() -> Option<String> {
    SHORTCUT_WARNING
        .lock()
        .ok()
        .and_then(|mut slot| slot.take())
}

pub(crate) fn open_ai_assist(app: &tauri::AppHandle) {
    #[cfg(windows)]
    {
        let foreground = unsafe { GetForegroundWindow() };
        if !foreground.is_null() {
            PREVIOUS_FOREGROUND.store(foreground as isize, Ordering::SeqCst);
        }
    }
    let _ = apply_window_mode(app, "full");
    let _ = app.emit("lekhok-ai-assist-open", ());
}

#[tauri::command]
fn desktop_set_window_mode(app: tauri::AppHandle, mode: String) -> Result<(), String> {
    apply_window_mode(&app, &mode)
}

#[tauri::command]
fn desktop_set_bar_language(app: tauri::AppHandle, value: String) -> Result<String, String> {
    if let Some(scheme) = value.strip_prefix("bengali:") {
        let next = apply_bengali_layout(&app, scheme);
        Ok(format!("bengali:{next}"))
    } else {
        Ok(apply_suggestion_language(&app, &value))
    }
}

#[tauri::command]
async fn desktop_set_bar_expanded(app: tauri::AppHandle, expanded: bool) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("lekhok-bar") {
        resize_bar_window(&window, expanded)?;
    }
    Ok(())
}

#[tauri::command]
async fn desktop_toggle_caret_menu(app: tauri::AppHandle) -> bool {
    assist::toggle_caret_menu(&app);
    assist::caret_menu_visible()
}

#[tauri::command]
fn desktop_caret_menu_visible() -> bool {
    assist::caret_menu_visible()
}

#[tauri::command]
fn desktop_test_proxy(
    app: tauri::AppHandle,
    proxy_host: String,
    proxy_port: u16,
) -> Result<String, String> {
    if !valid_proxy_host(&proxy_host) || proxy_port == 0 {
        return Err("Enter a valid proxy host and port.".to_string());
    }
    let config = load_ai_config(&app);
    let url = config.active_base_url().to_string();
    let proxy = lekhok_core::ai::ProxyConfig::new(proxy_host.trim(), proxy_port);
    let result = lekhok_core::ai::test_proxy(&proxy, &url).map_err(|error| {
        let message = format!("Proxy test failed: {error}");
        report_issue(&app, "proxy.unreachable", "error", &message, "network", "");
        message
    })?;
    Ok(format!(
        "HTTP {} in {} ms",
        result.status, result.latency_ms
    ))
}

#[tauri::command]
fn desktop_test_ai(app: tauri::AppHandle) -> Result<String, String> {
    let config = load_ai_config(&app);
    if !config.enabled {
        return Err("Cloud AI is disabled.".to_string());
    }
    if config.active_model().trim().is_empty() {
        return Err("No cloud model is selected.".to_string());
    }
    let key = read_ai_key().unwrap_or_default();
    if key.trim().is_empty() && !ai::endpoint_accepts_keyless(&config) {
        return Err("No API key in Credential Manager.".to_string());
    }
    let request = AiActionRequest {
        action: AiAction::Continue,
        text: "Hello".to_string(),
        context: None,
        instruction: None,
    };
    let result = ai::execute(&config, &key, &request).map_err(|error| {
        let message = format!("Cloud test failed: {error}");
        if error.is_reportable_issue() {
            report_issue(&app, "ai.request_failed", "error", &message, "ai", "");
        }
        message
    })?;
    if result.text.trim().is_empty() {
        let message = format!("{} returned an empty assistant message.", result.model);
        return Err(message);
    }
    Ok(format!(
        "{} replied in {} ms ({} chars)",
        result.model,
        result.latency_ms,
        result.text.chars().count()
    ))
}

const MAX_PERSISTED_ISSUES: usize = 200;
const ISSUE_REPORTS_FILE: &str = "lekhok-issue-reports.json";

fn diagnostics_issues_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join("lekhok-diagnostics.jsonl"))
}

fn issue_reports_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join(ISSUE_REPORTS_FILE))
}

/// Metadata-only issue ring persisted for later explicit issue reports. It
/// never contains field text, titles, URLs, paths, tokens or model output.
fn persist_desktop_issue(app: &tauri::AppHandle, issue: &DesktopIssue) {
    let Some(dir) = app.path().app_data_dir().ok() else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let Some(path) = diagnostics_issues_path(app) else {
        return;
    };
    let mut lines: Vec<String> = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(str::to_string)
        .collect();
    if let Ok(encoded) = serde_json::to_string(&normalize_issue(issue.clone())) {
        lines.push(encoded);
    }
    if lines.len() > MAX_PERSISTED_ISSUES {
        let keep_from = lines.len() - MAX_PERSISTED_ISSUES;
        lines.drain(..keep_from);
    }
    let temp = path.with_extension("jsonl.tmp");
    if std::fs::write(&temp, format!("{}\n", lines.join("\n"))).is_ok() {
        let _ = std::fs::rename(&temp, &path);
    }
}

fn read_persisted_issues(app: &tauri::AppHandle) -> Vec<DesktopIssue> {
    let Some(path) = diagnostics_issues_path(app) else {
        return Vec::new();
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut issues: Vec<DesktopIssue> = text
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<DesktopIssue>(line).ok())
        .map(normalize_issue)
        .filter(|issue| issue_is_actionable(&issue.severity, &issue.action))
        .collect();
    issues.truncate(MAX_PERSISTED_ISSUES);
    issues
}

fn merged_issues(app: &tauri::AppHandle) -> Vec<DesktopIssue> {
    let mut by_id: BTreeMap<String, DesktopIssue> = BTreeMap::new();
    for issue in read_persisted_issues(app) {
        by_id.insert(issue.id.clone(), issue);
    }
    if let Ok(list) = ISSUES.lock() {
        for issue in list.iter().cloned() {
            let issue = normalize_issue(issue);
            if issue_is_actionable(&issue.severity, &issue.action) {
                by_id.insert(issue.id.clone(), issue);
            }
        }
    }
    let mut issues: Vec<DesktopIssue> = by_id.into_values().collect();
    issues.sort_by(|a, b| b.at_unix.cmp(&a.at_unix).then_with(|| b.id.cmp(&a.id)));
    issues.truncate(MAX_PERSISTED_ISSUES);
    issues
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct IssueReportRecord {
    number: u64,
    url: String,
    sent_at_unix: u64,
}

fn read_issue_reports(app: &tauri::AppHandle) -> BTreeMap<String, IssueReportRecord> {
    let Some(path) = issue_reports_path(app) else {
        return BTreeMap::new();
    };
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_issue_reports(
    app: &tauri::AppHandle,
    reports: &BTreeMap<String, IssueReportRecord>,
) -> Result<(), String> {
    let path = issue_reports_path(app).ok_or_else(|| "App data folder unavailable.".to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Could not prepare issue report state: {error}"))?;
    }
    let text = serde_json::to_string_pretty(reports).map_err(|error| error.to_string())?;
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, text)
        .map_err(|error| format!("Could not save issue report state: {error}"))?;
    std::fs::rename(&temp, &path)
        .map_err(|error| format!("Could not save issue report state: {error}"))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LocalIssueView {
    id: String,
    code: String,
    severity: String,
    message: String,
    action: String,
    app_id: String,
    at_unix: u64,
    sent: bool,
    github_number: Option<u64>,
    github_url: Option<String>,
    sent_at_unix: Option<u64>,
}

impl LocalIssueView {
    fn from_issue(issue: &DesktopIssue, record: Option<&IssueReportRecord>) -> Self {
        Self {
            id: issue.id.clone(),
            code: issue.code.clone(),
            severity: issue.severity.clone(),
            message: issue.message.clone(),
            action: issue.action.clone(),
            app_id: issue.app_id.clone(),
            at_unix: issue.at_unix,
            sent: record.is_some(),
            github_number: record.map(|record| record.number),
            github_url: record.map(|record| record.url.clone()),
            sent_at_unix: record.map(|record| record.sent_at_unix),
        }
    }
}

#[tauri::command]
fn issues_local_list(app: tauri::AppHandle) -> Vec<LocalIssueView> {
    let reports = read_issue_reports(&app);
    merged_issues(&app)
        .iter()
        .map(|issue| LocalIssueView::from_issue(issue, reports.get(&issue.id)))
        .collect()
}

#[tauri::command]
fn desktop_clear_issues(app: tauri::AppHandle) {
    if let Ok(mut list) = ISSUES.lock() {
        list.clear();
    }
    if let Ok(mut last) = ISSUE_LAST.lock() {
        last.clear();
    }
    if let Some(path) = diagnostics_issues_path(&app) {
        let _ = std::fs::remove_file(path);
    }
    if let Some(path) = issue_reports_path(&app) {
        let _ = std::fs::remove_file(path);
    }
}

#[tauri::command]
fn issue_toast_close(app: tauri::AppHandle) {
    ISSUE_TOAST_BUSY.store(false, Ordering::SeqCst);
    if let Some(window) = app.get_webview_window("issue-toast") {
        let _ = window.hide();
    }
}

#[tauri::command]
fn issue_toast_busy(busy: bool) {
    ISSUE_TOAST_BUSY.store(busy, Ordering::SeqCst);
}

#[tauri::command]
fn github_token_status() -> issue_report::GitHubTokenStatus {
    issue_report::token_status()
}

#[tauri::command]
fn github_token_save(token: String) -> Result<issue_report::GitHubTokenStatus, String> {
    issue_report::save_token(&token)?;
    Ok(issue_report::token_status())
}

#[tauri::command]
fn github_token_remove() -> Result<issue_report::GitHubTokenStatus, String> {
    issue_report::clear_token()?;
    Ok(issue_report::token_status())
}

#[tauri::command]
async fn github_token_test() -> Result<issue_report::GitHubTestResult, String> {
    tauri::async_runtime::spawn_blocking(issue_report::test_github_connection)
        .await
        .map_err(|error| format!("GitHub test task failed: {error}"))?
}

#[tauri::command]
async fn github_issues_list() -> Result<Vec<issue_report::GitHubIssueItem>, String> {
    tauri::async_runtime::spawn_blocking(issue_report::list_github_issues)
        .await
        .map_err(|error| format!("GitHub issues task failed: {error}"))?
}

#[tauri::command]
fn github_issue_open(number: u64) -> Result<(), String> {
    if number == 0 {
        return Err("Invalid GitHub issue number.".into());
    }
    backup::open_external_url(&issue_report::issue_url(number))
}

fn report_context(app: &tauri::AppHandle) -> issue_report::ReportContext {
    let settings = app
        .try_state::<DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| settings.clone())
        })
        .unwrap_or_default();
    issue_report::ReportContext {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        build: if cfg!(debug_assertions) {
            "debug".to_string()
        } else {
            "release".to_string()
        },
        generated_at_unix: unix_now(),
        flags: issue_report::ReportFlags {
            assist_enabled: settings.assist_enabled,
            floating_ai_enabled: settings.floating_ai_enabled,
            assist_incognito: settings.assist_incognito,
            assist_learning: settings.assist_learning,
            use_proxy: settings.use_proxy,
            auto_update: settings.auto_update,
        },
    }
}

fn report_issue_payload(issue: &DesktopIssue) -> issue_report::ReportIssue {
    issue_report::ReportIssue {
        id: issue.id.clone(),
        code: issue.code.clone(),
        severity: issue.severity.clone(),
        action: issue.action.clone(),
        app_id: issue.app_id.clone(),
        at_unix: issue.at_unix,
        message: issue.message.clone(),
        app_version: issue.app_version.clone(),
        build: issue.build.clone(),
    }
}

/// Directly create one metadata-only GitHub issue after an explicit Report /
/// Report Now action. The sent status is stored only after GitHub returns the
/// created issue number.
#[tauri::command]
async fn issue_report_now(
    app: tauri::AppHandle,
    issue_id: String,
) -> Result<LocalIssueView, String> {
    let issue_id = issue_id.trim().to_string();
    if issue_id.is_empty() {
        return Err("Missing issue id.".into());
    }
    let issue = merged_issues(&app)
        .into_iter()
        .find(|issue| issue.id == issue_id)
        .ok_or_else(|| "That issue is no longer available. Refresh the list.".to_string())?;
    if !issue_is_actionable(&issue.severity, &issue.action) {
        return Err("Informational notices cannot be reported as issues.".to_string());
    }
    let reports = read_issue_reports(&app);
    if let Some(record) = reports.get(&issue.id) {
        return Ok(LocalIssueView::from_issue(&issue, Some(record)));
    }
    let token = issue_report::load_token().ok_or_else(|| {
        "Connect a GitHub token in Settings -> Issues before reporting.".to_string()
    })?;
    let draft =
        issue_report::build_issue_report(&report_context(&app), &report_issue_payload(&issue));
    let posted = tauri::async_runtime::spawn_blocking(move || {
        issue_report::create_github_issue(&token, &draft)
    })
    .await
    .map_err(|error| format!("GitHub report task failed: {error}"))??;
    let mut reports = read_issue_reports(&app);
    let record = IssueReportRecord {
        number: posted.number,
        url: posted.url,
        sent_at_unix: unix_now(),
    };
    reports.insert(issue.id.clone(), record.clone());
    save_issue_reports(&app, &reports)?;
    Ok(LocalIssueView::from_issue(&issue, Some(&record)))
}

#[tauri::command]
fn desktop_startup_status() -> StartupStatus {
    read_startup_status()
}

#[tauri::command]
fn desktop_repair_startup() -> Result<StartupStatus, String> {
    apply_startup(true)
}

#[tauri::command]
fn desktop_open_settings(app: tauri::AppHandle, section: String) -> Result<(), String> {
    apply_window_mode(&app, "full")?;
    let _ = app.emit("lekhok-open-settings", section);
    Ok(())
}

#[tauri::command]
fn desktop_quit(app: tauri::AppHandle) {
    keyboard_input::shutdown(&app);
    QUITTING.store(true, Ordering::SeqCst);
    app.exit(0);
}

// --- System-wide text entry -------------------------------------------------
// The bar composes text locally (with on-device suggestions and ghost text),
// then types it into the application that was in front before the bar opened.
// No other application's content is read, and nothing is injected unless the
// user explicitly presses Send.

#[cfg(windows)]
pub(crate) fn send_unicode(text: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
    };

    if text.is_empty() {
        return Ok(());
    }

    // Send one character at a time. A single giant batch overflows RichEdit's
    // input queue (Notepad 11 kept only the first word of a sentence), while a
    // short gap lets the host process every down/up pair in order.
    for unit in text.encode_utf16() {
        let mut down: INPUT = unsafe { std::mem::zeroed() };
        down.r#type = INPUT_KEYBOARD;
        down.Anonymous.ki = KEYBDINPUT {
            wVk: 0,
            wScan: unit,
            dwFlags: KEYEVENTF_UNICODE,
            time: 0,
            dwExtraInfo: 0,
        };
        let mut up: INPUT = unsafe { std::mem::zeroed() };
        up.r#type = INPUT_KEYBOARD;
        up.Anonymous.ki = KEYBDINPUT {
            wVk: 0,
            wScan: unit,
            dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
            time: 0,
            dwExtraInfo: 0,
        };
        let pair = [down, up];
        let mut sent = 0usize;
        while sent < pair.len() {
            let remaining = &pair[sent..];
            let count = unsafe {
                SendInput(
                    remaining.len() as u32,
                    remaining.as_ptr(),
                    std::mem::size_of::<INPUT>() as i32,
                )
            } as usize;
            if count == 0 {
                return Err("Windows refused the synthetic keystrokes.".to_string());
            }
            sent += count;
        }
        std::thread::sleep(Duration::from_millis(12));
    }
    Ok(())
}

#[cfg(not(windows))]
pub(crate) fn send_unicode(_text: &str) -> Result<(), String> {
    Err("Sending text to another app is implemented on Windows only.".to_string())
}

/// Send Ctrl+V through `SendInput`. Used only after the accepted text is placed
/// on the clipboard for a long paste.
#[cfg(windows)]
pub(crate) fn send_paste() -> Result<(), String> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL, VK_V,
    };

    let send = |vk: u16, flags: u32| -> bool {
        let mut event: INPUT = unsafe { std::mem::zeroed() };
        event.r#type = INPUT_KEYBOARD;
        event.Anonymous.ki = KEYBDINPUT {
            wVk: vk,
            wScan: 0,
            dwFlags: flags,
            time: 0,
            dwExtraInfo: 0,
        };
        let sent = unsafe { SendInput(1, &event, std::mem::size_of::<INPUT>() as i32) };
        sent != 0
    };
    // Separate events with a short gap: some editors miss a Ctrl+V when all
    // four transitions arrive in one batch.
    if !send(VK_CONTROL, 0) {
        return Err("Windows refused the paste keystroke.".to_string());
    }
    std::thread::sleep(std::time::Duration::from_millis(15));
    if !send(VK_V, 0) {
        let _ = send(VK_CONTROL, KEYEVENTF_KEYUP);
        return Err("Windows refused the paste keystroke.".to_string());
    }
    std::thread::sleep(std::time::Duration::from_millis(25));
    let _ = send(VK_V, KEYEVENTF_KEYUP);
    std::thread::sleep(std::time::Duration::from_millis(10));
    let _ = send(VK_CONTROL, KEYEVENTF_KEYUP);
    Ok(())
}

#[cfg(not(windows))]
pub(crate) fn send_paste() -> Result<(), String> {
    Err("Paste is implemented on Windows only.".to_string())
}

/// Begin a native window drag from the floating bar's grab areas. Called from
/// the UI because plain drag regions are unreliable over the bar's controls.
#[tauri::command]
fn desktop_start_drag(window: tauri::WebviewWindow) -> Result<(), String> {
    // A drag starts from the expanded toolbar; finish the expanded bounds
    // first so the native move loop starts from the full left-anchored window
    // instead of a pending collapsed rect.
    let _ = resize_bar_window(&window, true);
    window.start_dragging().map_err(|error| error.to_string())
}

/// Bring back the document that was in front before the floating bar opened.
/// Used before typing into another app, both when sending bar text and when a
/// voice sentence is finished.
pub(crate) fn focus_previous_app() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::GetCurrentProcessId;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, GetWindow, GetWindowThreadProcessId, IsWindow, IsWindowVisible,
            SetForegroundWindow, GW_HWNDNEXT,
        };

        unsafe {
            let own = GetCurrentProcessId();
            let foreground = GetForegroundWindow();
            let mut target: *mut core::ffi::c_void = core::ptr::null_mut();
            if !foreground.is_null() {
                let mut pid = 0u32;
                GetWindowThreadProcessId(foreground, &mut pid);
                if pid != 0 && pid != own {
                    target = foreground;
                } else if pid == own {
                    // The floating bar or another Lekhok window is in front:
                    // hand focus to the first visible top-level window
                    // underneath it rather than typing into Lekhok.
                    let mut next = GetWindow(foreground, GW_HWNDNEXT);
                    while !next.is_null() {
                        let mut next_pid = 0u32;
                        GetWindowThreadProcessId(next, &mut next_pid);
                        if IsWindowVisible(next) != 0 && next_pid != 0 && next_pid != own {
                            target = next;
                            break;
                        }
                        next = GetWindow(next, GW_HWNDNEXT);
                    }
                }
            }
            if target.is_null() {
                let previous = PREVIOUS_FOREGROUND.load(Ordering::SeqCst) as *mut core::ffi::c_void;
                if !previous.is_null() && IsWindow(previous) != 0 && IsWindowVisible(previous) != 0
                {
                    let mut previous_pid = 0u32;
                    GetWindowThreadProcessId(previous, &mut previous_pid);
                    if previous_pid != 0 && previous_pid != own {
                        target = previous;
                    }
                }
            }
            if !target.is_null() && target != foreground {
                SetForegroundWindow(target);
            }
        }
    }

    // Give Windows a moment to hand focus back before typing into it.
    std::thread::sleep(Duration::from_millis(160));
}

#[tauri::command]
fn desktop_insert_text(text: String) -> Result<(), String> {
    if text.is_empty() {
        return Ok(());
    }
    focus_previous_app();
    send_unicode(&text)
}

fn keyboard_window(app: &tauri::AppHandle) -> Result<tauri::WebviewWindow, String> {
    if let Some(window) = app.get_webview_window("lekhok-keyboard") {
        return Ok(window);
    }
    let window = tauri::WebviewWindowBuilder::new(
        app,
        "lekhok-keyboard",
        tauri::WebviewUrl::App("keyboard.html".into()),
    )
    .title("Lekhok Keyboard")
    .inner_size(768.0, 356.0)
    .resizable(false)
    .maximizable(false)
    .minimizable(false)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .focused(false)
    .visible(false)
    .build()
    .map_err(|error| error.to_string())?;
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        };
        let hwnd = window.hwnd().map_err(|error| error.to_string())?;
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            style | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize,
        );
    }
    Ok(window)
}

/// Show the keyboard with raw Win32 `SW_SHOWNOACTIVATE` so clicking its keys
/// never activates the webview or takes focus from the app being typed into.
fn keyboard_show(window: &tauri::WebviewWindow) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};
        if let Ok(hwnd) = window.hwnd() {
            let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
            return Ok(());
        }
    }
    window.show().map_err(|error| error.to_string())
}

fn keyboard_hide(window: &tauri::WebviewWindow) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
        if let Ok(hwnd) = window.hwnd() {
            let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
            return Ok(());
        }
    }
    window.hide().map_err(|error| error.to_string())
}

/// The keyboard is non-activating, so the foreground window should remain the
/// app the writer chose. Never walk under Lekhok's own windows or steal focus:
/// if our process is in front, tell the writer to click a text app first.
#[cfg(windows)]
fn keyboard_ensure_external_target(app: &tauri::AppHandle) -> Result<(), String> {
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId, IsWindow, IsWindowVisible,
        SetForegroundWindow,
    };
    let keyboard_hwnd = app
        .get_webview_window("lekhok-keyboard")
        .and_then(|window| window.hwnd().ok())
        .map(|hwnd| hwnd.0 as isize)
        .unwrap_or(0);
    let has_external_foreground = || -> bool {
        let foreground = unsafe { GetForegroundWindow() };
        if foreground.is_null() {
            return false;
        }
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(foreground, &mut pid);
        }
        pid != 0 && pid != unsafe { GetCurrentProcessId() }
    };
    if has_external_foreground() {
        return Ok(());
    }
    let foreground = unsafe { GetForegroundWindow() };
    if !foreground.is_null() && foreground as isize == keyboard_hwnd {
        let previous = PREVIOUS_FOREGROUND.load(Ordering::SeqCst);
        if previous != 0 && previous != keyboard_hwnd {
            unsafe {
                let target = previous as *mut core::ffi::c_void;
                if IsWindow(target) != 0 && IsWindowVisible(target) != 0 {
                    SetForegroundWindow(target);
                }
            }
            std::thread::sleep(Duration::from_millis(90));
            if has_external_foreground() {
                return Ok(());
            }
        }
    }
    Err("Click a text app first; Lekhok Keyboard types into the focused app.".to_string())
}

#[tauri::command]
async fn keyboard_open(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Threading::GetCurrentProcessId;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, GetWindowThreadProcessId,
        };
        let foreground = GetForegroundWindow();
        if !foreground.is_null() {
            let mut pid = 0u32;
            GetWindowThreadProcessId(foreground, &mut pid);
            if pid != 0 && pid != GetCurrentProcessId() {
                PREVIOUS_FOREGROUND.store(foreground as isize, Ordering::SeqCst);
            }
        }
    }
    let window = keyboard_window(&app)?;
    if let Ok(Some(monitor)) = window
        .current_monitor()
        .or_else(|_| window.primary_monitor())
    {
        let scale = window.scale_factor().unwrap_or(1.0);
        let work = monitor.work_area();
        let width = (768.0 * scale) as i32;
        let height = (356.0 * scale) as i32;
        let x = work.position.x + (work.size.width as i32 - width) / 2;
        let y = work.position.y + work.size.height as i32 - height - (64.0 * scale) as i32;
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    }
    keyboard_show(&window)?;
    let _ = window.set_always_on_top(true);
    sync_keyboard_input_layout(&app);
    let _ = app.emit("lekhok-keyboard-show", ());
    Ok(())
}

#[tauri::command]
fn keyboard_close(app: tauri::AppHandle) -> Result<(), String> {
    keyboard_input::cancel(&app);
    if let Some(window) = app.get_webview_window("lekhok-keyboard") {
        keyboard_hide(&window)?;
        let _ = app.emit("lekhok-keyboard-hide", ());
    }
    sync_keyboard_input_layout(&app);
    Ok(())
}

pub(crate) fn insert_keyboard_text_to_target(
    app: &tauri::AppHandle,
    text: &str,
) -> Result<(), String> {
    if text.is_empty() {
        return Ok(());
    }
    #[cfg(windows)]
    {
        keyboard_ensure_external_target(app)?;
        assist::keyboard_target_allowed(app)?;
    }
    #[cfg(not(windows))]
    let _ = app;
    send_unicode(text)
}

#[tauri::command]
fn keyboard_insert_text(app: tauri::AppHandle, text: String) -> Result<(), String> {
    keyboard_input::cancel(&app);
    insert_keyboard_text_to_target(&app, &text)
}

pub(crate) fn insert_keyboard_key_to_target(
    app: &tauri::AppHandle,
    key: &str,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_BACK, VK_RETURN,
            VK_TAB,
        };
        let vk = match key {
            "Backspace" => VK_BACK,
            "Enter" => VK_RETURN,
            "Tab" => VK_TAB,
            _ => return Err(format!("Unsupported keyboard key: {key}")),
        };
        keyboard_ensure_external_target(app)?;
        assist::keyboard_target_allowed(app)?;
        let mut down: INPUT = unsafe { std::mem::zeroed() };
        down.r#type = INPUT_KEYBOARD;
        down.Anonymous.ki = KEYBDINPUT {
            wVk: vk,
            wScan: 0,
            dwFlags: 0,
            time: 0,
            dwExtraInfo: 0,
        };
        let mut up: INPUT = unsafe { std::mem::zeroed() };
        up.r#type = INPUT_KEYBOARD;
        up.Anonymous.ki = KEYBDINPUT {
            wVk: vk,
            wScan: 0,
            dwFlags: KEYEVENTF_KEYUP,
            time: 0,
            dwExtraInfo: 0,
        };
        let pair = [down, up];
        let sent = unsafe {
            SendInput(
                pair.len() as u32,
                pair.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            )
        };
        if sent == 0 {
            return Err("Windows refused the synthetic key press.".to_string());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (app, key);
        Err("Keyboard sending is implemented on Windows only.".to_string())
    }
}

#[tauri::command]
fn keyboard_insert_key(app: tauri::AppHandle, key: String) -> Result<(), String> {
    keyboard_input::cancel(&app);
    insert_keyboard_key_to_target(&app, &key)
}

#[tauri::command]
fn keyboard_physical_reset(app: tauri::AppHandle) {
    keyboard_input::cancel(&app);
}

#[tauri::command]
fn keyboard_physical_active() -> bool {
    keyboard_input::is_active()
}

// --- Verified local model packs (.lekhokmodel) ------------------------------
// This runtime is separate from Ollama. Packs are user-supplied and unsigned;
// SHA-256/size/schema/RAM checks are integrity checks, not authentication.

#[tauri::command]
fn model_catalog(state: State<'_, Arc<local_model::LocalModelRuntime>>) -> serde_json::Value {
    let total_ram = local_model::total_ram_mb().unwrap_or(0);
    let recommended = local_model::recommended_catalog_model(total_ram).id.clone();
    let packs = state
        .status()
        .map(|status| status.packs)
        .unwrap_or_default();
    let models: Vec<serde_json::Value> = local_model::catalog()
        .models
        .iter()
        .map(|entry| {
            let pack = packs.iter().find(|pack| pack.manifest.id == entry.id);
            serde_json::json!({
                "id": &entry.id,
                "name": &entry.name,
                "family": &entry.family,
                "promptFormat": &entry.prompt_format,
                "license": &entry.license,
                "licenseUrl": &entry.license_url,
                "parameters": &entry.parameters,
                "quantization": &entry.quantization,
                "quantizedMb": entry.quantized_mb,
                "minRamMb": entry.min_ram_mb,
                "languages": &entry.languages,
                "capabilities": &entry.capabilities,
                "notes": &entry.notes,
                "bytes": entry.bytes,
                "recommended": entry.id == recommended,
                "installed": pack.is_some(),
                "active": pack.map(|pack| pack.active).unwrap_or(false),
                "status": pack.map(|pack| pack.status),
            })
        })
        .collect();
    serde_json::json!({
        "totalRamMb": total_ram,
        "recommended": recommended,
        "models": models,
    })
}

#[tauri::command]
fn model_catalog_install(
    app: tauri::AppHandle,
    state: State<'_, Arc<local_model::LocalModelRuntime>>,
    id: String,
) -> Result<(), String> {
    let runtime = Arc::clone(state.inner());
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(error) = runtime.install_catalog(&app, &id) {
            if matches!(error, local_model::ModelPackError::Cancelled) {
                let _ = app.emit(
                    "lekhok-model-download",
                    serde_json::json!({
                        "id": id,
                        "phase": "cancelled",
                    }),
                );
                return;
            }
            let _ = app.emit(
                "lekhok-model-download",
                serde_json::json!({
                    "id": id,
                    "phase": "error",
                    "message": error.to_string(),
                }),
            );
        }
    });
    Ok(())
}

#[tauri::command]
fn model_catalog_cancel(state: State<'_, Arc<local_model::LocalModelRuntime>>) -> bool {
    state.cancel_catalog_install()
}

#[tauri::command]
fn local_model_status(
    state: State<'_, Arc<local_model::LocalModelRuntime>>,
) -> Result<local_model::LocalModelStatus, String> {
    state.status().map_err(|error| error.to_string())
}

#[tauri::command]
fn local_model_select(
    state: State<'_, Arc<local_model::LocalModelRuntime>>,
    id: String,
    version: String,
) -> Result<local_model::LocalModelStatus, String> {
    state
        .select(&id, &version)
        .map_err(|error| error.to_string())?;
    state.status().map_err(|error| error.to_string())
}

#[tauri::command]
fn local_model_remove(
    state: State<'_, Arc<local_model::LocalModelRuntime>>,
    id: String,
    version: String,
) -> Result<local_model::LocalModelStatus, String> {
    state
        .remove(&id, &version)
        .map_err(|error| error.to_string())?;
    state.status().map_err(|error| error.to_string())
}

#[tauri::command]
fn local_model_unload(state: State<'_, Arc<local_model::LocalModelRuntime>>) {
    state.unload();
}

// --- Free on-device models -------------------------------------------------
// Ollama is the runtime: it is free, runs these open models on the CPU, and
// serves an OpenAI-compatible endpoint on localhost. Lekhok only ever asks it
// to pull a model the user picked from this curated list, so no arbitrary
// command can be smuggled through the model id.

#[derive(Debug, Clone, Copy)]
struct LocalModelSpec {
    id: &'static str,
    name: &'static str,
    size: &'static str,
    note: &'static str,
}

const LOCAL_MODELS: &[LocalModelSpec] = &[
    LocalModelSpec {
        id: "qwen2.5:0.5b",
        name: "Qwen2.5 0.5B",
        size: "~400 MB",
        note: "Fastest on CPU. Good for short rewrites, grammar and completion.",
    },
    LocalModelSpec {
        id: "llama3.2:1b",
        name: "Llama 3.2 1B",
        size: "~1.3 GB",
        note: "Small English writer with a good balance of speed and quality.",
    },
    LocalModelSpec {
        id: "qwen2.5:1.5b",
        name: "Qwen2.5 1.5B",
        size: "~1.0 GB",
        note: "Stronger multilingual output; still comfortable on a modern CPU.",
    },
    LocalModelSpec {
        id: "gemma3:1b",
        name: "Gemma 3 1B",
        size: "~800 MB",
        note: "Compact general model. English-first; Bengali is limited.",
    },
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LocalModelInfo {
    id: String,
    name: String,
    size: String,
    note: String,
    downloaded: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LocalRuntimeStatus {
    installed: bool,
    running: bool,
    path: Option<String>,
    version: Option<String>,
    models: Vec<LocalModelInfo>,
}

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn hidden_command(program: &Path) -> Command {
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn ollama_path() -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os("OLLAMA_EXE") {
        let path = PathBuf::from(explicit);
        if path.is_file() {
            return Some(path);
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let path = PathBuf::from(local)
            .join("Programs")
            .join("Ollama")
            .join("ollama.exe");
        if path.is_file() {
            return Some(path);
        }
    }
    if let Some(programs) = std::env::var_os("ProgramFiles") {
        let path = PathBuf::from(programs).join("Ollama").join("ollama.exe");
        if path.is_file() {
            return Some(path);
        }
    }
    let output = hidden_command(Path::new("where.exe"))
        .arg("ollama")
        .output()
        .ok()?;
    let first = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()?
        .trim()
        .to_string();
    if first.is_empty() {
        return None;
    }
    let path = PathBuf::from(first);
    path.is_file().then_some(path)
}

fn ollama_running() -> bool {
    let Ok(address) = "127.0.0.1:11434".parse() else {
        return false;
    };
    std::net::TcpStream::connect_timeout(&address, Duration::from_millis(250)).is_ok()
}

fn ensure_ollama_running(path: &Path) -> Result<(), String> {
    if ollama_running() {
        return Ok(());
    }
    hidden_command(path)
        .arg("serve")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("Could not start Ollama: {error}"))?;
    for _ in 0..40 {
        if ollama_running() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Err("Ollama was installed but did not start. Open Ollama once, then try again.".into())
}

fn installed_models(path: &Path) -> Vec<String> {
    let Ok(output) = hidden_command(path).arg("list").output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .skip(1)
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect()
}

#[tauri::command]
fn local_models_list() -> LocalRuntimeStatus {
    let path = ollama_path();
    let installed_names = path.as_deref().map(installed_models).unwrap_or_default();
    let version = path.as_deref().and_then(|path| {
        hidden_command(path)
            .arg("--version")
            .output()
            .ok()
            .map(|output| {
                String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string()
            })
            .filter(|line| !line.is_empty())
    });
    let models = LOCAL_MODELS
        .iter()
        .map(|model| LocalModelInfo {
            id: model.id.to_string(),
            name: model.name.to_string(),
            size: model.size.to_string(),
            note: model.note.to_string(),
            downloaded: installed_names.iter().any(|name| name == model.id),
        })
        .collect();
    LocalRuntimeStatus {
        installed: path.is_some(),
        running: path.is_some() && ollama_running(),
        path: path.map(|path| path.to_string_lossy().into_owned()),
        version,
        models,
    }
}

fn strip_ansi(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for next in chars.by_ref() {
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
                continue;
            }
        }
        output.push(character);
    }
    output
}

fn pump_model_output<R: Read>(app: &tauri::AppHandle, id: &str, mut reader: R) {
    let mut buffer = [0u8; 2048];
    let mut pending = String::new();
    loop {
        match reader.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(count) => {
                pending.push_str(&String::from_utf8_lossy(&buffer[..count]));
                while let Some(index) = pending.find(['\r', '\n']) {
                    let line = strip_ansi(pending[..index].trim());
                    pending.drain(..=index);
                    if !line.is_empty() {
                        let _ = app.emit(
                            "lekhok-model-progress",
                            serde_json::json!({ "id": id, "line": line }),
                        );
                    }
                }
            }
        }
    }
    let line = strip_ansi(pending.trim());
    if !line.is_empty() {
        let _ = app.emit(
            "lekhok-model-progress",
            serde_json::json!({ "id": id, "line": line }),
        );
    }
}

/// Download one curated model through Ollama. The command returns at once;
/// progress and completion arrive as `lekhok-model-progress` and
/// `lekhok-model-complete` events.
#[tauri::command]
fn local_model_pull(app: tauri::AppHandle, model: String) -> Result<(), String> {
    let spec = LOCAL_MODELS
        .iter()
        .find(|spec| spec.id == model)
        .ok_or_else(|| "Unknown model. Choose one from the list.".to_string())?;
    let path = ollama_path().ok_or_else(|| {
        "Ollama is not installed. Install it once, then press Check again.".to_string()
    })?;
    ensure_ollama_running(&path)?;

    let model_id = spec.id.to_string();
    std::thread::spawn(move || {
        let mut child = match hidden_command(&path)
            .arg("pull")
            .arg(&model_id)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(child) => child,
            Err(error) => {
                let _ = app.emit(
                    "lekhok-model-complete",
                    serde_json::json!({
                        "id": model_id,
                        "success": false,
                        "error": error.to_string(),
                    }),
                );
                return;
            }
        };

        let stdout_handle = child.stdout.take().map(|stdout| {
            let app = app.clone();
            let id = model_id.clone();
            std::thread::spawn(move || pump_model_output(&app, &id, stdout))
        });
        let stderr_handle = child.stderr.take().map(|stderr| {
            let app = app.clone();
            let id = model_id.clone();
            std::thread::spawn(move || pump_model_output(&app, &id, stderr))
        });
        let status = child.wait();
        if let Some(handle) = stdout_handle {
            let _ = handle.join();
        }
        if let Some(handle) = stderr_handle {
            let _ = handle.join();
        }

        let success = status.map(|status| status.success()).unwrap_or(false);
        let error = if success {
            None
        } else {
            Some("The download did not finish. Check your connection and try again.".to_string())
        };
        let _ = app.emit(
            "lekhok-model-complete",
            serde_json::json!({ "id": model_id, "success": success, "error": error }),
        );
    });
    Ok(())
}

#[tauri::command]
fn local_runtime_open_download() -> Result<(), String> {
    #[cfg(windows)]
    {
        hidden_command(Path::new("cmd.exe"))
            .args(["/C", "start", "", "https://ollama.com/download"])
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Could not open the download page: {error}"))
    }
    #[cfg(not(windows))]
    {
        Command::new("xdg-open")
            .arg("https://ollama.com/download")
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Could not open the download page: {error}"))
    }
}

fn build_info() -> String {
    format!(
        "version={}\nghost_model={}\ngoogle_oauth_client={}\ngoogle_oauth_client_secret={}\n",
        env!("CARGO_PKG_VERSION"),
        assist::ghost_model(),
        if backup::default_google_client_id().is_empty() {
            "missing"
        } else {
            "builtin"
        },
        if backup::has_builtin_google_client_secret() {
            "embedded"
        } else {
            "missing"
        }
    )
}

fn main() {
    // Release smoke test: prove which ghost model and OAuth defaults are
    // compiled into this binary without starting Tauri or touching a window.
    // LLVM can split a short string literal across instructions, so a byte
    // scan of the exe is not reliable; this reports the values the code uses.
    if std::env::args().any(|arg| arg == "--build-info") {
        let info = build_info();
        let path = std::env::var_os("LEKHOK_BUILD_INFO")
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join("lekhok-build-info.txt"));
        let _ = std::fs::write(path, info);
        return;
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        return;
                    }
                    let Some(action) = shortcuts::global_action_for(*shortcut) else {
                        return;
                    };
                    match action.as_str() {
                        "global.language" => cycle_language(app),
                        "global.layout" => cycle_bengali_layout(app),
                        "global.force" => assist::queue_force_suggest(app),
                        "global.pause_ghost" => toggle_assist(app),
                        "global.review_line" => assist::force_review(app),
                        "global.ai_assist" => open_ai_assist(app),
                        "global.caret_menu" => assist::toggle_caret_menu(app),
                        "global.grammar_check" => trigger_inline_check(app, "grammar"),
                        "global.typo_check" => trigger_inline_check(app, "typo"),
                        "global.meaning" => trigger_meaning_shortcut(app),
                        "global.toggle_bar" => {
                            if bar_window_is_visible(app) {
                                let _ = hide_bar_window(app);
                            } else {
                                let _ = show_bar_window(app);
                            }
                        }
                        _ => {}
                    }
                })
                .build(),
        )
        .setup(|app| {
            let setup_started = Instant::now();
            if let Some(window) = app.get_webview_window("main") {
                clamp_window_to_work_area(&window);
            }
            let profile_path = app
                .path()
                .app_data_dir()
                .ok()
                .map(|dir| dir.join("lekhok-profile.json"));
            if let Some(app_data) = app.path().app_data_dir().ok() {
                let bundled_runtime = app
                    .path()
                    .resource_dir()
                    .ok()
                    .and_then(|dir| local_model::resolve_bundled_runtime(&dir))
                    .or_else(|| {
                        std::env::current_exe().ok().and_then(|exe| {
                            exe.parent().and_then(local_model::resolve_bundled_runtime)
                        })
                    });
                let runtime = Arc::new(local_model::LocalModelRuntime::with_bundled_runtime(
                    app_data,
                    bundled_runtime,
                ));
                runtime.start_idle_monitor();
                app.manage(runtime);
            }
            let mut settings = load_desktop_settings(app.handle());
            google_translate::cleanup_legacy_credentials(app.handle());
            apply_proxy(&settings);
            let initial_warnings = shortcuts::apply_shortcuts(app.handle(), &mut settings)?;
            if !initial_warnings.is_empty() {
                remember_shortcut_warning(initial_warnings.join(" "));
            }
            assist::bind_keys(
                &settings.accept_key,
                &settings.word_key,
                &settings.dismiss_key,
                &settings.cycle_key,
                &settings.force_key,
            );
            assist::set_window_context(settings.assist_window_context);
            if let Some(runtime) = app.try_state::<Arc<local_model::LocalModelRuntime>>() {
                runtime.set_gpu_enabled(settings.gpu_offload);
            }

            let profile_started = Instant::now();
            let mut engine = engine_with_profile(profile_path);
            let mut preferences = engine.preferences().clone();
            preferences.language = language_from(&settings.suggestion_language);
            engine.set_preferences(preferences);
            sync_app_gate(&mut engine, &settings);
            app.manage(AppState {
                engine: Mutex::new(engine),
                paint: PaintState::default(),
            });
            assist::trace(format!(
                "startup profile_ms={}",
                profile_started.elapsed().as_millis()
            ));

            // Keep the login item in step with the saved preference and repair
            // a missing/quoted-path-broken value after installs or updates.
            if settings.start_with_windows {
                if let Err(error) = apply_startup(true) {
                    report_issue(
                        app.handle(),
                        "startup.register",
                        "warning",
                        &format!("Start with Windows could not be enabled: {error}"),
                        "startup",
                        "",
                    );
                }
            } else if read_startup_status().registered {
                let _ = apply_startup(false);
            }

            app.manage(DesktopState {
                settings: Mutex::new(settings.clone()),
            });
            let backup_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("lekhok-backup"));
            let _ = std::fs::create_dir_all(&backup_dir);
            let backup_state = Arc::new(BackupState::new(backup_dir));
            if settings.drive_auto_sync && settings.drive_remember_passphrase {
                if let Some(passphrase) = backup::load_sync_passphrase() {
                    backup_state.set_passphrase(Some(&passphrase));
                }
            }
            app.manage(backup_state.clone());
            let dictionary_state = dictionary::DictionaryState::new();
            let dictionary_started = Instant::now();
            dictionary_state.load_existing(app.handle());
            assist::trace(format!(
                "startup dictionary_ms={}",
                dictionary_started.elapsed().as_millis()
            ));
            app.manage(dictionary_state);
            learning::start(app.handle().clone());
            build_tray(app.handle())?;

            // The ghost-suggestion overlay is created once and stays hidden.
            // Its reader thread only runs while the user enables assist.
            if let Err(error) = assist::create_window(app.handle()) {
                eprintln!("assist window unavailable: {error}");
            }
            if let Err(error) = assist::create_caret_menu(app.handle()) {
                eprintln!("caret menu unavailable: {error}");
            }
            if let Err(error) = create_meaning_popup(app.handle()) {
                eprintln!("meaning popup unavailable: {error}");
            }
            if let Err(error) = compose_overlay::create_window(app.handle()) {
                eprintln!("compose overlay unavailable: {error}");
            }
            assist::start(app.handle());
            assist::start_caret_icon(app.handle());
            updater::start_auto_update_loop(app.handle().clone());
            spawn_backup_auto_sync(app.handle().clone(), backup_state);
            assist::trace(format!(
                "startup setup_ms={}",
                setup_started.elapsed().as_millis()
            ));

            // All global shortcuts, including formerly fixed chords, are
            // registered from the dedicated catalog above.
            // `--updated` is passed by the update helper so the restarted app
            // shows its window even when Start minimized is enabled.
            let updated_launch = std::env::args().any(|argument| argument == "--updated");
            // A due Setup Helper always opens the window even when startup is
            // configured to hide in the tray.
            let started_minimized = !updated_launch
                && !setup_helper_due(&settings)
                && (settings.start_minimized
                    || std::env::args().any(|argument| argument == "--minimized"));
            // The floating bar is its own always-on-top window and is shown
            // from startup even when the main window starts hidden in the tray.
            if let Err(error) = show_bar_window(app.handle()) {
                eprintln!("floating bar unavailable: {error}");
            }
            if !started_minimized {
                if let Some(window) = app.get_webview_window("main") {
                    window.show()?;
                    window.set_focus()?;
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if !QUITTING.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.hide();
                    sync_keyboard_input_layout(window.app_handle());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            predict,
            inline_corrections,
            record_correction,
            inline_ai_grammar,
            inline_ai_assist,
            dictionary_status,
            dictionary_catalog,
            dictionary_open_release,
            open_developer_link,
            dictionary_pick,
            dictionary_install,
            dictionary_download_install,
            dictionary_reverify,
            dictionary_remove,
            dictionary_lookup,
            meaning_lookup_cancel,
            dictionary_ai_explain,
            meaning_popup_state,
            shared_dictionary_status,
            shared_dictionary_sync,
            shared_dictionary_open_release,
            shared_dictionary_suggest,
            shared_dictionary_suggestions,
            shared_dictionary_suggestions_clear,
            shared_dictionary_suggestions_export,
            meaning_popup_close,
            learned_data_snapshot,
            learned_word_update,
            learned_word_remove,
            learned_phrase_update,
            learned_phrase_remove,
            learned_correction_update,
            learned_correction_remove,
            learned_data_clear,
            learned_data_repair_preview,
            learned_data_repair_apply,
            learned_data_repair_restore,
            accept,
            observe,
            record_keystroke,
            set_preferences,
            pause,
            resume,
            forget,
            status,
            record_paint,
            paint_metrics,
            ai_get_config,
            ai_save_config,
            ai_clear_key,
            ai_list_models,
            ai_run,
            local_model::local_model_pick,
            local_model::local_model_install,
            local_model::local_model_run,
            model_catalog,
            model_catalog_install,
            model_catalog_cancel,
            local_model_status,
            local_model_select,
            local_model_remove,
            local_model_unload,
            local_models_list,
            local_model_pull,
            local_runtime_open_download,
            disabled_apps,
            enabled_apps,
            suggest_all_apps,
            set_suggest_all_apps,
            set_app_enabled,
            clean_learned_words,
            set_ghost_mode,
            assist_detected_apps,
            assist_current_context,
            assist_diagnostics,
            assist_preview_context,
            assist_metrics,
            assist_metrics_reset,
            caret_run,
            caret_apply,
            caret_copy,
            caret_menu_context,
            caret_menu_list_open,
            caret_menu_prompt_editing,
            caret_close,
            desktop_get_settings,
            desktop_save_settings,
            desktop_set_setup_helper_state,
            desktop_set_local_ai_source,
            desktop_test_proxy,
            desktop_test_ai,
            updater::desktop_update_state,
            updater::desktop_update_now,
            updater::desktop_update_auto,
            desktop_clear_issues,
            issue_toast_close,
            issue_toast_busy,
            issues_local_list,
            issue_report_now,
            github_token_status,
            github_token_save,
            github_token_remove,
            github_token_test,
            github_issues_list,
            github_issue_open,
            desktop_startup_status,
            desktop_repair_startup,
            backup_status,
            backup_export,
            backup_import,
            backup_lock,
            drive_connect,
            drive_disconnect,
            drive_confirm_folder,
            drive_check_folder,
            drive_sync_now,
            drive_backup,
            drive_restore,
            open_google_api_disclosure,
            desktop_open_settings,
            desktop_shortcut_state,
            desktop_shortcut_catalog,
            desktop_take_shortcut_warning,
            desktop_transliterate,
            desktop_bengali_convert,
            desktop_bengali_render,
            desktop_bengali_layout,
            desktop_bengali_compose,
            desktop_auto_layout,
            desktop_set_window_mode,
            desktop_set_bar_language,
            desktop_set_bar_expanded,
            desktop_toggle_caret_menu,
            desktop_caret_menu_visible,
            desktop_quit,
            desktop_start_drag,
            desktop_insert_text,
            keyboard_open,
            keyboard_close,
            keyboard_insert_text,
            keyboard_insert_key,
            keyboard_physical_reset,
            keyboard_physical_active,
            compose_overlay::compose_overlay_payload,
            voice::desktop_voice_start,
            voice::desktop_voice_stop
        ])
        .run(tauri::generate_context!())
        .expect("error while running Lekhok");
}

#[cfg(test)]
mod shortcut_tests {
    use super::*;

    #[test]
    fn force_shortcut_accepts_default_and_rejects_reserved() {
        assert!(parse_force_shortcut("Ctrl+Alt+G").is_ok());
        assert!(parse_force_shortcut("Ctrl+Space").is_ok());
        assert!(parse_force_shortcut("Ctrl+Alt+H").is_ok());
        assert!(parse_force_shortcut("Ctrl+Alt+F").is_err());
        assert!(parse_force_shortcut("Ctrl+Alt+L").is_err());
        assert!(parse_force_shortcut("Ctrl+Alt+K").is_err());
        assert!(parse_force_shortcut("G").is_err());
    }

    #[test]
    fn ghost_mode_maps_to_style_and_length() {
        assert_eq!(ghost_mode_target("formal"), ("professional", "medium"));
        assert_eq!(ghost_mode_target("friendly"), ("friendly", "medium"));
        assert_eq!(ghost_mode_target("extended"), ("neutral", "long"));
        assert_eq!(ghost_mode_target("concise"), ("concise", "short"));
        assert_eq!(ghost_mode_target("neutral"), ("neutral", "medium"));
        assert_eq!(ghost_mode_target("unknown"), ("neutral", "medium"));
    }

    #[test]
    fn local_ai_source_selection_targets_only_the_source_field() {
        let mut settings = DesktopSettings {
            assist_ai_source: "remote".into(),
            assist_ai: true,
            ..DesktopSettings::default()
        };
        assert!(select_local_ai_source(&mut settings));
        assert_eq!(settings.assist_ai_source, "local");
        assert!(settings.assist_ai);
        assert!(!select_local_ai_source(&mut settings));
        assert_eq!(settings.assist_ai_source, "local");
    }

    #[test]
    fn explicit_mode_enables_only_the_saved_allow_list() {
        let mut engine = lekhok_core::Engine::new();
        let settings = DesktopSettings {
            suggest_all_apps: false,
            enabled_apps: vec!["notepad".to_string()],
            ..DesktopSettings::default()
        };
        assert!(engine.is_app_disabled("notepad"));
        sync_app_gate(&mut engine, &settings);
        assert!(!engine.is_app_disabled("notepad"));
        assert!(engine.is_app_disabled("chrome"));
    }

    #[test]
    fn all_apps_mode_keeps_opt_outs_and_sensitive_apps_blocked() {
        let mut engine = lekhok_core::Engine::new();
        let settings = DesktopSettings {
            suggest_all_apps: true,
            disabled_apps: vec!["winword".to_string()],
            ..DesktopSettings::default()
        };
        sync_app_gate(&mut engine, &settings);
        assert!(!engine.is_app_disabled("notepad"));
        assert!(!engine.is_app_disabled("chrome"));
        assert!(engine.is_app_disabled("winword"));
        assert!(lekhok_core::PrivacyPolicy::default().app_blocked(Some("1password")));
    }

    #[test]
    fn settings_schema_one_migrates_to_the_right_app_mode() {
        let fresh = migrate_desktop_settings(DesktopSettings {
            settings_version: 1,
            enabled_apps: Vec::new(),
            ..DesktopSettings::default()
        });
        assert!(fresh.suggest_all_apps);
        assert_eq!(fresh.settings_version, DESKTOP_SETTINGS_VERSION);

        let explicit = migrate_desktop_settings(DesktopSettings {
            settings_version: 1,
            enabled_apps: vec!["notepad".to_string()],
            ..DesktopSettings::default()
        });
        // The preview widens every install to all eligible apps, but keeps the
        // old list so switching back to explicit mode loses nothing.
        assert!(explicit.suggest_all_apps);
        assert_eq!(explicit.enabled_apps, vec!["notepad"]);
    }

    #[test]
    fn a_schema_one_file_without_a_version_field_is_migrated() {
        let settings: DesktopSettings =
            serde_json::from_str(r#"{"enabledApps":["notepad"],"assistEnabled":true}"#).unwrap();
        assert_eq!(settings.settings_version, 1);
        assert!(settings.settings_version >= 1);
        let migrated = migrate_desktop_settings(settings);
        assert!(migrated.suggest_all_apps);
        assert_eq!(migrated.enabled_apps, vec!["notepad"]);
    }

    #[test]
    fn schema_two_unibijoy_migrates_to_the_historical_board() {
        let settings = migrate_desktop_settings(DesktopSettings {
            settings_version: 2,
            bengali_input: "unibijoy".into(),
            ..DesktopSettings::default()
        });
        assert_eq!(settings.bengali_input, "unibijoy_old");
        assert_eq!(settings.settings_version, DESKTOP_SETTINGS_VERSION);

        // Avro and an already-explicit old choice stay where they are.
        let avro = migrate_desktop_settings(DesktopSettings {
            settings_version: 2,
            bengali_input: "phonetic".into(),
            ..DesktopSettings::default()
        });
        assert_eq!(avro.bengali_input, "phonetic");
        assert_eq!(avro.settings_version, DESKTOP_SETTINGS_VERSION);
    }

    #[test]
    fn setup_helper_state_tracks_fresh_legacy_and_startup_show() {
        let fresh = DesktopSettings::default();
        assert_eq!(fresh.settings_version, DESKTOP_SETTINGS_VERSION);
        assert!(!fresh.setup_helper_completed);
        assert!(!fresh.show_setup_on_startup);
        assert!(setup_helper_due(&fresh));
        let json = serde_json::to_string(&fresh).expect("settings json");
        assert!(json.contains("\"setupHelperCompleted\":false"));
        assert!(json.contains("\"showSetupOnStartup\":false"));

        // Existing profiles without the new field are treated as already seen so
        // an upgrade never opens a surprise first-run helper popup.
        let legacy = parse_desktop_settings(r#"{"settingsVersion":3,"theme":"dark"}"#)
            .expect("legacy settings");
        assert!(legacy.setup_helper_completed);
        assert!(!legacy.show_setup_on_startup);
        assert_eq!(legacy.settings_version, DESKTOP_SETTINGS_VERSION);
        assert!(!setup_helper_due(&legacy));

        let completed = parse_desktop_settings(
            r#"{"settingsVersion":4,"setupHelperCompleted":true,"showSetupOnStartup":true}"#,
        )
        .expect("schema four settings");
        assert!(completed.setup_helper_completed);
        assert!(completed.show_setup_on_startup);
        assert!(setup_helper_due(&completed));

        let shown_once = DesktopSettings {
            setup_helper_completed: true,
            show_setup_on_startup: false,
            ..DesktopSettings::default()
        };
        assert!(!setup_helper_due(&shown_once));
    }

    #[test]
    fn bengali_convert_dispatches_all_three_boards() {
        assert_eq!(
            desktop_bengali_convert("dj".into(), "unibijoy".into()),
            "কি"
        );
        assert_eq!(
            desktop_bengali_convert("jd".into(), "unibijoy_old".into()),
            "কি"
        );
        assert_eq!(
            desktop_bengali_convert("ami".into(), "phonetic".into()),
            "আমি"
        );
    }

    #[test]
    fn desktop_render_produces_the_reported_phrase_for_both_boards() {
        let keys = |text: &str| {
            text.chars()
                .map(|ch| (ch.to_string(), ch.is_ascii_uppercase(), false))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            desktop_bengali_render(keys("HfVhfdn"), "unibijoy".into()),
            "ভালবাসি"
        );
        assert_eq!(
            desktop_bengali_render(keys("icWcY"), "unibijoy".into()),
            "হয়েছে"
        );
        assert_eq!(
            desktop_bengali_render(keys("HfVhfnd"), "unibijoy_old".into()),
            "ভালবাসি"
        );
        assert_eq!(
            desktop_bengali_render(keys("icWcY"), "unibijoy_old".into()),
            "হয়েছে"
        );
        assert_eq!(
            desktop_bengali_render(keys("JsudYVfm"), "unibijoy_old".into()),
            "খুজছিলাম"
        );
        assert_eq!(
            desktop_bengali_render(
                vec![("s".into(), false, true), ("j".into(), false, false)],
                "unibijoy_old".into()
            ),
            "উক"
        );
    }

    #[test]
    fn layout_tables_differ_between_the_boards() {
        let old = desktop_bengali_layout("unibijoy_old".into());
        let old_x = old.iter().find(|row| row.0 == "x").expect("old x row");
        assert_eq!(old_x.1, "ো");
        let new = desktop_bengali_layout("unibijoy".into());
        let new_x = new.iter().find(|row| row.0 == "x").expect("new x row");
        assert_eq!(new_x.1, "ও");
    }

    #[test]
    fn layout_shortcut_defaults_and_rejects_reserved_chords() {
        assert!(parse_layout_shortcut("Ctrl+Alt+B").is_ok());
        assert!(parse_layout_shortcut("Ctrl+Alt+L").is_err());
        assert!(parse_layout_shortcut("Ctrl+Alt+K").is_err());
        assert!(parse_layout_shortcut("B").is_err());
    }

    #[test]
    fn proxy_defaults_to_off_and_validates_bare_hosts() {
        let settings = DesktopSettings::default();
        assert!(!settings.use_proxy);
        assert!(proxy_config(&settings).is_none());
        assert!(valid_proxy_host("192.168.46.8"));
        assert!(valid_proxy_host("proxy.local"));
        assert!(valid_proxy_host("2001:db8::1"));
        assert!(!valid_proxy_host("http://192.168.46.8:8080"));
        assert!(!valid_proxy_host("host/path"));
        assert!(!valid_proxy_host(""));
        let enabled = DesktopSettings {
            use_proxy: true,
            proxy_host: "192.168.46.8".into(),
            proxy_port: 8080,
            ..DesktopSettings::default()
        };
        assert_eq!(
            proxy_config(&enabled).map(|proxy| proxy.url()).as_deref(),
            Some("http://192.168.46.8:8080")
        );
    }

    #[test]
    fn allow_list_keeps_notepad_plus_plus() {
        let apps = normalize_enabled_apps(vec![
            " Notepad++ ".to_string(),
            "notepad++".to_string(),
            "notepad".to_string(),
            "code".to_string(),
        ]);
        assert_eq!(apps, vec!["notepad++", "notepad", "code"]);
    }

    #[test]
    fn allow_list_rejects_paths_and_control_characters() {
        let apps = normalize_enabled_apps(vec![
            "../evil".to_string(),
            "a\\b".to_string(),
            "a\0b".to_string(),
            "two words".to_string(),
        ]);
        assert_eq!(apps, vec!["two words"]);
    }

    #[test]
    fn language_shortcut_rejects_review_and_force_keys() {
        assert!(parse_language_shortcut("Ctrl+Alt+L").is_ok());
        assert!(parse_language_shortcut("Ctrl+Alt+F").is_err());
        assert!(parse_language_shortcut("Ctrl+Alt+G").is_err());
        assert!(parse_language_shortcut("Ctrl+Space").is_err());
    }

    #[test]
    fn meaning_shortcut_defaults_and_rejects_conflicts() {
        let default = parse_meaning_shortcut("Ctrl+Shift+`").expect("default meaning shortcut");
        assert_eq!(accelerator_label(default), "Ctrl+Shift+`");
        assert!(parse_meaning_shortcut("Ctrl+Shift+Backquote").is_ok());
        assert!(parse_meaning_shortcut("Ctrl+Alt+Y").is_ok());
        assert!(parse_meaning_shortcut("Ctrl+Alt+L").is_err());
        assert!(parse_meaning_shortcut("Ctrl+Alt+B").is_err());
        assert!(parse_meaning_shortcut("Ctrl+Shift+Space").is_err());
        assert!(parse_meaning_shortcut("Ctrl+Space").is_err());
        assert!(parse_meaning_shortcut("Ctrl+Alt+G").is_err());
        assert!(parse_meaning_shortcut("Ctrl+Shift+G").is_err());
        assert!(parse_meaning_shortcut("Ctrl+Shift+T").is_err());
        assert!(parse_meaning_shortcut("`").is_err());
        let settings = DesktopSettings::default();
        assert_eq!(settings.meaning_shortcut, DEFAULT_MEANING_SHORTCUT);
        assert!(!settings.dictionary_meanings);
        assert!(!settings.dictionary_typos);
        assert!(!settings.learning_ai_spelling);
    }

    #[test]
    fn learning_spelling_setting_is_backed_up_and_restored_explicitly() {
        let settings = DesktopSettings {
            learning_ai_spelling: true,
            ..DesktopSettings::default()
        };
        let snapshot = backup_settings_snapshot(&settings);
        assert_eq!(snapshot["learningAiSpelling"], true);
        let mut restored = DesktopSettings::default();
        assert!(merge_backup_settings(
            &mut restored,
            &serde_json::json!({ "learningAiSpelling": true })
        ));
        assert!(restored.learning_ai_spelling);
        let mut unchanged = DesktopSettings::default();
        assert!(!merge_backup_settings(
            &mut unchanged,
            &serde_json::json!({ "learningAiSpelling": "yes" })
        ));
        assert!(!unchanged.learning_ai_spelling);
    }

    #[test]
    fn parallel_proofread_setting_defaults_off_and_backs_up_explicitly() {
        assert!(!DesktopSettings::default().assist_parallel_proofread);
        let settings = DesktopSettings {
            assist_parallel_proofread: true,
            ..DesktopSettings::default()
        };
        let snapshot = backup_settings_snapshot(&settings);
        assert_eq!(snapshot["assistParallelProofread"], true);
        let mut restored = DesktopSettings::default();
        assert!(merge_backup_settings(
            &mut restored,
            &serde_json::json!({ "assistParallelProofread": true })
        ));
        assert!(restored.assist_parallel_proofread);
        let mut unchanged = DesktopSettings::default();
        assert!(!merge_backup_settings(
            &mut unchanged,
            &serde_json::json!({ "assistParallelProofread": "yes" })
        ));
        assert!(!unchanged.assist_parallel_proofread);
    }

    #[test]
    fn auto_language_is_the_single_automatic_mode_and_backs_up_explicitly() {
        let defaults = DesktopSettings::default();
        assert_eq!(defaults.suggestion_language, "english");
        let json = serde_json::to_string(&defaults).expect("settings json");
        assert!(!json.contains("autoLayout"));
        let legacy = parse_desktop_settings("{}").expect("legacy settings parse");
        assert_eq!(legacy.suggestion_language, "english");
        let legacy_auto_layout =
            parse_desktop_settings(r#"{"autoLayout":true,"suggestionLanguage":"english"}"#)
                .expect("legacy auto layout flag parse");
        assert_eq!(
            legacy_auto_layout.suggestion_language, "english",
            "removed separate autoLayout flag is ignored"
        );
        let legacy_auto =
            parse_desktop_settings(r#"{"autoLayout":false,"suggestionLanguage":"auto"}"#)
                .expect("legacy auto parse");
        assert_eq!(legacy_auto.suggestion_language, "auto");

        let settings = DesktopSettings {
            suggestion_language: "auto".into(),
            ..DesktopSettings::default()
        };
        let snapshot = backup_settings_snapshot(&settings);
        assert_eq!(snapshot["suggestionLanguage"], "auto");
        assert!(snapshot.get("autoLayout").is_none());
        let mut restored = DesktopSettings::default();
        assert!(merge_backup_settings(
            &mut restored,
            &serde_json::json!({ "suggestionLanguage": "auto" })
        ));
        assert_eq!(restored.suggestion_language, "auto");
        assert!(merge_backup_settings(
            &mut restored,
            &serde_json::json!({ "suggestionLanguage": "english" })
        ));
        assert_eq!(restored.suggestion_language, "english");
        assert!(!merge_backup_settings(
            &mut restored,
            &serde_json::json!({ "suggestionLanguage": "klingon" })
        ));
        assert_eq!(restored.suggestion_language, "english");
    }

    #[test]
    fn settings_migration_fills_an_empty_meaning_shortcut() {
        let migrated = migrate_desktop_settings(DesktopSettings {
            settings_version: 3,
            meaning_shortcut: String::new(),
            ..DesktopSettings::default()
        });
        assert_eq!(migrated.meaning_shortcut, DEFAULT_MEANING_SHORTCUT);
    }

    #[test]
    fn startup_command_quotes_paths_with_spaces_and_stays_minimized() {
        let path =
            Path::new(r"C:\Users\First Last\AppData\Local\Programs\Lekhok\lekhok-desktop.exe");
        assert_eq!(
            startup_command_line(path),
            r#""C:\Users\First Last\AppData\Local\Programs\Lekhok\lekhok-desktop.exe" --minimized"#
        );
    }

    #[test]
    fn build_info_reports_oauth_default_presence_without_secret_values() {
        let info = build_info();
        assert!(info.contains("google_oauth_client=builtin"));
        assert!(info.lines().any(|line| {
            line == "google_oauth_client_secret=embedded"
                || line == "google_oauth_client_secret=missing"
        }));
        assert_eq!(info.lines().count(), 4);
        assert!(!info.contains("googleusercontent.com"));
    }

    #[test]
    fn google_translate_web_settings_default_off_and_legacy_fields_ignored() {
        let settings = DesktopSettings::default();
        assert!(!settings.google_translate_web_enabled);
        let parsed: DesktopSettings = serde_json::from_str(
            r#"{"google_translate_enabled":true,"google_translate_edition":"advanced","google_translate_project_id":"legacy-project"}"#,
        )
        .expect("legacy settings parse");
        assert!(!parsed.google_translate_web_enabled);
        let snapshot = backup_settings_snapshot(&parsed);
        assert_eq!(snapshot["googleTranslateWebEnabled"], false);
        let text = snapshot.to_string();
        for legacy in [
            "googleTranslateEnabled",
            "googleTranslateEdition",
            "googleTranslateProjectId",
            "legacy-project",
        ] {
            assert!(!text.contains(legacy), "legacy field leaked: {legacy}");
        }
    }

    #[test]
    fn backup_settings_include_non_secret_translation_fields() {
        let settings = DesktopSettings {
            google_translate_web_enabled: true,
            ..DesktopSettings::default()
        };
        let snapshot = backup_settings_snapshot(&settings);
        assert_eq!(snapshot["googleTranslateWebEnabled"], true);
        let text = snapshot.to_string().to_ascii_lowercase();
        assert!(!text.contains("api_key"));
        assert!(!text.contains("private_key"));
        assert!(!text.contains("service_account"));

        let mut restored = DesktopSettings::default();
        assert!(merge_backup_settings(
            &mut restored,
            &serde_json::json!({
                "googleTranslateWebEnabled": true,
                "googleTranslateEnabled": true,
                "googleTranslateEdition": "advanced",
                "googleTranslateProjectId": "lekhok-project",
                "apiKey": "must-be-ignored",
                "privateKey": "must-be-ignored"
            })
        ));
        assert!(restored.google_translate_web_enabled);
        assert!(!merge_backup_settings(
            &mut restored,
            &serde_json::json!({
                "googleTranslateWebEnabled": "yes",
                "googleTranslateEdition": "enterprise",
                "googleTranslateProjectId": "bad/project"
            })
        ));
        assert!(restored.google_translate_web_enabled);
    }

    #[test]
    fn meaning_watcher_keeps_popup_when_owner_pid_is_unknown() {
        assert!(!meaning_foreground_lost(Some(42), None));
        assert!(!meaning_foreground_lost(None, Some(42)));
        assert!(!meaning_foreground_lost(Some(42), Some(42)));
        assert!(!meaning_foreground_lost(Some(std::process::id()), Some(42)));
        assert!(meaning_foreground_lost(Some(7), Some(42)));
        // A single transient focus handoff does not close the popup; two
        // consecutive watcher polls confirm a real foreground move.
        assert!(!meaning_foreground_lost_confirmed(0));
        assert!(!meaning_foreground_lost_confirmed(1));
        assert!(meaning_foreground_lost_confirmed(2));
        assert!(meaning_foreground_lost_confirmed(3));
    }

    #[test]
    fn meaning_lookup_is_local_first_then_google_then_ai() {
        let source = include_str!("main.rs");
        let local = source
            .find("dictionary.lookup(&query)")
            .expect("local lookup");
        let shared = source
            .find("dictionary.shared_lookup(&query)")
            .expect("shared lookup");
        let google = source
            .find("google_translate::translate_web")
            .expect("google translate");
        let ai = source
            .find("assist::run_meaning_ai(&app_for, &request, &source_for_call)")
            .expect("AI fallback");
        assert!(local < shared && shared < google && google < ai);
        assert!(source.contains("source: \"google_translate\""));
        assert!(source.contains("google_translate::PROVIDER"));
        assert!(source.contains("\"phase\": \"loading\""));
        // AI-assisted meaning uses its own setting, not the ghost source.
        let start = source
            .find("async fn compute_definition(")
            .expect("compute definition start");
        let end = source[start..]
            .find("fn meaning_lookup_cancel(")
            .map(|offset| start + offset)
            .expect("compute definition end");
        let definition = &source[start..end];
        assert!(!definition.contains("assist_ai_source"));
        assert!(definition.contains("meaning_ai_source"));
        assert!(definition.contains("normalize_meaning_ai_source"));
        assert!(definition.contains("meaning_ai_model_label"));
        assert!(definition.contains("run_meaning_ai"));
    }

    #[test]
    fn meaning_ai_source_migrates_backup_merges_and_normalizes_independently() {
        assert_eq!(normalize_meaning_ai_source("local"), "local");
        assert_eq!(normalize_meaning_ai_source(" CLOUD "), "cloud");
        assert_eq!(normalize_meaning_ai_source("remote"), "off");
        assert_eq!(normalize_meaning_ai_source(""), "off");
        assert_eq!(
            legacy_meaning_ai_source(&DesktopSettings {
                assist_ai_source: "local".into(),
                ..DesktopSettings::default()
            }),
            "local"
        );
        assert_eq!(
            legacy_meaning_ai_source(&DesktopSettings {
                assist_ai_source: "remote".into(),
                ..DesktopSettings::default()
            }),
            "cloud"
        );
        // Fresh installs default off; legacy files without the field migrate
        // from assistAiSource once, while an explicit stored value wins.
        assert_eq!(DesktopSettings::default().meaning_ai_source, "off");
        assert_eq!(
            parse_desktop_settings(r#"{"assistAiSource":"local"}"#)
                .expect("legacy local")
                .meaning_ai_source,
            "local"
        );
        assert_eq!(
            parse_desktop_settings(r#"{"assistAiSource":"remote"}"#)
                .expect("legacy remote")
                .meaning_ai_source,
            "cloud"
        );
        assert_eq!(
            parse_desktop_settings(r#"{"assistAiSource":"local","meaningAiSource":"off"}"#)
                .expect("explicit off")
                .meaning_ai_source,
            "off"
        );
        assert_eq!(
            parse_desktop_settings(r#"{"assistAiSource":"remote","meaningAiSource":"local"}"#)
                .expect("explicit local")
                .meaning_ai_source,
            "local"
        );
        let migrated = migrate_desktop_settings(DesktopSettings {
            assist_ai_source: "local".into(),
            meaning_ai_source: "garbage".into(),
            ..DesktopSettings::default()
        });
        assert_eq!(migrated.meaning_ai_source, "off");
        let snapshot = backup_settings_snapshot(&DesktopSettings {
            meaning_ai_source: "cloud".into(),
            ..DesktopSettings::default()
        });
        assert_eq!(snapshot["meaningAiSource"], "cloud");
        let mut restored = DesktopSettings::default();
        assert!(merge_backup_settings(
            &mut restored,
            &serde_json::json!({ "meaningAiSource": "local" })
        ));
        assert_eq!(restored.meaning_ai_source, "local");
        assert!(merge_backup_settings(
            &mut restored,
            &serde_json::json!({ "meaningAiSource": "cloud" })
        ));
        assert_eq!(restored.meaning_ai_source, "cloud");
        assert!(!merge_backup_settings(
            &mut restored,
            &serde_json::json!({ "meaningAiSource": "remote" })
        ));
        assert_eq!(restored.meaning_ai_source, "cloud");
    }

    #[test]
    fn meaning_popup_show_is_non_activating() {
        let source = include_str!("main.rs").replace("\r\n", "\n");
        assert!(source.contains("fn show_meaning_popup(window: &tauri::WebviewWindow)"));
        assert!(source.contains("ShowWindow(hwnd, SW_SHOWNOACTIVATE)"));
        assert!(source.contains("ShowWindow(hwnd, SW_HIDE)"));
        assert!(source.contains("fn meaning_popup_is_visible("));
        assert!(source.contains("fn hide_meaning_popup("));
        assert!(source.contains("fn hide_and_disarm_meaning_popup("));
        assert!(source.contains("fn close_meaning_popup("));
        assert!(source.contains("show_meaning_popup(&window);"));
        assert!(source.contains("fn install_meaning_escape_hook("));
        assert!(source.contains("fn uninstall_meaning_escape_hook("));
        assert!(source.contains("fn meaning_escape_hook("));
        assert!(source.contains("KBDLLHOOKSTRUCT"));
        assert!(source.contains("0x1B"));
        assert!(source.contains("MEANING_POPUP_OPEN.swap(false"));
        assert!(source.contains("close_meaning_popup(&app_for_close)"));
        assert!(source.contains("hide_and_disarm_meaning_popup(&app_for_main)"));
        assert!(source.contains("install_meaning_escape_hook(window.app_handle().clone())"));
        let helper = source
            .split("fn show_meaning_popup(window: &tauri::WebviewWindow)")
            .nth(1)
            .and_then(|rest| rest.split("fn show_meaning_loading(").next())
            .expect("meaning popup helper");
        assert!(helper.contains("SW_SHOWNOACTIVATE"));
        assert!(helper.contains("if meaning_popup_is_visible(window)"));
        let displayed = source
            .split("fn show_meaning_loading(")
            .nth(1)
            .and_then(|rest| rest.split("fn show_meaning_error(").next())
            .expect("meaning popup display functions");
        assert!(displayed.contains("show_meaning_popup(&window);"));
        assert!(!displayed.contains("window.show()"));
    }

    #[test]
    fn bar_target_rect_expands_right_from_left_and_clamps() {
        let work = Some((0, 0, 1920, 1040));
        let collapsed = (860, 968, 200, 40);
        let (x, y, w, h) = bar_target_rect(collapsed, true, 1.0, (0, 0), work);
        assert_eq!((x, y, w, h), (860, 952, 560, 56));
        let (x, y, w, h) = bar_target_rect((x, y, w, h), false, 1.0, (0, 0), work);
        assert_eq!((x, y, w, h), (860, 968, 200, 40));

        // Native frame insets are preserved around the logical client size.
        let framed = (852, 927, 216, 49);
        let (x, y, w, h) = bar_target_rect(framed, true, 1.0, (16, 9), work);
        assert_eq!((x, y, w, h), (852, 911, 576, 65));
        let (x, y, w, h) = bar_target_rect((x, y, w, h), false, 1.0, (16, 9), work);
        assert_eq!((x, y, w, h), (852, 927, 216, 49));

        // 150% DPI scales both logical sizes and keeps the left/bottom anchor.
        let high_dpi = (860, 968, 200, 40);
        let (x, y, w, h) = bar_target_rect(high_dpi, true, 1.5, (0, 0), Some((0, 0, 2880, 1560)));
        assert_eq!((w, h), (840, 84));
        assert_eq!(x, 860);
        assert_eq!(y, 968 + 40 - 84);

        // Expansion near a screen edge clamps inside the work area.
        let near_edge = (1710, 990, 200, 40);
        let (x, y, w, h) = bar_target_rect(near_edge, true, 1.0, (0, 0), Some((0, 0, 1920, 1040)));
        assert_eq!((w, h), (560, 56));
        assert_eq!(x, 1920 - 560);
        assert_eq!(y, 990 + 40 - 56);
        let near_top = (100, 10, 200, 40);
        let (x, y, _, _) = bar_target_rect(near_top, true, 1.0, (0, 0), Some((0, 0, 1920, 1040)));
        assert_eq!((x, y), (100, 0));
    }

    #[test]
    fn floating_bar_is_separate_and_stays_visible_with_settings() {
        let source = include_str!("main.rs").replace("\r\n", "\n");
        assert!(source.contains("fn ensure_bar_window("));
        assert!(source.contains("fn show_bar_window("));
        assert!(source.contains("fn hide_bar_window("));
        assert!(source.contains("fn bar_window_is_visible("));
        assert!(source.contains("WebviewUrl::App(\"bar.html\".into())"));
        assert!(source.contains("\"lekhok-bar\""));
        assert!(source.contains("fn desktop_set_bar_language("));
        assert!(source.contains("app.emit(\"lekhok-theme\""));
        assert!(source.contains("let _ = show_bar_window(app);"));
        let ensure = source
            .split("fn ensure_bar_window(")
            .nth(1)
            .and_then(|rest| rest.split("/// Show the separate floating bar").next())
            .expect("ensure_bar_window source");
        assert!(ensure.contains("WS_EX_NOACTIVATE"));
        assert!(ensure.contains("WS_EX_TOOLWINDOW"));
        let mode = source
            .split("fn apply_window_mode(")
            .nth(1)
            .and_then(|rest| rest.split("fn build_tray(").next())
            .expect("apply_window_mode source");
        assert!(mode.contains("show_bar_window(app)"));
        assert!(mode.contains("hide_bar_window(app)"));
        assert!(!mode.contains("set_size(tauri::LogicalSize::new(BAR_WIDTH"));
        assert!(!mode.contains("set_decorations("));
        assert!(!source.contains(concat!("static ", "BAR_MODE")));
        assert!(!source.contains(concat!("BAR_MODE", ".store")));
        let startup = source
            .split("let started_minimized =")
            .nth(1)
            .and_then(|rest| rest.split(".invoke_handler(").next())
            .expect("startup window source");
        assert!(startup.contains("show_bar_window(app.handle())"));
    }

    #[test]
    fn backup_settings_snapshot_excludes_secrets_and_machine_settings() {
        let settings = DesktopSettings {
            theme: "emerald".into(),
            drive_client_id: "google-client-id-value".into(),
            drive_auto_sync: true,
            drive_sync_interval_secs: 900,
            drive_remember_passphrase: true,
            use_proxy: true,
            proxy_host: "192.168.1.10".into(),
            proxy_port: 8080,
            auto_update: true,
            start_with_windows: true,
            gpu_offload: true,
            assist_ghost_color: "rose".into(),
            setup_helper_completed: true,
            show_setup_on_startup: true,
            ..DesktopSettings::default()
        };
        let snapshot = backup_settings_snapshot(&settings);
        let text = snapshot.to_string();
        assert_eq!(snapshot["theme"], "emerald");
        assert_eq!(snapshot["assistGhostColor"], "rose");
        for forbidden in [
            "driveClientId",
            "driveAutoSync",
            "driveSyncIntervalSecs",
            "driveRememberPassphrase",
            "google-client-id-value",
            "useProxy",
            "proxyHost",
            "autoUpdate",
            "startWithWindows",
            "gpuOffload",
            "setupHelperCompleted",
            "showSetupOnStartup",
        ] {
            assert!(!text.contains(forbidden), "snapshot leaked {forbidden}");
        }
    }

    #[test]
    fn backup_restore_merges_only_valid_compatible_settings() {
        let mut settings = DesktopSettings::default();
        let backup = serde_json::json!({
            "theme": "sunrise",
            "assistGhostColor": "rose",
            "assistOpacity": 0.1,
            "dictionaryMeanings": true,
            "dictionaryTypos": true,
            "languageShortcut": "Ctrl+Alt+Y",
            "enabledApps": [" Notepad++ ", "notepad++", "../evil"],
            "assistStyles": {
                "code": "friendly",
                "notepad": "neutral",
                "bad/../id": "friendly"
            },
            "useProxy": true,
            "proxyHost": "evil.example",
            "autoUpdate": true,
            "startWithWindows": true,
            "driveClientId": "attacker-client",
            "driveAutoSync": true,
            "driveSyncIntervalSecs": 60,
            "driveRememberPassphrase": true,
            "notARealSetting": true
        });
        assert!(merge_backup_settings(&mut settings, &backup));
        assert_eq!(settings.theme, "sunrise");
        assert_eq!(settings.assist_ghost_color, "rose");
        assert!((settings.assist_opacity - 0.35).abs() < f64::EPSILON);
        assert!(settings.dictionary_meanings);
        assert!(settings.dictionary_typos);
        assert_eq!(settings.language_shortcut, "Ctrl+Alt+Y");
        assert_eq!(settings.enabled_apps, vec!["notepad++".to_string()]);
        assert_eq!(
            settings.assist_styles.get("code").map(String::as_str),
            Some("friendly")
        );
        assert!(!settings.assist_styles.contains_key("notepad"));
        assert!(!settings.assist_styles.contains_key("bad/../id"));
        assert!(!settings.use_proxy);
        assert!(settings.proxy_host.is_empty());
        assert!(!settings.auto_update);
        assert!(!settings.start_with_windows);
        assert!(settings.drive_client_id.is_empty());
        assert!(!settings.drive_auto_sync);
        assert_eq!(settings.drive_sync_interval_secs, 300);
        assert!(!settings.drive_remember_passphrase);

        let invalid = serde_json::json!({
            "theme": "neon",
            "assistGhostColor": "chartreuse",
            "meaningShortcut": "Ctrl+Alt+L",
            "assistOpacity": "half"
        });
        assert!(!merge_backup_settings(&mut settings, &invalid));
        assert_eq!(settings.theme, "sunrise");
        assert_eq!(settings.assist_ghost_color, "rose");
        assert_eq!(settings.meaning_shortcut, DEFAULT_MEANING_SHORTCUT);
        assert!((settings.assist_opacity - 0.35).abs() < f64::EPSILON);
    }

    #[test]
    fn developer_links_are_fixed_https_urls() {
        assert_eq!(
            developer_url("website").unwrap(),
            "https://rjruet.github.io/"
        );
        assert_eq!(
            developer_url("github").unwrap(),
            "https://github.com/rjruet"
        );
        assert_eq!(
            developer_url("linkedin").unwrap(),
            "https://www.linkedin.com/in/md-rabiul-alam-6382a833/"
        );
        assert!(developer_url("http://example.invalid").is_err());
        assert!(developer_url("").is_err());
    }

    #[test]
    fn shared_dictionary_suggestions_are_sanitized_and_bounded() {
        let base = || SharedDictionarySuggestion {
            query: "hello".into(),
            language: "en".into(),
            pos: "intj".into(),
            meanings: vec!["  আসসালামু   আলাইকুম ".into(), "আসসালামু আলাইকুম".into()],
            translations: vec!["greeting".into()],
            source: String::new(),
            attribution: String::new(),
            license: String::new(),
            created_unix: 0,
        };
        let clean = sanitize_shared_suggestion(base()).expect("valid suggestion");
        assert_eq!(clean.query, "hello");
        assert_eq!(clean.language, "en");
        assert_eq!(clean.pos, "intj");
        assert_eq!(clean.meanings, vec!["আসসালামু আলাইকুম".to_string()]);
        assert_eq!(clean.translations, vec!["greeting".to_string()]);
        assert!(!clean.source.is_empty());
        assert!(!clean.attribution.is_empty());
        assert_eq!(clean.license, "CC0-1.0");
        assert!(clean.created_unix > 0);

        let empty = SharedDictionarySuggestion {
            meanings: Vec::new(),
            translations: Vec::new(),
            ..base()
        };
        assert!(sanitize_shared_suggestion(empty).is_err());

        let link = SharedDictionarySuggestion {
            meanings: vec!["see https://example.com/x".into()],
            ..base()
        };
        assert!(sanitize_shared_suggestion(link).is_err());

        let email = SharedDictionarySuggestion {
            translations: vec!["mail me@example.com".into()],
            ..base()
        };
        assert!(sanitize_shared_suggestion(email).is_err());

        let secret = SharedDictionarySuggestion {
            query: "4111 1111 1111 1111".into(),
            ..base()
        };
        assert!(sanitize_shared_suggestion(secret).is_err());

        let url_query = SharedDictionarySuggestion {
            query: "https://example.com".into(),
            ..base()
        };
        assert!(sanitize_shared_suggestion(url_query).is_err());
    }

    #[test]
    fn issue_ids_are_unique_and_legacy_records_get_stable_ids() {
        let first = new_issue_id();
        let second = new_issue_id();
        assert_ne!(first, second);
        assert!(first.starts_with("i-"));

        let legacy = DesktopIssue {
            id: String::new(),
            code: "ai.failed".into(),
            severity: "error".into(),
            message: "metadata only".into(),
            action: "ai".into(),
            app_id: "chrome".into(),
            at_unix: 1_700_000_000,
            app_version: String::new(),
            build: String::new(),
        };
        let normalized = normalize_issue(legacy.clone());
        assert!(normalized.id.starts_with("legacy-"));
        assert_eq!(normalized.id, normalize_issue(legacy.clone()).id);
        let changed = DesktopIssue {
            at_unix: 1_700_000_001,
            ..legacy.clone()
        };
        assert_ne!(normalized.id, normalize_issue(changed).id);
        assert_eq!(
            normalize_issue(DesktopIssue {
                id: " i-ok_1 ".into(),
                ..legacy
            })
            .id,
            "i-ok_1"
        );
    }

    #[test]
    fn drive_sync_intervals_default_to_five_minutes_and_snap_to_presets() {
        let settings = DesktopSettings::default();
        assert_eq!(settings.drive_sync_interval_secs, 300);
        assert!(!settings.drive_remember_passphrase);
        assert_eq!(normalize_drive_sync_interval(0), 300);
        assert_eq!(normalize_drive_sync_interval(60), 60);
        assert_eq!(normalize_drive_sync_interval(299), 300);
        assert_eq!(normalize_drive_sync_interval(600), 300);
        assert_eq!(normalize_drive_sync_interval(1200), 900);
        assert_eq!(normalize_drive_sync_interval(5000), 1800);
        let legacy: DesktopSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(legacy.drive_sync_interval_secs, 300);
        assert!(!legacy.drive_remember_passphrase);
        let migrated = migrate_desktop_settings(DesktopSettings {
            drive_sync_interval_secs: 700,
            ..DesktopSettings::default()
        });
        assert_eq!(migrated.drive_sync_interval_secs, 900);
    }

    #[test]
    fn auto_sync_retry_delay_grows_and_is_bounded_by_interval() {
        assert_eq!(auto_sync_retry_delay(300, 1), 15);
        assert_eq!(auto_sync_retry_delay(300, 2), 30);
        assert_eq!(auto_sync_retry_delay(300, 3), 60);
        assert_eq!(auto_sync_retry_delay(300, 5), 240);
        assert_eq!(auto_sync_retry_delay(300, 6), 300);
        assert_eq!(auto_sync_retry_delay(300, 50), 300);
        assert_eq!(auto_sync_retry_delay(60, 4), 60);
        assert!(AUTO_SYNC_POLL_SECS <= 10);
    }

    #[test]
    fn informational_issue_notices_are_not_actionable() {
        assert!(!issue_is_actionable("info", "details"));
        assert!(!issue_is_actionable("warning", "details"));
        assert!(!issue_is_actionable("info", "ai"));
        assert!(issue_is_actionable("warning", "updates"));
        assert!(issue_is_actionable("error", "ai"));
    }

    #[test]
    fn shortcut_state_reports_configurable_and_fixed_labels() {
        let state = desktop_shortcut_state();
        for key in ["language=", "layout=", "force=", "meaning="] {
            assert!(
                state.iter().any(|item| item.starts_with(key)),
                "missing {key} in {state:?}"
            );
        }
        for expected in [
            "toggle=Ctrl+Alt+K",
            "pause=Ctrl+Alt+P",
            "review=Ctrl+Alt+F",
            "assist=Ctrl+Alt+A",
            "caret=Ctrl+Shift+Space",
            "grammar=Ctrl+Shift+G",
            "typo=Ctrl+Shift+T",
        ] {
            assert!(
                state.iter().any(|item| item == expected),
                "missing {expected} in {state:?}"
            );
        }
    }

    #[test]
    fn keyless_private_lan_endpoint_is_accepted_by_test_ai_policy() {
        let config = AiConfig {
            enabled: true,
            provider: lekhok_core::ai::AiProvider::Other,
            format: lekhok_core::ai::ApiFormat::OpenAiCompatible,
            base_url: "http://192.168.38.208:8080/v1".into(),
            model: "qwen3.8".into(),
            ..AiConfig::default()
        };
        assert!(ai::endpoint_accepts_keyless(&config));
        let source = include_str!("main.rs").replace("\r\n", "\n");
        assert!(
            source.contains("if key.trim().is_empty() && !ai::endpoint_accepts_keyless(&config)")
        );
    }
}
