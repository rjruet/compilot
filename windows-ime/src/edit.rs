//! TSF edit sessions. All document changes must happen inside
//! `ITfEditSession::DoEditSession`.

use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::rc::Rc;

use windows::core::{implement, Interface as _, BOOL};
use windows::Win32::UI::TextServices::{
    ITfComposition, ITfCompositionSink, ITfContext, ITfContextComposition, ITfEditSession,
    ITfEditSession_Impl, ITfInsertAtSelection, ITfRange, INSERT_TEXT_AT_SELECTION_FLAGS,
    TF_AE_NONE, TF_ANCHOR_END, TF_SELECTION, TF_SELECTIONSTYLE,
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
