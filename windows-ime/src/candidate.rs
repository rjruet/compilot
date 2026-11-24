//! TSF candidate-list UI element for the English suggestion profile.
//!
//! This is the display half only. The service decides when suggestions exist
//! and when the list should close; this object answers the TSF UI manager's
//! candidate queries.

use std::cell::RefCell;
use std::rc::Rc;

use windows::core::{implement, BOOL, BSTR, GUID};
use windows::Win32::UI::TextServices::{
    ITfCandidateListUIElement, ITfCandidateListUIElement_Impl, ITfDocumentMgr, ITfUIElement,
    ITfUIElement_Impl, TF_CLUIE_COUNT, TF_CLUIE_SELECTION, TF_CLUIE_STRING,
};

use crate::english::EnglishSuggestion;

const GUID_ENGLISH_CANDIDATES: GUID = GUID::from_u128(0x7a9e4d21_6c3b_4f80_b2d1_5e8a0c4f9d37);

pub struct CandidateModel {
    document: Option<ITfDocumentMgr>,
    suggestions: Vec<EnglishSuggestion>,
    selection: usize,
    shown: bool,
    flags: u32,
}

impl CandidateModel {
    pub fn new(document: ITfDocumentMgr, suggestions: Vec<EnglishSuggestion>) -> Self {
        Self {
            document: Some(document),
            suggestions,
            selection: 0,
            shown: false,
            flags: TF_CLUIE_COUNT | TF_CLUIE_SELECTION | TF_CLUIE_STRING,
        }
    }

    pub fn update(&mut self, suggestions: Vec<EnglishSuggestion>) {
        self.suggestions = suggestions;
        self.selection = 0;
        self.flags = TF_CLUIE_COUNT | TF_CLUIE_SELECTION | TF_CLUIE_STRING;
    }

    pub fn set_shown(&mut self, shown: bool) {
        self.shown = shown;
    }

    pub fn suggestions(&self) -> &[EnglishSuggestion] {
        &self.suggestions
    }
}

#[implement(ITfUIElement, ITfCandidateListUIElement)]
pub struct CandidateList {
    model: Rc<RefCell<CandidateModel>>,
}

impl CandidateList {
    pub fn new(document: ITfDocumentMgr, suggestions: Vec<EnglishSuggestion>) -> Self {
        Self {
            model: Rc::new(RefCell::new(CandidateModel::new(document, suggestions))),
        }
    }

    pub fn model(&self) -> Rc<RefCell<CandidateModel>> {
        self.model.clone()
    }
}

impl ITfUIElement_Impl for CandidateList_Impl {
    fn GetDescription(&self) -> windows::core::Result<BSTR> {
        Ok(BSTR::from("Lekhok English suggestions"))
    }

    fn GetGUID(&self) -> windows::core::Result<GUID> {
        Ok(GUID_ENGLISH_CANDIDATES)
    }

    fn Show(&self, bshow: BOOL) -> windows::core::Result<()> {
        self.model.borrow_mut().set_shown(bshow.as_bool());
        Ok(())
    }

    fn IsShown(&self) -> windows::core::Result<BOOL> {
        Ok(BOOL(self.model.borrow().shown as i32))
    }
}

impl ITfCandidateListUIElement_Impl for CandidateList_Impl {
    fn GetUpdatedFlags(&self) -> windows::core::Result<u32> {
        Ok(self.model.borrow().flags)
    }

    fn GetDocumentMgr(&self) -> windows::core::Result<ITfDocumentMgr> {
        self.model
            .borrow()
            .document
            .clone()
            .ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))
    }

    fn GetCount(&self) -> windows::core::Result<u32> {
        Ok(self.model.borrow().suggestions.len() as u32)
    }

    fn GetSelection(&self) -> windows::core::Result<u32> {
        Ok(self.model.borrow().selection as u32)
    }

    fn GetString(&self, uindex: u32) -> windows::core::Result<BSTR> {
        let model = self.model.borrow();
        let suggestion = model
            .suggestions
            .get(uindex as usize)
            .ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_INVALIDARG))?;
        Ok(BSTR::from(suggestion.text.as_str()))
    }

    fn GetPageIndex(
        &self,
        pindex: *mut u32,
        usize: u32,
        pupagecnt: *mut u32,
    ) -> windows::core::Result<()> {
        unsafe {
            if !pupagecnt.is_null() {
                *pupagecnt = 1;
            }
            if !pindex.is_null() && usize > 0 {
                *pindex = 0;
            }
        }
        Ok(())
    }

    fn SetPageIndex(&self, _pindex: *const u32, _upagecnt: u32) -> windows::core::Result<()> {
        Ok(())
    }

    fn GetCurrentPage(&self) -> windows::core::Result<u32> {
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_updates_and_resets_selection() {
        // The COM document manager is only required by TSF; the pure state can
        // be tested through a dummy-free helper by using the same fields.
        let mut model = CandidateModel {
            document: None,
            suggestions: vec![EnglishSuggestion {
                text: "back".into(),
                replace_chars: 0,
            }],
            selection: 0,
            shown: false,
            flags: 0,
        };
        model.update(vec![
            EnglishSuggestion {
                text: "back".into(),
                replace_chars: 2,
            },
            EnglishSuggestion {
                text: "back to you".into(),
                replace_chars: 2,
            },
        ]);
        assert_eq!(model.suggestions().len(), 2);
        assert_eq!(model.selection, 0);
        assert!(model.flags & TF_CLUIE_STRING != 0);
        assert_eq!(model.suggestions()[0].replace_chars, 2);
    }
}
