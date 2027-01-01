//! Encrypted, opt-in Google Drive backup and sync support.
//!
//! Security model:
//! - Backup payloads are encrypted on the desktop with a passphrase-derived
//!   key (Argon2id + AES-256-GCM) before any network call or local file write.
//! - OAuth uses Authorization Code + PKCE with a loopback redirect and the
//!   least-privilege `drive.file` scope for the visible shared
//!   `app.lekhok.desktop` folder. Legacy hidden `drive.appdata` backups are
//!   read only once for migration. The refresh token (and optional client
//!   secret) live in Windows Credential Manager; access tokens stay in memory.
//!   The optional remembered sync passphrase (opt-in) also lives only in
//!   Credential Manager under a separate account; it is never written to
//!   settings, backups, Drive payloads, diagnostics or logs.
//! - The local profile is protected with Windows DPAPI through the core
//!   `ProfileCipher` hook while keeping plaintext migration compatibility.
//! - No AI key, log, field text, URL, path or token is ever included in the
//!   backup content.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use rand::rngs::OsRng;
use rand::RngCore;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const DRIVE_SCOPE: &str = "https://www.googleapis.com/auth/drive.file";
pub const BACKUP_NAME: &str = "lekhok-profile.lekbackup";

/// Public Google OAuth desktop client ID for the `lekhok-sync` Cloud project.
/// It identifies Lekhok the app, not any user: every user signs in with their
/// own Google account and stores an encrypted snapshot in that account's own
/// Google Drive. `LEKHOK_GOOGLE_CLIENT_ID` can override it at build time.
pub const DEFAULT_GOOGLE_CLIENT_ID: &str =
    "551118804138-sahbkg6scur625l22bhvtqqfrjh0geg6.apps.googleusercontent.com";

mod google_oauth_build_defaults {
    include!(concat!(env!("OUT_DIR"), "/google_oauth_defaults.rs"));
}

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const REVOKE_URL: &str = "https://oauth2.googleapis.com/revoke";
const DRIVE_FILES_URL: &str = "https://www.googleapis.com/drive/v3/files";
const DRIVE_UPLOAD_URL: &str = "https://www.googleapis.com/upload/drive/v3/files";
const CREDENTIAL_SERVICE: &str = "app.lekhok.desktop.drive";
const REFRESH_TOKEN_ACCOUNT: &str = "oauth-refresh-token";
const CLIENT_SECRET_ACCOUNT: &str = "oauth-client-secret";
const CLIENT_ID_ACCOUNT: &str = "oauth-client-id";
const SYNC_PASSPHRASE_ACCOUNT: &str = "sync-passphrase";
const MAX_SYNC_PASSPHRASE_CHARS: usize = 256;
pub const MAX_BACKUP_BYTES: u64 = 64 * 1024 * 1024;
const MAX_DRIVE_RESPONSE_BYTES: u64 = 1024 * 1024;
const PROFILE_MAGIC: &[u8] = b"LEKHOKENC1\n";
const MIN_PASSPHRASE_CHARS: usize = 8;

// --- Local profile protection (Windows DPAPI) ------------------------------

#[derive(Debug, Clone, Copy, Default)]
pub struct DpapiProfileCipher;

/// Whether the on-disk profile is currently encrypted with Windows DPAPI.
/// A missing file reports `true` on Windows because the shell encrypts it on
/// the first save.
pub fn profile_is_protected(path: &Path) -> bool {
    match std::fs::read(path) {
        Ok(bytes) => bytes.starts_with(PROFILE_MAGIC),
        Err(_) => cfg!(windows),
    }
}

#[cfg(windows)]
mod dpapi {
    use super::*;
    use windows::Win32::Foundation::LocalFree;
    use windows::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    fn protect(plain: &[u8]) -> Result<Vec<u8>, String> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: plain.len() as u32,
            pbData: plain.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        unsafe {
            CryptProtectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
            .map_err(|error| format!("DPAPI protect failed: {error}"))?;
        }
        let bytes =
            unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
        unsafe {
            let _ = LocalFree(Some(windows::Win32::Foundation::HLOCAL(
                output.pbData as *mut core::ffi::c_void,
            )));
        }
        Ok(bytes)
    }

    fn unprotect(stored: &[u8]) -> Result<Vec<u8>, String> {
        let input = CRYPT_INTEGER_BLOB {
            cbData: stored.len() as u32,
            pbData: stored.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        unsafe {
            CryptUnprotectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
            .map_err(|error| format!("DPAPI unprotect failed: {error}"))?;
        }
        let bytes =
            unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
        unsafe {
            let _ = LocalFree(Some(windows::Win32::Foundation::HLOCAL(
                output.pbData as *mut core::ffi::c_void,
            )));
        }
        Ok(bytes)
    }

    pub fn encrypt_profile(plain: &[u8]) -> Result<Vec<u8>, String> {
        let protected = protect(plain)?;
        let mut out = PROFILE_MAGIC.to_vec();
        out.extend_from_slice(&protected);
        Ok(out)
    }

    pub fn decrypt_profile(stored: &[u8]) -> Result<Vec<u8>, String> {
        if !stored.starts_with(PROFILE_MAGIC) {
            return Err("not an encrypted Lekhok profile".into());
        }
        unprotect(&stored[PROFILE_MAGIC.len()..])
    }
}

#[cfg(not(windows))]
mod dpapi {
    pub fn encrypt_profile(_plain: &[u8]) -> Result<Vec<u8>, String> {
        Err("Windows DPAPI profile protection is available on Windows only.".into())
    }

    pub fn decrypt_profile(_stored: &[u8]) -> Result<Vec<u8>, String> {
        Err("Windows DPAPI profile protection is available on Windows only.".into())
    }
}

impl lekhok_core::engine::ProfileCipher for DpapiProfileCipher {
    fn encrypt(&self, plain: &[u8]) -> Result<Vec<u8>, String> {
        dpapi::encrypt_profile(plain)
    }

    fn decrypt(&self, stored: &[u8]) -> Result<Vec<u8>, String> {
        dpapi::decrypt_profile(stored)
    }
}

// --- Passphrase-encrypted backup envelope -----------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EncryptedBackup {
    format: String,
    version: u32,
    kdf: String,
    salt: String,
    m_cost_kib: u32,
    t_cost: u32,
    p_cost: u32,
    cipher: String,
    nonce: String,
    ciphertext: String,
    plain_sha256: String,
}

fn argon2_params(m_cost_kib: u32, t_cost: u32, p_cost: u32) -> Result<Params, String> {
    Params::new(m_cost_kib, t_cost, p_cost, Some(32))
        .map_err(|error| format!("Invalid backup KDF parameters: {error}"))
}

fn derive_backup_key(
    passphrase: &str,
    salt: &[u8],
    m_cost_kib: u32,
    t_cost: u32,
    p_cost: u32,
) -> Result<[u8; 32], String> {
    if passphrase.is_empty() {
        return Err("Enter a backup passphrase.".into());
    }
    if m_cost_kib < 8 * 1024 || t_cost == 0 || p_cost == 0 {
        return Err("Backup KDF parameters are below the allowed minimum.".into());
    }
    let params = argon2_params(m_cost_kib, t_cost, p_cost)?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = [0u8; 32];
    argon
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|error| format!("Could not derive the backup key: {error}"))?;
    Ok(key)
}

fn validate_new_passphrase(passphrase: &str) -> Result<(), String> {
    if passphrase.trim().is_empty() {
        return Err("Enter a backup passphrase.".into());
    }
    if passphrase.trim().chars().count() < MIN_PASSPHRASE_CHARS {
        return Err(format!(
            "Use a backup passphrase of at least {MIN_PASSPHRASE_CHARS} characters."
        ));
    }
    Ok(())
}

