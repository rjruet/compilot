//! Caret-anchored popup for the English suggestion profile.
//!
//! TSF lets a text service publish an `ITfCandidateListUIElement`, but that
//! only helps an application that renders candidate UI itself. Notepad, Chrome
//! and most editors do not. This module owns the fallback that every app can
//! display: a tracking tooltip owned by the foreground window.
//!
//! The popup never activates, never takes focus and never joins the tab order.
//! It shows one line of locally generated text and is hidden by the service as
//! soon as the suggestion is accepted, dismissed or invalidated.

use std::mem::size_of;

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromRect, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::Controls::{
    TOOLTIPS_CLASSW, TOOLTIP_FLAGS, TTF_ABSOLUTE, TTF_TRACK, TTF_TRANSPARENT, TTM_ADDTOOLW,
    TTM_SETMAXTIPWIDTH, TTM_TRACKACTIVATE, TTM_TRACKPOSITION, TTM_UPDATETIPTEXTW, TTS_ALWAYSTIP,
    TTS_NOPREFIX, TTTOOLINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GetForegroundWindow, SendMessageW, WINDOW_EX_STYLE,
    WINDOW_STYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

/// `MAKELPARAM` is not exported by windows-rs; the tracking tooltip still wants
/// the packed 16-bit screen coordinates in `lParam`.
fn make_lparam(x: i32, y: i32) -> LPARAM {
    let packed = ((y as u32 & 0xffff) << 16) | (x as u32 & 0xffff);
    LPARAM(packed as i32 as isize)
}

/// One tracking tooltip owned by the active foreground window.
pub struct CandidateWindow {
    hwnd: HWND,
    tool: TTTOOLINFOW,
    text: Vec<u16>,
    visible: bool,
}

impl CandidateWindow {
    /// Create the popup. Returns `None` when there is no foreground window to
    /// own it, which also means there is nothing to suggest into.
    pub fn new() -> Option<Self> {
        unsafe {
            let owner = GetForegroundWindow();
            if owner.is_invalid() {
                return None;
            }
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(WS_EX_TOPMOST.0 | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0),
                TOOLTIPS_CLASSW,
                PCWSTR::null(),
                WINDOW_STYLE(WS_POPUP.0 | TTS_ALWAYSTIP | TTS_NOPREFIX),
                0,
                0,
                0,
                0,
                Some(owner),
                None,
                None,
                None,
            )
            .ok()?;
            let mut tool = TTTOOLINFOW {
                cbSize: size_of::<TTTOOLINFOW>() as u32,
                uFlags: TOOLTIP_FLAGS(TTF_TRACK.0 | TTF_ABSOLUTE.0 | TTF_TRANSPARENT.0),
                hwnd: owner,
                uId: 1,
                ..Default::default()
            };
            SendMessageW(
                hwnd,
                TTM_ADDTOOLW,
                None,
                Some(LPARAM(&mut tool as *mut TTTOOLINFOW as isize)),
            );
            SendMessageW(hwnd, TTM_SETMAXTIPWIDTH, None, Some(LPARAM(640)));
            Some(Self {
                hwnd,
                tool,
                text: Vec::new(),
                visible: false,
            })
        }
    }

    /// Show `text` just below `caret`, kept inside the caret monitor's work
    /// area. `caret` is in physical screen pixels, as TSF reports it.
    pub fn show(&mut self, text: &str, caret: RECT) {
        if text.is_empty() {
            self.hide();
            return;
        }
        self.text.clear();
        self.text.extend(text.encode_utf16());
        self.text.push(0);
        self.tool.lpszText = PWSTR(self.text.as_mut_ptr());

        unsafe {
            SendMessageW(
                self.hwnd,
                TTM_UPDATETIPTEXTW,
                None,
                Some(LPARAM(&mut self.tool as *mut TTTOOLINFOW as isize)),
            );

            let (x, y) = self.place(caret, text);
            SendMessageW(self.hwnd, TTM_TRACKPOSITION, None, Some(make_lparam(x, y)));
            SendMessageW(
                self.hwnd,
                TTM_TRACKACTIVATE,
                Some(WPARAM(1)),
                Some(LPARAM(&mut self.tool as *mut TTTOOLINFOW as isize)),
            );
        }
        self.visible = true;
    }

    pub fn hide(&mut self) {
        if !self.visible {
            return;
        }
        unsafe {
            SendMessageW(
                self.hwnd,
                TTM_TRACKACTIVATE,
                Some(WPARAM(0)),
                Some(LPARAM(&mut self.tool as *mut TTTOOLINFOW as isize)),
            );
        }
        self.visible = false;
    }

    /// Clamp the popup to the monitor that holds the caret.
    fn place(&self, caret: RECT, text: &str) -> (i32, i32) {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = unsafe {
            let monitor = MonitorFromRect(&caret, MONITOR_DEFAULTTONEAREST);
            if GetMonitorInfoW(monitor, &mut info).as_bool() {
                info.rcWork
            } else {
                caret
            }
        };
        // The tooltip sizes itself; this is only an estimate used to keep the
        // anchor inside the work area on the right and bottom edges.
        let width = (text.chars().count() as i32 * 8).clamp(120, 520) + 32;
        let height = 32;
        let mut x = caret.left;
        let mut y = caret.bottom + 4;
        if x + width > work.right {
            x = (work.right - width).max(work.left + 4);
        }
        if y + height > work.bottom {
            y = (caret.top - height).max(work.top + 4);
        }
        (x, y)
    }
}

impl Drop for CandidateWindow {
    fn drop(&mut self) {
        self.hide();
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
