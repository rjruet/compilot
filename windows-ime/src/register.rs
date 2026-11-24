//! Registration for the Lekhok TSF text service.
//!
//! Everything is per-user: the COM class lives under
//! `HKCU\Software\Classes\CLSID`, and TSF stores the language profiles under
//! `HKCU\Software\Microsoft\CTF`. No administrator rights are required.

use std::path::Path;

use windows::core::{Interface as _, Result, GUID, HRESULT, PCWSTR};
use windows::Win32::Foundation::WIN32_ERROR;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyW, RegDeleteTreeW, RegSetValueExW, HKEY, HKEY_CLASSES_ROOT, REG_SZ,
};
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, CLSID_TF_InputProcessorProfiles, ITfCategoryMgr,
    ITfInputProcessorProfileMgr, ITfInputProcessorProfiles, GUID_TFCAT_TIP_KEYBOARD,
};

use crate::globals::{
    self, CLSID_LEKHOK_TEXT_SERVICE, DESCRIPTION_AVRO, DESCRIPTION_ENGLISH, DESCRIPTION_UNIBIJOY,
    GUID_PROFILE_AVRO, GUID_PROFILE_ENGLISH, GUID_PROFILE_UNIBIJOY, LANGID_EN_US,
};

fn wide_null(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn win32_error(status: WIN32_ERROR) -> windows::core::Error {
    windows::core::Error::from_hresult(HRESULT::from_win32(status.0))
}

fn set_string(root: HKEY, path: &str, name: Option<&str>, value: &str) -> Result<()> {
    let path = wide_null(path);
    let name = name.map(wide_null);
    let data = wide_null(value);
    unsafe {
        let mut key = HKEY::default();
        let status = RegCreateKeyW(root, PCWSTR(path.as_ptr()), &mut key);
        if status.0 != 0 {
            return Err(win32_error(status));
        }
        let bytes = std::slice::from_raw_parts(
            data.as_ptr() as *const u8,
            data.len() * std::mem::size_of::<u16>(),
        );
        let name_ptr = name
            .as_ref()
            .map_or(PCWSTR::null(), |value| PCWSTR(value.as_ptr()));
        let status = RegSetValueExW(key, name_ptr, None, REG_SZ, Some(bytes));
        let _ = RegCloseKey(key);
        if status.0 != 0 {
            return Err(win32_error(status));
        }
    }
    Ok(())
}

fn register_com_server(dll: &Path) -> Result<()> {
    let clsid = globals::guid_string(&CLSID_LEKHOK_TEXT_SERVICE);
    let key = format!("CLSID\\{clsid}\\InProcServer32");
    set_string(HKEY_CLASSES_ROOT, &key, None, &dll.to_string_lossy())?;
    set_string(HKEY_CLASSES_ROOT, &key, Some("ThreadingModel"), "Apartment")?;
    Ok(())
}

fn unregister_com_server() {
    let clsid = globals::guid_string(&CLSID_LEKHOK_TEXT_SERVICE);
    let key = wide_null(&format!("CLSID\\{clsid}"));
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CLASSES_ROOT, PCWSTR(key.as_ptr()));
    }
}

unsafe fn register_profile(
    profiles: &ITfInputProcessorProfiles,
    manager: &ITfInputProcessorProfileMgr,
    dll: &Path,
    profile: &GUID,
    description: &str,
) -> Result<()> {
    let description = wide_null(description);
    let icon = wide_null(&dll.to_string_lossy());
    manager.RegisterProfile(
        &CLSID_LEKHOK_TEXT_SERVICE,
        LANGID_EN_US,
        profile,
        &description,
        &icon,
        0,
        HKL::default(),
        0,
        false,
        0,
    )?;
    profiles.EnableLanguageProfile(&CLSID_LEKHOK_TEXT_SERVICE, LANGID_EN_US, profile, true)?;
    globals::log(&format!("registered profile {description:?}"));
    Ok(())
}