pub fn seal_backup_bytes(plain: &[u8], passphrase: &str) -> Result<String, String> {
    validate_new_passphrase(passphrase)?;
    let m_cost_kib = 19 * 1024;
    let t_cost = 2;
    let p_cost = 1;
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce_bytes);
    let key = derive_backup_key(passphrase, &salt, m_cost_kib, t_cost, p_cost)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|error| error.to_string())?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce_bytes), plain)
        .map_err(|_| "Could not encrypt the backup payload.".to_string())?;
    let mut digest = Sha256::new();
    digest.update(plain);
    let envelope = EncryptedBackup {
        format: "lekhok-encrypted-backup".into(),
        version: 1,
        kdf: "argon2id".into(),
        salt: STANDARD.encode(salt),
        m_cost_kib,
        t_cost,
        p_cost,
        cipher: "aes-256-gcm".into(),
        nonce: STANDARD.encode(nonce_bytes),
        ciphertext: STANDARD.encode(ciphertext),
        plain_sha256: hex_bytes(&digest.finalize()),
    };
    serde_json::to_string(&envelope).map_err(|error| error.to_string())
}

pub fn open_backup_bytes(serialized: &str, passphrase: &str) -> Result<Vec<u8>, String> {
    let envelope: EncryptedBackup = serde_json::from_str(serialized)
        .map_err(|_| "This file is not a valid Lekhok encrypted backup.".to_string())?;
    if envelope.format != "lekhok-encrypted-backup"
        || envelope.version != 1
        || envelope.kdf != "argon2id"
        || envelope.cipher != "aes-256-gcm"
    {
        return Err("Unsupported backup format or cipher.".into());
    }
    let salt = STANDARD
        .decode(envelope.salt.as_bytes())
        .map_err(|_| "Corrupted backup salt.".to_string())?;
    let nonce = STANDARD
        .decode(envelope.nonce.as_bytes())
        .map_err(|_| "Corrupted backup nonce.".to_string())?;
    if nonce.len() != 12 || salt.len() < 8 || salt.len() > 64 {
        return Err("Corrupted backup cryptographic metadata.".into());
    }
    if envelope.m_cost_kib < 8 * 1024
        || envelope.m_cost_kib > 512 * 1024
        || envelope.t_cost == 0
        || envelope.t_cost > 8
        || envelope.p_cost == 0
        || envelope.p_cost > 4
    {
        return Err("Backup KDF parameters are outside the allowed range.".into());
    }
    let ciphertext = STANDARD
        .decode(envelope.ciphertext.as_bytes())
        .map_err(|_| "Corrupted backup ciphertext.".to_string())?;
    let key = derive_backup_key(
        passphrase,
        &salt,
        envelope.m_cost_kib,
        envelope.t_cost,
        envelope.p_cost,
    )?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|error| error.to_string())?;
    let plain = cipher
        .decrypt(Nonce::from_slice(&nonce), ciphertext.as_ref())
        .map_err(|_| "Wrong passphrase or corrupted backup.".to_string())?;
    let mut digest = Sha256::new();
    digest.update(&plain);
    if !hex_bytes(&digest.finalize()).eq_ignore_ascii_case(&envelope.plain_sha256) {
        return Err("Backup content checksum mismatch.".into());
    }
    Ok(plain)
}

fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

// --- OAuth PKCE helpers ------------------------------------------------------

pub fn pkce_pair() -> (String, String) {
    let mut verifier_bytes = [0u8; 32];
    OsRng.fill_bytes(&mut verifier_bytes);
    let verifier = URL_SAFE_NO_PAD.encode(verifier_bytes);
    let mut digest = Sha256::new();
    digest.update(verifier.as_bytes());
    let challenge = URL_SAFE_NO_PAD.encode(digest.finalize());
    (verifier, challenge)
}

pub fn oauth_state() -> String {
    let mut bytes = [0u8; 24];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn percent_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push_str(&format!("{byte:02X}"));
        }
    }
    out
}

pub fn auth_url(client_id: &str, redirect_uri: &str, state: &str, challenge: &str) -> String {
    format!(
        "{AUTH_URL}?response_type=code&client_id={}&redirect_uri={}&scope={}&access_type=offline&prompt=consent&include_granted_scopes=true&state={}&code_challenge={}&code_challenge_method=S256",
        percent_encode(client_id),
        percent_encode(redirect_uri),
        percent_encode(DRIVE_SCOPE),
        percent_encode(state),
        percent_encode(challenge),
    )
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    expires_in: Option<u64>,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    error_description: Option<String>,
}

fn parse_token_response(status: u16, body: &str) -> Result<(String, Option<String>, u64), String> {
    let parsed: TokenResponse = serde_json::from_str(body)
        .map_err(|_| format!("OAuth token response was not JSON (HTTP {status})."))?;
    if status >= 400 || parsed.error.is_some() {
        return Err(parsed
            .error_description
            .or(parsed.error)
            .unwrap_or_else(|| format!("OAuth token request failed (HTTP {status}).")));
    }
    Ok((
        parsed.access_token,
        parsed.refresh_token,
        parsed.expires_in.unwrap_or(3600),
    ))
}

/// Extract an authorization code from an OAuth loopback redirect request line.
pub fn parse_loopback_code(request_line: &str, expected_state: &str) -> Result<String, String> {
    let target = request_line.split_whitespace().nth(1).unwrap_or("");
    let query = target.split_once('?').map(|(_, q)| q).unwrap_or("");
    let mut code = None;
    let mut state = None;
    let mut error = None;
    for pair in query.split('&') {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let value = percent_decode(value);
        match key {
            "code" => code = Some(value),
            "state" => state = Some(value),
            "error" => error = Some(value),
            _ => {}
        }
    }
    if let Some(error) = error {
        return Err(format!("Google sign-in was cancelled or refused: {error}"));
    }
    if state.as_deref() != Some(expected_state) {
        return Err("OAuth state mismatch.".into());
    }
    code.filter(|value| !value.is_empty())
        .ok_or_else(|| "OAuth redirect did not include a code.".into())
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(decoded) = u8::from_str_radix(
                std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap_or(""),
                16,
            ) {
                out.push(decoded);
                index += 3;
                continue;
            }
        }
        out.push(if bytes[index] == b'+' {
            b' '
        } else {
            bytes[index]
        });
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn credential_entry(account: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(CREDENTIAL_SERVICE, account)
        .map_err(|error| format!("Credential store unavailable: {error}"))
}

pub fn store_refresh_token(token: &str) -> Result<(), String> {
    let entry = credential_entry(REFRESH_TOKEN_ACCOUNT)?;
    if token.is_empty() {
        return clear_refresh_token();
    }
    entry
        .set_password(token)
        .map_err(|error| format!("Could not save the Google Drive session: {error}"))
}

pub fn load_refresh_token() -> Option<String> {
    credential_entry(REFRESH_TOKEN_ACCOUNT)
        .ok()?
        .get_password()
        .ok()
        .filter(|token| !token.trim().is_empty())
}

pub fn clear_refresh_token() -> Result<(), String> {
    match credential_entry(REFRESH_TOKEN_ACCOUNT)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(format!("Could not clear the Google Drive session: {error}")),
    }
}

/// Narrow seam for the remembered sync passphrase so tests can exercise the
/// validate/store/load/clear behavior without writing into the real vault.
trait SecretStore {
    fn set(&self, account: &str, value: &str) -> Result<(), String>;
    fn get(&self, account: &str) -> Option<String>;
    fn delete(&self, account: &str) -> Result<(), String>;
}

struct SystemSecretStore;

impl SecretStore for SystemSecretStore {
    fn set(&self, account: &str, value: &str) -> Result<(), String> {
        credential_entry(account)?
            .set_password(value)
            .map_err(|error| {
                format!("Could not save the sync passphrase in Windows Credential Manager: {error}")
            })
    }

    fn get(&self, account: &str) -> Option<String> {
        credential_entry(account)
            .ok()?
            .get_password()
            .ok()
            .filter(|value| !value.is_empty())
    }

    fn delete(&self, account: &str) -> Result<(), String> {
        match credential_entry(account)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(format!(
                "Could not clear the remembered sync passphrase: {error}"
            )),
        }
    }
}

fn validate_sync_passphrase(passphrase: &str) -> Result<(), String> {
    let count = passphrase.trim().chars().count();
    if count == 0 {
        return Err("Enter a sync passphrase.".into());
    }
    if count < MIN_PASSPHRASE_CHARS {
        return Err(format!(
            "Use a sync passphrase of at least {MIN_PASSPHRASE_CHARS} characters."
        ));
    }
    if passphrase.chars().count() > MAX_SYNC_PASSPHRASE_CHARS {
        return Err("The sync passphrase is too long to remember on this PC.".into());
    }
    Ok(())
}

