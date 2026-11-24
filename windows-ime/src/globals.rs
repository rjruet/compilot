//! Process-wide state for the Lekhok TSF text service.

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use windows::core::GUID;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;

/// COM class id of the Lekhok text service.
pub const CLSID_LEKHOK_TEXT_SERVICE: GUID = GUID::from_u128(0x6f3b0a52_7e4c_4a57_9e3b_2d7c1a9f4b61);

/// Language profile for Avro phonetic input.
pub const GUID_PROFILE_AVRO: GUID = GUID::from_u128(0x9c2e4d71_3b5a_4f08_a6d2_8e1b7c5f0a93);

/// Language profile for classic Bijoy Unicode input. The historical
/// `UniBijoy` constant name and GUID are persisted compatibility identifiers.
pub const GUID_PROFILE_UNIBIJOY: GUID = GUID::from_u128(0xb47d2e19_6a83_4c05_9f1d_3e8a5c7b2d64);

/// Language profile for English next-word suggestions. This is an opt-in
/// profile; the normal US keyboard remains untouched.
pub const GUID_PROFILE_ENGLISH: GUID = GUID::from_u128(0xd5a7c2e1_4b96_4f38_8a1d_7c3e9b5f2a64);

/// English (United States). The TIP is listed under the installed UI language,
/// which is what makes it reachable with Win+Space on a default Windows setup.
pub const LANGID_EN_US: u16 = 0x0409;

pub const DESCRIPTION_AVRO: &str = "Lekhok Bengali (Avro phonetic)";
pub const DESCRIPTION_UNIBIJOY: &str = "Lekhok Bengali (Bijoy Classic Unicode)";
pub const DESCRIPTION_ENGLISH: &str = "Lekhok English (suggestions)";

static DLL_INSTANCE: AtomicIsize = AtomicIsize::new(0);
static REF_COUNT: AtomicU32 = AtomicU32::new(0);

pub fn set_dll_instance(module: HMODULE) {
    DLL_INSTANCE.store(module.0 as isize, Ordering::Relaxed);
}

pub fn dll_instance() -> HMODULE {
    HMODULE(DLL_INSTANCE.load(Ordering::Relaxed) as *mut c_void)
}

pub fn add_ref() {
    REF_COUNT.fetch_add(1, Ordering::Relaxed);
}

pub fn release_ref() {
    REF_COUNT.fetch_sub(1, Ordering::Relaxed);
}

pub fn object_count() -> u32 {
    REF_COUNT.load(Ordering::Relaxed)
}

/// Full path of the DLL that is currently running.
pub fn dll_path() -> Option<PathBuf> {
    let module = dll_instance();
    if module.0.is_null() {
        return None;
    }
    let mut buffer = vec![0u16; 32_768];
    let length = unsafe { GetModuleFileNameW(Some(module), &mut buffer) } as usize;
    if length == 0 {
        return None;
    }
    buffer.truncate(length);
    Some(PathBuf::from(String::from_utf16_lossy(&buffer)))
}

/// Optional diagnostics. Never logs typed characters: only counts, keys and
/// status strings, so the privacy promise holds even with logging enabled.
pub fn log(message: &str) {
    let Ok(path) = std::env::var("LEKHOK_IME_DEBUG") else {
        return;
    };
    if path.trim().is_empty() {
        return;
    }
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        use std::io::Write as _;
        let _ = writeln!(file, "{millis} {message}");
    }
}

/// `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}` for the registry.
pub fn guid_string(guid: &GUID) -> String {
    format!(
        "{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        guid.data1,
        guid.data2,
        guid.data3,
        guid.data4[0],
        guid.data4[1],
        guid.data4[2],
        guid.data4[3],
        guid.data4[4],
        guid.data4[5],
        guid.data4[6],
        guid.data4[7],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persisted_profile_guids_remain_stable() {
        assert_eq!(
            GUID_PROFILE_AVRO,
            GUID::from_u128(0x9c2e4d71_3b5a_4f08_a6d2_8e1b7c5f0a93)
        );
        assert_eq!(
            GUID_PROFILE_UNIBIJOY,
            GUID::from_u128(0xb47d2e19_6a83_4c05_9f1d_3e8a5c7b2d64)
        );
        assert_eq!(
            GUID_PROFILE_ENGLISH,
            GUID::from_u128(0xd5a7c2e1_4b96_4f38_8a1d_7c3e9b5f2a64)
        );
    }
}
