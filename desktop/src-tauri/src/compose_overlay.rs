//! Caret-anchored live composition preview and suggestion chips for physical
//! typing.
//!
//! The target app text is still changed only when a word or a visibly selected
//! suggestion chip is committed. While the writer types, this non-activating,
//! click-through overlay displays the in-memory composition and local-first
//! suggestion chips at the focused caret. Suggestion text is derived from that
//! preview plus the existing bounded assist context; nothing is logged, learned
//! or persisted here. The overlay hides whenever the target, caret, gate,
//! layout or visible Lekhok surface changes.

use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use tauri::{Emitter, Manager};

use crate::assist::ComposeCaretGeometry;

const COMPOSE_WIDTH: f64 = 380.0;
const COMPOSE_HEIGHT: f64 = 44.0;
const COMPOSE_GAP: f64 = 4.0;
const COMPOSE_CHIP_GAP: f64 = 6.0;
const COMPOSE_CHIP_LINE_HEIGHT: f64 = 16.0;
const COMPOSE_CHIP_PADDING: f64 = 8.0;
const COMPOSE_CHIP_LINE_CHARS: usize = 18;
const WATCHDOG_POLL: Duration = Duration::from_millis(100);

/// One visible compose suggestion chip. `text` is the exact replacement for
/// the in-memory composition (without the delimiter) that Space commits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct ComposeChip {
    pub text: String,
    /// `completion` for the word being composed, `continuation` for following
    /// words.
    pub kind: String,
    /// `local` Tier 0 or opt-in `ai`.
    pub source: String,
}

#[derive(Clone, Debug, PartialEq)]
struct PlacementStyle {
    font_px: f64,
    font_family: String,
    font_weight: u32,
    italic: bool,
    align_right: bool,
}

#[derive(Clone)]
struct OverlayState {
    active: bool,
    generation: u64,
    target_fg: isize,
    target_focus: isize,
    rect: (i32, i32, i32, i32),
    work: Option<(i32, i32, i32, i32)>,
    scale: f64,
    style: PlacementStyle,
}

impl OverlayState {
    const fn inactive() -> Self {
        Self {
            active: false,
            generation: 0,
            target_fg: 0,
            target_focus: 0,
            rect: (0, 0, 0, 0),
            work: None,
            scale: 1.0,
            style: PlacementStyle {
                font_px: 15.0,
                font_family: String::new(),
                font_weight: 400,
                italic: false,
                align_right: false,
            },
        }
    }
}

static STATE: Mutex<OverlayState> = Mutex::new(OverlayState::inactive());
static LAST_PAYLOAD: Mutex<Option<Value>> = Mutex::new(None);

fn lock_state() -> std::sync::MutexGuard<'static, OverlayState> {
    STATE.lock().unwrap_or_else(|error| error.into_inner())
}

fn current_theme(app: &tauri::AppHandle) -> String {
    app.try_state::<crate::DesktopState>()
        .and_then(|desktop| {
            desktop
                .settings
                .lock()
                .ok()
                .map(|settings| settings.theme.clone())
        })
        .unwrap_or_else(|| "dark".to_string())
}

pub(crate) fn current_payload() -> Option<Value> {
    LAST_PAYLOAD.lock().ok().and_then(|slot| slot.clone())
}

#[tauri::command]
pub(crate) fn compose_overlay_payload() -> Option<Value> {
    current_payload()
}

#[cfg(windows)]
fn apply_noactivate_style(window: &tauri::WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW,
    };
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let wanted = (style | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize)
                & !(WS_EX_APPWINDOW.0 as isize);
            if wanted != style {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, wanted);
            }
        }
    }
}

#[cfg(not(windows))]
fn apply_noactivate_style(_window: &tauri::WebviewWindow) {}

#[cfg(windows)]
fn show_window_raw(window: &tauri::WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_SHOWWINDOW, SW_SHOWNOACTIVATE,
    };
    apply_noactivate_style(window);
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
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
        }
        return;
    }
    let _ = window.show();
}

#[cfg(not(windows))]
fn show_window_raw(window: &tauri::WebviewWindow) {
    let _ = window.show();
}

fn hide_window_raw(window: &tauri::WebviewWindow) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
        if let Ok(hwnd) = window.hwnd() {
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            return;
        }
    }
    let _ = window.hide();
}