fn store_sync_passphrase_in(store: &dyn SecretStore, passphrase: &str) -> Result<(), String> {
    validate_sync_passphrase(passphrase)?;
    store.set(SYNC_PASSPHRASE_ACCOUNT, passphrase)
}

fn load_sync_passphrase_in(store: &dyn SecretStore) -> Option<String> {
    store
        .get(SYNC_PASSPHRASE_ACCOUNT)
        .filter(|value| !value.trim().is_empty())
}

fn clear_sync_passphrase_in(store: &dyn SecretStore) -> Result<(), String> {
    store.delete(SYNC_PASSPHRASE_ACCOUNT)
}

/// Opt-in remembered sync passphrase in Windows Credential Manager. It is never
/// written to desktop settings, backups, Drive snapshots, or logs.
pub fn store_sync_passphrase(passphrase: &str) -> Result<(), String> {
    store_sync_passphrase_in(&SystemSecretStore, passphrase)
}

pub fn load_sync_passphrase() -> Option<String> {
    load_sync_passphrase_in(&SystemSecretStore)
}

pub fn has_sync_passphrase() -> bool {
    load_sync_passphrase().is_some()
}

pub fn clear_sync_passphrase() -> Result<(), String> {
    clear_sync_passphrase_in(&SystemSecretStore)
}

fn non_empty_trimmed(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

/// Effective built-in Google OAuth desktop client ID. A build-time
/// `LEKHOK_GOOGLE_CLIENT_ID` override wins; otherwise the public `lekhok-sync`
/// desktop client ID is used.
pub fn default_google_client_id() -> &'static str {
    non_empty_trimmed(google_oauth_build_defaults::BUILD_GOOGLE_CLIENT_ID)
        .unwrap_or(DEFAULT_GOOGLE_CLIENT_ID)
}

/// Whether this build embedded the Google OAuth desktop client secret from
/// `LEKHOK_GOOGLE_CLIENT_SECRET`. Only reports presence, never the value.
pub fn has_builtin_google_client_secret() -> bool {
    builtin_google_client_secret().is_some()
}

fn builtin_google_client_secret() -> Option<&'static str> {
    non_empty_trimmed(google_oauth_build_defaults::BUILD_GOOGLE_CLIENT_SECRET)
}

/// A resolved OAuth desktop client for one sign-in or Drive call. The secret
/// stays in memory for this call only; built-in secrets are never persisted
/// to settings, Credential Manager, backups or logs.
pub(crate) struct ResolvedOAuthClient {
    pub client_id: String,
    pub client_secret: String,
    /// A user-supplied secret that may be stored in Windows Credential Manager
    /// only after Google accepts the sign-in.
    pub secret_to_store: Option<String>,
    /// True when the build's embedded secret was selected; any stale stored
    /// override for another client is cleared after a successful sign-in.
    pub uses_embedded_secret: bool,
}

/// Pure resolver used by `resolve_oauth_client` and unit tests. A blank client
/// ID selects the built-in Lekhok desktop client; a non-empty ID is a user
/// override. Secrets never cross between the built-in client and an override.
fn resolve_oauth_client_parts(
    override_client_id: &str,
    provided_secret: Option<&str>,
    stored_secret: Option<&str>,
    default_id: &str,
    default_secret: Option<&str>,
) -> Result<ResolvedOAuthClient, String> {
    let override_id = override_client_id.trim();
    let using_default = override_id.is_empty();
    let client_id = if using_default {
        default_id.trim()
    } else {
        override_id
    };
    if client_id.is_empty() {
        return Err("Enter a Google OAuth desktop client ID under Advanced first.".into());
    }
    if client_id.chars().count() > 256 {
        return Err("The Google OAuth client ID is too long.".into());
    }
    let provided = non_empty_trimmed(provided_secret);
    let stored = non_empty_trimmed(stored_secret);
    let embedded = non_empty_trimmed(default_secret);
    let (client_secret, secret_to_store, uses_embedded_secret) = if let Some(secret) = provided {
        (secret.to_string(), Some(secret.to_string()), false)
    } else if let Some(secret) = stored {
        (secret.to_string(), None, false)
    } else if using_default {
        if let Some(secret) = embedded {
            (secret.to_string(), None, true)
        } else {
            return Err(
                "This build has no embedded Google OAuth client secret. Use an official Lekhok build, rebuild with LEKHOK_GOOGLE_CLIENT_SECRET set, or enter a custom OAuth client ID and secret under Settings -> Sync -> Advanced."
                    .into(),
            );
        }
    } else {
        return Err(
            "Enter the Google OAuth desktop client secret for your custom client ID under Advanced."
                .into(),
        );
    };
    Ok(ResolvedOAuthClient {
        client_id: client_id.to_string(),
        client_secret,
        secret_to_store,
        uses_embedded_secret,
    })
}

/// Resolve the effective Google OAuth desktop client for a command. Blank
/// Advanced fields use the built-in Lekhok client and embedded build secret;
/// explicit fields override it for custom Google Cloud projects.
pub(crate) fn resolve_oauth_client(
    override_client_id: &str,
    provided_secret: Option<&str>,
) -> Result<ResolvedOAuthClient, String> {
    let override_id = override_client_id.trim();
    let using_default = override_id.is_empty();
    let default_id = default_google_client_id();
    let lookup_id = if using_default {
        default_id.trim()
    } else {
        override_id
    };
    let stored = if non_empty_trimmed(provided_secret).is_none() && !lookup_id.is_empty() {
        load_stored_client_secret_for(lookup_id, !using_default)
    } else {
        None
    };
    resolve_oauth_client_parts(
        override_client_id,
        provided_secret,
        stored.as_deref(),
        default_id,
        builtin_google_client_secret(),
    )
}

/// Store a user-supplied OAuth override secret, bound to the client ID it was
/// entered for. Built-in build-time secrets are never sent here.
pub fn store_client_secret_for(client_id: &str, secret: &str) -> Result<(), String> {
    let client_id = client_id.trim();
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        return clear_client_secret();
    }
    if client_id.is_empty() {
        return Err("A Google OAuth client ID is required before storing its secret.".into());
    }
    let entry = credential_entry(CLIENT_SECRET_ACCOUNT)?;
    entry
        .set_password(trimmed)
        .map_err(|error| format!("Could not save the Google OAuth client secret: {error}"))?;
    let id_entry = match credential_entry(CLIENT_ID_ACCOUNT) {
        Ok(entry) => entry,
        Err(error) => {
            let _ = clear_client_secret();
            return Err(error);
        }
    };
    if let Err(error) = id_entry.set_password(client_id) {
        let _ = clear_client_secret();
        return Err(format!(
            "Could not save the Google OAuth client binding: {error}"
        ));
    }
    Ok(())
}

pub fn load_client_secret() -> Option<String> {
    credential_entry(CLIENT_SECRET_ACCOUNT)
        .ok()?
        .get_password()
        .ok()
        .filter(|secret| !secret.trim().is_empty())
}

fn load_stored_client_secret_for(client_id: &str, allow_legacy: bool) -> Option<String> {
    let secret = load_client_secret()?;
    let associated = credential_entry(CLIENT_ID_ACCOUNT)
        .ok()
        .and_then(|entry| entry.get_password().ok())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    match associated {
        Some(id) if id == client_id.trim() => Some(secret),
        Some(_) => None,
        // Version 0.1.24 stored only the secret; trust that legacy entry only
        // for an explicit custom client ID, never for the built-in default.
        None if allow_legacy => Some(secret),
        None => None,
    }
}

pub fn clear_client_secret() -> Result<(), String> {
    let mut result = Ok(());
    for account in [CLIENT_SECRET_ACCOUNT, CLIENT_ID_ACCOUNT] {
        match credential_entry(account)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => {}
            Err(error) => {
                result = Err(format!(
                    "Could not clear the Google OAuth client secret: {error}"
                ));
            }
        }
    }
    result
}

