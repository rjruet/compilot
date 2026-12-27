//! Read-only fallback for Microsoft Word 2007's `_WwG` document surface.
//!
//! Word 2007 exposes no UI Automation TextPattern/ValuePattern for its
//! document body. This module attaches to the already-running Word instance
//! through COM, reads only the active selection's surrounding text, and runs
//! on a dedicated worker thread with a bounded wait so a slow/hung Word
//! automation call can never block the ghost loop for other applications.
//! It never modifies the document, never stores text, and fails closed on
//! non-Word-2007 versions, read-only/protected documents, selections, or any
//! foreground/title mismatch.

#![cfg(windows)]

use std::sync::mpsc::{self, SyncSender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::core::{IUnknown, Interface, PCWSTR};
use windows::Win32::Foundation::RECT;
use windows::Win32::Globalization::GetUserDefaultLCID;
use windows::Win32::System::Com::{
    CLSIDFromProgID, CoInitializeEx, IDispatch, COINIT_MULTITHREADED, DISPATCH_FLAGS,
    DISPATCH_METHOD, DISPATCH_PROPERTYGET, DISPPARAMS,
};
use windows::Win32::System::Ole::GetActiveObject;
use windows::Win32::System::Variant::{
    VariantClear, VARIANT, VT_BOOL, VT_BSTR, VT_BYREF, VT_DISPATCH, VT_EMPTY, VT_I2, VT_I4, VT_UI2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId,
};

use crate::assist::{MAX_CONTEXT_CHARS, MAX_LINE_CHARS, MENU_FIELD_MAX_CHARS};

const WORD_2007_VERSION: &str = "12.0";
const WORD_READ_TIMEOUT: Duration = Duration::from_millis(80);
const WORD_POLL_INTERVAL: Duration = Duration::from_millis(70);
const WORD_MAIN_TEXT_STORY: i32 = 1;
const WORD_SELECTION_IP: i32 = 1;
const WORD_NO_PROTECTION: i32 = -1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WordReadIssue {
    NotForeground,
    UnsupportedVersion,
    DocumentBlocked,
    Unreadable,
    Busy,
    Timeout,
    Unavailable,
}

impl WordReadIssue {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::NotForeground => "legacy-word-foreground",
            Self::UnsupportedVersion => "legacy-word-unsupported",
            Self::DocumentBlocked => "legacy-word-blocked",
            Self::Unreadable => "legacy-word-unreadable",
            Self::Busy => "legacy-word-busy",
            Self::Timeout => "legacy-word-timeout",
            Self::Unavailable => "legacy-word-unavailable",
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct LegacyWordField {
    pub line: String,
    pub suffix: String,
    pub context: String,
    pub whole_text: Option<String>,
    pub whole_text_too_long: bool,
    pub caret: RECT,
    pub target: isize,
    pub title: String,
    pub writable: bool,
    pub exact: bool,
}

struct WordRequest {
    expected_pid: u32,
    expected_hwnd: isize,
    with_whole: bool,
    reply: mpsc::Sender<Result<LegacyWordField, WordReadIssue>>,
}

static WORD_WORKER: OnceLock<Mutex<Option<SyncSender<WordRequest>>>> = OnceLock::new();

struct CachedWord {
    expected_pid: u32,
    expected_hwnd: isize,
    with_whole: bool,
    at: Instant,
    result: Result<LegacyWordField, WordReadIssue>,
}

static WORD_CACHE: OnceLock<Mutex<Option<CachedWord>>> = OnceLock::new();

fn worker_sender() -> Option<SyncSender<WordRequest>> {
    let slot = WORD_WORKER.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel::<WordRequest>(2);
        let spawned = std::thread::Builder::new()
            .name("lekhok-legacy-word".into())
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                }
                while let Ok(request) = rx.recv() {
                    let result = worker_read(&request);
                    let _ = request.reply.send(result);
                }
            });
        if spawned.is_ok() {
            Mutex::new(Some(tx))
        } else {
            Mutex::new(None)
        }
    });
    slot.lock().ok().and_then(|guard| guard.clone())
}

