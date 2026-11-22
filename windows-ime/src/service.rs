//! The TSF text service: key sink, composition lifetime and scheme selection.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use windows::core::{implement, IUnknownImpl as _, Interface as _, Ref, BOOL, GUID};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
    VIRTUAL_KEY, VK_BACK, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT,
    VK_LWIN, VK_MENU, VK_RETURN, VK_RIGHT, VK_RWIN, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
};
use windows::Win32::UI::TextServices::{
    CLSID_TF_InputProcessorProfiles, ITfComposition, ITfCompositionSink, ITfCompositionSink_Impl,
    ITfContext, ITfEditSession, ITfInputProcessorProfileMgr, ITfInputProcessorProfiles,
    ITfKeyEventSink, ITfKeyEventSink_Impl, ITfKeystrokeMgr, ITfTextInputProcessor,
    ITfTextInputProcessor_Impl, ITfThreadMgr, GUID_TFCAT_TIP_KEYBOARD, TF_ES_READWRITE, TF_ES_SYNC,
    TF_INPUTPROCESSORPROFILE,
};
use windows::Win32::UI::WindowsAndMessaging::GetMessageExtraInfo;

use crate::edit::{CancelSession, CommitSession, CompositionSession, InsertSession};
use crate::globals::{self, CLSID_LEKHOK_TEXT_SERVICE, GUID_PROFILE_UNIBIJOY};
use crate::keys;
use crate::state::{InputBuffer, Scheme};

/// The COM object exposed to TSF.
#[implement(ITfTextInputProcessor, ITfKeyEventSink, ITfCompositionSink)]
pub struct TextService {
    thread_mgr: RefCell<Option<ITfThreadMgr>>,
    client_id: Cell<u32>,
    composition: RefCell<Option<ITfComposition>>,
    buffer: RefCell<InputBuffer>,
    scheme: Cell<Scheme>,
    active: Cell<bool>,
}

impl TextService {
    pub fn new() -> Self {
        globals::add_ref();
        let scheme = scheme_override().unwrap_or_else(detect_scheme);
        globals::log(&format!("TextService::new scheme={scheme:?}"));
        Self {
            thread_mgr: RefCell::new(None),
            client_id: Cell::new(0),
            composition: RefCell::new(None),
            buffer: RefCell::new(InputBuffer::new(scheme)),
            scheme: Cell::new(scheme),
            active: Cell::new(false),
        }
    }

    /// Push the current buffer into the active composition, creating one if
    /// needed. Returns an error when the document is not writable.
    fn refresh(
        &self,
        context: &ITfContext,
        text: String,
        sink: &ITfCompositionSink,
    ) -> windows::core::Result<()> {
        let existing = self.composition.borrow().clone();
        globals::log(&format!(
            "refresh text_len={} existing={}",
            text.chars().count(),
            existing.is_some()
        ));
        let result = Rc::new(RefCell::new(None));
        let session = CompositionSession::new(
            context.clone(),
            text,
            existing,
            sink.clone(),
            result.clone(),
        );
        let session: ITfEditSession = session.into();
        let hr = unsafe {
            context.RequestEditSession(
                self.client_id.get(),
                &session,
                TF_ES_SYNC | TF_ES_READWRITE,
            )?
        };
        if hr.is_err() {
            globals::log(&format!("refresh failed hr={hr:?}"));
            return Err(windows::core::Error::from_hresult(hr));
        }
        *self.composition.borrow_mut() = result.borrow().clone();
        globals::log(&format!(
            "refresh done composition={}",
            self.composition.borrow().is_some()
        ));
        Ok(())
    }

    fn insert_text(&self, context: &ITfContext, text: &str) -> windows::core::Result<()> {
        let session = InsertSession::new(context.clone(), text.to_string());
        let session: ITfEditSession = session.into();
        let hr = unsafe {
            context.RequestEditSession(
                self.client_id.get(),
                &session,
                TF_ES_SYNC | TF_ES_READWRITE,
            )?
        };
        if hr.is_err() {
            return Err(windows::core::Error::from_hresult(hr));
        }
        Ok(())
    }