pub(crate) fn create_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    if app.get_webview_window("lekhok-compose").is_some() {
        return Ok(());
    }
    let window = tauri::WebviewWindowBuilder::new(
        app,
        "lekhok-compose",
        tauri::WebviewUrl::App("compose.html".into()),
    )
    .title("Lekhok compose")
    .inner_size(COMPOSE_WIDTH, COMPOSE_HEIGHT)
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
    .build()?;
    apply_noactivate_style(&window);
    let _ = window.set_ignore_cursor_events(true);
    Ok(())
}

fn ensure_window(app: &tauri::AppHandle) -> Option<tauri::WebviewWindow> {
    if let Some(window) = app.get_webview_window("lekhok-compose") {
        return Some(window);
    }
    create_window(app).ok()?;
    app.get_webview_window("lekhok-compose")
}

/// Height needed for the compose card plus the vertically listed suggestion
/// chips. The estimate is intentionally conservative so wrapped chip text is
/// never clipped and the caret placement can flip/clamp using the real height.
fn compose_height(chips: &[ComposeChip]) -> f64 {
    if chips.is_empty() {
        return COMPOSE_HEIGHT;
    }
    let rows: usize = chips
        .iter()
        .map(|chip| {
            let chars = chip.text.chars().count() + 2;
            chars.div_ceil(COMPOSE_CHIP_LINE_CHARS).max(1)
        })
        .sum();
    COMPOSE_HEIGHT
        + COMPOSE_CHIP_GAP
        + rows as f64 * COMPOSE_CHIP_LINE_HEIGHT
        + chips.len() as f64 * COMPOSE_CHIP_PADDING
}

fn payload_for(
    text: &str,
    board: Option<&str>,
    theme: &str,
    style: &PlacementStyle,
    visible: bool,
    chips: &[ComposeChip],
    selected: usize,
) -> Value {
    let chips: Vec<Value> = chips
        .iter()
        .enumerate()
        .map(|(index, chip)| {
            serde_json::json!({
                "number": index + 1,
                "text": chip.text,
                "kind": chip.kind,
                "source": chip.source,
                "selected": index == selected,
            })
        })
        .collect();
    serde_json::json!({
        "text": text,
        "board": board.unwrap_or(""),
        "theme": theme,
        "fontPx": style.font_px,
        "fontFamily": style.font_family,
        "fontWeight": style.font_weight,
        "italic": style.italic,
        "align": if style.align_right { "right" } else { "left" },
        "visible": visible,
        "chips": chips,
    })
}

fn emit_update(window: &tauri::WebviewWindow, payload: &Value) {
    let _ = window.emit("lekhok-compose-update", payload.clone());
}

/// Compute the physical window position for a caret rect. The overlay sits just
/// below the caret so it cannot overlap the caret-adjacent AI icon above it;
/// near the bottom edge it falls back above the caret using the real window
/// height (which grows when suggestion chips are visible). Returns the top-left
/// position and whether the text should align to the right of the surface.
fn compute_placement(
    caret: (i32, i32, i32, i32),
    work: Option<(i32, i32, i32, i32)>,
    scale: f64,
    height_logical: f64,
) -> ((i32, i32), bool) {
    let scale = if (0.5..=4.0).contains(&scale) {
        scale
    } else {
        1.0
    };
    let width = (COMPOSE_WIDTH * scale).round() as i32;
    let height = (height_logical.max(1.0) * scale).round() as i32;
    let gap = (COMPOSE_GAP * scale).round() as i32;
    let (left, top, _right, bottom) = caret;
    let mut x = left;
    let mut y = bottom + gap;
    let mut align_right = false;
    if let Some((work_left, work_top, work_right, work_bottom)) = work {
        if x + width > work_right {
            x = left - width + (12.0 * scale).round() as i32;
            align_right = true;
        }
        x = x.clamp(work_left, (work_right - width).max(work_left));
        if y + height > work_bottom {
            y = top - height - gap;
        }
        y = y.clamp(work_top, (work_bottom - height).max(work_top));
    }
    ((x, y), align_right)
}

fn style_from_geometry(geometry: &ComposeCaretGeometry) -> PlacementStyle {
    PlacementStyle {
        font_px: geometry.font_px,
        font_family: geometry.font_family.clone(),
        font_weight: geometry.font_weight,
        italic: geometry.italic,
        align_right: false,
    }
}

