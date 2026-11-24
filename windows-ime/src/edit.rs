//! TSF edit sessions. All document changes must happen inside
//! `ITfEditSession::DoEditSession`.

use std::cell::{Cell, RefCell};
use std::mem::ManuallyDrop;
use std::rc::Rc;

use windows::core::{implement, Interface as _, BOOL};
use windows::Win32::Foundation::{E_FAIL, RECT};
use windows::Win32::UI::TextServices::{
    ITfComposition, ITfCompositionSink, ITfContext, ITfContextComposition, ITfEditSession,
    ITfEditSession_Impl, ITfInsertAtSelection, ITfRange, INSERT_TEXT_AT_SELECTION_FLAGS,
    TF_AE_NONE, TF_ANCHOR_END, TF_DEFAULT_SELECTION, TF_SELECTION, TF_SELECTIONSTYLE,
};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

/// Put the caret at the end of a range.
unsafe fn select_end(ec: u32, context: &ITfContext, range: &ITfRange) -> windows::core::Result<()> {
    range.Collapse(ec, TF_ANCHOR_END)?;
    let selection = TF_SELECTION {
        range: ManuallyDrop::new(Some(range.clone())),
        style: TF_SELECTIONSTYLE {
            ase: TF_AE_NONE,
            fInterimChar: BOOL(0),
        },
    };
    context.SetSelection(ec, &[selection])?;
    Ok(())
}

/// Start a composition for `text`, or replace the text of `existing`.
///
/// The resulting `ITfComposition` is written into `result` so the caller can
/// keep it for the next keystroke.
#[implement(ITfEditSession)]
pub struct CompositionSession {
    context: ITfContext,
    text: String,
    existing: Option<ITfComposition>,
    sink: ITfCompositionSink,
    result: Rc<RefCell<Option<ITfComposition>>>,
}

impl CompositionSession {
    pub fn new(
        context: ITfContext,
        text: String,
        existing: Option<ITfComposition>,
        sink: ITfCompositionSink,
        result: Rc<RefCell<Option<ITfComposition>>>,
    ) -> Self {
        Self {
            context,
            text,
            existing,
            sink,
            result,
        }
    }
}

impl ITfEditSession_Impl for CompositionSession_Impl {
    fn DoEditSession(&self, ec: u32) -> windows::core::Result<()> {
        let text = wide(&self.text);
        unsafe {
            if let Some(composition) = &self.existing {
                let range = composition.GetRange()?;
                range.SetText(ec, 0, &text)?;
                select_end(ec, &self.context, &range)?;
                *self.result.borrow_mut() = Some(composition.clone());
            } else if text.is_empty() {
                // A pending pre-base vowel or the Bijoy conversion key owns a
                // raw keystroke before it has visible text. Start a zero-width
                // composition at the caret instead of asking the host to insert
                // an empty string (Notepad rejects that path).
                let mut selection = [TF_SELECTION::default()];
                let mut fetched = 0u32;
                self.context.GetSelection(
                    ec,
                    TF_DEFAULT_SELECTION,
                    &mut selection,
                    &mut fetched,
                )?;
                if fetched == 0 {
                    return Err(windows::core::Error::from(E_FAIL));
                }
                let range = selection[0]
                    .range
                    .as_ref()
                    .cloned()
                    .ok_or_else(|| windows::core::Error::from(E_FAIL))?;
                range.Collapse(ec, TF_ANCHOR_END)?;
                let context_composition: ITfContextComposition = self.context.cast()?;
                let composition = context_composition.StartComposition(ec, &range, &self.sink)?;
                select_end(ec, &self.context, &range)?;
                *self.result.borrow_mut() = Some(composition);
            } else {
                let insert: ITfInsertAtSelection = self.context.cast()?;
                let range =
                    insert.InsertTextAtSelection(ec, INSERT_TEXT_AT_SELECTION_FLAGS(0), &text)?;
                let context_composition: ITfContextComposition = self.context.cast()?;
                let composition = context_composition.StartComposition(ec, &range, &self.sink)?;
                select_end(ec, &self.context, &range)?;
                *self.result.borrow_mut() = Some(composition);
            }
        }
        Ok(())
    }
}

/// End a composition while keeping its text (the word is finished).
#[implement(ITfEditSession)]
pub struct CommitSession {
    context: ITfContext,
    composition: ITfComposition,
    text: String,
}

impl CommitSession {
    pub fn new(context: ITfContext, composition: ITfComposition, text: String) -> Self {
        Self {
            context,
            composition,
            text,
        }
    }
}