    /// Deliver a key the IME does not translate. Injected events are tagged so
    /// the key sink does not see its own replay.
    fn deliver_key(&self, context: &ITfContext, vk: u16, ch: Option<char>) {
        if let Some(ch) = ch {
            if let Err(error) = self.insert_text(context, &ch.to_string()) {
                globals::log(&format!("insert delimiter failed: {error:?}"));
            }
        } else {
            send_simulated_key(vk);
        }
    }

    fn commit(&self, context: &ITfContext) {
        let text = self.buffer.borrow().text();
        let Some(composition) = self.composition.borrow_mut().take() else {
            self.buffer.borrow_mut().clear();
            return;
        };
        let session = CommitSession::new(context.clone(), composition, text);
        let session: ITfEditSession = session.into();
        let hr = unsafe {
            context.RequestEditSession(self.client_id.get(), &session, TF_ES_SYNC | TF_ES_READWRITE)
        };
        globals::log(&format!(
            "commit len={} hr={hr:?}",
            self.buffer.borrow().raw_len()
        ));
        self.buffer.borrow_mut().clear();
    }

    fn cancel(&self, context: &ITfContext) {
        if let Some(composition) = self.composition.borrow_mut().take() {
            let session = CancelSession::new(composition);
            let session: ITfEditSession = session.into();
            let _ = unsafe {
                context.RequestEditSession(
                    self.client_id.get(),
                    &session,
                    TF_ES_SYNC | TF_ES_READWRITE,
                )
            };
        }
        self.buffer.borrow_mut().clear();
    }

    /// Discard local state without touching the document. Used when focus is
    /// gone; TSF will terminate the composition itself.
    fn forget(&self) {
        self.buffer.borrow_mut().clear();
        *self.composition.borrow_mut() = None;
    }

    fn composing(&self) -> bool {
        !self.buffer.borrow().is_empty()
    }

    /// Refresh the scheme when a new word starts. TSF may reuse one service
    /// instance across language profiles, so the active profile is checked
    /// again rather than trusted from Activate.
    fn refresh_scheme(&self) {
        let detected = scheme_override().unwrap_or_else(detect_scheme);
        if detected != self.scheme.get() {
            self.scheme.set(detected);
            *self.buffer.borrow_mut() = InputBuffer::new(detected);
            *self.composition.borrow_mut() = None;
            globals::log(&format!("scheme switched to {detected:?}"));
        }
    }

    fn accepts_avro(&self, ch: char) -> bool {
        ch.is_ascii_alphanumeric() || matches!(ch, '^' | ':' | '.' | '$' | ',' | '`' | '+')
    }

    fn avro_start(&self, ch: char) -> bool {
        ch.is_ascii_alphanumeric()
    }

    /// Insert or update one Avro character.
    fn feed_avro(
        &self,
        context: &ITfContext,
        ch: char,
        sink: &ITfCompositionSink,
    ) -> windows::core::Result<bool> {
        let composing = self.composing();
        if composing && !self.accepts_avro(ch) {
            self.commit(context);
            return Ok(false);
        }
        if !composing && !self.avro_start(ch) {
            return Ok(false);
        }
        self.buffer.borrow_mut().push_avro(ch);
        let text = self.buffer.borrow().text();
        if text.is_empty() {
            self.buffer.borrow_mut().backspace();
            return Ok(false);
        }
        if let Err(error) = self.refresh(context, text, sink) {
            globals::log(&format!("avro refresh failed: {error:?}"));
            self.forget();
            return Ok(false);
        }
        Ok(true)
    }

    /// Insert or update one UniBijoy keystroke.
    fn feed_unibijoy(
        &self,
        context: &ITfContext,
        key: char,
        shift: bool,
        altgr: bool,
        sink: &ITfCompositionSink,
    ) -> windows::core::Result<bool> {
        let Some(_) = lekhok_core::layout::keystroke(key, shift, altgr) else {
            if self.composing() {
                self.commit(context);
            }
            return Ok(false);
        };
        self.buffer.borrow_mut().push_unibijoy(key, shift, altgr);
        let text = self.buffer.borrow().text();
        if text.is_empty() {
            self.buffer.borrow_mut().backspace();
            return Ok(false);
        }
        if let Err(error) = self.refresh(context, text, sink) {
            globals::log(&format!("unibijoy refresh failed: {error:?}"));
            self.forget();
            return Ok(false);
        }
        Ok(true)
    }