/// Update the live composition preview and its suggestion chips. Empty text
/// hides the overlay; non-empty text shows it at the caret on first use and then
/// updates text, selection, chip content and height in place.
pub(crate) fn update(
    app: &tauri::AppHandle,
    text: &str,
    board: Option<&str>,
    chips: &[ComposeChip],
    selected: usize,
) {
    if text.is_empty() {
        hide(app);
        return;
    }
    let height_logical = compose_height(chips);
    let theme = current_theme(app);
    let mut state = lock_state();
    if state.active {
        let Some(window) = ensure_window(app) else {
            return;
        };
        let scale = if (0.5..=4.0).contains(&state.scale) {
            state.scale
        } else {
            1.0
        };
        let ((x, y), align_right) =
            compute_placement(state.rect, state.work, scale, height_logical);
        let mut style = state.style.clone();
        style.align_right = align_right;
        let width = (COMPOSE_WIDTH * scale).round() as u32;
        let height = (height_logical * scale).round() as u32;
        let _ = window.set_size(tauri::PhysicalSize::new(width, height));
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
        let payload = payload_for(text, board, &theme, &style, true, chips, selected);
        if let Ok(mut slot) = LAST_PAYLOAD.lock() {
            *slot = Some(payload.clone());
        }
        emit_update(&window, &payload);
        state.style = style;
        return;
    }
    let Some((target_fg, target_focus)) = crate::keyboard_input::gate_snapshot() else {
        return;
    };
    let Some(geometry) = crate::assist::compose_caret_geometry(app) else {
        return;
    };
    let Some(window) = ensure_window(app) else {
        return;
    };
    let rect = (geometry.left, geometry.top, geometry.right, geometry.bottom);
    let work = crate::assist::compose_work_area(rect.0, rect.1, rect.2, rect.3);
    let scale = if (0.5..=4.0).contains(&geometry.scale) {
        geometry.scale
    } else {
        1.0
    };
    let ((x, y), align_right) = compute_placement(rect, work, scale, height_logical);
    let width = (COMPOSE_WIDTH * scale).round() as u32;
    let height = (height_logical * scale).round() as u32;
    let _ = window.set_size(tauri::PhysicalSize::new(width, height));
    let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    let mut style = style_from_geometry(&geometry);
    style.align_right = align_right;
    let payload = payload_for(text, board, &theme, &style, true, chips, selected);
    if let Ok(mut slot) = LAST_PAYLOAD.lock() {
        *slot = Some(payload.clone());
    }
    emit_update(&window, &payload);
    state.active = true;
    state.generation = state.generation.wrapping_add(1);
    state.target_fg = target_fg;
    state.target_focus = target_focus;
    state.rect = rect;
    state.work = work;
    state.scale = scale;
    state.style = style;
    let next_generation = state.generation;
    drop(state);
    show_window_raw(&window);
    spawn_watchdog(app.clone(), next_generation);
}

fn spawn_watchdog(app: tauri::AppHandle, generation: u64) {
    std::thread::spawn(move || loop {
        std::thread::sleep(WATCHDOG_POLL);
        let snapshot = {
            let state = lock_state();
            if !state.active || state.generation != generation {
                return;
            }
            (
                state.target_fg,
                state.target_focus,
                state.rect,
                state.generation,
            )
        };
        let (target_fg, target_focus, rect, generation) = snapshot;
        let gate_ok = crate::keyboard_input::gate_snapshot() == Some((target_fg, target_focus));
        let geometry_ok = gate_ok
            && crate::assist::compose_caret_geometry(&app)
                .map(|geometry| {
                    (geometry.left, geometry.top, geometry.right, geometry.bottom) == rect
                })
                .unwrap_or(false);
        if geometry_ok {
            continue;
        }
        let still_current = {
            let state = lock_state();
            state.active && state.generation == generation
        };
        if still_current {
            crate::keyboard_input::discard_for_overlay(&app);
            hide(&app);
            return;
        }
    });
}