unsafe fn unregister_profile(
    profiles: &ITfInputProcessorProfiles,
    manager: &ITfInputProcessorProfileMgr,
    profile: &GUID,
) {
    let _ = manager.UnregisterProfile(&CLSID_LEKHOK_TEXT_SERVICE, LANGID_EN_US, profile, 0);
    let _ = profiles.RemoveLanguageProfile(&CLSID_LEKHOK_TEXT_SERVICE, LANGID_EN_US, profile);
}

pub fn register() -> Result<()> {
    globals::log("register: start");
    let dll = globals::dll_path()
        .ok_or_else(|| windows::core::Error::from_hresult(windows::Win32::Foundation::E_FAIL))?;
    globals::log(&format!("register: dll={}", dll.display()));
    register_com_server(&dll)?;
    globals::log("register: com server ok");

    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    globals::log(&format!("register: CoInitializeEx={com:?}"));
    let initialized = com.is_ok();
    let result = (|| -> Result<()> {
        unsafe {
            let profiles: ITfInputProcessorProfiles =
                CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
            globals::log("register: profiles created");
            profiles.Register(&CLSID_LEKHOK_TEXT_SERVICE)?;
            globals::log("register: profiles.Register ok");
            let manager: ITfInputProcessorProfileMgr = profiles.cast()?;
            globals::log("register: profile manager ok");
            register_profile(
                &profiles,
                &manager,
                &dll,
                &GUID_PROFILE_AVRO,
                DESCRIPTION_AVRO,
            )?;
            globals::log("register: avro profile ok");
            register_profile(
                &profiles,
                &manager,
                &dll,
                &GUID_PROFILE_UNIBIJOY,
                DESCRIPTION_UNIBIJOY,
            )?;
            globals::log("register: unibijoy profile ok");
            register_profile(
                &profiles,
                &manager,
                &dll,
                &GUID_PROFILE_ENGLISH,
                DESCRIPTION_ENGLISH,
            )?;
            globals::log("register: english profile ok");

            let categories: ITfCategoryMgr =
                CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
            categories.RegisterCategory(
                &CLSID_LEKHOK_TEXT_SERVICE,
                &GUID_TFCAT_TIP_KEYBOARD,
                &CLSID_LEKHOK_TEXT_SERVICE,
            )?;
            globals::log("register: category ok");
        }
        Ok(())
    })();

    if initialized {
        unsafe { CoUninitialize() };
    }
    match &result {
        Ok(()) => globals::log("register: ok"),
        Err(error) => globals::log(&format!("register: failed {error:?}")),
    }
    result
}

pub fn unregister() -> Result<()> {
    globals::log("unregister: start");
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let initialized = com.is_ok();
    unsafe {
        if let Ok(profiles) = CoCreateInstance::<_, ITfInputProcessorProfiles>(
            &CLSID_TF_InputProcessorProfiles,
            None,
            CLSCTX_INPROC_SERVER,
        ) {
            if let Ok(manager) = profiles.cast::<ITfInputProcessorProfileMgr>() {
                unregister_profile(&profiles, &manager, &GUID_PROFILE_AVRO);
                unregister_profile(&profiles, &manager, &GUID_PROFILE_UNIBIJOY);
                unregister_profile(&profiles, &manager, &GUID_PROFILE_ENGLISH);
            }
            let _ = profiles.Unregister(&CLSID_LEKHOK_TEXT_SERVICE);
        }
        if let Ok(categories) =
            CoCreateInstance::<_, ITfCategoryMgr>(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)
        {
            let _ = categories.UnregisterCategory(
                &CLSID_LEKHOK_TEXT_SERVICE,
                &GUID_TFCAT_TIP_KEYBOARD,
                &CLSID_LEKHOK_TEXT_SERVICE,
            );
        }
    }
    unregister_com_server();
    if initialized {
        unsafe { CoUninitialize() };
    }
    globals::log("unregister: ok");
    Ok(())
}