    fn backspace(
        &self,
        context: &ITfContext,
        sink: &ITfCompositionSink,
    ) -> windows::core::Result<bool> {
        if !self.composing() {
            globals::log("backspace: no buffer");
            return Ok(false);
        }
        let before = self.buffer.borrow().raw_len();
        let remaining = self.buffer.borrow_mut().backspace();
        globals::log(&format!(
            "backspace before={before} remaining={remaining} composition={}",
            self.composition.borrow().is_some()
        ));
        if !remaining {
            self.cancel(context);
            return Ok(true);
        }
        let text = self.buffer.borrow().text();
        if let Err(error) = self.refresh(context, text, sink) {
            globals::log(&format!("backspace refresh failed: {error:?}"));
            self.forget();
            return Ok(false);
        }
        Ok(true)
    }
}

impl Drop for TextService {
    fn drop(&mut self) {
        globals::release_ref();
    }
}

fn scheme_override() -> Option<Scheme> {
    std::env::var("LEKHOK_IME_SCHEME").ok().and_then(|value| {
        match value.to_ascii_lowercase().as_str() {
            "avro" => Some(Scheme::Avro),
            "unibijoy" => Some(Scheme::UniBijoy),
            _ => None,
        }
    })
}

fn detect_scheme() -> Scheme {
    unsafe {
        let Ok(profiles) = CoCreateInstance::<_, ITfInputProcessorProfiles>(
            &CLSID_TF_InputProcessorProfiles,
            None,
            CLSCTX_INPROC_SERVER,
        ) else {
            globals::log("detect_scheme: no profiles object");
            return Scheme::Avro;
        };
        let mut language = 0u16;
        let mut legacy_profile = GUID::from_u128(0);
        let legacy = profiles.GetActiveLanguageProfile(
            &CLSID_LEKHOK_TEXT_SERVICE,
            &mut language,
            &mut legacy_profile,
        );
        globals::log(&format!(
            "active legacy lang=0x{language:04x} profile={} hr={legacy:?}",
            globals::guid_string(&legacy_profile)
        ));
        if legacy.is_ok() && legacy_profile == GUID_PROFILE_UNIBIJOY {
            return Scheme::UniBijoy;
        }
        if let Ok(manager) = profiles.cast::<ITfInputProcessorProfileMgr>() {
            let mut active = std::mem::zeroed::<TF_INPUTPROCESSORPROFILE>();
            let hr = manager.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut active);
            globals::log(&format!(
                "active manager hr={hr:?} clsid={} profile={} type={}",
                globals::guid_string(&active.clsid),
                globals::guid_string(&active.guidProfile),
                active.dwProfileType
            ));
            if hr.is_ok()
                && active.clsid == CLSID_LEKHOK_TEXT_SERVICE
                && active.guidProfile == GUID_PROFILE_UNIBIJOY
            {
                return Scheme::UniBijoy;
            }
        }
    }
    Scheme::Avro
}

fn key_down(vk: i32) -> bool {
    unsafe { GetKeyState(vk) < 0 }
}

fn shift_down() -> bool {
    key_down(VK_SHIFT.0 as i32)
}

fn control_down() -> bool {
    key_down(VK_CONTROL.0 as i32)
}

fn alt_down() -> bool {
    key_down(VK_MENU.0 as i32)
}

fn is_modifier(vk: u16) -> bool {
    matches!(
        vk,
        value if value == VK_SHIFT.0
            || value == VK_CONTROL.0
            || value == VK_MENU.0
            || value == VK_LWIN.0
            || value == VK_RWIN.0
    )
}

fn is_navigation(vk: u16) -> bool {
    matches!(
        vk,
        value if value == VK_LEFT.0
            || value == VK_RIGHT.0
            || value == VK_UP.0
            || value == VK_DOWN.0
            || value == VK_HOME.0
            || value == VK_END.0
            || value == VK_DELETE.0
    )
}

/// `dwExtraInfo` marker for keys replayed by the service.
const SIMULATED_TAG: usize = 0x4C4B_494D;

fn is_simulated() -> bool {
    unsafe { GetMessageExtraInfo() }.0 as usize == SIMULATED_TAG
}