fn foreground_word_window(expected_pid: u32) -> Option<(isize, String)> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid != expected_pid {
            return None;
        }
        let mut class = [0u16; 96];
        let len = GetClassNameW(hwnd, &mut class);
        if len <= 0 {
            return None;
        }
        let class = String::from_utf16_lossy(&class[..len as usize]);
        if !class.eq_ignore_ascii_case("OpusApp") {
            return None;
        }
        let title_len = GetWindowTextLengthW(hwnd);
        if title_len <= 0 {
            return None;
        }
        let mut buffer = vec![0u16; title_len as usize + 1];
        let copied = GetWindowTextW(hwnd, &mut buffer);
        if copied <= 0 {
            return None;
        }
        let title = String::from_utf16_lossy(&buffer[..copied as usize]);
        Some((hwnd.0 as isize, title))
    }
}

fn foreground_matches(expected_pid: u32, expected_hwnd: isize) -> bool {
    foreground_word_window(expected_pid).is_some_and(|(hwnd, _)| hwnd == expected_hwnd)
}

/// Read the focused Word 2007 document body. The returned field is only
/// produced when the expected foreground Word window is still active.
/// `fresh` skips the short poll cache for explicit/accept validation.
pub(crate) fn read_focused(
    expected_pid: u32,
    with_whole: bool,
    fresh: bool,
) -> Result<LegacyWordField, WordReadIssue> {
    let Some((expected_hwnd, _)) = foreground_word_window(expected_pid) else {
        return Err(WordReadIssue::NotForeground);
    };
    if !fresh {
        let cached = WORD_CACHE.get_or_init(|| Mutex::new(None));
        if let Ok(guard) = cached.lock() {
            if let Some(entry) = guard.as_ref() {
                if entry.expected_pid == expected_pid
                    && entry.expected_hwnd == expected_hwnd
                    && entry.with_whole == with_whole
                    && entry.at.elapsed() < WORD_POLL_INTERVAL
                {
                    return entry.result.clone();
                }
            }
        }
    }
    let sender = worker_sender().ok_or(WordReadIssue::Unavailable)?;
    let (reply_tx, reply_rx) = mpsc::channel();
    let request = WordRequest {
        expected_pid,
        expected_hwnd,
        with_whole,
        reply: reply_tx,
    };
    let result = if sender.try_send(request).is_err() {
        Err(WordReadIssue::Busy)
    } else {
        match reply_rx.recv_timeout(WORD_READ_TIMEOUT) {
            Ok(reply) => reply,
            Err(mpsc::RecvTimeoutError::Timeout) => Err(WordReadIssue::Timeout),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(WordReadIssue::Unavailable),
        }
    };
    let result = match result {
        Ok(field)
            if field.target != expected_hwnd
                || !foreground_matches(expected_pid, expected_hwnd) =>
        {
            Err(WordReadIssue::NotForeground)
        }
        other => other,
    };
    let cached = WORD_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = cached.lock() {
        *guard = Some(CachedWord {
            expected_pid,
            expected_hwnd,
            with_whole,
            at: Instant::now(),
            result: result.clone(),
        });
    }
    result
}