// --- Drive client ------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveStatus {
    pub client_id_configured: bool,
    pub client_secret_stored: bool,
    pub connected: bool,
    pub file_id: Option<String>,
    pub last_sync_unix: Option<u64>,
    pub last_hash: Option<String>,
    pub last_content_hash: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct SyncMetadata {
    file_id: Option<String>,
    last_sync_unix: Option<u64>,
    last_hash: Option<String>,
    last_content_hash: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DriveFile {
    id: String,
    #[serde(default)]
    #[serde(rename = "modifiedTime")]
    #[allow(dead_code)]
    modified_time: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DriveList {
    #[serde(default)]
    files: Vec<DriveFile>,
}

struct DriveSession {
    access_token: String,
    expires_at: u64,
}

pub struct DriveClient {
    session: std::sync::Mutex<Option<DriveSession>>,
    metadata_path: PathBuf,
}

impl DriveClient {
    pub fn new(app_data_dir: PathBuf) -> Self {
        Self {
            session: std::sync::Mutex::new(None),
            metadata_path: app_data_dir.join("drive-sync.json"),
        }
    }

    fn metadata(&self) -> SyncMetadata {
        std::fs::read_to_string(&self.metadata_path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    fn save_metadata(&self, metadata: &SyncMetadata) {
        if let Some(parent) = self.metadata_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(metadata) {
            let tmp = self.metadata_path.with_extension("json.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, &self.metadata_path);
            }
        }
    }

    pub fn connected(&self) -> bool {
        load_refresh_token().is_some()
    }

    pub fn stored_content_hash(&self) -> Option<String> {
        self.metadata().last_content_hash
    }

    /// Mark a successful Drive restore after the payload has been verified and
    /// applied. A failed passphrase or bad payload must not update sync state.
    pub fn record_restore(&self, content_hash: &str) {
        let mut metadata = self.metadata();
        metadata.last_sync_unix = Some(now_unix());
        metadata.last_content_hash = Some(content_hash.to_string());
        self.save_metadata(&metadata);
    }

    pub fn status(&self, client_id_from_settings: &str) -> DriveStatus {
        let metadata = self.metadata();
        let connected = load_refresh_token().is_some();
        let client_id_configured =
            !client_id_from_settings.trim().is_empty() || !default_google_client_id().is_empty();
        let client_secret_stored = load_client_secret().is_some();
        DriveStatus {
            client_id_configured,
            client_secret_stored,
            connected,
            file_id: metadata.file_id,
            last_sync_unix: metadata.last_sync_unix,
            last_hash: metadata.last_hash,
            last_content_hash: metadata.last_content_hash,
            message: if connected {
                if !client_id_configured {
                    "Google session saved; enter a Google OAuth client ID to sync.".into()
                } else {
                    "Connected to Google Drive.".into()
                }
            } else if !client_id_configured {
                "Enter a Google OAuth desktop client ID, then click Sync.".into()
            } else {
                "Not connected. Click Sync to sign in with Google Drive.".into()
            },
        }
    }

    fn ensure_access_token(
        &self,
        client_id: &str,
        client_secret: Option<&str>,
    ) -> Result<String, String> {
        if client_id.trim().is_empty() {
            return Err("Enter a Google OAuth desktop client ID first.".into());
        }
        if let Ok(mut guard) = self.session.lock() {
            if let Some(session) = guard.as_ref() {
                if session.expires_at > now_unix() + 60 {
                    return Ok(session.access_token.clone());
                }
            }
            let refresh =
                load_refresh_token().ok_or_else(|| "Connect Google Drive first.".to_string())?;
            let (token, expires) =
                refresh_access_token_with_client(&refresh, client_id.trim(), client_secret)?;
            *guard = Some(DriveSession {
                access_token: token.clone(),
                expires_at: now_unix() + expires,
            });
            return Ok(token);
        }
        Err("Google Drive session lock is unavailable.".into())
    }

    pub fn connect(
        &self,
        client_id: &str,
        client_secret: Option<&str>,
    ) -> Result<DriveStatus, String> {
        if client_id.trim().is_empty() {
            return Err("Enter a Google OAuth desktop client ID first.".into());
        }
        let listener = TcpListener::bind("127.0.0.1:0")
            .map_err(|error| format!("Could not open the local sign-in listener: {error}"))?;
        let port = listener
            .local_addr()
            .map_err(|error| error.to_string())?
            .port();
        let redirect = format!("http://127.0.0.1:{port}/callback");
        let (verifier, challenge) = pkce_pair();
        let state = oauth_state();
        let url = auth_url(client_id.trim(), &redirect, &state, &challenge);
        open_external_url(&url)?;
        listener
            .set_nonblocking(true)
            .map_err(|error| error.to_string())?;
        let deadline = std::time::Instant::now() + Duration::from_secs(180);
        let mut request_line = String::new();
        while std::time::Instant::now() < deadline {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                    let mut buffer = [0u8; 4096];
                    let read = stream.read(&mut buffer).unwrap_or(0);
                    let request = String::from_utf8_lossy(&buffer[..read]);
                    request_line = request.lines().next().unwrap_or("").to_string();
                    let body = "<!doctype html><html><body><h3>Lekhok Google Drive</h3><p>You can close this tab and return to Lekhok.</p></body></html>";
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(response.as_bytes());
                    break;
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(120));
                }
                Err(error) => return Err(format!("Local sign-in listener failed: {error}")),
            }
        }
        if request_line.is_empty() {
            return Err("Google sign-in timed out. Try Connect again.".into());
        }
        let code = parse_loopback_code(&request_line, &state)?;
        let (access_token, refresh_token, expires_in) =
            exchange_code(client_id.trim(), &code, &redirect, &verifier, client_secret)?;
        let refresh = refresh_token.ok_or_else(|| {
            "Google did not return a refresh token. Remove Lekhok from your Google account permissions and connect again.".to_string()
        })?;
        store_refresh_token(&refresh)?;
        if let Ok(mut guard) = self.session.lock() {
            *guard = Some(DriveSession {
                access_token,
                expires_at: now_unix() + expires_in,
            });
        }
        Ok(self.status(client_id))
    }

    pub fn disconnect(
        &self,
        client_id: &str,
        client_secret: Option<&str>,
    ) -> Result<DriveStatus, String> {
        if let Some(refresh) = load_refresh_token() {
            if let Ok(token) = self.ensure_access_token(client_id, client_secret) {
                let _ = revoke_token(&token);
            } else {
                let _ = revoke_token(&refresh);
            }
        }
        let _ = clear_refresh_token();
        let _ = clear_client_secret();
        if let Ok(mut guard) = self.session.lock() {
            *guard = None;
        }
        let _ = std::fs::remove_file(&self.metadata_path);
        Ok(self.status(client_id))
    }

    fn find_backup_id(&self, token: &str) -> Result<Option<String>, String> {
        let query = format!("name='{BACKUP_NAME}' and trashed=false");
        let url = format!(
            "{DRIVE_FILES_URL}?spaces=appDataFolder&q={}&fields=files(id,name,modifiedTime,size)",
            percent_encode(&query)
        );
        let body = drive_get(&url, token, MAX_DRIVE_RESPONSE_BYTES)?;
        let parsed: DriveList =
            serde_json::from_str(&body).map_err(|error| format!("Drive list failed: {error}"))?;
        Ok(parsed.files.into_iter().next().map(|file| file.id))
    }

    pub fn upload_backup(
        &self,
        client_id: &str,
        client_secret: Option<&str>,
        serialized_envelope: &str,
        content_hash: &str,
    ) -> Result<DriveStatus, String> {
        let token = self.ensure_access_token(client_id, client_secret)?;
        let existing = self.find_backup_id(&token)?;
        let file_id = match existing {
            Some(id) => {
                let url = format!("{DRIVE_UPLOAD_URL}/{id}?uploadType=media");
                drive_upload(&url, &token, serialized_envelope.as_bytes(), "PATCH")?;
                id
            }
            None => {
                let metadata = serde_json::json!({
                    "name": BACKUP_NAME,
                    "parents": ["appDataFolder"]
                })
                .to_string();
                let create =
                    drive_post_json(&format!("{DRIVE_FILES_URL}?fields=id"), &token, &metadata)?;
                let created: serde_json::Value = serde_json::from_str(&create)
                    .map_err(|error| format!("Drive create response failed: {error}"))?;
                let id = created
                    .get("id")
                    .and_then(|value| value.as_str())
                    .ok_or_else(|| "Drive did not return a file id.".to_string())?
                    .to_string();
                let url = format!("{DRIVE_UPLOAD_URL}/{id}?uploadType=media");
                drive_upload(&url, &token, serialized_envelope.as_bytes(), "PATCH")?;
                id
            }
        };
        let hash = sha256_hex(serialized_envelope.as_bytes());
        let metadata = SyncMetadata {
            file_id: Some(file_id),
            last_sync_unix: Some(now_unix()),
            last_hash: Some(hash),
            last_content_hash: Some(content_hash.to_string()),
        };
        self.save_metadata(&metadata);
        Ok(self.status(client_id))
    }

    pub fn download_backup(
        &self,
        client_id: &str,
        client_secret: Option<&str>,
    ) -> Result<String, String> {
        let token = self.ensure_access_token(client_id, client_secret)?;
        let file_id = self
            .find_backup_id(&token)?
            .or_else(|| self.metadata().file_id)
            .ok_or_else(|| "No Lekhok backup exists in Google Drive yet.".to_string())?;
        let url = format!("{DRIVE_FILES_URL}/{file_id}?alt=media");
        let body = drive_get(&url, &token, MAX_BACKUP_BYTES)?;
        if body.len() as u64 > MAX_BACKUP_BYTES {
            return Err("Google Drive backup exceeds the allowed size.".into());
        }
        Ok(body)
    }
}

fn drive_get(url: &str, token: &str, max_bytes: u64) -> Result<String, String> {
    let response = lekhok_core::ai::http_agent()
        .get(url)
        .set("Authorization", &format!("Bearer {token}"))
        .timeout(Duration::from_secs(60))
        .call()
        .map_err(|error| format!("Google Drive request failed: {error}"))?;
    let mut reader = response.into_reader().take(max_bytes.saturating_add(1));
    let mut body = String::new();
    reader
        .read_to_string(&mut body)
        .map_err(|error| format!("Google Drive read failed: {error}"))?;
    if body.len() as u64 > max_bytes {
        return Err("Google Drive response exceeded the allowed size.".into());
    }
    Ok(body)
}

fn drive_post_json(url: &str, token: &str, body: &str) -> Result<String, String> {
    let response = lekhok_core::ai::http_agent()
        .post(url)
        .set("Authorization", &format!("Bearer {token}"))
        .set("Content-Type", "application/json")
        .timeout(Duration::from_secs(60))
        .send_string(body)
        .map_err(|error| format!("Google Drive request failed: {error}"))?;
    response
        .into_string()
        .map_err(|error| format!("Google Drive read failed: {error}"))
}

fn drive_upload(url: &str, token: &str, bytes: &[u8], method: &str) -> Result<(), String> {
    let response = lekhok_core::ai::http_agent()
        .request(method, url)
        .set("Authorization", &format!("Bearer {token}"))
        .set("Content-Type", "application/octet-stream")
        .timeout(Duration::from_secs(180))
        .send_bytes(bytes)
        .map_err(|error| format!("Google Drive upload failed: {error}"))?;
    let _ = response.into_string();
    Ok(())
}

fn append_client_secret(body: &mut String, client_secret: Option<&str>) {
    if let Some(secret) = client_secret
        .map(str::trim)
        .filter(|secret| !secret.is_empty())
    {
        body.push_str("&client_secret=");
        body.push_str(&percent_encode(secret));
    }
}

fn exchange_code(
    client_id: &str,
    code: &str,
    redirect_uri: &str,
    verifier: &str,
    client_secret: Option<&str>,
) -> Result<(String, Option<String>, u64), String> {
    let mut body = format!(
        "client_id={}&code={}&code_verifier={}&grant_type=authorization_code&redirect_uri={}",
        percent_encode(client_id),
        percent_encode(code),
        percent_encode(verifier),
        percent_encode(redirect_uri),
    );
    append_client_secret(&mut body, client_secret);
    let response = lekhok_core::ai::http_agent()
        .post(TOKEN_URL)
        .set("Content-Type", "application/x-www-form-urlencoded")
        .timeout(Duration::from_secs(60))
        .send_string(&body)
        .map_err(|error| format!("Google token exchange failed: {error}"))?;
    let status = response.status();
    let text = response
        .into_string()
        .map_err(|error| format!("Google token response failed: {error}"))?;
    parse_token_response(status, &text)
}

fn refresh_access_token_with_client(
    refresh_token: &str,
    client_id: &str,
    client_secret: Option<&str>,
) -> Result<(String, u64), String> {
    let mut body = format!(
        "client_id={}&refresh_token={}&grant_type=refresh_token",
        percent_encode(client_id),
        percent_encode(refresh_token),
    );
    append_client_secret(&mut body, client_secret);
    let response = lekhok_core::ai::http_agent()
        .post(TOKEN_URL)
        .set("Content-Type", "application/x-www-form-urlencoded")
        .timeout(Duration::from_secs(60))
        .send_string(&body)
        .map_err(|error| format!("Google token refresh failed: {error}"))?;
    let status = response.status();
    let text = response
        .into_string()
        .map_err(|error| format!("Google token response failed: {error}"))?;
    let (token, _refresh, expires_in) = parse_token_response(status, &text)?;
    Ok((token, expires_in))
}

fn revoke_token(token: &str) -> Result<(), String> {
    let body = format!("token={}", percent_encode(token));
    let response = lekhok_core::ai::http_agent()
        .post(REVOKE_URL)
        .set("Content-Type", "application/x-www-form-urlencoded")
        .timeout(Duration::from_secs(30))
        .send_string(&body)
        .map_err(|error| format!("Google revoke failed: {error}"))?;
    let _ = response.into_string();
    Ok(())
}

/// Open a fixed HTTPS link in the default browser. Only HTTPS URLs are
/// accepted; callers construct the URL from a pinned destination or OAuth
/// endpoint. No frontend-supplied URL is passed directly.
pub(crate) fn open_external_url(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("Refusing to open a non-HTTPS link.".into());
    }
    #[cfg(windows)]
    {
        let mut command = Command::new("cmd.exe");
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command
            .arg("/C")
            .raw_arg(format!("start \"\" \"{}\"", url.replace('"', "%22")))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW);
        command
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Could not open the Google sign-in page: {error}"))
    }
    #[cfg(not(windows))]
    {
        let program = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        Command::new(program)
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Could not open the Google sign-in page: {error}"))
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut digest = Sha256::new();
    digest.update(bytes);
    hex_bytes(&digest.finalize())
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

// --- Encrypted backup payload and deterministic profile merge ----------------

pub const BACKUP_SCHEMA: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupPayload {
    pub schema: u32,
    pub app_version: String,
    pub exported_at_unix: u64,
    pub device_id: String,
    pub profile: lekhok_core::profile::ProfileFile,
    #[serde(default)]
    pub settings: serde_json::Value,
}

pub fn seal_payload(payload: &BackupPayload, passphrase: &str) -> Result<String, String> {
    seal_json(payload, passphrase)
}

/// Encrypt any serializable payload with the same Argon2id + AES-256-GCM
/// envelope used by local backups and shared Drive snapshots.
pub fn seal_json<T: Serialize>(value: &T, passphrase: &str) -> Result<String, String> {
    let bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    seal_backup_bytes(&bytes, passphrase)
}

pub fn open_json<T: DeserializeOwned>(serialized: &str, passphrase: &str) -> Result<T, String> {
    let bytes = open_backup_bytes(serialized, passphrase)?;
    serde_json::from_slice(&bytes)
        .map_err(|_| "Decrypted payload is not valid Lekhok data.".to_string())
}

static DRIVE_ACCESS_TOKEN: std::sync::Mutex<Option<(String, u64)>> = std::sync::Mutex::new(None);

/// Cached OAuth access token for the shared Drive client. Refresh token and
/// optional client secret stay in Windows Credential Manager; access tokens
/// stay only in memory.
pub(crate) fn oauth_access_token(
    client_id: &str,
    client_secret: Option<&str>,
) -> Result<String, String> {
    if client_id.trim().is_empty() {
        return Err("Enter a Google OAuth desktop client ID first.".into());
    }
    if let Ok(cache) = DRIVE_ACCESS_TOKEN.lock() {
        if let Some((token, expires_at)) = cache.as_ref() {
            if *expires_at > now_unix() + 60 {
                return Ok(token.clone());
            }
        }
    }
    let refresh = load_refresh_token().ok_or_else(|| "Connect Google Drive first.".to_string())?;
    let (token, expires) =
        refresh_access_token_with_client(&refresh, client_id.trim(), client_secret)?;
    if let Ok(mut cache) = DRIVE_ACCESS_TOKEN.lock() {
        *cache = Some((token.clone(), now_unix() + expires));
    }
    Ok(token)
}

pub(crate) fn clear_oauth_token_cache() {
    if let Ok(mut cache) = DRIVE_ACCESS_TOKEN.lock() {
        *cache = None;
    }
}

/// Best-effort one-time read of the Phase 2 hidden app-data backup using the
/// existing token grant before re-consenting for the visible `drive.file`
/// folder. Returns the encrypted envelope unchanged.
pub(crate) fn read_legacy_hidden_backup(
    client_id: &str,
    client_secret: Option<&str>,
) -> Result<Option<String>, String> {
    if client_id.trim().is_empty() || load_refresh_token().is_none() {
        return Ok(None);
    }
    let token = refresh_access_token_with_client(
        &load_refresh_token().unwrap_or_default(),
        client_id.trim(),
        client_secret,
    )
    .map(|(token, _)| token)?;
    let query = format!("name='{BACKUP_NAME}' and trashed=false");
    let url = format!(
        "{DRIVE_FILES_URL}?spaces=appDataFolder&q={}&fields=files(id,name,modifiedTime,size)",
        percent_encode(&query)
    );
    let body = drive_get(&url, &token, MAX_DRIVE_RESPONSE_BYTES)?;
    let parsed: DriveList = serde_json::from_str(&body)
        .map_err(|error| format!("Legacy Drive list failed: {error}"))?;
    let Some(file) = parsed.files.into_iter().next() else {
        return Ok(None);
    };
    let data_url = format!("{DRIVE_FILES_URL}/{}?alt=media", file.id);
    let envelope = drive_get(&data_url, &token, MAX_BACKUP_BYTES)?;
    Ok(Some(envelope))
}

pub fn open_payload(serialized: &str, passphrase: &str) -> Result<BackupPayload, String> {
    let bytes = open_backup_bytes(serialized, passphrase)?;
    let payload: BackupPayload = serde_json::from_slice(&bytes)
        .map_err(|_| "Decrypted backup is not a valid Lekhok backup payload.".to_string())?;
    if payload.schema != BACKUP_SCHEMA {
        return Err("Unsupported Lekhok backup schema.".into());
    }
    Ok(payload)
}

/// Stable content hash used to decide whether auto-sync has something new to
/// upload. Hash maps in the engine have randomized iteration order, so the
/// profile vectors are sorted before hashing.
pub fn payload_content_hash(payload: &BackupPayload) -> String {
    #[derive(Serialize)]
    struct Stable<'a> {
        profile: &'a lekhok_core::profile::ProfileFile,
        settings: &'a serde_json::Value,
    }
    let mut profile = payload.profile.clone();
    profile.words.sort_by(|a, b| a.0.cmp(&b.0));
    profile.bigrams.sort_by(|a, b| a.0.cmp(&b.0));
    profile.trigrams.sort_by(|a, b| a.0.cmp(&b.0));
    profile.phrases.sort_by(|a, b| a.0.cmp(&b.0));
    profile.forgotten.sort();
    profile.corrections.sort_by(|a, b| a.0.cmp(&b.0));
    profile.removed_phrases.sort();
    profile.removed_corrections.sort();
    profile.recency.sort_by(|a, b| a.0.cmp(&b.0));
    profile.disabled_apps.sort();
    let stable = Stable {
        profile: &profile,
        settings: &payload.settings,
    };
    let bytes = serde_json::to_vec(&stable).unwrap_or_default();
    sha256_hex(&bytes)
}