/// Hide and clear the overlay (memory-only text and chips are dropped
/// immediately).
pub(crate) fn hide(app: &tauri::AppHandle) {
    let was_active = {
        let mut state = lock_state();
        let had = state.active;
        state.active = false;
        state.generation = state.generation.wrapping_add(1);
        state.target_fg = 0;
        state.target_focus = 0;
        state.rect = (0, 0, 0, 0);
        state.work = None;
        state.scale = 1.0;
        had
    };
    if let Ok(mut slot) = LAST_PAYLOAD.lock() {
        *slot = None;
    }
    let Some(window) = app.get_webview_window("lekhok-compose") else {
        return;
    };
    let _ = window.emit("lekhok-compose-hide", ());
    if was_active || crate::window_is_visible(app, "lekhok-compose") {
        hide_window_raw(&window);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chip(text: &str) -> ComposeChip {
        ComposeChip {
            text: text.to_string(),
            kind: "continuation".to_string(),
            source: "local".to_string(),
        }
    }

    #[test]
    fn placement_clamps_and_flips_inside_work_area() {
        let work = Some((0, 0, 1280, 720));
        // Below the caret, never centered over the caret line or AI icon above.
        let ((x, y), align_right) =
            compute_placement((200, 300, 200, 324), work, 1.0, COMPOSE_HEIGHT);
        assert_eq!((x, y), (200, 328));
        assert!(!align_right);

        let ((x, y), align_right) =
            compute_placement((1200, 300, 1200, 324), work, 1.0, COMPOSE_HEIGHT);
        assert_eq!(x, 1200 - 380 + 12);
        assert_eq!(y, 328);
        assert!(align_right);

        // Bottom edge falls back above the caret rather than clipping off-screen.
        let ((x, y), _) = compute_placement((200, 700, 200, 724), work, 1.0, COMPOSE_HEIGHT);
        assert_eq!(x, 200);
        assert_eq!(y, 700 - 44 - 4);

        let ((x, y), _) = compute_placement(
            (-1000, 200, -1000, 224),
            Some((-1280, 0, 0, 1024)),
            1.0,
            COMPOSE_HEIGHT,
        );
        assert_eq!(x, -1000);
        assert_eq!(y, 228);
    }

    #[test]
    fn placement_respects_dpi_scale() {
        let ((x, y), _) = compute_placement(
            (100, 100, 102, 126),
            Some((0, 0, 1920, 1080)),
            1.5,
            COMPOSE_HEIGHT,
        );
        assert_eq!(x, 100);
        // Gap and window height scale together at 150%.
        assert_eq!(y, 126 + 6);
        assert_eq!(some_width(1.5), 570);
        assert_eq!(some_height(1.5), 66);
    }

    #[test]
    fn chip_height_grows_and_flips_inside_work_area() {
        assert_eq!(compose_height(&[]), COMPOSE_HEIGHT);
        let chips = vec![
            chip("hello world"),
            chip("hello world again"),
            chip(&"x".repeat(64)),
        ];
        let tall = compose_height(&chips);
        assert!(tall > COMPOSE_HEIGHT);
        let bounded = vec![
            chip(&"x".repeat(64)),
            chip(&"y".repeat(64)),
            chip(&"z".repeat(64)),
            chip(&"w".repeat(64)),
        ];
        assert!(compose_height(&bounded) <= 380.0);

        let work = Some((0, 0, 1280, 400));
        // Default single-line preview fits below the caret.
        let ((_, y), _) = compute_placement((200, 320, 200, 350), work, 1.0, COMPOSE_HEIGHT);
        assert_eq!(y, 354);
        // With chips the real height is used to flip above the caret.
        let ((x, y), _) = compute_placement((200, 320, 200, 350), work, 1.0, tall);
        assert_eq!(x, 200);
        assert_eq!(y, 320 - tall.round() as i32 - 4);
    }

    #[test]
    fn payload_carries_exact_chip_text_and_selection() {
        let style = PlacementStyle {
            font_px: 15.0,
            font_family: "Segoe UI".into(),
            font_weight: 400,
            italic: false,
            align_right: false,
        };
        let chips = vec![
            ComposeChip {
                text: "আমার".into(),
                kind: "completion".into(),
                source: "local".into(),
            },
            ComposeChip {
                text: "আমি ভালো".into(),
                kind: "continuation".into(),
                source: "ai".into(),
            },
        ];
        let payload = payload_for(
            "আম",
            Some("Auto · Avro"),
            "sunrise",
            &style,
            true,
            &chips,
            1,
        );
        assert_eq!(payload["text"], "আম");
        assert_eq!(payload["board"], "Auto · Avro");
        assert_eq!(payload["chips"][0]["text"], "আমার");
        assert_eq!(payload["chips"][0]["number"], 1);
        assert_eq!(payload["chips"][0]["source"], "local");
        assert_eq!(payload["chips"][0]["selected"], false);
        assert_eq!(payload["chips"][1]["text"], "আমি ভালো");
        assert_eq!(payload["chips"][1]["kind"], "continuation");
        assert_eq!(payload["chips"][1]["number"], 2);
        assert_eq!(payload["chips"][1]["source"], "ai");
        assert_eq!(payload["chips"][1]["selected"], true);
    }

    fn some_width(scale: f64) -> i32 {
        (COMPOSE_WIDTH * scale).round() as i32
    }

    fn some_height(scale: f64) -> i32 {
        (COMPOSE_HEIGHT * scale).round() as i32
    }
}