fn worker_read(request: &WordRequest) -> Result<LegacyWordField, WordReadIssue> {
    if !foreground_matches(request.expected_pid, request.expected_hwnd) {
        return Err(WordReadIssue::NotForeground);
    }
    let result = read_word_com(
        request.expected_pid,
        request.expected_hwnd,
        request.with_whole,
    );
    if !foreground_matches(request.expected_pid, request.expected_hwnd) {
        return Err(WordReadIssue::NotForeground);
    }
    result
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

const IID_NULL: windows::core::GUID = windows::core::GUID::zeroed();

fn var_vt(value: &VARIANT) -> u16 {
    unsafe { (*value.Anonymous.Anonymous).vt.0 }
}

fn clear_variant(value: &mut VARIANT) {
    let vt = var_vt(value);
    if vt == VT_EMPTY.0 || (vt & VT_BYREF.0) != 0 {
        return;
    }
    unsafe {
        let _ = VariantClear(value);
    }
}

fn var_i4(value: i32) -> VARIANT {
    let mut variant = VARIANT::default();
    unsafe {
        let body = &mut *variant.Anonymous.Anonymous;
        body.vt = VT_I4;
        body.Anonymous.lVal = value;
    }
    variant
}

fn var_dispatch(value: &IDispatch) -> VARIANT {
    let mut variant = VARIANT::default();
    unsafe {
        let body = &mut *variant.Anonymous.Anonymous;
        body.vt = VT_DISPATCH;
        body.Anonymous.pdispVal = std::mem::ManuallyDrop::new(Some(value.clone()));
    }
    variant
}

fn var_byref_i4(pointer: *mut i32) -> VARIANT {
    let mut variant = VARIANT::default();
    unsafe {
        let body = &mut *variant.Anonymous.Anonymous;
        body.vt = windows::Win32::System::Variant::VARENUM(VT_BYREF.0 | VT_I4.0);
        body.Anonymous.pintVal = pointer;
    }
    variant
}

struct OwnedVariant(VARIANT);

impl Drop for OwnedVariant {
    fn drop(&mut self) {
        clear_variant(&mut self.0);
    }
}

impl OwnedVariant {
    fn as_string(&self) -> Option<String> {
        if var_vt(&self.0) != VT_BSTR.0 {
            return None;
        }
        unsafe {
            let body = &*self.0.Anonymous.Anonymous;
            Some(body.Anonymous.bstrVal.to_string())
        }
    }

    fn as_i32(&self) -> Option<i32> {
        let vt = var_vt(&self.0);
        unsafe {
            let body = &*self.0.Anonymous.Anonymous;
            match vt {
                v if v == VT_I4.0 => Some(body.Anonymous.lVal),
                v if v == VT_I2.0 => Some(body.Anonymous.iVal as i32),
                v if v == VT_UI2.0 => Some(body.Anonymous.uiVal as i32),
                _ => None,
            }
        }
    }

    fn as_bool(&self) -> Option<bool> {
        let vt = var_vt(&self.0);
        unsafe {
            let body = &*self.0.Anonymous.Anonymous;
            match vt {
                v if v == VT_BOOL.0 => Some(body.Anonymous.boolVal.as_bool()),
                v if v == VT_I4.0 => Some(body.Anonymous.lVal != 0),
                _ => None,
            }
        }
    }

    fn as_dispatch(&self) -> Option<IDispatch> {
        if var_vt(&self.0) != VT_DISPATCH.0 {
            return None;
        }
        unsafe {
            let body = &*self.0.Anonymous.Anonymous;
            (&*body.Anonymous.pdispVal).clone()
        }
    }
}

fn invoke(
    dispatch: &IDispatch,
    name: &str,
    flags: DISPATCH_FLAGS,
    args: Vec<VARIANT>,
) -> Option<OwnedVariant> {
    let lcid = unsafe { GetUserDefaultLCID() };
    let wide = to_wide(name);
    let names = [PCWSTR(wide.as_ptr())];
    let mut dispid = 0i32;
    unsafe {
        dispatch
            .GetIDsOfNames(&IID_NULL, names.as_ptr(), 1, lcid, &mut dispid)
            .ok()?;
    }
    let mut reversed: Vec<VARIANT> = args.into_iter().rev().collect();
    let params = DISPPARAMS {
        rgvarg: if reversed.is_empty() {
            std::ptr::null_mut()
        } else {
            reversed.as_mut_ptr()
        },
        rgdispidNamedArgs: std::ptr::null_mut(),
        cArgs: reversed.len() as u32,
        cNamedArgs: 0,
    };
    let mut result = VARIANT::default();
    let invoke_result = unsafe {
        dispatch.Invoke(
            dispid,
            &IID_NULL,
            lcid,
            flags,
            &params,
            Some(&mut result),
            None,
            None,
        )
    };
    for argument in &mut reversed {
        clear_variant(argument);
    }
    if invoke_result.is_err() {
        clear_variant(&mut result);
        return None;
    }
    Some(OwnedVariant(result))
}

fn prop(dispatch: &IDispatch, name: &str) -> Option<OwnedVariant> {
    invoke(dispatch, name, DISPATCH_PROPERTYGET, Vec::new())
}

fn prop_dispatch(dispatch: &IDispatch, name: &str) -> Option<IDispatch> {
    prop(dispatch, name)?.as_dispatch()
}

fn prop_string(dispatch: &IDispatch, name: &str) -> Option<String> {
    prop(dispatch, name)?.as_string()
}

fn prop_i32(dispatch: &IDispatch, name: &str) -> Option<i32> {
    prop(dispatch, name)?.as_i32()
}

fn prop_bool(dispatch: &IDispatch, name: &str) -> Option<bool> {
    prop(dispatch, name)?.as_bool()
}

fn method_dispatch(dispatch: &IDispatch, name: &str, args: Vec<VARIANT>) -> Option<IDispatch> {
    invoke(dispatch, name, DISPATCH_METHOD, args)?.as_dispatch()
}

fn range_text(doc: &IDispatch, start: i32, end: i32) -> Option<String> {
    if end <= start {
        return Some(String::new());
    }
    let range = method_dispatch(doc, "Range", vec![var_i4(start), var_i4(end)])?;
    prop_string(&range, "Text")
}

fn get_point(window: &IDispatch, range: &IDispatch) -> Option<(i32, i32, i32, i32)> {
    let mut left = 0i32;
    let mut top = 0i32;
    let mut width = 0i32;
    let mut height = 0i32;
    let _ = invoke(
        window,
        "GetPoint",
        DISPATCH_METHOD,
        vec![
            var_byref_i4(&mut left),
            var_byref_i4(&mut top),
            var_byref_i4(&mut width),
            var_byref_i4(&mut height),
            var_dispatch(range),
        ],
    )?;
    Some((left, top, width, height))
}

fn tail_chars(value: &str, limit: usize) -> String {
    let count = value.chars().count();
    if count <= limit {
        return value.to_string();
    }
    value.chars().skip(count - limit).collect()
}

fn is_line_break(ch: char) -> bool {
    matches!(ch, '\r' | '\n' | '\u{000b}' | '\u{000c}')
}

fn parse_word_windows(before: &str, after: &str) -> Option<(String, String, String)> {
    let (context_raw, line_raw) = match before.rfind(is_line_break) {
        Some(index) => {
            let split_at = index + before[index..].chars().next()?.len_utf8();
            (&before[..index], &before[split_at..])
        }
        None => ("", before),
    };
    let line = tail_chars(line_raw, MAX_LINE_CHARS);
    if line.trim().is_empty() || line.contains('\u{0000}') {
        return None;
    }
    let suffix = after.split(is_line_break).next().unwrap_or("").to_string();
    let context = tail_chars(
        context_raw.trim_end_matches(is_line_break),
        MAX_CONTEXT_CHARS,
    );
    Some((line, suffix, context))
}

fn word_version_supported(version: &str) -> bool {
    version.trim() == WORD_2007_VERSION
}

fn read_word_com(
    expected_pid: u32,
    expected_hwnd: isize,
    with_whole: bool,
) -> Result<LegacyWordField, WordReadIssue> {
    let wide = to_wide("Word.Application");
    let clsid = unsafe { CLSIDFromProgID(PCWSTR(wide.as_ptr())) }
        .map_err(|_| WordReadIssue::Unavailable)?;
    let mut active: Option<IUnknown> = None;
    unsafe { GetActiveObject(&clsid, None, &mut active) }
        .map_err(|_| WordReadIssue::Unavailable)?;
    let app: IDispatch = active
        .ok_or(WordReadIssue::Unavailable)?
        .cast()
        .map_err(|_| WordReadIssue::Unavailable)?;
    let version = prop_string(&app, "Version").ok_or(WordReadIssue::Unavailable)?;
    if !word_version_supported(&version) {
        return Err(WordReadIssue::UnsupportedVersion);
    }
    let doc = prop_dispatch(&app, "ActiveDocument").ok_or(WordReadIssue::Unavailable)?;
    if prop_bool(&doc, "ReadOnly").ok_or(WordReadIssue::Unavailable)? {
        return Err(WordReadIssue::DocumentBlocked);
    }
    if prop_i32(&doc, "ProtectionType").ok_or(WordReadIssue::Unavailable)? != WORD_NO_PROTECTION {
        return Err(WordReadIssue::DocumentBlocked);
    }
    let window = prop_dispatch(&app, "ActiveWindow").ok_or(WordReadIssue::Unavailable)?;
    let caption = prop_string(&window, "Caption").ok_or(WordReadIssue::Unavailable)?;
    let (fg_hwnd, fg_title) =
        foreground_word_window(expected_pid).ok_or(WordReadIssue::NotForeground)?;
    if fg_hwnd != expected_hwnd || caption.is_empty() || !fg_title.starts_with(&caption) {
        return Err(WordReadIssue::NotForeground);
    }
    let selection = prop_dispatch(&app, "Selection").ok_or(WordReadIssue::Unavailable)?;
    let story = prop_i32(&selection, "StoryType").ok_or(WordReadIssue::Unavailable)?;
    let selection_type = prop_i32(&selection, "Type").ok_or(WordReadIssue::Unavailable)?;
    if story != WORD_MAIN_TEXT_STORY || selection_type != WORD_SELECTION_IP {
        return Err(WordReadIssue::DocumentBlocked);
    }
    let start = prop_i32(&selection, "Start").ok_or(WordReadIssue::Unavailable)?;
    let end = prop_i32(&selection, "End").ok_or(WordReadIssue::Unavailable)?;
    if start != end || start < 0 {
        return Err(WordReadIssue::DocumentBlocked);
    }
    let content = prop_dispatch(&doc, "Content").ok_or(WordReadIssue::Unavailable)?;
    let doc_end = prop_i32(&content, "End").ok_or(WordReadIssue::Unavailable)?;
    if doc_end < 0 {
        return Err(WordReadIssue::Unreadable);
    }
    let before_limit = (MAX_CONTEXT_CHARS + MAX_LINE_CHARS) as i32;
    let before_from = start.saturating_sub(before_limit).max(0);
    let before =
        range_text(&doc, before_from, start.min(doc_end)).ok_or(WordReadIssue::Unreadable)?;
    let after_to = start.saturating_add(MAX_LINE_CHARS as i32).min(doc_end);
    let after = range_text(&doc, start.min(doc_end), after_to).ok_or(WordReadIssue::Unreadable)?;
    let (line, suffix, context) =
        parse_word_windows(&before, &after).ok_or(WordReadIssue::Unreadable)?;
    let selection_range = prop_dispatch(&selection, "Range").ok_or(WordReadIssue::Unavailable)?;
    let (left, top, width, height) =
        get_point(&window, &selection_range).ok_or(WordReadIssue::Unreadable)?;
    if !(6..=400).contains(&height)
        || !(-32000..=32000).contains(&left)
        || !(-32000..=32000).contains(&top)
    {
        return Err(WordReadIssue::Unreadable);
    }
    let (whole_text, whole_text_too_long) = if with_whole {
        if doc_end > MENU_FIELD_MAX_CHARS as i32 {
            (None, true)
        } else if doc_end == 0 {
            (Some(String::new()), false)
        } else {
            (
                Some(range_text(&doc, 0, doc_end).ok_or(WordReadIssue::Unreadable)?),
                false,
            )
        }
    } else {
        (None, false)
    };
    Ok(LegacyWordField {
        line,
        suffix,
        context,
        whole_text,
        whole_text_too_long,
        caret: RECT {
            left,
            top,
            right: left.saturating_add(width.max(0)),
            bottom: top.saturating_add(height),
        },
        target: expected_hwnd,
        title: fg_title,
        writable: true,
        exact: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_document_lines_suffix_and_context() {
        let (line, suffix, context) =
            parse_word_windows("first line\rsecond line\rI will send the ", "message\rnext")
                .expect("readable line");
        assert_eq!(line, "I will send the ");
        assert_eq!(suffix, "message");
        assert_eq!(context, "first line\rsecond line");
    }

    #[test]
    fn supports_browser_style_nbsp_and_line_breaks() {
        let (line, suffix, context) =
            parse_word_windows("earlier\u{000b}ami\u{00a0}", " next\u{000b}later")
                .expect("readable line");
        assert_eq!(line, "ami\u{00a0}");
        assert_eq!(suffix, " next");
        assert_eq!(context, "earlier");
    }

    #[test]
    fn rejects_empty_or_control_only_lines() {
        assert!(parse_word_windows("", "x").is_none());
        assert!(parse_word_windows("   ", "x").is_none());
        assert!(parse_word_windows("\u{0000}", "x").is_none());
    }

    #[test]
    fn caps_line_and_context_to_lead_bounds() {
        let long_line = "a".repeat(MAX_LINE_CHARS + 25);
        let (line, _, _) = parse_word_windows(&long_line, "").expect("line");
        assert_eq!(line.chars().count(), MAX_LINE_CHARS);
    }

    #[test]
    fn only_word_2007_version_is_supported() {
        assert!(word_version_supported("12.0"));
        assert!(!word_version_supported("11.0"));
        assert!(!word_version_supported("16.0"));
    }
}