pub fn device_id(app_data_dir: &Path) -> String {
    let path = app_data_dir.join("lekhok-device-id");
    if let Ok(existing) = std::fs::read_to_string(&path) {
        let trimmed = existing.trim();
        if !trimmed.is_empty() && trimmed.len() <= 64 {
            return trimmed.to_string();
        }
    }
    let mut bytes = [0u8; 16];
    OsRng.fill_bytes(&mut bytes);
    let id = hex_bytes(&bytes);
    if std::fs::create_dir_all(app_data_dir).is_ok() {
        let _ = std::fs::write(&path, &id);
    }
    id
}

/// Merge remote learned data into `local` conservatively. Forgotten words win
/// over every learned record; counts take the maximum to avoid double-counting
/// across repeated syncs.
pub fn merge_profile(
    local: &mut lekhok_core::profile::ProfileFile,
    remote: &lekhok_core::profile::ProfileFile,
) -> bool {
    use std::collections::{BTreeMap, BTreeSet};
    let before = serde_json::to_string(local).unwrap_or_default();
    let forgotten: BTreeSet<String> = local
        .forgotten
        .iter()
        .chain(remote.forgotten.iter())
        .map(|word| word.to_lowercase())
        .collect();
    let is_forgotten =
        |word: &str, forgotten: &BTreeSet<String>| forgotten.contains(&word.to_lowercase());
    let removed_phrases: BTreeSet<String> = local
        .removed_phrases
        .iter()
        .chain(remote.removed_phrases.iter())
        .map(|phrase| phrase.to_lowercase())
        .collect();
    let removed_corrections: BTreeSet<String> = local
        .removed_corrections
        .iter()
        .chain(remote.removed_corrections.iter())
        .map(|typed| typed.to_lowercase())
        .collect();

    let mut words: BTreeMap<String, u32> = local
        .words
        .iter()
        .filter(|(word, _)| !is_forgotten(word, &forgotten))
        .cloned()
        .collect();
    for (word, count) in &remote.words {
        if is_forgotten(word, &forgotten) {
            continue;
        }
        words
            .entry(word.clone())
            .and_modify(|current| *current = (*current).max(*count))
            .or_insert(*count);
    }
    local.words = words.into_iter().collect();

    let mut bigrams: BTreeMap<(String, String), u32> = local
        .bigrams
        .iter()
        .filter(|((a, b), _)| !is_forgotten(a, &forgotten) && !is_forgotten(b, &forgotten))
        .cloned()
        .collect();
    for (key, count) in &remote.bigrams {
        if is_forgotten(&key.0, &forgotten) || is_forgotten(&key.1, &forgotten) {
            continue;
        }
        bigrams
            .entry(key.clone())
            .and_modify(|current| *current = (*current).max(*count))
            .or_insert(*count);
    }
    local.bigrams = bigrams.into_iter().collect();

    let mut trigrams: BTreeMap<(String, String, String), u32> = local
        .trigrams
        .iter()
        .filter(|((a, b, c), _)| {
            !is_forgotten(a, &forgotten)
                && !is_forgotten(b, &forgotten)
                && !is_forgotten(c, &forgotten)
        })
        .cloned()
        .collect();
    for (key, count) in &remote.trigrams {
        if is_forgotten(&key.0, &forgotten)
            || is_forgotten(&key.1, &forgotten)
            || is_forgotten(&key.2, &forgotten)
        {
            continue;
        }
        trigrams
            .entry(key.clone())
            .and_modify(|current| *current = (*current).max(*count))
            .or_insert(*count);
    }
    local.trigrams = trigrams.into_iter().collect();

    let mut phrases: BTreeMap<String, u32> = local
        .phrases
        .iter()
        .filter(|(phrase, _)| {
            !removed_phrases.contains(&phrase.to_lowercase())
                && !phrase
                    .split_whitespace()
                    .any(|word| is_forgotten(word, &forgotten))
        })
        .cloned()
        .collect();
    for (phrase, count) in &remote.phrases {
        if removed_phrases.contains(&phrase.to_lowercase())
            || phrase
                .split_whitespace()
                .any(|word| is_forgotten(word, &forgotten))
        {
            continue;
        }
        phrases
            .entry(phrase.clone())
            .and_modify(|current| *current = (*current).max(*count))
            .or_insert(*count);
    }
    local.phrases = phrases.into_iter().collect();

    let mut corrections: BTreeMap<String, String> = local
        .corrections
        .iter()
        .filter(|(typed, fixed)| {
            !removed_corrections.contains(&typed.to_lowercase())
                && !is_forgotten(typed, &forgotten)
                && !is_forgotten(fixed, &forgotten)
        })
        .cloned()
        .collect();
    for (typed, fixed) in &remote.corrections {
        if removed_corrections.contains(&typed.to_lowercase())
            || is_forgotten(typed, &forgotten)
            || is_forgotten(fixed, &forgotten)
        {
            continue;
        }
        corrections
            .entry(typed.clone())
            .or_insert_with(|| fixed.clone());
    }
    local.corrections = corrections.into_iter().collect();
    local.removed_phrases = removed_phrases.into_iter().collect();
    local.removed_corrections = removed_corrections.into_iter().collect();

    let mut recency: BTreeMap<String, u64> = local
        .recency
        .iter()
        .filter(|(word, _)| !is_forgotten(word, &forgotten))
        .cloned()
        .collect();
    for (word, clock) in &remote.recency {
        if is_forgotten(word, &forgotten) {
            continue;
        }
        recency
            .entry(word.clone())
            .and_modify(|current| *current = (*current).max(*clock))
            .or_insert(*clock);
    }
    local.recency = recency.into_iter().collect();

    local.forgotten = forgotten.into_iter().collect();
    local.updated_at_ms = local.updated_at_ms.max(remote.updated_at_ms);
    serde_json::to_string(local).unwrap_or_default() != before
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::Mutex as TestMutex;

    struct MemorySecretStore {
        values: TestMutex<BTreeMap<String, String>>,
    }

    impl MemorySecretStore {
        fn new() -> Self {
            Self {
                values: TestMutex::new(BTreeMap::new()),
            }
        }
    }

    impl SecretStore for MemorySecretStore {
        fn set(&self, account: &str, value: &str) -> Result<(), String> {
            self.values
                .lock()
                .unwrap()
                .insert(account.to_string(), value.to_string());
            Ok(())
        }

        fn get(&self, account: &str) -> Option<String> {
            self.values.lock().unwrap().get(account).cloned()
        }

        fn delete(&self, account: &str) -> Result<(), String> {
            self.values.lock().unwrap().remove(account);
            Ok(())
        }
    }

    #[test]
    fn sync_passphrase_round_trips_in_secret_store_without_touching_settings() {
        let store = MemorySecretStore::new();
        assert!(store_sync_passphrase_in(&store, "").is_err());
        assert!(store_sync_passphrase_in(&store, "short").is_err());
        assert!(
            store_sync_passphrase_in(&store, &"x".repeat(MAX_SYNC_PASSPHRASE_CHARS + 1)).is_err()
        );
        assert!(load_sync_passphrase_in(&store).is_none());

        store_sync_passphrase_in(&store, "correct horse battery").unwrap();
        assert_eq!(
            load_sync_passphrase_in(&store).as_deref(),
            Some("correct horse battery")
        );
        assert_eq!(
            store
                .values
                .lock()
                .unwrap()
                .get(SYNC_PASSPHRASE_ACCOUNT)
                .map(String::as_str),
            Some("correct horse battery")
        );

        clear_sync_passphrase_in(&store).unwrap();
        assert!(load_sync_passphrase_in(&store).is_none());
        // Clearing an absent entry is a successful no-op.
        clear_sync_passphrase_in(&store).unwrap();
    }

    #[test]
    fn backup_envelope_round_trips_and_rejects_wrong_passphrase_or_tamper() {
        let plain = b"hello learned profile \xE0\xA6\xAC\xE0\xA6\xBE";
        let sealed = seal_backup_bytes(plain, "correct horse").unwrap();
        assert!(sealed.contains("lekhok-encrypted-backup"));
        assert!(!sealed.contains("hello learned profile"));
        assert_eq!(open_backup_bytes(&sealed, "correct horse").unwrap(), plain);
        assert!(open_backup_bytes(&sealed, "wrong").is_err());
        let mut tampered: serde_json::Value = serde_json::from_str(&sealed).unwrap();
        tampered["ciphertext"] = serde_json::json!("AAAA");
        assert!(open_backup_bytes(&tampered.to_string(), "correct horse").is_err());
    }

    #[test]
    fn backup_envelope_requires_a_long_enough_passphrase() {
        assert!(seal_backup_bytes(b"hello", "short").is_err());
        assert!(seal_backup_bytes(b"hello", "        ").is_err());
        assert!(seal_backup_bytes(b"hello", "long enough").is_ok());
    }

    #[test]
    fn backup_envelope_rejects_out_of_range_kdf_parameters() {
        let sealed = seal_backup_bytes(b"hello", "correct horse").unwrap();
        let mut memory_cost: serde_json::Value = serde_json::from_str(&sealed).unwrap();
        memory_cost["mCostKib"] = serde_json::json!(1024 * 1024);
        let error = open_backup_bytes(&memory_cost.to_string(), "correct horse").unwrap_err();
        assert!(error.contains("KDF parameters"));
        let mut time_cost: serde_json::Value = serde_json::from_str(&sealed).unwrap();
        time_cost["tCost"] = serde_json::json!(100);
        let error = open_backup_bytes(&time_cost.to_string(), "correct horse").unwrap_err();
        assert!(error.contains("KDF parameters"));
    }

    #[test]
    fn pkce_pair_and_auth_url_are_well_formed() {
        let (verifier, challenge) = pkce_pair();
        assert!(verifier.len() >= 43);
        assert_eq!(challenge.len(), 43);
        let url = auth_url(
            "client id",
            "http://127.0.0.1:1234/callback",
            "state",
            &challenge,
        );
        assert!(url.contains("code_challenge_method=S256"));
        assert!(url.contains("drive.file"));
        assert!(!url.contains("drive.appdata"));
        assert!(url.contains("client_id=client%20id"));
        assert!(url.contains("state=state"));
        assert!(url.contains("prompt=consent"));
        assert!(!url.contains("client_secret"));
    }

    #[test]
    fn merge_keeps_removed_phrases_and_corrections_removed() {
        let mut local = lekhok_core::profile::ProfileFile::default();
        local.phrases = vec![("good morning".into(), 2)];
        local.removed_phrases = vec!["good morning".into()];
        local.corrections = vec![
            ("teh".into(), "the".into()),
            ("recieve".into(), "receive".into()),
        ];
        local.removed_corrections = vec!["teh".into()];
        let mut remote = lekhok_core::profile::ProfileFile::default();
        remote.phrases = vec![("good morning".into(), 9), ("clean phrase".into(), 2)];
        remote.corrections = vec![("teh".into(), "the".into()), ("adn".into(), "and".into())];
        assert!(merge_profile(&mut local, &remote));
        assert!(!local.phrases.iter().any(|(p, _)| p == "good morning"));
        assert!(local.phrases.iter().any(|(p, _)| p == "clean phrase"));
        assert!(!local.corrections.iter().any(|(t, _)| t == "teh"));
        assert!(local
            .corrections
            .iter()
            .any(|(t, f)| t == "adn" && f == "and"));
        assert!(local.removed_phrases.contains(&"good morning".to_string()));
        assert!(local.removed_corrections.contains(&"teh".to_string()));
    }

    #[test]
    fn loopback_redirect_validates_state_and_decodes_code() {
        assert_eq!(
            parse_loopback_code("GET /callback?code=abc%2F123&state=good HTTP/1.1", "good")
                .unwrap(),
            "abc/123"
        );
        assert!(parse_loopback_code("GET /callback?code=abc&state=bad HTTP/1.1", "good").is_err());
        assert!(parse_loopback_code(
            "GET /callback?error=access_denied&state=good HTTP/1.1",
            "good"
        )
        .is_err());
    }

    #[test]
    fn optional_client_secret_is_percent_encoded_only_when_present() {
        let mut body = String::from("client_id=abc");
        append_client_secret(&mut body, None);
        assert_eq!(body, "client_id=abc");
        append_client_secret(&mut body, Some("  "));
        assert_eq!(body, "client_id=abc");
        append_client_secret(&mut body, Some("s3cr+ /x"));
        assert_eq!(body, "client_id=abc&client_secret=s3cr%2B%20%2Fx");
    }

    #[test]
    fn merge_keeps_forgotten_words_deleted_and_takes_max_counts() {
        let mut local = lekhok_core::profile::ProfileFile::default();
        local.words = vec![("hello".into(), 2), ("old".into(), 3)];
        local.phrases = vec![("old friend".into(), 2)];
        local.corrections = vec![("teh".into(), "the".into())];
        local.forgotten = vec!["old".into()];
        let mut remote = lekhok_core::profile::ProfileFile::default();
        remote.words = vec![("hello".into(), 5), ("old".into(), 9), ("world".into(), 4)];
        remote.phrases = vec![("old friend".into(), 7), ("good morning".into(), 3)];
        remote.bigrams = vec![(("old".into(), "friend".into()), 9)];
        remote.corrections = vec![("recieve".into(), "receive".into())];
        remote.forgotten = vec!["world".into()];
        assert!(merge_profile(&mut local, &remote));
        assert!(local.words.iter().any(|(w, c)| w == "hello" && *c == 5));
        assert!(!local.words.iter().any(|(w, _)| w == "old" || w == "world"));
        assert!(!local.phrases.iter().any(|(p, _)| p == "old friend"));
        assert!(local
            .phrases
            .iter()
            .any(|(p, c)| p == "good morning" && *c == 3));
        assert!(local.bigrams.is_empty());
        assert!(local
            .corrections
            .iter()
            .any(|(t, f)| t == "recieve" && f == "receive"));
        assert!(local
            .corrections
            .iter()
            .any(|(t, f)| t == "teh" && f == "the"));
        assert!(local.forgotten.contains(&"world".to_string()));
        assert!(!merge_profile(&mut local, &remote));
    }

    #[test]
    fn encrypted_payload_round_trips_profile() {
        let mut profile = lekhok_core::profile::ProfileFile::default();
        profile.words = vec![("hello".into(), 2)];
        let payload = BackupPayload {
            schema: BACKUP_SCHEMA,
            app_version: "test".into(),
            exported_at_unix: 1,
            device_id: "device".into(),
            profile,
            settings: serde_json::json!({"theme":"dark"}),
        };
        let sealed = seal_payload(&payload, "passphrase").unwrap();
        let opened = open_payload(&sealed, "passphrase").unwrap();
        assert_eq!(opened.profile.words, vec![("hello".to_string(), 2)]);
        assert!(open_payload(&sealed, "wrong").is_err());
    }

    #[test]
    fn content_hash_ignores_hash_map_order_and_export_time() {
        let mut profile = lekhok_core::profile::ProfileFile::default();
        profile.words = vec![("beta".into(), 2), ("alpha".into(), 1)];
        let payload = BackupPayload {
            schema: BACKUP_SCHEMA,
            app_version: "test".into(),
            exported_at_unix: 1,
            device_id: "device".into(),
            profile: profile.clone(),
            settings: serde_json::json!({"theme": "dark"}),
        };
        profile.words = vec![("alpha".into(), 1), ("beta".into(), 2)];
        let reordered = BackupPayload {
            exported_at_unix: 99,
            profile,
            ..payload.clone()
        };
        assert_eq!(
            payload_content_hash(&payload),
            payload_content_hash(&reordered)
        );
        let mut changed = reordered;
        changed.profile.words.push(("gamma".into(), 1));
        assert_ne!(
            payload_content_hash(&payload),
            payload_content_hash(&changed)
        );
    }

    #[test]
    fn token_errors_are_classified() {
        assert!(parse_token_response(
            400,
            r#"{"error":"invalid_grant","error_description":"bad code"}"#
        )
        .is_err());
        let (token, refresh, expires) = parse_token_response(
            200,
            r#"{"access_token":"tok","refresh_token":"ref","expires_in":3600}"#,
        )
        .unwrap();
        assert_eq!(token, "tok");
        assert_eq!(refresh.as_deref(), Some("ref"));
        assert_eq!(expires, 3600);
    }

    #[test]
    fn builtin_google_oauth_client_resolves_when_user_fields_are_blank() {
        assert_eq!(
            DEFAULT_GOOGLE_CLIENT_ID,
            "551118804138-sahbkg6scur625l22bhvtqqfrjh0geg6.apps.googleusercontent.com"
        );
        assert!(default_google_client_id().ends_with(".apps.googleusercontent.com"));
        let resolved = resolve_oauth_client_parts(
            "   ",
            None,
            None,
            "public-client.apps.googleusercontent.com",
            Some("build-secret"),
        )
        .unwrap();
        assert_eq!(
            resolved.client_id,
            "public-client.apps.googleusercontent.com"
        );
        assert_eq!(resolved.client_secret, "build-secret");
        assert!(resolved.uses_embedded_secret);
        assert!(resolved.secret_to_store.is_none());
    }

    #[test]
    fn custom_google_oauth_override_never_borrows_the_builtin_secret() {
        let resolved = resolve_oauth_client_parts(
            " custom-client.apps.googleusercontent.com ",
            Some(" user-secret "),
            Some("stored-secret"),
            "builtin-client.apps.googleusercontent.com",
            Some("build-secret"),
        )
        .unwrap();
        assert_eq!(
            resolved.client_id,
            "custom-client.apps.googleusercontent.com"
        );
        assert_eq!(resolved.client_secret, "user-secret");
        assert!(!resolved.uses_embedded_secret);
        assert_eq!(resolved.secret_to_store.as_deref(), Some("user-secret"));

        let stored_override = resolve_oauth_client_parts(
            "custom-client.apps.googleusercontent.com",
            None,
            Some("stored-secret"),
            "builtin-client.apps.googleusercontent.com",
            Some("build-secret"),
        )
        .unwrap();
        assert_eq!(stored_override.client_secret, "stored-secret");
        assert!(stored_override.secret_to_store.is_none());

        assert!(resolve_oauth_client_parts(
            "custom-client.apps.googleusercontent.com",
            None,
            None,
            "builtin-client.apps.googleusercontent.com",
            Some("build-secret"),
        )
        .is_err());
    }

    #[test]
    fn stored_google_oauth_override_beats_embedded_only_for_same_client() {
        let override_secret = resolve_oauth_client_parts(
            "",
            None,
            Some("stored-override"),
            "builtin-client.apps.googleusercontent.com",
            Some("build-secret"),
        )
        .unwrap();
        assert_eq!(override_secret.client_secret, "stored-override");
        assert!(!override_secret.uses_embedded_secret);

        let embedded = resolve_oauth_client_parts(
            "",
            None,
            None,
            "builtin-client.apps.googleusercontent.com",
            Some("build-secret"),
        )
        .unwrap();
        assert_eq!(embedded.client_secret, "build-secret");

        assert!(resolve_oauth_client_parts(
            "",
            None,
            None,
            "builtin-client.apps.googleusercontent.com",
            None,
        )
        .is_err());
    }

    #[cfg(windows)]
    #[test]
    fn dpapi_profile_cipher_round_trips_and_marks_the_file() {
        use lekhok_core::engine::ProfileCipher;
        let cipher = DpapiProfileCipher;
        let plain = b"{\"version\":3,\"words\":[[\"hello\",2]]}";
        let encrypted = cipher.encrypt(plain).unwrap();
        assert!(encrypted.starts_with(PROFILE_MAGIC));
        assert!(!encrypted.windows(plain.len()).any(|window| window == plain));
        assert_eq!(cipher.decrypt(&encrypted).unwrap(), plain);
        assert!(cipher.decrypt(plain).is_err());
    }
}