fn send_simulated_key(vk: u16) {
    let mut down = INPUT {
        r#type: INPUT_KEYBOARD,
        ..Default::default()
    };
    down.Anonymous.ki = KEYBDINPUT {
        wVk: VIRTUAL_KEY(vk),
        wScan: 0,
        dwFlags: KEYBD_EVENT_FLAGS(0),
        time: 0,
        dwExtraInfo: SIMULATED_TAG,
    };
    let mut up = INPUT {
        r#type: INPUT_KEYBOARD,
        ..Default::default()
    };
    up.Anonymous.ki = KEYBDINPUT {
        wVk: VIRTUAL_KEY(vk),
        wScan: 0,
        dwFlags: KEYEVENTF_KEYUP,
        time: 0,
        dwExtraInfo: SIMULATED_TAG,
    };
    unsafe {
        SendInput(&[down, up], std::mem::size_of::<INPUT>() as i32);
    }
}

impl ITfTextInputProcessor_Impl for TextService_Impl {
    fn Activate(&self, ptim: Ref<'_, ITfThreadMgr>, tid: u32) -> windows::core::Result<()> {
        let thread_mgr = ptim.ok()?.clone();
        let keystroke: ITfKeystrokeMgr = thread_mgr.cast()?;
        let sink: ITfKeyEventSink = self.to_interface();
        unsafe { keystroke.AdviseKeyEventSink(tid, &sink, true)? };
        *self.thread_mgr.borrow_mut() = Some(thread_mgr);
        self.client_id.set(tid);
        self.scheme
            .set(scheme_override().unwrap_or_else(detect_scheme));
        *self.buffer.borrow_mut() = InputBuffer::new(self.scheme.get());
        self.active.set(true);
        globals::log(&format!(
            "Activate tid={tid} scheme={:?}",
            self.scheme.get()
        ));
        Ok(())
    }

    fn Deactivate(&self) -> windows::core::Result<()> {
        if let Some(thread_mgr) = self.thread_mgr.borrow().as_ref() {
            if let Ok(keystroke) = thread_mgr.cast::<ITfKeystrokeMgr>() {
                let _ = unsafe { keystroke.UnadviseKeyEventSink(self.client_id.get()) };
            }
        }
        self.forget();
        self.active.set(false);
        self.client_id.set(0);
        *self.thread_mgr.borrow_mut() = None;
        globals::log("Deactivate");
        Ok(())
    }
}

impl ITfKeyEventSink_Impl for TextService_Impl {
    fn OnSetFocus(&self, foreground: BOOL) -> windows::core::Result<()> {
        if !foreground.as_bool() {
            self.forget();
        }
        Ok(())
    }

    fn OnTestKeyDown(
        &self,
        _context: Ref<'_, ITfContext>,
        wparam: WPARAM,
        _lparam: LPARAM,
    ) -> windows::core::Result<BOOL> {
        if !self.active.get() || is_simulated() {
            return Ok(BOOL(0));
        }
        let vk = wparam.0 as u16;
        if is_modifier(vk) {
            return Ok(BOOL(0));
        }
        if !self.composing() {
            self.refresh_scheme();
        }
        let scheme = self.scheme.get();
        let altgr = control_down() && alt_down();
        if scheme == Scheme::Avro && (control_down() || alt_down()) {
            return Ok(BOOL(0));
        }
        if scheme == Scheme::UniBijoy && (control_down() || alt_down()) && !altgr {
            return Ok(BOOL(0));
        }

        // Once a word is open the service owns every ordinary key. OnKeyDown
        // either updates the composition or commits it and inserts the
        // delimiter itself; returning FALSE after a claimed key does not
        // reliably deliver it to the application.
        if self.composing() {
            return Ok(BOOL(1));
        }
        let shift = shift_down();
        match scheme {
            Scheme::Avro => {
                let Some(ch) = keys::us_char(vk, shift) else {
                    return Ok(BOOL(0));
                };
                Ok(BOOL(self.avro_start(ch) as i32))
            }
            Scheme::UniBijoy => {
                let Some(base) = keys::us_char(vk, false) else {
                    return Ok(BOOL(0));
                };
                let mapped = lekhok_core::layout::keystroke(base, shift, altgr).is_some();
                Ok(BOOL(mapped as i32))
            }
        }
    }