impl ITfEditSession_Impl for CommitSession_Impl {
    fn DoEditSession(&self, ec: u32) -> windows::core::Result<()> {
        let text = wide(&self.text);
        unsafe {
            let range = self.composition.GetRange()?;
            range.SetText(ec, 0, &text)?;
            select_end(ec, &self.context, &range)?;
            self.composition.EndComposition(ec)?;
        }
        Ok(())
    }
}

/// Insert literal text at the current selection. Used for the delimiter that
/// ends a word (space, `?`, ...): TSF does not reliably pass a key back to the
/// application after a composition, so the service inserts it itself.
#[implement(ITfEditSession)]
pub struct InsertSession {
    context: ITfContext,
    text: String,
}

impl InsertSession {
    pub fn new(context: ITfContext, text: String) -> Self {
        Self { context, text }
    }
}

impl ITfEditSession_Impl for InsertSession_Impl {
    fn DoEditSession(&self, ec: u32) -> windows::core::Result<()> {
        let text = wide(&self.text);
        unsafe {
            let insert: ITfInsertAtSelection = self.context.cast()?;
            let range =
                insert.InsertTextAtSelection(ec, INSERT_TEXT_AT_SELECTION_FLAGS(0), &text)?;
            select_end(ec, &self.context, &range)?;
        }
        Ok(())
    }
}

/// Replace the characters immediately before the caret with `text`.
///
/// The English provider reports how much of the half-typed word a completion
/// covers. Inserting at the caret would duplicate that prefix, so acceptance
/// extends the selection backwards by `replace_chars` before writing.
#[implement(ITfEditSession)]
pub struct ReplaceSession {
    context: ITfContext,
    text: String,
    replace_chars: usize,
}

impl ReplaceSession {
    pub fn new(context: ITfContext, text: String, replace_chars: usize) -> Self {
        Self {
            context,
            text,
            replace_chars,
        }
    }
}

impl ITfEditSession_Impl for ReplaceSession_Impl {
    fn DoEditSession(&self, ec: u32) -> windows::core::Result<()> {
        let text = wide(&self.text);
        unsafe {
            let mut selection = [TF_SELECTION::default()];
            let mut fetched = 0u32;
            self.context
                .GetSelection(ec, TF_DEFAULT_SELECTION, &mut selection, &mut fetched)?;
            if fetched == 0 {
                return Err(windows::core::Error::from(E_FAIL));
            }
            let range = selection[0]
                .range
                .as_ref()
                .cloned()
                .ok_or_else(|| windows::core::Error::from(E_FAIL))?;
            range.Collapse(ec, TF_ANCHOR_END)?;
            if self.replace_chars > 0 {
                let mut shifted = 0i32;
                range.ShiftStart(
                    ec,
                    -(self.replace_chars as i32),
                    &mut shifted,
                    std::ptr::null(),
                )?;
            }
            range.SetText(ec, 0, &text)?;
            select_end(ec, &self.context, &range)?;
        }
        Ok(())
    }
}

/// Read the caret rectangle in screen coordinates without changing the
/// document. The popup uses it to sit next to the caret.
#[implement(ITfEditSession)]
pub struct CaretRectSession {
    context: ITfContext,
    result: Rc<Cell<Option<RECT>>>,
}

impl CaretRectSession {
    pub fn new(context: ITfContext, result: Rc<Cell<Option<RECT>>>) -> Self {
        Self { context, result }
    }
}

impl ITfEditSession_Impl for CaretRectSession_Impl {
    fn DoEditSession(&self, ec: u32) -> windows::core::Result<()> {
        unsafe {
            let mut selection = [TF_SELECTION::default()];
            let mut fetched = 0u32;
            self.context
                .GetSelection(ec, TF_DEFAULT_SELECTION, &mut selection, &mut fetched)?;
            if fetched == 0 {
                return Ok(());
            }
            let Some(range) = selection[0].range.as_ref().cloned() else {
                return Ok(());
            };
            let view = self.context.GetActiveView()?;
            let mut rect = RECT::default();
            let mut clipped = BOOL(0);
            view.GetTextExt(ec, &range, &mut rect, &mut clipped)?;
            self.result.set(Some(rect));
        }
        Ok(())
    }
}

/// Remove a composition's text (Escape, or Backspace on an empty buffer).
#[implement(ITfEditSession)]
pub struct CancelSession {
    composition: ITfComposition,
}

impl CancelSession {
    pub fn new(composition: ITfComposition) -> Self {
        Self { composition }
    }
}

impl ITfEditSession_Impl for CancelSession_Impl {
    fn DoEditSession(&self, ec: u32) -> windows::core::Result<()> {
        unsafe {
            let range = self.composition.GetRange()?;
            range.SetText(ec, 0, &[])?;
            self.composition.EndComposition(ec)?;
        }
        Ok(())
    }
}
