//! Lekhok's Windows TSF text service.
//!
//! A real in-process IME: Windows loads this DLL into the application that has
//! focus, and the service turns Latin keystrokes into Bengali through the same
//! offline core used by the Android keyboard and the desktop playground. All
//! processing stays in the host process; there is no network call and no
//! global keyboard hook.

#![cfg(windows)]
// The four COM exports are intentional; the MSVC linker's "should be PRIVATE"
// note is noise for an in-proc server.
#![allow(linker_messages)]

mod candidate;
mod candidate_window;
mod edit;
pub mod english;
mod globals;
mod keys;
mod register;
mod service;
mod state;

use std::ffi::c_void;
use std::panic;

use crate::globals::CLSID_LEKHOK_TEXT_SERVICE;
use crate::service::TextService;
use windows::core::{implement, IUnknown, Interface as _, Ref, BOOL, GUID, HRESULT};
use windows::Win32::Foundation::{
    CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_FAIL, E_POINTER, HMODULE, S_FALSE, S_OK,
};
use windows::Win32::System::Com::{IClassFactory, IClassFactory_Impl};
use windows::Win32::System::LibraryLoader::DisableThreadLibraryCalls;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;

#[implement(IClassFactory)]
struct ClassFactory;

impl ClassFactory {
    fn new() -> Self {
        globals::add_ref();
        Self
    }
}

impl Drop for ClassFactory {
    fn drop(&mut self) {
        globals::release_ref();
    }
}

impl IClassFactory_Impl for ClassFactory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<'_, IUnknown>,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> windows::core::Result<()> {
        unsafe {
            if ppv.is_null() {
                return Err(windows::core::Error::from_hresult(E_POINTER));
            }
            *ppv = std::ptr::null_mut();
            if outer.is_some() {
                return Err(windows::core::Error::from_hresult(CLASS_E_NOAGGREGATION));
            }
            let service: IUnknown = TextService::new().into();
            service.query(&*riid, ppv).ok()
        }
    }

    fn LockServer(&self, lock: BOOL) -> windows::core::Result<()> {
        if lock.as_bool() {
            globals::add_ref();
        } else {
            globals::release_ref();
        }
        Ok(())
    }
}

#[no_mangle]
pub extern "system" fn DllMain(module: HMODULE, reason: u32, _reserved: *mut c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        globals::set_dll_instance(module);
        unsafe {
            let _ = DisableThreadLibraryCalls(module);
        }
    }
    BOOL(1)
}

#[no_mangle]
pub extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    panic::catch_unwind(|| unsafe {
        if ppv.is_null() || rclsid.is_null() || riid.is_null() {
            return E_FAIL;
        }
        *ppv = std::ptr::null_mut();
        if *rclsid != CLSID_LEKHOK_TEXT_SERVICE {
            return CLASS_E_CLASSNOTAVAILABLE;
        }
        let factory: IUnknown = ClassFactory::new().into();
        factory.query(&*riid, ppv)
    })
    .unwrap_or(E_FAIL)
}

#[no_mangle]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    if globals::object_count() == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

#[no_mangle]
pub extern "system" fn DllRegisterServer() -> HRESULT {
    panic::catch_unwind(|| match register::register() {
        Ok(()) => S_OK,
        Err(error) => {
            globals::log(&format!("DllRegisterServer failed: {error:?}"));
            error.code()
        }
    })
    .unwrap_or(E_FAIL)
}

#[no_mangle]
pub extern "system" fn DllUnregisterServer() -> HRESULT {
    panic::catch_unwind(|| match register::unregister() {
        Ok(()) => S_OK,
        Err(error) => {
            globals::log(&format!("DllUnregisterServer failed: {error:?}"));
            error.code()
        }
    })
    .unwrap_or(E_FAIL)
}