    fn OnTestKeyUp(
        &self,
        _context: Ref<'_, ITfContext>,
        _wparam: WPARAM,
        _lparam: LPARAM,
    ) -> windows::core::Result<BOOL> {
        Ok(BOOL(0))
    }

    fn OnKeyDown(
        &self,
        context: Ref<'_, ITfContext>,
        wparam: WPARAM,
        _lparam: LPARAM,
    ) -> windows::core::Result<BOOL> {
        if !self.active.get() || is_simulated() {
            return Ok(BOOL(0));
        }
        let context = context.ok()?.clone();
        let vk = wparam.0 as u16;
        if is_modifier(vk) {
            return Ok(BOOL(0));
        }
        if !self.composing() {
            self.refresh_scheme();
        }
        let scheme = self.scheme.get();
        let altgr = control_down() && alt_down();
        if scheme == Scheme::Avro && (control_down() || alt_down()) {
            return Ok(BOOL(0));
        }
        if scheme == Scheme::UniBijoy && (control_down() || alt_down()) && !altgr {
            return Ok(BOOL(0));
        }

        if vk == VK_ESCAPE.0 {
            if self.composing() {
                self.cancel(&context);
                return Ok(BOOL(1));
            }
            return Ok(BOOL(0));
        }
        let sink: ITfCompositionSink = windows::core::IUnknownImpl::to_interface(self);
        if vk == VK_BACK.0 {
            return Ok(BOOL(self.backspace(&context, &sink)? as i32));
        }

        // The service ends the word and inserts the boundary itself. A claimed
        // key cannot be handed back to the application reliably in TSF.
        if vk == VK_SPACE.0 {
            if self.composing() {
                self.commit(&context);
                self.deliver_key(&context, vk, Some(' '));
                return Ok(BOOL(1));
            }
            return Ok(BOOL(0));
        }
        if vk == VK_RETURN.0 || vk == VK_TAB.0 || is_navigation(vk) {
            if self.composing() {
                self.commit(&context);
                self.deliver_key(&context, vk, None);
                return Ok(BOOL(1));
            }
            return Ok(BOOL(0));
        }

        let shift = shift_down();
        match scheme {
            Scheme::Avro => {
                let Some(ch) = keys::us_char(vk, shift) else {
                    if self.composing() {
                        self.commit(&context);
                        self.deliver_key(&context, vk, None);
                        return Ok(BOOL(1));
                    }
                    return Ok(BOOL(0));
                };
                if self.composing() && !self.accepts_avro(ch) {
                    self.commit(&context);
                    self.deliver_key(&context, vk, Some(ch));
                    return Ok(BOOL(1));
                }
                Ok(BOOL(self.feed_avro(&context, ch, &sink)? as i32))
            }
            Scheme::UniBijoy => {
                let Some(base) = keys::us_char(vk, false) else {
                    if self.composing() {
                        self.commit(&context);
                        self.deliver_key(&context, vk, None);
                        return Ok(BOOL(1));
                    }
                    return Ok(BOOL(0));
                };
                let mapped = lekhok_core::layout::keystroke(base, shift, altgr).is_some();
                if self.composing() && !mapped {
                    self.commit(&context);
                    self.deliver_key(&context, vk, keys::us_char(vk, shift));
                    return Ok(BOOL(1));
                }
                Ok(BOOL(
                    self.feed_unibijoy(&context, base, shift, altgr, &sink)? as i32,
                ))
            }
        }
    }

    fn OnKeyUp(
        &self,
        _context: Ref<'_, ITfContext>,
        _wparam: WPARAM,
        _lparam: LPARAM,
    ) -> windows::core::Result<BOOL> {
        Ok(BOOL(0))
    }

    fn OnPreservedKey(
        &self,
        _context: Ref<'_, ITfContext>,
        _guid: *const GUID,
    ) -> windows::core::Result<BOOL> {
        Ok(BOOL(0))
    }
}

impl ITfCompositionSink_Impl for TextService_Impl {
    fn OnCompositionTerminated(
        &self,
        _ecwrite: u32,
        _composition: Ref<'_, ITfComposition>,
    ) -> windows::core::Result<()> {
        globals::log("composition terminated by host");
        self.forget();
        Ok(())
    }
}
