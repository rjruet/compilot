//! Windows `.lekhokmodel` parity with Android.
//!
//! A pack is data only: a ZIP containing exactly `manifest.json` and
//! `model.bin`. Import, extraction and inference all fail closed. The llama.cpp
//! runtime is pinned to v1.0.0 / b1b770d and loaded only for an explicit action.

use std::ffi::{CStr, CString};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use lekhok_core::ai::{AiAction, AiActionRequest};
use lekhok_core::download::{download_to_file, DownloadError, DownloadOptions};
use lekhok_core::privacy::PrivacyPolicy;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::os::windows::ffi::OsStrExt;
use tauri::{AppHandle, Emitter};

pub const MANIFEST_ENTRY: &str = "manifest.json";
pub const MODEL_ENTRY: &str = "model.bin";
pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
pub const MAX_MODEL_BYTES: u64 = 4_500_000_000;
pub const MAX_ARCHIVE_BYTES: u64 = MAX_MODEL_BYTES + MAX_MANIFEST_BYTES + 1024 * 1024;
pub const MAX_COMPRESSION_RATIO: u64 = 200;
pub const DISK_SLACK_BYTES: u64 = 64 * 1024 * 1024;
pub const LLAMA_CPP_VERSION: &str = "v1.0.0";
pub const LLAMA_CPP_COMMIT: &str = "b1b770d";
pub const LLAMA_RUNTIME_DIR: &str = "llama.cpp-v1.0.0-b1b770d";
pub const LLAMA_VULKAN_RUNTIME_DIR: &str = "llama.cpp-v1.0.0-b1b770d-vulkan";
pub const LLAMA_VULKAN_BACKEND: &str = "ggml-vulkan.dll";
pub const LLAMA_RUNTIME_FILES: &[&str] =
    &["ggml-base.dll", "ggml-cpu.dll", "ggml.dll", "llama.dll"];
/// Upstream release bundles load the CPU backend as a `ggml-cpu-*.dll` plugin
/// and require the OpenMP runtime; the source build links `ggml-cpu.dll`.
pub const LLAMA_UPSTREAM_BASE_FILES: &[&str] = &["ggml-base.dll", "ggml.dll", "llama.dll"];
pub const LLAMA_UPSTREAM_CPU_PREFIX: &str = "ggml-cpu-";
pub const LLAMA_UPSTREAM_OMP: &str = "libomp.dll";
pub const IDLE_UNLOAD: Duration = Duration::from_secs(120);

/// Re-export the canonical catalog shared with Android and future shells.
pub use lekhok_core::local_catalog::{catalog, CatalogModel};
use lekhok_core::local_catalog::{prompt_format_for, render_prompt};

/// Pick the entry that fits the machine. The 4B needs 16 GB for a good
/// experience even though it can start on 8 GB; the 1.7B is the 8-12 GB default.
pub fn recommended_catalog_model(total_ram_mb: u64) -> &'static CatalogModel {
    let id = if total_ram_mb >= 16_000 {
        "qwen3-4b-q4_k_m"
    } else if total_ram_mb >= 6_000 {
        "qwen3-1.7b-q8_0"
    } else {
        "qwen3-0.6b-q8_0"
    };
    let models = &catalog().models;
    models
        .iter()
        .find(|model| model.id == id)
        .unwrap_or(&models[0])
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelPackManifest {
    pub schema: u32,
    pub id: String,
    pub version: String,
    pub sha256: String,
    pub bytes: u64,
    pub min_ram_mb: u32,
    pub languages: Vec<String>,
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub prompt_format: String,
}

impl ModelPackManifest {
    pub fn key(&self) -> String {
        format!("{}:{}", self.id, self.version)
    }

    pub fn supports_language(&self, language: &str) -> bool {
        self.languages
            .iter()
            .any(|value| value.eq_ignore_ascii_case(language))
    }

    pub fn supports_capability(&self, capability: &str) -> bool {
        self.capabilities
            .iter()
            .any(|value| value.eq_ignore_ascii_case(capability))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelPackError {
    Invalid(String),
    Io(String),
    InsufficientRam {
        required_mb: u32,
        available_mb: u64,
    },
    InsufficientDisk {
        required_bytes: u64,
        available_bytes: u64,
    },
    RuntimeUnavailable(String),
    UnsupportedLanguage(String),
    UnsupportedCapability(String),
    EmptyInput,
    InputTooLong,
    SensitiveContent,
    Busy,
    Cancelled,
}

impl std::fmt::Display for ModelPackError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(message) => write!(formatter, "{message}"),
            Self::Io(message) => write!(formatter, "{message}"),
            Self::InsufficientRam {
                required_mb,
                available_mb,
            } => write!(
                formatter,
                "model needs {required_mb} MB RAM; {available_mb} MB is available"
            ),
            Self::InsufficientDisk {
                required_bytes,
                available_bytes,
            } => write!(
                formatter,
                "model needs {required_bytes} bytes of free disk space; {available_bytes} bytes are available"
            ),
            Self::RuntimeUnavailable(message) => write!(formatter, "{message}"),
            Self::UnsupportedLanguage(language) => write!(
                formatter,
                "the active model pack does not declare {language} language support"
            ),
            Self::UnsupportedCapability(capability) => write!(
                formatter,
                "the active model pack does not declare the {capability} capability"
            ),
            Self::EmptyInput => write!(formatter, "Select some text first."),
            Self::InputTooLong => write!(formatter, "That selection is too long for one local request."),
            Self::SensitiveContent => write!(
                formatter,
                "That text looks like a card number or secret token, so local inference is refused."
            ),
            Self::Busy => write!(formatter, "A local model action is already running."),
            Self::Cancelled => write!(formatter, "Download cancelled."),
        }
    }
}

impl std::error::Error for ModelPackError {}

fn invalid(message: impl Into<String>) -> ModelPackError {
    ModelPackError::Invalid(message.into())
}

fn io_error(context: &str, error: std::io::Error) -> ModelPackError {
    ModelPackError::Io(format!("{context}: {error}"))
}

#[derive(Debug, Deserialize)]
struct ManifestWire {
    schema: u32,
    id: String,
    version: String,
    sha256: String,
    bytes: u64,
    #[serde(rename = "minRamMb")]
    min_ram_mb: u32,
    languages: Vec<String>,
    capabilities: Vec<String>,
    #[serde(rename = "promptFormat", default)]
    prompt_format: String,
}

pub fn parse_manifest(bytes: &[u8]) -> Result<ModelPackManifest, ModelPackError> {
    if bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(invalid("manifest.json is too large"));
    }
    let wire: ManifestWire =
        serde_json::from_slice(bytes).map_err(|_| invalid("manifest.json is not valid JSON"))?;
    validate_manifest(wire)
}

fn validate_manifest(wire: ManifestWire) -> Result<ModelPackManifest, ModelPackError> {
    if wire.schema != 1 {
        return Err(invalid(format!(
            "unsupported model-pack schema {}; expected 1",
            wire.schema
        )));
    }
    if !safe_component(&wire.id) || !safe_component(&wire.version) {
        return Err(invalid(
            "manifest id/version must use letters, numbers, '.', '-' or '_'",
        ));
    }
    let sha = wire.sha256.trim().to_ascii_lowercase();
    if sha.len() != 64 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(invalid(
            "manifest sha256 must contain 64 hexadecimal characters",
        ));
    }
    if wire.bytes == 0 || wire.bytes > MAX_MODEL_BYTES {
        return Err(invalid(
            "model.bin size is invalid or exceeds the allowed model size",
        ));
    }
    if wire.min_ram_mb == 0 || wire.min_ram_mb > 1_000_000 {
        return Err(invalid("manifest minRamMb must be positive and plausible"));
    }
    validate_string_list(&wire.languages, "languages", true)?;
    validate_string_list(&wire.capabilities, "capabilities", false)?;
    let requested_format = wire.prompt_format.trim().to_ascii_lowercase();
    if !requested_format.is_empty() && !catalog().prompt_formats.contains_key(&requested_format) {
        return Err(invalid(format!(
            "manifest promptFormat \"{}\" is not supported",
            wire.prompt_format
        )));
    }
    let prompt_format = prompt_format_for(&wire.id, &requested_format);
    Ok(ModelPackManifest {
        schema: wire.schema,
        id: wire.id.trim().to_string(),
        version: wire.version.trim().to_string(),
        sha256: sha,
        bytes: wire.bytes,
        min_ram_mb: wire.min_ram_mb,
        languages: wire.languages,
        capabilities: wire.capabilities,
        prompt_format,
    })
}

fn validate_string_list(
    values: &[String],
    field: &str,
    require_nonempty: bool,
) -> Result<(), ModelPackError> {
    if require_nonempty && values.is_empty() {
        return Err(invalid(format!("manifest {field} must not be empty")));
    }
    if values.len() > 64 {
        return Err(invalid(format!("manifest {field} has too many entries")));
    }
    for value in values {
        let value = value.trim();
        if value.is_empty() || value.len() > 64 || value.chars().any(char::is_control) {
            return Err(invalid(format!(
                "manifest {field} contains an invalid entry"
            )));
        }
    }
    Ok(())
}

fn safe_component(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
}

/// Fixed minimum headroom above model weights for the 4K context and compute
/// buffers. This is a pre-load memory-pressure guard; the manifest's
/// `minRamMb` is the total-system-RAM compatibility threshold.
const RUNTIME_RAM_HEADROOM_MIN_MB: u64 = 512;

/// RAM needed to load and run a pack without thrashing: its weights rounded up
/// to MiB plus at least 512 MiB of headroom (or a quarter of the weights for
/// larger models, covering their 4K KV cache and buffers).
fn runtime_required_ram_mb(model_bytes: u64) -> u64 {
    let weights_mb = model_bytes.saturating_add(1024 * 1024 - 1) / (1024 * 1024);
    let headroom_mb = (weights_mb.saturating_add(3) / 4).max(RUNTIME_RAM_HEADROOM_MIN_MB);
    weights_mb.saturating_add(headroom_mb)
}

fn ensure_total_ram(total_ram_mb: Option<u64>, min_ram_mb: u32) -> Result<(), ModelPackError> {
    let total = total_ram_mb
        .ok_or_else(|| invalid("could not determine total system RAM on this platform"))?;
    if total < u64::from(min_ram_mb) {
        return Err(ModelPackError::InsufficientRam {
            required_mb: min_ram_mb,
            available_mb: total,
        });
    }
    Ok(())
}

fn ensure_available_ram(
    available_ram_mb: Option<u64>,
    required_ram_mb: u64,
) -> Result<(), ModelPackError> {
    let available = available_ram_mb.ok_or_else(|| invalid("could not determine available RAM"))?;
    if available < required_ram_mb {
        return Err(ModelPackError::InsufficientRam {
            required_mb: required_ram_mb.min(u32::MAX as u64) as u32,
            available_mb: available,
        });
    }
    Ok(())
}

/// A resident pack already owns the RAM it needs; only a load or model switch
/// should check free memory again.
fn model_needs_load(loaded_key: Option<&str>, has_loaded: bool, pack_key: &str) -> bool {
    !has_loaded || loaded_key != Some(pack_key)
}

/// Verify the complete archive while streaming `model.bin` to `model_out`.
/// Nothing is installed or loaded until every check succeeds.
pub fn verify_archive(
    archive: &Path,
    total_ram_mb: u64,
    model_out: &Path,
) -> Result<ModelPackManifest, ModelPackError> {
    let metadata =
        fs::metadata(archive).map_err(|error| io_error("could not stat model pack", error))?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.len() > MAX_ARCHIVE_BYTES {
        return Err(invalid(
            "model pack size is invalid or exceeds the import limit",
        ));
    }
    let file = File::open(archive).map_err(|error| io_error("could not open model pack", error))?;
    let mut zip =
        zip::ZipArchive::new(file).map_err(|_| invalid("model pack is not a valid ZIP"))?;
    if zip.len() != 2 {
        return Err(invalid(
            "model pack must contain exactly manifest.json and model.bin",
        ));
    }

    let mut manifest_index = None;
    let mut model_index = None;
    for index in 0..zip.len() {
        let entry = zip.by_index(index).map_err(|error| {
            ModelPackError::Io(format!("could not read ZIP directory: {error}"))
        })?;
        if entry.encrypted() {
            return Err(invalid("encrypted model-pack entries are not allowed"));
        }
        let name = entry.name().map_err(|error| {
            ModelPackError::Io(format!("could not read ZIP entry name: {error}"))
        })?;
        match name.as_ref() {
            MANIFEST_ENTRY if manifest_index.is_none() => manifest_index = Some(index),
            MODEL_ENTRY if model_index.is_none() => model_index = Some(index),
            // Exact names reject duplicates, traversal, absolute paths and every
            // extra entry without ever extracting by an untrusted path.
            _ => {
                return Err(invalid(
                    "model pack must contain exactly manifest.json and model.bin",
                ))
            }
        }
    }
    let manifest_index = manifest_index.ok_or_else(|| invalid("manifest.json is missing"))?;
    let model_index = model_index.ok_or_else(|| invalid("model.bin is missing"))?;

    let manifest_entry = zip.by_index(manifest_index).unwrap();
    if manifest_entry.size() == 0 || manifest_entry.size() > MAX_MANIFEST_BYTES {
        return Err(invalid("manifest.json size is invalid"));
    }
    let mut manifest_bytes = Vec::new();
    manifest_entry
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut manifest_bytes)
        .map_err(|error| ModelPackError::Io(format!("could not read manifest.json: {error}")))?;
    if manifest_bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(invalid("manifest.json is too large"));
    }
    let manifest = parse_manifest(&manifest_bytes)?;

    let (compressed, uncompressed) = {
        let model_entry = zip.by_index(model_index).unwrap();
        (model_entry.compressed_size(), model_entry.size())
    };
    if compressed == 0 || uncompressed > compressed.saturating_mul(MAX_COMPRESSION_RATIO) {
        return Err(invalid(
            "model.bin compression ratio exceeds the zip-bomb limit",
        ));
    }
    if uncompressed == 0 || uncompressed > MAX_MODEL_BYTES {
        return Err(invalid("model.bin size is invalid"));
    }
    if uncompressed != manifest.bytes {
        return Err(invalid(format!(
            "size mismatch: manifest says {} bytes, ZIP entry has {uncompressed}",
            manifest.bytes
        )));
    }
    ensure_total_ram(Some(total_ram_mb), manifest.min_ram_mb)?;

    if let Some(parent) = model_out.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| io_error("could not create model cache", error))?;
    }
    let mut output = File::create(model_out)
        .map_err(|error| io_error("could not create verified model cache", error))?;
    let mut hasher = Sha256::new();
    let mut written = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    let mut reader = zip.by_index(model_index).unwrap();
    loop {
        let count = reader
            .read(&mut buffer)
            .map_err(|error| ModelPackError::Io(format!("could not read model.bin: {error}")))?;
        if count == 0 {
            break;
        }
        written += count as u64;
        if written > manifest.bytes {
            return Err(invalid("model.bin expanded beyond its declared size"));
        }
        hasher.update(&buffer[..count]);
        output
            .write_all(&buffer[..count])
            .map_err(|error| io_error("could not cache model.bin", error))?;
    }
    output
        .flush()
        .map_err(|error| io_error("could not flush model cache", error))?;
    if written != manifest.bytes {
        return Err(invalid("model.bin size changed while reading"));
    }
    let actual = hex_digest(&hasher.finalize());
    if actual != manifest.sha256 {
        return Err(invalid("SHA-256 mismatch for model.bin"));
    }
    Ok(manifest)
}

fn common_prefix_len(left: &[i32], right: &[i32]) -> usize {
    left.iter()
        .zip(right)
        .take_while(|(left, right)| left == right)
        .count()
}

fn hex_digest(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredPack {
    manifest: ModelPackManifest,
    file_name: String,
    archive_bytes: u64,
    installed_at_unix: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackCatalog {
    schema: u32,
    packs: Vec<StoredPack>,
    active: Option<String>,
}

impl Default for PackCatalog {
    fn default() -> Self {
        Self {
            schema: 1,
            packs: Vec::new(),
            active: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PackStatus {
    Ready,
    Missing,
    SizeMismatch,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledModelPack {
    pub manifest: ModelPackManifest,
    pub archive_path: PathBuf,
    pub active: bool,
    pub status: PackStatus,
}

impl InstalledModelPack {
    pub fn key(&self) -> String {
        self.manifest.key()
    }
}

#[derive(Debug, Clone)]
pub struct ModelPackStore {
    root: PathBuf,
    /// Cache marker (`id:version:sha256`) verified in this process. The cached
    /// GGUF is hashed once per session; later calls reuse it instead of
    /// re-extracting the whole archive on every inference request.
    verified_cache: Arc<Mutex<Option<String>>>,
}

impl ModelPackStore {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            verified_cache: Arc::new(Mutex::new(None)),
        }
    }

    fn catalog_path(&self) -> PathBuf {
        self.root.join("catalog.json")
    }

    fn runtime_dir(&self) -> PathBuf {
        self.root.join("model-runtime")
    }

    fn load_catalog(&self) -> Result<PackCatalog, ModelPackError> {
        match fs::read(self.catalog_path()) {
            Ok(bytes) => {
                let catalog: PackCatalog = serde_json::from_slice(&bytes)
                    .map_err(|_| invalid("model-pack catalog is invalid"))?;
                if catalog.schema != 1 {
                    return Err(invalid("unsupported model-pack catalog schema"));
                }
                for pack in &catalog.packs {
                    if pack.file_name != pack_file_name(&pack.manifest) {
                        return Err(invalid("model-pack catalog contains an unsafe file name"));
                    }
                }
                Ok(catalog)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Ok(PackCatalog::default())
            }
            Err(error) => Err(io_error("could not read model-pack catalog", error)),
        }
    }

    fn save_catalog(&self, catalog: &PackCatalog) -> Result<(), ModelPackError> {
        fs::create_dir_all(&self.root)
            .map_err(|error| io_error("could not create model store", error))?;
        let bytes = serde_json::to_vec_pretty(catalog)
            .map_err(|_| invalid("could not serialize model-pack catalog"))?;
        atomic_write(&self.catalog_path(), &bytes)
    }

    pub fn list(&self) -> Result<Vec<InstalledModelPack>, ModelPackError> {
        let mut catalog = self.load_catalog()?;
        let before = catalog.packs.len();
        catalog.packs.retain(|pack| {
            let path = self.root.join(&pack.file_name);
            match fs::metadata(&path) {
                Ok(metadata) if metadata.is_file() && metadata.len() == pack.archive_bytes => true,
                _ => false,
            }
        });
        if catalog.packs.len() != before {
            if let Some(active) = &catalog.active {
                if !catalog
                    .packs
                    .iter()
                    .any(|pack| &pack.manifest.key() == active)
                {
                    catalog.active = catalog.packs.first().map(|pack| pack.manifest.key());
                }
            } else {
                catalog.active = catalog.packs.first().map(|pack| pack.manifest.key());
            }
            self.save_catalog(&catalog)?;
        }
        Ok(catalog
            .packs
            .iter()
            .map(|pack| {
                let archive_path = self.root.join(&pack.file_name);
                let status = match fs::metadata(&archive_path) {
                    Ok(metadata) if metadata.is_file() && metadata.len() == pack.archive_bytes => {
                        PackStatus::Ready
                    }
                    Ok(_) => PackStatus::SizeMismatch,
                    Err(_) => PackStatus::Missing,
                };
                InstalledModelPack {
                    manifest: pack.manifest.clone(),
                    archive_path,
                    active: catalog.active.as_deref() == Some(pack.manifest.key().as_str()),
                    status,
                }
            })
            .collect())
    }

    pub fn active(&self) -> Result<Option<InstalledModelPack>, ModelPackError> {
        let packs = self.list()?;
        Ok(packs.into_iter().find(|pack| pack.active).or_else(|| {
            // `list` repairs a stale active selection, so this is only reached
            // for an empty store.
            None
        }))
    }

    pub fn install(&self, source: &Path) -> Result<ModelPackManifest, ModelPackError> {
        let ram = total_ram_mb()
            .ok_or_else(|| invalid("could not determine total system RAM on this platform"))?;
        self.install_with_limits(source, ram, available_disk_bytes(&self.root)?)
    }

    pub fn install_with_limits(
        &self,
        source: &Path,
        total_ram_mb: u64,
        available_disk_bytes: u64,
    ) -> Result<ModelPackManifest, ModelPackError> {
        let source_bytes = fs::metadata(source)
            .map_err(|error| io_error("could not stat selected model pack", error))?
            .len();
        let required = source_bytes
            .checked_add(MAX_MODEL_BYTES)
            .and_then(|value| value.checked_add(DISK_SLACK_BYTES))
            .ok_or_else(|| invalid("model pack size overflow"))?;
        if available_disk_bytes < required {
            return Err(ModelPackError::InsufficientDisk {
                required_bytes: required,
                available_bytes: available_disk_bytes,
            });
        }
        fs::create_dir_all(&self.root)
            .map_err(|error| io_error("could not create model store", error))?;
        fs::create_dir_all(self.runtime_dir())
            .map_err(|error| io_error("could not create model cache", error))?;
        let nonce = format!("{}-{}", std::process::id(), unix_now_nanos());
        let temp_model = self.runtime_dir().join(format!(".import-{nonce}.gguf"));
        let temp_archive = self.root.join(format!(".import-{nonce}.lekhokmodel"));
        // Copy first, then verify the private copy. This closes the race where a
        // selected file could change between verification and installation.
        if let Err(error) = copy_limited(source, &temp_archive, MAX_ARCHIVE_BYTES) {
            let _ = fs::remove_file(&temp_archive);
            let _ = fs::remove_file(&temp_model);
            return Err(error);
        }
        let archive_bytes = fs::metadata(&temp_archive)
            .map_err(|error| io_error("could not stat import copy", error))?
            .len();
        let result = verify_archive(&temp_archive, total_ram_mb, &temp_model);
        let manifest = match result {
            Ok(manifest) => manifest,
            Err(error) => {
                let _ = fs::remove_file(&temp_archive);
                let _ = fs::remove_file(&temp_model);
                return Err(error);
            }
        };

        let file_name = pack_file_name(&manifest);
        let target = self.root.join(&file_name);
        let mut catalog = self.load_catalog()?;
        if let Some(existing) = catalog
            .packs
            .iter()
            .find(|pack| pack.manifest.key() == manifest.key())
        {
            if existing.manifest.sha256 != manifest.sha256 {
                let _ = fs::remove_file(&temp_archive);
                let _ = fs::remove_file(&temp_model);
                return Err(invalid(
                    "a different pack with the same id/version is already installed",
                ));
            }
        }
        if let Err(error) = replace_file(&temp_archive, &target) {
            let _ = fs::remove_file(&temp_model);
            return Err(error);
        }
        let cache = self
            .runtime_dir()
            .join(format!("{}.gguf", manifest.key().replace(':', "-")));
        if let Err(error) = replace_file(&temp_model, &cache) {
            let _ = fs::remove_file(&cache);
            return Err(error);
        }

        catalog
            .packs
            .retain(|pack| pack.manifest.key() != manifest.key());
        catalog.packs.push(StoredPack {
            manifest: manifest.clone(),
            file_name,
            archive_bytes,
            installed_at_unix: unix_now(),
        });
        catalog.active = Some(manifest.key());
        self.save_catalog(&catalog)?;
        Ok(manifest)
    }

    pub fn select(&self, id: &str, version: &str) -> Result<(), ModelPackError> {
        let mut catalog = self.load_catalog()?;
        let key = format!("{id}:{version}");
        if !catalog.packs.iter().any(|pack| pack.manifest.key() == key) {
            return Err(invalid("that model pack is not installed"));
        }
        catalog.active = Some(key);
        self.save_catalog(&catalog)
    }

    pub fn remove(&self, id: &str, version: &str) -> Result<(), ModelPackError> {
        let mut catalog = self.load_catalog()?;
        let key = format!("{id}:{version}");
        let Some(index) = catalog
            .packs
            .iter()
            .position(|pack| pack.manifest.key() == key)
        else {
            return Err(invalid("that model pack is not installed"));
        };
        let pack = catalog.packs.remove(index);
        let _ = fs::remove_file(self.root.join(pack.file_name));
        let _ = fs::remove_file(
            self.runtime_dir()
                .join(format!("{}.gguf", pack.manifest.key().replace(':', "-"))),
        );
        if catalog.active.as_deref() == Some(key.as_str()) {
            catalog.active = catalog.packs.first().map(|pack| pack.manifest.key());
        }
        self.save_catalog(&catalog)
    }

    /// Reverify the stored archive before every runtime load. A verified import
    /// marker is never treated as proof that the file is still intact.
    pub fn ensure_model_file(&self, pack: &InstalledModelPack) -> Result<PathBuf, ModelPackError> {
        self.ensure_model_file_with_limits(pack, total_ram_mb(), available_disk_bytes(&self.root)?)
    }

    pub fn ensure_model_file_with_limits(
        &self,
        pack: &InstalledModelPack,
        total_ram_mb: Option<u64>,
        available_disk_bytes: u64,
    ) -> Result<PathBuf, ModelPackError> {
        let total_ram = total_ram_mb
            .ok_or_else(|| invalid("could not determine total system RAM on this platform"))?;
        ensure_total_ram(Some(total_ram), pack.manifest.min_ram_mb)?;
        let required = pack
            .manifest
            .bytes
            .checked_add(DISK_SLACK_BYTES)
            .ok_or_else(|| invalid("model size overflow"))?;
        if available_disk_bytes < required {
            return Err(ModelPackError::InsufficientDisk {
                required_bytes: required,
                available_bytes: available_disk_bytes,
            });
        }
        fs::create_dir_all(self.runtime_dir())
            .map_err(|error| io_error("could not create model cache", error))?;
        let cache = self
            .runtime_dir()
            .join(format!("{}.gguf", pack.manifest.key().replace(':', "-")));
        if self.cache_is_verified(pack, &cache) {
            return Ok(cache);
        }
        let temp = self.runtime_dir().join(format!(
            ".verify-{}-{}.gguf",
            std::process::id(),
            unix_now_nanos()
        ));
        let result = verify_archive(&pack.archive_path, total_ram, &temp);
        if let Err(error) = result {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        if let Err(error) = replace_file(&temp, &cache) {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        self.mark_cache_verified(pack);
        Ok(cache)
    }

    fn cache_marker(pack: &InstalledModelPack) -> String {
        format!("{}:{}", pack.manifest.key(), pack.manifest.sha256)
    }

    fn mark_cache_verified(&self, pack: &InstalledModelPack) {
        if let Ok(mut marker) = self.verified_cache.lock() {
            *marker = Some(Self::cache_marker(pack));
        }
    }

    fn cache_is_verified(&self, pack: &InstalledModelPack, cache: &Path) -> bool {
        let marker = Self::cache_marker(pack);
        if let Ok(guard) = self.verified_cache.lock() {
            if guard.as_deref() == Some(marker.as_str()) {
                return true;
            }
        }
        let metadata = match fs::metadata(cache) {
            Ok(metadata) => metadata,
            Err(_) => return false,
        };
        if metadata.len() != pack.manifest.bytes {
            return false;
        }
        let mut file = match File::open(cache) {
            Ok(file) => file,
            Err(_) => return false,
        };
        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 64 * 1024];
        loop {
            match file.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => hasher.update(&buffer[..count]),
                Err(_) => return false,
            }
        }
        let digest = hex_digest(hasher.finalize().as_slice());
        if !digest.eq_ignore_ascii_case(&pack.manifest.sha256) {
            return false;
        }
        self.mark_cache_verified(pack);
        true
    }
}

fn copy_limited(source: &Path, target: &Path, limit: u64) -> Result<(), ModelPackError> {
    let mut input = File::open(source)
        .map_err(|error| io_error("could not open selected model pack", error))?;
    let mut output =
        File::create(target).map_err(|error| io_error("could not create import copy", error))?;
    let mut buffer = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let count = input
            .read(&mut buffer)
            .map_err(|error| io_error("could not read selected model pack", error))?;
        if count == 0 {
            break;
        }
        total += count as u64;
        if total > limit {
            return Err(invalid("model pack exceeds the import size limit"));
        }
        output
            .write_all(&buffer[..count])
            .map_err(|error| io_error("could not write import copy", error))?;
    }
    output
        .flush()
        .map_err(|error| io_error("could not flush import copy", error))
}

fn pack_file_name(manifest: &ModelPackManifest) -> String {
    let digest = Sha256::digest(format!("{}\0{}", manifest.id, manifest.version).as_bytes());
    format!(
        "{}-{}-{}.lekhokmodel",
        safe_file_part(&manifest.id),
        safe_file_part(&manifest.version),
        hex_digest(&digest[..8])
    )
}

fn safe_file_part(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .take(48)
        .collect()
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

fn unix_now_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default()
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), ModelPackError> {
    let parent = path
        .parent()
        .ok_or_else(|| invalid("model path has no parent"))?;
    fs::create_dir_all(parent)
        .map_err(|error| io_error("could not create model directory", error))?;
    let temp = parent.join(format!(
        ".{}-{}.tmp",
        path.file_name().unwrap().to_string_lossy(),
        unix_now_nanos()
    ));
    fs::write(&temp, bytes).map_err(|error| io_error("could not write model metadata", error))?;
    if let Err(error) = replace_file(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    Ok(())
}

#[cfg(windows)]
fn replace_file(from: &Path, to: &Path) -> Result<(), ModelPackError> {
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };
    let from: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
    let to: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
    let moved = unsafe {
        MoveFileExW(
            from.as_ptr(),
            to.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if moved == 0 {
        Err(io_error(
            "could not replace model file",
            std::io::Error::last_os_error(),
        ))
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn replace_file(from: &Path, to: &Path) -> Result<(), ModelPackError> {
    if to.exists() {
        fs::remove_file(to).map_err(|error| io_error("could not replace model file", error))?;
    }
    fs::rename(from, to).map_err(|error| io_error("could not replace model file", error))
}

#[cfg(windows)]
pub fn total_ram_mb() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..unsafe { std::mem::zeroed() }
    };
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        None
    } else {
        Some(status.ullTotalPhys / (1024 * 1024))
    }
}

#[cfg(not(windows))]
pub fn total_ram_mb() -> Option<u64> {
    None
}

#[cfg(windows)]
pub fn available_ram_mb() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..unsafe { std::mem::zeroed() }
    };
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        None
    } else {
        Some(status.ullAvailPhys / (1024 * 1024))
    }
}

#[cfg(not(windows))]
pub fn available_ram_mb() -> Option<u64> {
    None
}

/// Current working set and peak working set of this process, in MiB.
#[cfg(all(windows, test))]
fn process_memory_mb() -> Option<(u64, u64)> {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::GetCurrentProcess;
    let mut counters = PROCESS_MEMORY_COUNTERS {
        cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) }.ok()?;
    Some((
        counters.WorkingSetSize as u64 / (1024 * 1024),
        counters.PeakWorkingSetSize as u64 / (1024 * 1024),
    ))
}

#[cfg(all(not(windows), test))]
fn process_memory_mb() -> Option<(u64, u64)> {
    None
}

#[cfg(windows)]
pub fn available_disk_bytes(path: &Path) -> Result<u64, ModelPackError> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    fs::create_dir_all(path).map_err(|error| io_error("could not create model store", error))?;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut free = 0u64;
    let mut total = 0u64;
    let mut available = 0u64;
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, &mut total, &mut available) };
    if ok == 0 {
        Err(io_error(
            "could not determine free disk space",
            std::io::Error::last_os_error(),
        ))
    } else {
        Ok(available)
    }
}

#[cfg(not(windows))]
pub fn available_disk_bytes(_path: &Path) -> Result<u64, ModelPackError> {
    Err(invalid(
        "free-disk detection is implemented on Windows only",
    ))
}

// --- Prompt parity with Android --------------------------------------------

pub fn local_instruction(action: AiAction, custom: Option<&str>) -> Result<String, ModelPackError> {
    let custom = custom.map(str::trim).filter(|value| !value.is_empty());
    let instruction = match action {
        AiAction::Rewrite => "Rewrite the following text clearly while preserving its meaning.",
        AiAction::Expand => "Expand the following text with useful detail.",
        AiAction::Shorten => "Shorten the following text without losing key information.",
        AiAction::Grammar => "Fix spelling, grammar and punctuation in the following text.",
        AiAction::Assist => {
            // The desktop ghost supplies the full correction-plus-continuation
            // instruction (length and tone included). Honour it verbatim so
            // local packs follow the same task as cloud endpoints.
            if let Some(text) = custom {
                return Ok(text.to_string());
            }
            "Correct spelling, grammar and punctuation, then continue the following text naturally in the same language."
        }
        AiAction::Continue => {
            let base = "Continue the following text with only the next few words. Do not repeat, correct, or explain it.";
            if let Some(text) = custom {
                return Ok(format!("{base} {text}"));
            }
            base
        }
        AiAction::TranslateEnglish => "Translate the following text into natural English.",
        AiAction::TranslateBengali => "Translate the following text into natural Bengali (বাংলা).",
        AiAction::SpellCorrect => {
            "Correct only misspelled words in the following text, in any language or mixed-language text. Preserve the language, meaning, word order, names, numbers, URLs and punctuation. Return only the corrected text."
        }
        AiAction::Custom => custom.ok_or_else(|| invalid("Write a custom instruction first."))?,
    };
    Ok(instruction.to_string())
}

fn qwen3_no_think_suffix(model_id: &str, format_key: &str) -> &'static str {
    if prompt_format_for(model_id, format_key) == "chatml"
        && model_id.trim().to_ascii_lowercase().starts_with("qwen3")
    {
        "\n/no_think"
    } else {
        ""
    }
}

pub fn local_prompt_for_model(
    model_id: &str,
    format_key: &str,
    action: AiAction,
    text: &str,
    custom: Option<&str>,
) -> Result<String, ModelPackError> {
    let instruction = local_instruction(action, custom)?;
    let system = catalog().system_prompt.as_str();
    // Qwen3's soft switch is recognized at the end of the user turn, after the
    // user text. Appending it to the instruction placed it before `{text}`, so
    // the model still opened a hidden reasoning block that consumed the ghost
    // token budget and left no visible continuation after stripping.
    let suffix = qwen3_no_think_suffix(model_id, format_key);
    if suffix.is_empty() {
        render_prompt(format_key, system, &instruction, text).ok_or_else(|| {
            invalid(format!(
                "unsupported local prompt format \"{}\"",
                format_key
            ))
        })
    } else {
        let text_with_suffix = format!("{text}{suffix}");
        render_prompt(format_key, system, &instruction, &text_with_suffix).ok_or_else(|| {
            invalid(format!(
                "unsupported local prompt format \"{}\"",
                format_key
            ))
        })
    }
}

pub fn local_prompt_for_format(
    format_key: &str,
    action: AiAction,
    text: &str,
    custom: Option<&str>,
) -> Result<String, ModelPackError> {
    local_prompt_for_model("", format_key, action, text, custom)
}

pub fn local_prompt(
    action: AiAction,
    text: &str,
    custom: Option<&str>,
) -> Result<String, ModelPackError> {
    local_prompt_for_format("chatml", action, text, custom)
}

/// Remove `<think …>…</think …>` blocks. An unclosed block drops the rest, so
/// reasoning never reaches the ghost or the accept path.
fn strip_think_blocks(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let mut output = String::new();
    let mut cursor = 0usize;
    while let Some(relative) = lower[cursor..].find("<think") {
        let start = cursor + relative;
        output.push_str(&text[cursor..start]);
        let after_open = start + "<think".len();
        let Some(open_end) = lower[after_open..].find('>') else {
            return output.trim().to_string();
        };
        let content_start = after_open + open_end + 1;
        let Some(close) = lower[content_start..].find("</think") else {
            return output.trim().to_string();
        };
        let close_start = content_start + close;
        let after_close = close_start + "</think".len();
        let Some(close_end) = lower[after_close..].find('>') else {
            return output.trim().to_string();
        };
        cursor = after_close + close_end + 1;
    }
    output.push_str(&text[cursor..]);

    // Drop orphan tags from a partial or unusual stream.
    let mut cleaned = output;
    loop {
        let lower = cleaned.to_ascii_lowercase();
        let Some(start) = lower.find("<think") else {
            break;
        };
        let Some(end) = lower[start..].find('>') else {
            cleaned.truncate(start);
            break;
        };
        cleaned.replace_range(start..start + end + 1, "");
    }
    loop {
        let lower = cleaned.to_ascii_lowercase();
        let Some(start) = lower.find("</think") else {
            break;
        };
        let Some(end) = lower[start..].find('>') else {
            cleaned.truncate(start);
            break;
        };
        cleaned.replace_range(start..start + end + 1, "");
    }
    cleaned.trim().to_string()
}

pub fn clean_local_output_for(format_key: &str, output: &str) -> String {
    let without_thinking = strip_think_blocks(output);
    let mut output = lekhok_core::local_catalog::clean_output(format_key, &without_thinking);
    if let Some(rest) = output.strip_prefix("/no_think") {
        output = rest.trim_start().to_string();
    }
    if output.starts_with("```") && output.ends_with("```") {
        if let Some(first_newline) = output.find('\n') {
            output = output[first_newline + 1..].trim_end().to_string();
        }
        if output.ends_with("```") {
            output.truncate(output.len() - 3);
            output = output.trim().to_string();
        }
    }
    output.chars().take(20_000).collect()
}

pub fn clean_local_output(output: &str) -> String {
    clean_local_output_for("chatml", output)
}

fn required_language(action: AiAction, text: &str) -> &'static str {
    match action {
        AiAction::TranslateEnglish => "en",
        AiAction::TranslateBengali => "bn",
        _ if text
            .chars()
            .any(|character| ('\u{0980}'..='\u{09ff}').contains(&character)) =>
        {
            "bn"
        }
        _ => "en",
    }
}

fn required_capability(action: AiAction) -> &'static str {
    match action {
        AiAction::Rewrite => "rewrite",
        AiAction::Expand => "expand",
        AiAction::Shorten => "shorten",
        AiAction::Grammar => "grammar",
        AiAction::Assist => "assist",
        AiAction::Continue => "assist",
        AiAction::TranslateEnglish | AiAction::TranslateBengali => "translate",
        AiAction::SpellCorrect => "grammar",
        AiAction::Custom => "custom",
    }
}

// --- Pinned llama.cpp v1.0.0 C ABI ------------------------------------------

#[repr(C)]
struct LlamaModelParams {
    devices: *mut std::ffi::c_void,
    tensor_buft_overrides: *const std::ffi::c_void,
    n_gpu_layers: i32,
    split_mode: i32,
    load_mode: i32,
    lazy_mode: i32,
    main_gpu: i32,
    tensor_split: *const f32,
    progress_callback: *const std::ffi::c_void,
    progress_callback_user_data: *mut std::ffi::c_void,
    kv_overrides: *const std::ffi::c_void,
    vocab_only: bool,
    check_tensors: bool,
    use_extra_bufts: bool,
    no_host: bool,
    no_alloc: bool,
    load_mtp: bool,
}

#[repr(C)]
struct LlamaContextParams {
    n_ctx: u32,
    n_batch: u32,
    n_ubatch: u32,
    n_seq_max: u32,
    n_rs_seq: u32,
    n_outputs_max: u32,
    n_outputs_max_per_seq: u32,
    n_threads: i32,
    n_threads_batch: i32,
    ctx_type: i32,
    rope_scaling_type: i32,
    pooling_type: i32,
    attention_type: i32,
    flash_attn_type: i32,
    rope_freq_base: f32,
    rope_freq_scale: f32,
    yarn_ext_factor: f32,
    yarn_attn_factor: f32,
    yarn_beta_fast: f32,
    yarn_beta_slow: f32,
    yarn_orig_ctx: u32,
    cb_eval: *const std::ffi::c_void,
    cb_eval_user_data: *mut std::ffi::c_void,
    type_k: i32,
    type_v: i32,
    moe_cache_size: usize,
    moe_cache_cpu_share: f32,
    abort_callback: *const std::ffi::c_void,
    abort_callback_data: *mut std::ffi::c_void,
    embeddings: bool,
    offload_kqv: bool,
    no_perf: bool,
    op_offload: bool,
    swa_full: bool,
    kv_unified: bool,
    samplers: *mut std::ffi::c_void,
    n_samplers: usize,
    ctx_other: *mut LlamaContext,
}

#[repr(C)]
struct LlamaBatch {
    n_tokens: i32,
    token: *mut i32,
    embd: *mut f32,
    pos: *mut i32,
    n_seq_id: *mut i32,
    seq_id: *mut *mut i32,
    logits: *mut i8,
}

#[repr(C)]
struct LlamaSamplerChainParams {
    no_perf: bool,
}

enum LlamaModel {}
enum LlamaContext {}
enum LlamaVocab {}
enum LlamaMemory {}
enum LlamaSampler {}

type ModelParamsFn = unsafe extern "C" fn() -> LlamaModelParams;
type ContextParamsFn = unsafe extern "C" fn() -> LlamaContextParams;
type LoadModelFn =
    unsafe extern "C" fn(*const std::ffi::c_char, LlamaModelParams) -> *mut LlamaModel;
type ContextFn = unsafe extern "C" fn(*mut LlamaModel, LlamaContextParams) -> *mut LlamaContext;
type VocabFn = unsafe extern "C" fn(*const LlamaModel) -> *const LlamaVocab;
type BatchFn = unsafe extern "C" fn(*mut i32, i32) -> LlamaBatch;
type DecodeFn = unsafe extern "C" fn(*mut LlamaContext, LlamaBatch) -> i32;
type LogitsFn = unsafe extern "C" fn(*mut LlamaContext, i32) -> *mut f32;
type TokenizeFn = unsafe extern "C" fn(
    *const LlamaVocab,
    *const std::ffi::c_char,
    i32,
    *mut i32,
    i32,
    bool,
    bool,
) -> i32;
type TokenPieceFn =
    unsafe extern "C" fn(*const LlamaVocab, i32, *mut std::ffi::c_char, i32, i32, bool) -> i32;
type TokenTextFn = unsafe extern "C" fn(*const LlamaVocab, i32) -> *const std::ffi::c_char;
type TokenFn = unsafe extern "C" fn(*const LlamaVocab) -> i32;
type SamplerInitFn = unsafe extern "C" fn(LlamaSamplerChainParams) -> *mut LlamaSampler;
type SamplerAddFn = unsafe extern "C" fn(*mut LlamaSampler, *mut LlamaSampler);
type SampleFn = unsafe extern "C" fn(*mut LlamaSampler, *mut LlamaContext, i32) -> i32;
type MemoryFn = unsafe extern "C" fn(*const LlamaContext) -> *mut LlamaMemory;
type MemoryClearFn = unsafe extern "C" fn(*mut LlamaMemory, bool);
type MemorySeqRmFn = unsafe extern "C" fn(*mut LlamaMemory, i32, i32, i32) -> bool;
type LogSetFn = unsafe extern "C" fn(
    unsafe extern "C" fn(i32, *const std::ffi::c_char, *mut std::ffi::c_void),
    *mut std::ffi::c_void,
);

unsafe extern "C" fn silent_llama_log(
    _level: i32,
    _text: *const std::ffi::c_char,
    _user_data: *mut std::ffi::c_void,
) {
}

#[derive(Clone, Copy)]
struct LlamaApi {
    backend_init: unsafe extern "C" fn(),
    model_default_params: ModelParamsFn,
    context_default_params: ContextParamsFn,
    load_model: LoadModelFn,
    get_vocab: VocabFn,
    new_context: ContextFn,
    free_model: unsafe extern "C" fn(*mut LlamaModel),
    free_context: unsafe extern "C" fn(*mut LlamaContext),
    batch_get_one: BatchFn,
    decode: DecodeFn,
    logits_ith: LogitsFn,
    vocab_n_tokens: unsafe extern "C" fn(*const LlamaVocab) -> i32,
    tokenize: TokenizeFn,
    token_to_piece: TokenPieceFn,
    token_text: TokenTextFn,
    token_eot: TokenFn,
    sampler_chain_init: SamplerInitFn,
    sampler_chain_add: SamplerAddFn,
    sampler_init_greedy: unsafe extern "C" fn() -> *mut LlamaSampler,
    sampler_sample: SampleFn,
    sampler_free: unsafe extern "C" fn(*mut LlamaSampler),
    get_memory: MemoryFn,
    memory_clear: MemoryClearFn,
    memory_seq_rm: Option<MemorySeqRmFn>,
    log_set: LogSetFn,
    version: unsafe extern "C" fn() -> *const std::ffi::c_char,
}

struct LoadedModel {
    api: LlamaApi,
    model: *mut LlamaModel,
    context: *mut LlamaContext,
    /// GPU layers actually used after a load retry (0 means CPU).
    gpu_layers: i32,
    /// Token ids currently represented in the KV cache, in order. Includes the
    /// prompt and every decoded generated token, so the next call can keep the
    /// common prefix instead of re-prefilling the whole line.
    cached_tokens: Vec<i32>,
    _libraries: Vec<libloading::Library>,
}

// SAFETY: the opaque llama handles are accessed only while `RuntimeState`'s
// mutex is held. They may move between shell worker threads between explicit
// actions, but are never used concurrently and are freed before the libraries.
unsafe impl Send for LoadedModel {}

impl Drop for LoadedModel {
    fn drop(&mut self) {
        unsafe {
            (self.api.free_context)(self.context);
            (self.api.free_model)(self.model);
        }
    }
}

impl LoadedModel {
    fn load(directory: &Path) -> Result<Self, ModelPackError> {
        let mut libraries = Vec::new();
        for name in runtime_files(directory) {
            let path = directory.join(name);
            if !path.is_file() {
                return Err(ModelPackError::RuntimeUnavailable(runtime_message(
                    directory,
                )));
            }
            let library = unsafe { libloading::Library::new(&path) }.map_err(|error| {
                ModelPackError::RuntimeUnavailable(format!(
                    "pinned llama.cpp runtime could not load {}: {error}",
                    path.display()
                ))
            })?;
            libraries.push(library);
        }
        let llama = libraries.last().unwrap();
        macro_rules! symbol {
            ($name:literal) => {
                *llama.get($name).map_err(|error| {
                    ModelPackError::RuntimeUnavailable(format!(
                        "pinned llama.cpp is missing symbol {}: {error}",
                        String::from_utf8_lossy($name)
                    ))
                })?
            };
        }
        // SAFETY: every symbol is from the pinned v1.0.0 C ABI and the owning
        // libraries stay alive in `LoadedModel` until after model/context free.
        let api = unsafe {
            LlamaApi {
                backend_init: symbol!(b"llama_backend_init"),
                model_default_params: symbol!(b"llama_model_default_params"),
                context_default_params: symbol!(b"llama_context_default_params"),
                load_model: symbol!(b"llama_model_load_from_file"),
                get_vocab: symbol!(b"llama_model_get_vocab"),
                new_context: symbol!(b"llama_init_from_model"),
                free_model: symbol!(b"llama_model_free"),
                free_context: symbol!(b"llama_free"),
                batch_get_one: symbol!(b"llama_batch_get_one"),
                decode: symbol!(b"llama_decode"),
                logits_ith: symbol!(b"llama_get_logits_ith"),
                vocab_n_tokens: symbol!(b"llama_vocab_n_tokens"),
                tokenize: symbol!(b"llama_tokenize"),
                token_to_piece: symbol!(b"llama_token_to_piece"),
                token_text: symbol!(b"llama_vocab_get_text"),
                token_eot: symbol!(b"llama_vocab_eot"),
                sampler_chain_init: symbol!(b"llama_sampler_chain_init"),
                sampler_chain_add: symbol!(b"llama_sampler_chain_add"),
                sampler_init_greedy: symbol!(b"llama_sampler_init_greedy"),
                sampler_sample: symbol!(b"llama_sampler_sample"),
                sampler_free: symbol!(b"llama_sampler_free"),
                get_memory: symbol!(b"llama_get_memory"),
                memory_clear: symbol!(b"llama_memory_clear"),
                memory_seq_rm: llama.get(b"llama_memory_seq_rm").ok().map(|symbol| *symbol),
                log_set: symbol!(b"llama_log_set"),
                version: symbol!(b"llama_version"),
            }
        };
        unsafe { (api.log_set)(silent_llama_log, std::ptr::null_mut()) };
        let version = unsafe { CStr::from_ptr((api.version)()) }
            .to_string_lossy()
            .into_owned();
        if !version.starts_with(LLAMA_CPP_VERSION.trim_start_matches('v')) {
            return Err(ModelPackError::RuntimeUnavailable(format!(
                "pinned llama.cpp ABI mismatch: expected {LLAMA_CPP_VERSION}, found {version}"
            )));
        }
        // Release bundles ship the CPU and Vulkan backends as plugins. The
        // registry otherwise scans only the executable directory, so register
        // the runtime directory explicitly.
        let load_all = libraries.iter().find_map(|library| unsafe {
            library
                .get::<unsafe extern "C" fn(*const std::ffi::c_char)>(
                    b"ggml_backend_load_all_from_path",
                )
                .ok()
                .map(|symbol| *symbol)
        });
        if let Some(load_all) = load_all {
            if let Ok(directory) = CString::new(directory.as_os_str().to_string_lossy().as_bytes())
            {
                unsafe { load_all(directory.as_ptr()) };
            }
        }
        Ok(Self {
            api,
            model: std::ptr::null_mut(),
            context: std::ptr::null_mut(),
            gpu_layers: 0,
            cached_tokens: Vec::new(),
            _libraries: libraries,
        })
    }

    fn open_model(&mut self, path: &Path, gpu_layers: i32) -> Result<(), ModelPackError> {
        let path = CString::new(path.as_os_str().to_string_lossy().as_bytes())
            .map_err(|_| invalid("model path contains a NUL byte"))?;
        unsafe {
            (self.api.backend_init)();
            let mut params = (self.api.model_default_params)();
            params.n_gpu_layers = gpu_layers;
            params.check_tensors = true;
            self.model = (self.api.load_model)(path.as_ptr(), params);
            let mut active_gpu_layers = if self.model.is_null() { 0 } else { gpu_layers };
            if self.model.is_null() && gpu_layers != 0 {
                // A machine without a usable Vulkan device must still run on CPU.
                let mut cpu_params = (self.api.model_default_params)();
                cpu_params.n_gpu_layers = 0;
                cpu_params.check_tensors = true;
                self.model = (self.api.load_model)(path.as_ptr(), cpu_params);
                active_gpu_layers = 0;
            }
            if self.model.is_null() {
                return Err(ModelPackError::RuntimeUnavailable(
                    "llama.cpp could not load the verified GGUF model.".to_string(),
                ));
            }
            let mut params = (self.api.context_default_params)();
            params.n_ctx = 4096;
            params.n_batch = 512;
            params.n_ubatch = 512;
            params.n_threads = std::thread::available_parallelism()
                .map(|value| value.get())
                .unwrap_or(4)
                .min(8) as i32;
            params.n_threads_batch = params.n_threads;
            params.offload_kqv = active_gpu_layers != 0;
            params.op_offload = active_gpu_layers != 0;
            params.no_perf = true;
            self.context = (self.api.new_context)(self.model, params);
            if self.context.is_null() {
                (self.api.free_model)(self.model);
                self.model = std::ptr::null_mut();
                return Err(ModelPackError::RuntimeUnavailable(
                    "llama.cpp could not create an inference context.".to_string(),
                ));
            }
            self.gpu_layers = active_gpu_layers;
        }
        Ok(())
    }

    fn generate(&mut self, prompt: &str, max_tokens: usize) -> Result<String, ModelPackError> {
        self.generate_streaming(
            prompt,
            max_tokens,
            "chatml",
            &mut |_| {},
            &AtomicBool::new(false),
        )
    }

    fn generate_streaming(
        &mut self,
        prompt: &str,
        max_tokens: usize,
        format_key: &str,
        on_piece: &mut dyn FnMut(&str),
        cancel: &AtomicBool,
    ) -> Result<String, ModelPackError> {
        if cancel.load(Ordering::SeqCst) {
            return Err(invalid("local generation cancelled"));
        }
        let prompt = CString::new(prompt).map_err(|_| invalid("prompt contains a NUL byte"))?;
        let vocab = unsafe { (self.api.get_vocab)(self.model) };
        if vocab.is_null() {
            return Err(ModelPackError::RuntimeUnavailable(
                "llama.cpp did not expose a model vocabulary.".to_string(),
            ));
        }
        let text_len = i32::try_from(prompt.as_bytes().len())
            .map_err(|_| invalid("prompt is too large for llama.cpp"))?;
        let needed = unsafe {
            (self.api.tokenize)(
                vocab,
                prompt.as_ptr(),
                text_len,
                std::ptr::null_mut(),
                0,
                true,
                true,
            )
        }
        .unsigned_abs() as usize;
        if needed == 0 || needed > 3800 {
            return Err(invalid(
                "local prompt is empty or too long for the model context",
            ));
        }
        let mut tokens = vec![0i32; needed];
        let count = unsafe {
            (self.api.tokenize)(
                vocab,
                prompt.as_ptr(),
                text_len,
                tokens.as_mut_ptr(),
                needed as i32,
                true,
                true,
            )
        };
        if count <= 0 {
            return Err(ModelPackError::RuntimeUnavailable(
                "llama.cpp could not tokenize the local prompt.".to_string(),
            ));
        }
        tokens.truncate(count as usize);

        let memory = unsafe { (self.api.get_memory)(self.context) };
        if memory.is_null() {
            return Err(ModelPackError::RuntimeUnavailable(
                "llama.cpp did not expose the KV cache.".to_string(),
            ));
        }
        let mut keep = common_prefix_len(&self.cached_tokens, &tokens);
        if keep == 0 {
            unsafe { (self.api.memory_clear)(memory, true) };
            self.cached_tokens.clear();
        } else {
            // Keep the shared prefix but re-decode its last token so the logits
            // belong to the new prompt, not the previously generated token.
            keep = keep.saturating_sub(1);
            let removed = self
                .api
                .memory_seq_rm
                .map(|seq_rm| unsafe { seq_rm(memory, 0, keep as i32, -1) })
                .unwrap_or(false);
            if !removed {
                unsafe { (self.api.memory_clear)(memory, true) };
                self.cached_tokens.clear();
                keep = 0;
            } else {
                self.cached_tokens.truncate(keep);
            }
        }

        for chunk in tokens[keep..].chunks(512) {
            if cancel.load(Ordering::SeqCst) {
                return Err(invalid("local generation cancelled"));
            }
            let batch =
                unsafe { (self.api.batch_get_one)(chunk.as_ptr() as *mut i32, chunk.len() as i32) };
            if unsafe { (self.api.decode)(self.context, batch) } != 0 {
                self.cached_tokens.clear();
                return Err(ModelPackError::RuntimeUnavailable(
                    "llama.cpp failed while reading the local prompt.".to_string(),
                ));
            }
            self.cached_tokens.extend_from_slice(chunk);
        }

        let chain_params = LlamaSamplerChainParams { no_perf: true };
        let sampler = unsafe {
            let chain = (self.api.sampler_chain_init)(chain_params);
            let greedy = (self.api.sampler_init_greedy)();
            (self.api.sampler_chain_add)(chain, greedy);
            chain
        };
        if sampler.is_null() {
            return Err(ModelPackError::RuntimeUnavailable(
                "llama.cpp could not initialize sampling.".to_string(),
            ));
        }
        let vocab_size = unsafe { (self.api.vocab_n_tokens)(vocab) };
        let eot = unsafe { (self.api.token_eot)(vocab) };
        let mut output = Vec::new();
        let mut next_token = unsafe { (self.api.sampler_sample)(sampler, self.context, -1) };
        for _ in 0..max_tokens {
            if cancel.load(Ordering::SeqCst) {
                unsafe { (self.api.sampler_free)(sampler) };
                return Err(invalid("local generation cancelled"));
            }
            if next_token == eot || output.len() >= 20_000 {
                break;
            }
            let text_ptr = unsafe { (self.api.token_text)(vocab, next_token) };
            if !text_ptr.is_null() {
                let text = unsafe { CStr::from_ptr(text_ptr) }.to_bytes();
                if text.starts_with(b"<|") || text.starts_with(b"<s>") || text.starts_with(b"</s>")
                {
                    break;
                }
            }
            let mut piece = [0u8; 256];
            let piece_len = unsafe {
                (self.api.token_to_piece)(
                    vocab,
                    next_token,
                    piece.as_mut_ptr() as *mut std::ffi::c_char,
                    piece.len() as i32,
                    0,
                    false,
                )
            };
            if piece_len < 0 {
                break;
            }
            output.extend_from_slice(&piece[..piece_len as usize]);
            let piece_text = String::from_utf8_lossy(&piece[..piece_len as usize]);
            if !piece_text.is_empty() {
                on_piece(&piece_text);
            }
            let batch = unsafe { (self.api.batch_get_one)(&mut next_token, 1) };
            if unsafe { (self.api.decode)(self.context, batch) } != 0 {
                break;
            }
            self.cached_tokens.push(next_token);
            if vocab_size <= 0 {
                break;
            }
            let logits = unsafe { (self.api.logits_ith)(self.context, -1) };
            if !logits.is_null() {
                // Keep the pointer read alive; the sampler above is the single
                // source of the selected token, but touching logits synchronizes
                // backend output before the next decode on all CPU backends.
                let _ = unsafe { *logits };
            }
            next_token = unsafe { (self.api.sampler_sample)(sampler, self.context, -1) };
        }
        unsafe { (self.api.sampler_free)(sampler) };
        let output = String::from_utf8_lossy(&output).to_string();
        let output = clean_local_output_for(format_key, &output);
        if output.is_empty() {
            Err(ModelPackError::RuntimeUnavailable(
                "the local model returned no text.".to_string(),
            ))
        } else {
            Ok(output)
        }
    }
}

fn runtime_files(directory: &Path) -> Vec<String> {
    let mut files = Vec::with_capacity(6);
    // The upstream layout loads libomp.dll as an explicit dependency of
    // ggml-base.dll, so it must be resident first.
    let upstream = !directory.join("ggml-cpu.dll").is_file()
        && upstream_cpu_plugin(directory).is_some()
        && directory.join(LLAMA_UPSTREAM_OMP).is_file();
    if upstream {
        files.push(LLAMA_UPSTREAM_OMP.to_string());
    }
    files.push("ggml-base.dll".to_string());
    if directory.join("ggml-cpu.dll").is_file() {
        files.push("ggml-cpu.dll".to_string());
    }
    // The CPU plugin and ggml-vulkan.dll are backend plugins. They are loaded
    // and registered by ggml_backend_load_all_from_path, never by libloading.
    files.push("ggml.dll".to_string());
    files.push("llama.dll".to_string());
    files
}

fn gpu_layers_for(enabled: bool, has_vulkan: bool) -> i32 {
    if enabled && has_vulkan {
        999
    } else {
        0
    }
}

fn runtime_message(directory: &Path) -> String {
    format!(
        "local inference is unavailable: pinned llama.cpp {} ({}) DLLs are missing from {}",
        LLAMA_CPP_VERSION,
        LLAMA_CPP_COMMIT,
        directory.display()
    )
}

fn gpu_runtime_directory(app_data: &Path, bundled: Option<&Path>) -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os("LEKHOK_LLAMA_VULKAN_DIR") {
        let path = PathBuf::from(explicit);
        return runtime_available_gpu(&path).then_some(path);
    }
    if let Some(bundled) = bundled {
        if let Some(parent) = bundled.parent() {
            let path = parent.join(LLAMA_VULKAN_RUNTIME_DIR);
            if runtime_available_gpu(&path) {
                return Some(path);
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let path = parent.join("runtime").join(LLAMA_VULKAN_RUNTIME_DIR);
            if runtime_available_gpu(&path) {
                return Some(path);
            }
        }
    }
    let path = app_data.join("runtime").join(LLAMA_VULKAN_RUNTIME_DIR);
    runtime_available_gpu(&path).then_some(path)
}

fn runtime_directory(app_data: &Path, bundled: Option<&Path>, gpu: bool) -> PathBuf {
    if let Some(explicit) = std::env::var_os("LEKHOK_LLAMA_DIR") {
        return PathBuf::from(explicit);
    }
    if gpu {
        if let Some(directory) = gpu_runtime_directory(app_data, bundled) {
            return directory;
        }
    }
    // Tauri resource location, when the main session adds the four DLLs under
    // resources/runtime/llama.cpp-v1.0.0-b1b770d/.
    if let Some(bundled) = bundled {
        if runtime_available(bundled) {
            return bundled.to_path_buf();
        }
    }
    // Also accept a portable layout next to the executable.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let portable = parent.join("runtime").join(LLAMA_RUNTIME_DIR);
            if runtime_available(&portable) {
                return portable;
            }
        }
    }
    app_data.join("runtime").join(LLAMA_RUNTIME_DIR)
}

fn runtime_available(directory: &Path) -> bool {
    if !LLAMA_UPSTREAM_BASE_FILES
        .iter()
        .all(|name| directory.join(name).is_file())
    {
        return false;
    }
    if directory.join("ggml-cpu.dll").is_file() {
        return true;
    }
    upstream_cpu_plugin(directory).is_some() && directory.join(LLAMA_UPSTREAM_OMP).is_file()
}

/// Resolve the bundled llama.cpp runtime for both Tauri layouts: some installs
/// place it under `<resource_dir>/runtime`, others under
/// `<resource_dir>/resources/runtime`.
pub fn resolve_bundled_runtime(base: &Path) -> Option<PathBuf> {
    for candidate in [
        base.join("runtime").join(LLAMA_RUNTIME_DIR),
        base.join("resources")
            .join("runtime")
            .join(LLAMA_RUNTIME_DIR),
    ] {
        if runtime_available(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn upstream_cpu_plugin(directory: &Path) -> Option<String> {
    let mut variants: Vec<String> = fs::read_dir(directory)
        .ok()?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| {
            name.starts_with(LLAMA_UPSTREAM_CPU_PREFIX)
                && name.ends_with(".dll")
                && !name.eq_ignore_ascii_case(LLAMA_VULKAN_BACKEND)
        })
        .collect();
    variants.sort();
    if variants.iter().any(|name| name == "ggml-cpu-x64.dll") {
        return Some("ggml-cpu-x64.dll".to_string());
    }
    variants.into_iter().next()
}

fn runtime_available_gpu(directory: &Path) -> bool {
    runtime_available(directory) && directory.join(LLAMA_VULKAN_BACKEND).is_file()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalModelStatus {
    pub runtime_available: bool,
    pub runtime_path: String,
    pub runtime_version: String,
    pub runtime_message: String,
    pub gpu_enabled: bool,
    pub gpu_runtime_available: bool,
    pub gpu_active: bool,
    pub loaded: bool,
    pub loaded_model: Option<String>,
    pub idle_unload_secs: u64,
    pub total_ram_mb: Option<u64>,
    pub available_ram_mb: Option<u64>,
    pub available_disk_bytes: Option<u64>,
    pub packs: Vec<InstalledModelPack>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalModelResult {
    pub text: String,
    pub model: String,
    pub latency_ms: u64,
}

struct RuntimeState {
    loaded: Option<LoadedModel>,
    loaded_key: Option<String>,
    last_used: Option<Instant>,
}

pub struct LocalModelRuntime {
    app_data: PathBuf,
    bundled_runtime: Option<PathBuf>,
    store: ModelPackStore,
    state: Mutex<RuntimeState>,
    busy: AtomicBool,
    catalog_cancel: AtomicBool,
    gpu_enabled: AtomicBool,
}

fn catalog_part_name(entry: &CatalogModel) -> String {
    let id: String = entry
        .id
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '-'
            }
        })
        .take(64)
        .collect();
    let hash_prefix: String = entry.sha256.chars().take(16).collect();
    format!(".{id}-{hash_prefix}.part")
}

fn catalog_download_error(error: DownloadError) -> ModelPackError {
    match error {
        DownloadError::Cancelled => ModelPackError::Cancelled,
        other => invalid(other.to_string()),
    }
}

fn download_catalog_entry(
    app: &AppHandle,
    entry: &CatalogModel,
    target: &Path,
    part_path: &Path,
    cancel: &AtomicBool,
) -> Result<(), ModelPackError> {
    let version = env!("CARGO_PKG_VERSION");
    let user_agent = format!("Lekhok/{version}");
    let mut options = DownloadOptions::new(&entry.url, target, part_path, entry.bytes);
    options.expected_bytes = Some(entry.bytes);
    options.expected_sha256 = Some(entry.sha256.as_str());
    options.user_agent = &user_agent;
    options.cancel = Some(cancel);
    options.max_attempts = 5;
    options.read_timeout = Duration::from_secs(45);
    let mut progress = |downloaded: u64, total: u64| {
        let _ = app.emit(
            "lekhok-model-download",
            serde_json::json!({
                "id": &entry.id,
                "phase": "downloading",
                "downloaded": downloaded,
                "total": if total == 0 { entry.bytes } else { total },
            }),
        );
    };
    let outcome = download_to_file(&options, &mut progress).map_err(catalog_download_error)?;
    let _ = app.emit(
        "lekhok-model-download",
        serde_json::json!({
            "id": &entry.id,
            "phase": "verified",
            "downloaded": outcome.bytes,
            "total": entry.bytes,
        }),
    );
    Ok(())
}

fn write_catalog_pack(
    entry: &CatalogModel,
    model_path: &Path,
    pack_path: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<(), ModelPackError> {
    let manifest = serde_json::json!({
        "schema": 1u32,
        "id": &entry.id,
        "version": "1",
        "sha256": &entry.sha256,
        "bytes": entry.bytes,
        "minRamMb": entry.min_ram_mb,
        "languages": &entry.languages,
        "capabilities": &entry.capabilities,
        "promptFormat": &entry.prompt_format,
    });
    let manifest_bytes = serde_json::to_vec(&manifest)
        .map_err(|_| invalid("could not serialize the catalog manifest"))?;
    let file = File::create(pack_path)
        .map_err(|error| io_error("could not create the catalog pack", error))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .unix_permissions(0o644);
    zip.start_file(MANIFEST_ENTRY, options)
        .map_err(|error| invalid(format!("could not start the pack manifest: {error}")))?;
    zip.write_all(&manifest_bytes)
        .map_err(|error| io_error("could not write the pack manifest", error))?;
    zip.start_file(MODEL_ENTRY, options)
        .map_err(|error| invalid(format!("could not start the pack model: {error}")))?;
    let mut model = File::open(model_path)
        .map_err(|error| io_error("could not open the downloaded model", error))?;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
            return Err(ModelPackError::Cancelled);
        }
        let read = model
            .read(&mut buffer)
            .map_err(|error| io_error("could not read the downloaded model", error))?;
        if read == 0 {
            break;
        }
        zip.write_all(&buffer[..read])
            .map_err(|error| io_error("could not add the model to the pack", error))?;
    }
    zip.finish()
        .map_err(|error| invalid(format!("could not finish the pack: {error}")))?;
    Ok(())
}

impl LocalModelRuntime {
    #[cfg(test)]
    pub fn new(app_data: PathBuf) -> Self {
        Self::with_bundled_runtime(app_data, None)
    }

    pub fn with_bundled_runtime(app_data: PathBuf, bundled_runtime: Option<PathBuf>) -> Self {
        let store = ModelPackStore::new(app_data.join("model-packs"));
        Self {
            app_data,
            bundled_runtime,
            store,
            state: Mutex::new(RuntimeState {
                loaded: None,
                loaded_key: None,
                last_used: None,
            }),
            busy: AtomicBool::new(false),
            catalog_cancel: AtomicBool::new(false),
            gpu_enabled: AtomicBool::new(false),
        }
    }

    pub fn cancel_catalog_install(&self) -> bool {
        let was_busy = self.busy.load(Ordering::SeqCst);
        self.catalog_cancel.store(true, Ordering::SeqCst);
        was_busy
    }

    fn cleanup_stale_catalog_temps(&self) {
        let mut roots = vec![self.store.root.clone(), self.store.runtime_dir()];
        for root in roots.drain(..) {
            let Ok(entries) = fs::read_dir(&root) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with(".catalog-") || name.starts_with(".import-") {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
    }

    pub fn set_gpu_enabled(&self, enabled: bool) {
        if self.gpu_enabled.swap(enabled, Ordering::SeqCst) != enabled {
            self.unload();
        }
    }

    pub fn status(&self) -> Result<LocalModelStatus, ModelPackError> {
        self.unload_if_idle();
        let gpu_enabled = self.gpu_enabled.load(Ordering::SeqCst);
        let directory =
            runtime_directory(&self.app_data, self.bundled_runtime.as_deref(), gpu_enabled);
        let available = runtime_available(&directory);
        let gpu_runtime_available =
            gpu_runtime_directory(&self.app_data, self.bundled_runtime.as_deref()).is_some();
        let state = self
            .state
            .lock()
            .map_err(|_| invalid("local runtime lock failed"))?;
        Ok(LocalModelStatus {
            runtime_available: available,
            runtime_path: directory.display().to_string(),
            runtime_version: format!("{LLAMA_CPP_VERSION} ({LLAMA_CPP_COMMIT})"),
            runtime_message: if available {
                "Pinned llama.cpp runtime files are present; inference is loaded only on demand."
                    .to_string()
            } else {
                runtime_message(&directory)
            },
            gpu_enabled,
            gpu_runtime_available,
            gpu_active: state
                .loaded
                .as_ref()
                .map(|loaded| loaded.gpu_layers != 0)
                .unwrap_or(false),
            loaded: state.loaded.is_some(),
            loaded_model: state.loaded_key.clone(),
            idle_unload_secs: IDLE_UNLOAD.as_secs(),
            total_ram_mb: total_ram_mb(),
            available_ram_mb: available_ram_mb(),
            available_disk_bytes: available_disk_bytes(&self.store.root).ok(),
            packs: self.store.list()?,
        })
    }

    pub fn install(&self, path: &Path) -> Result<ModelPackManifest, ModelPackError> {
        if self.busy.load(Ordering::SeqCst) {
            return Err(ModelPackError::Busy);
        }
        self.store.install(path)
    }

    /// Download a curated model, verify its exact size and SHA-256, wrap it in
    /// the existing verified-pack format, and install it. The runtime is marked
    /// busy for the whole operation so inference cannot race the install.
    pub fn install_catalog(
        &self,
        app: &AppHandle,
        id: &str,
    ) -> Result<ModelPackManifest, ModelPackError> {
        if self.busy.swap(true, Ordering::SeqCst) {
            return Err(ModelPackError::Busy);
        }
        self.catalog_cancel.store(false, Ordering::SeqCst);
        let result = self.install_catalog_inner(app, id);
        self.catalog_cancel.store(false, Ordering::SeqCst);
        self.busy.store(false, Ordering::SeqCst);
        result
    }

    fn install_catalog_inner(
        &self,
        app: &AppHandle,
        id: &str,
    ) -> Result<ModelPackManifest, ModelPackError> {
        let entry = catalog()
            .models
            .iter()
            .find(|model| model.id == id)
            .ok_or_else(|| invalid("that model is not in the curated catalog"))?;
        ensure_total_ram(total_ram_mb(), entry.min_ram_mb.min(u32::MAX as u64) as u32)?;
        // Peak disk: the downloaded GGUF, the generated pack, and the store's
        // private copy/extraction. The download and pack are removed as soon as
        // each stage finishes.
        let required = entry
            .bytes
            .checked_mul(3)
            .and_then(|value| value.checked_add(DISK_SLACK_BYTES))
            .ok_or_else(|| invalid("model download size overflow"))?;
        let available = available_disk_bytes(&self.store.root)?;
        if available < required {
            return Err(ModelPackError::InsufficientDisk {
                required_bytes: required,
                available_bytes: available,
            });
        }
        fs::create_dir_all(&self.store.root)
            .map_err(|error| io_error("could not create model store", error))?;
        fs::create_dir_all(self.store.runtime_dir())
            .map_err(|error| io_error("could not create model cache", error))?;
        self.cleanup_stale_catalog_temps();
        if self.catalog_cancel.load(Ordering::SeqCst) {
            return Err(ModelPackError::Cancelled);
        }
        let nonce = format!("{}-{}", std::process::id(), unix_now_nanos());
        let download = self.store.root.join(format!(".catalog-{nonce}.gguf"));
        let pack = self
            .store
            .root
            .join(format!(".catalog-{nonce}.lekhokmodel"));
        let part = self.store.root.join(catalog_part_name(entry));

        if let Err(error) =
            download_catalog_entry(app, entry, &download, &part, &self.catalog_cancel)
        {
            let _ = fs::remove_file(&download);
            return Err(error);
        }
        if self.catalog_cancel.load(Ordering::SeqCst) {
            let _ = fs::remove_file(&download);
            return Err(ModelPackError::Cancelled);
        }
        let _ = app.emit(
            "lekhok-model-download",
            serde_json::json!({
                "id": &entry.id,
                "phase": "packing",
                "downloaded": entry.bytes,
                "total": entry.bytes,
            }),
        );
        let pack_result = write_catalog_pack(entry, &download, &pack, Some(&self.catalog_cancel));
        let _ = fs::remove_file(&download);
        if let Err(error) = pack_result {
            let _ = fs::remove_file(&pack);
            return Err(error);
        }
        if self.catalog_cancel.load(Ordering::SeqCst) {
            let _ = fs::remove_file(&pack);
            return Err(ModelPackError::Cancelled);
        }
        let _ = app.emit(
            "lekhok-model-download",
            serde_json::json!({
                "id": &entry.id,
                "phase": "installing",
                "downloaded": entry.bytes,
                "total": entry.bytes,
            }),
        );
        let result = self.store.install(&pack);
        let _ = fs::remove_file(&pack);
        if let Ok(manifest) = &result {
            let _ = app.emit(
                "lekhok-model-download",
                serde_json::json!({
                    "id": &entry.id,
                    "phase": "installed",
                    "model": manifest.key(),
                }),
            );
        }
        result
    }

    pub fn select(&self, id: &str, version: &str) -> Result<(), ModelPackError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| invalid("local runtime lock failed"))?;
        if state.loaded_key.as_deref() != Some(format!("{id}:{version}").as_str()) {
            state.loaded = None;
            state.loaded_key = None;
            state.last_used = None;
        }
        self.store.select(id, version)
    }

    pub fn remove(&self, id: &str, version: &str) -> Result<(), ModelPackError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| invalid("local runtime lock failed"))?;
        if state.loaded_key.as_deref() == Some(format!("{id}:{version}").as_str()) {
            state.loaded = None;
            state.loaded_key = None;
            state.last_used = None;
        }
        self.store.remove(id, version)
    }

    pub fn unload(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.loaded = None;
            state.loaded_key = None;
            state.last_used = None;
        }
    }

    pub fn unload_if_idle(&self) {
        if self.busy.load(Ordering::SeqCst) {
            return;
        }
        if let Ok(mut state) = self.state.lock() {
            if state
                .last_used
                .is_some_and(|last| last.elapsed() >= IDLE_UNLOAD)
            {
                state.loaded = None;
                state.loaded_key = None;
                state.last_used = None;
            }
        }
    }

    /// True when the active verified pack is already resident. Automatic
    /// background work uses this to avoid starting a cold model load while the
    /// writer is still typing; explicit actions may load on demand.
    pub fn is_loaded(&self) -> bool {
        self.unload_if_idle();
        self.state
            .lock()
            .map(|state| state.loaded.is_some())
            .unwrap_or(false)
    }

    pub fn has_active_pack(&self) -> bool {
        self.store
            .active()
            .map(|active| active.is_some())
            .unwrap_or(false)
    }

    /// Public label for diagnostics and the meaning popup. Uses the shared
    /// catalog name when known, otherwise the verified pack id. Never includes
    /// paths or user text.
    pub fn active_pack_label(&self) -> Option<String> {
        let pack = self.store.active().ok().flatten()?;
        let catalog_model = catalog()
            .models
            .iter()
            .find(|model| model.id == pack.manifest.id);
        Some(if let Some(model) = catalog_model {
            model.name.clone()
        } else {
            format!("{} ({})", pack.manifest.id, pack.manifest.version)
        })
    }

    /// Keep the idle promise even when Settings is closed and no command is
    /// running. The monitor holds an Arc for the shell process lifetime.
    pub fn start_idle_monitor(self: &Arc<Self>) {
        let runtime = Arc::clone(self);
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(5));
            runtime.unload_if_idle();
        });
    }

    pub fn run(&self, request: &AiActionRequest) -> Result<LocalModelResult, ModelPackError> {
        self.run_streaming(request, &mut |_| {}, &AtomicBool::new(false))
    }

    /// Explicit user-initiated local actions take priority over background
    /// ghost/proofread work. Wait a bounded time for a slot instead of failing
    /// immediately with `Busy` while a cancelled background generation is
    /// still unwinding. The caller cancels background work first.
    pub fn run_when_available(
        &self,
        request: &AiActionRequest,
        wait: Duration,
    ) -> Result<LocalModelResult, ModelPackError> {
        let deadline = Instant::now() + wait;
        loop {
            match self.run(request) {
                Err(ModelPackError::Busy) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(25));
                }
                other => return other,
            }
        }
    }

    /// Stream each decoded token piece through `on_piece` and stop as soon as
    /// `cancel` is set. The runtime stays busy for the whole generation.
    pub fn run_streaming(
        &self,
        request: &AiActionRequest,
        on_piece: &mut dyn FnMut(&str),
        cancel: &AtomicBool,
    ) -> Result<LocalModelResult, ModelPackError> {
        self.run_streaming_with_limit(request, 128, on_piece, cancel)
    }

    /// Same as `run_streaming`, with a caller-chosen output cap. The inline
    /// ghost uses a much smaller cap than an explicit rewrite.
    pub fn run_streaming_with_limit(
        &self,
        request: &AiActionRequest,
        max_tokens: usize,
        on_piece: &mut dyn FnMut(&str),
        cancel: &AtomicBool,
    ) -> Result<LocalModelResult, ModelPackError> {
        self.unload_if_idle();
        if self.busy.swap(true, Ordering::SeqCst) {
            return Err(ModelPackError::Busy);
        }
        let result = self.run_inner_streaming(request, max_tokens, on_piece, cancel);
        self.busy.store(false, Ordering::SeqCst);
        result
    }

    fn run_inner_streaming(
        &self,
        request: &AiActionRequest,
        max_tokens: usize,
        on_piece: &mut dyn FnMut(&str),
        cancel: &AtomicBool,
    ) -> Result<LocalModelResult, ModelPackError> {
        let text = request.text.trim();
        if text.is_empty() {
            return Err(ModelPackError::EmptyInput);
        }
        if text.chars().count() > 8_000 {
            return Err(ModelPackError::InputTooLong);
        }
        if PrivacyPolicy::default().contains_secret(text) {
            return Err(ModelPackError::SensitiveContent);
        }
        if cancel.load(Ordering::SeqCst) {
            return Err(invalid("local generation cancelled"));
        }
        let pack = self
            .store
            .active()?
            .ok_or_else(|| invalid("no verified local model pack is installed"))?;
        let language = required_language(request.action, text);
        if !pack.manifest.supports_language(language) {
            return Err(ModelPackError::UnsupportedLanguage(language.to_string()));
        }
        let capability = required_capability(request.action);
        if !pack.manifest.supports_capability(capability) {
            return Err(ModelPackError::UnsupportedCapability(
                capability.to_string(),
            ));
        }
        let directory = runtime_directory(
            &self.app_data,
            self.bundled_runtime.as_deref(),
            self.gpu_enabled.load(Ordering::SeqCst),
        );
        if !runtime_available(&directory) {
            return Err(ModelPackError::RuntimeUnavailable(runtime_message(
                &directory,
            )));
        }
        let model_path = self.store.ensure_model_file(&pack)?;
        let prompt = local_prompt_for_model(
            &pack.manifest.id,
            &pack.manifest.prompt_format,
            request.action,
            text,
            request.instruction.as_deref(),
        )?;
        let started = Instant::now();
        let mut state = self
            .state
            .lock()
            .map_err(|_| invalid("local runtime lock failed"))?;
        let pack_key = pack.key();
        let needs_load = model_needs_load(
            state.loaded_key.as_deref(),
            state.loaded.is_some(),
            &pack_key,
        );
        if needs_load {
            if state.loaded_key.as_deref() != Some(pack_key.as_str()) {
                // Release a previously resident pack before measuring headroom
                // for the replacement.
                state.loaded = None;
                state.loaded_key = None;
                state.last_used = None;
            }
            ensure_available_ram(
                available_ram_mb(),
                runtime_required_ram_mb(pack.manifest.bytes),
            )?;
            let gpu_layers = gpu_layers_for(
                self.gpu_enabled.load(Ordering::SeqCst),
                directory.join(LLAMA_VULKAN_BACKEND).is_file(),
            );
            let mut loaded = LoadedModel::load(&directory)?;
            loaded.open_model(&model_path, gpu_layers)?;
            state.loaded = Some(loaded);
            state.loaded_key = Some(pack_key);
            // A cancelled or failed first generation must still idle-unload.
            state.last_used = Some(Instant::now());
            if cancel.load(Ordering::SeqCst) {
                return Err(invalid("local generation cancelled"));
            }
        }
        let output = state
            .loaded
            .as_mut()
            .ok_or_else(|| ModelPackError::RuntimeUnavailable("local model is not loaded.".into()))?
            .generate_streaming(
                &prompt,
                max_tokens,
                &pack.manifest.prompt_format,
                on_piece,
                cancel,
            )?;
        state.last_used = Some(Instant::now());
        Ok(LocalModelResult {
            text: output,
            model: pack.key(),
            latency_ms: started.elapsed().as_millis() as u64,
        })
    }
}

#[tauri::command]
pub fn local_model_pick(window: tauri::Window) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    window
        .dialog()
        .file()
        .add_filter("Lekhok model pack", &["lekhokmodel"])
        .blocking_pick_file()
        .and_then(|path| path.into_path().ok())
        .map(|path| path.to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn local_model_install(
    state: tauri::State<'_, std::sync::Arc<LocalModelRuntime>>,
    path: String,
) -> Result<ModelPackManifest, String> {
    let runtime = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || runtime.install(Path::new(&path)))
        .await
        .map_err(|error| format!("Local model task failed: {error}"))?
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn local_model_run(
    state: tauri::State<'_, std::sync::Arc<LocalModelRuntime>>,
    request: AiActionRequest,
) -> Result<LocalModelResult, String> {
    let runtime = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || runtime.run(&request))
        .await
        .map_err(|error| format!("Local model task failed: {error}"))?
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_entries_are_well_formed_and_https() {
        let mut ids = std::collections::HashSet::new();
        for entry in &catalog().models {
            assert!(ids.insert(entry.id.clone()), "duplicate id {}", entry.id);
            assert!(entry.url.starts_with("https://"));
            assert!(entry.bytes > 0);
            assert_eq!(entry.sha256.len(), 64);
            assert!(entry.sha256.chars().all(|ch| ch.is_ascii_hexdigit()));
            assert!(entry.min_ram_mb >= 1024);
            assert!(entry.languages.contains(&"en".to_string()));
            let exact = entry.bytes / (1024 * 1024);
            assert!(
                entry.quantized_mb.abs_diff(exact) <= 2,
                "{} size label is off",
                entry.id
            );
        }
    }

    #[test]
    fn catalog_recommendation_follows_the_ram_tiers() {
        assert_eq!(recommended_catalog_model(4096).id, "qwen3-0.6b-q8_0");
        assert_eq!(recommended_catalog_model(8192).id, "qwen3-1.7b-q8_0");
        assert_eq!(recommended_catalog_model(16384).id, "qwen3-4b-q4_k_m");
        assert_eq!(recommended_catalog_model(32768).id, "qwen3-4b-q4_k_m");
    }

    #[test]
    fn runtime_ram_guard_uses_weights_and_headroom_for_available_memory() {
        // Qwen3 4B Q4_K_M is 2,497,280,256 bytes (2,382 MiB): a 16 GB PC
        // qualifies on total RAM even with only ~3.7 GB free. The pre-load
        // guard needs the weights plus a 25% buffer (596 MiB), not the
        // manifest's 8 GB total-system-RAM threshold.
        assert_eq!(runtime_required_ram_mb(2_497_280_256), 2_978);
        assert_eq!(runtime_required_ram_mb(1024 * 1024), 513);
        assert!(ensure_total_ram(Some(16_225), 8192).is_ok());
        assert!(ensure_available_ram(Some(3_724), 2_978).is_ok());
        assert!(matches!(
            ensure_available_ram(Some(2_977), 2_978),
            Err(ModelPackError::InsufficientRam {
                required_mb: 2978,
                available_mb: 2977,
            })
        ));
        assert!(matches!(
            ensure_total_ram(Some(8_191), 8192),
            Err(ModelPackError::InsufficientRam {
                required_mb: 8192,
                available_mb: 8191,
            })
        ));
        assert!(matches!(
            ensure_total_ram(None, 8192),
            Err(ModelPackError::Invalid(_))
        ));
        assert!(matches!(
            ensure_available_ram(None, 2_978),
            Err(ModelPackError::Invalid(_))
        ));
        // A resident pack owns its RAM; only a load/switch needs free headroom.
        assert!(!model_needs_load(
            Some("qwen3-4b-q4_k_m:1"),
            true,
            "qwen3-4b-q4_k_m:1"
        ));
        assert!(model_needs_load(None, false, "qwen3-4b-q4_k_m:1"));
        assert!(model_needs_load(
            Some("qwen3-4b-q4_k_m:1"),
            false,
            "qwen3-4b-q4_k_m:1"
        ));
        assert!(model_needs_load(
            Some("qwen3-0.6b-q8_0:1"),
            true,
            "qwen3-4b-q4_k_m:1"
        ));
    }

    #[test]
    fn gpu_layers_need_both_the_toggle_and_the_vulkan_runtime() {
        assert_eq!(gpu_layers_for(false, false), 0);
        assert_eq!(gpu_layers_for(false, true), 0);
        assert_eq!(gpu_layers_for(true, false), 0);
        assert_eq!(gpu_layers_for(true, true), 999);
    }

    #[test]
    fn source_cpu_runtime_layout_is_available() {
        let dir = test_root("runtime-cpu-source");
        fs::create_dir_all(&dir).unwrap();
        for name in LLAMA_RUNTIME_FILES {
            fs::write(dir.join(name), b"").unwrap();
        }
        assert!(runtime_available(&dir));
        assert!(!runtime_available_gpu(&dir));
        let files = runtime_files(&dir);
        assert_eq!(files.len(), 4);
        assert!(files.contains(&"ggml-cpu.dll".to_string()));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn upstream_vulkan_runtime_layout_is_available() {
        let dir = test_root("runtime-vulkan-upstream");
        fs::create_dir_all(&dir).unwrap();
        for name in [
            "ggml-base.dll",
            "ggml.dll",
            "llama.dll",
            LLAMA_UPSTREAM_OMP,
            "ggml-cpu-x64.dll",
            LLAMA_VULKAN_BACKEND,
        ] {
            fs::write(dir.join(name), b"").unwrap();
        }
        assert!(runtime_available(&dir));
        assert!(runtime_available_gpu(&dir));
        let files = runtime_files(&dir);
        assert!(files.contains(&LLAMA_UPSTREAM_OMP.to_string()));
        // Backend plugins are registered by ggml, not loaded by libloading.
        assert!(!files.contains(&LLAMA_VULKAN_BACKEND.to_string()));
        assert!(!files.contains(&"ggml-cpu-x64.dll".to_string()));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn upstream_layout_requires_the_openmp_runtime() {
        let dir = test_root("runtime-vulkan-no-omp");
        fs::create_dir_all(&dir).unwrap();
        for name in [
            "ggml-base.dll",
            "ggml.dll",
            "llama.dll",
            "ggml-cpu-x64.dll",
            LLAMA_VULKAN_BACKEND,
        ] {
            fs::write(dir.join(name), b"").unwrap();
        }
        assert!(!runtime_available(&dir));
        assert!(!runtime_available_gpu(&dir));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn vulkan_layout_requires_a_cpu_plugin() {
        let dir = test_root("runtime-vulkan-no-cpu");
        fs::create_dir_all(&dir).unwrap();
        for name in [
            "ggml-base.dll",
            "ggml.dll",
            "llama.dll",
            LLAMA_UPSTREAM_OMP,
            LLAMA_VULKAN_BACKEND,
        ] {
            fs::write(dir.join(name), b"").unwrap();
        }
        assert!(!runtime_available(&dir));
        assert!(!runtime_available_gpu(&dir));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn prefix_cache_finds_the_shared_token_run() {
        assert_eq!(common_prefix_len(&[], &[1, 2]), 0);
        assert_eq!(common_prefix_len(&[1, 2, 3], &[1, 2, 4]), 2);
        assert_eq!(common_prefix_len(&[1, 2], &[1, 2]), 2);
        assert_eq!(common_prefix_len(&[9], &[1]), 0);
    }

    #[test]
    fn streaming_refuses_a_busy_runtime_without_blocking() {
        let dir = std::env::temp_dir().join(format!(
            "lekhok-stream-busy-{}-{}",
            std::process::id(),
            unix_now_nanos()
        ));
        fs::create_dir_all(&dir).expect("temp dir");
        let runtime = LocalModelRuntime::new(dir.clone());
        runtime.busy.store(true, Ordering::SeqCst);
        let request = AiActionRequest {
            action: AiAction::Assist,
            text: "hello".to_string(),
            context: None,
            instruction: None,
        };
        let error = runtime
            .run_streaming(&request, &mut |_| {}, &AtomicBool::new(false))
            .expect_err("busy runtime must refuse");
        assert!(matches!(error, ModelPackError::Busy));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn explicit_run_waits_for_a_busy_slot_with_a_bound() {
        let dir = std::env::temp_dir().join(format!(
            "lekhok-explicit-busy-{}-{}",
            std::process::id(),
            unix_now_nanos()
        ));
        fs::create_dir_all(&dir).expect("temp dir");
        let runtime = std::sync::Arc::new(LocalModelRuntime::new(dir.clone()));
        runtime.busy.store(true, Ordering::SeqCst);
        let request = AiActionRequest {
            action: AiAction::Custom,
            text: "hello".to_string(),
            context: None,
            instruction: None,
        };
        let timed_out = runtime
            .run_when_available(&request, Duration::from_millis(35))
            .expect_err("persistently busy runtime must time out");
        assert!(matches!(timed_out, ModelPackError::Busy));

        let release_runtime = std::sync::Arc::clone(&runtime);
        let release = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(70));
            release_runtime.busy.store(false, Ordering::SeqCst);
        });
        let started = std::time::Instant::now();
        let after_wait = runtime
            .run_when_available(&request, Duration::from_millis(500))
            .expect_err("no active pack after the slot frees");
        assert!(started.elapsed() >= Duration::from_millis(40));
        assert!(
            !matches!(after_wait, ModelPackError::Busy),
            "waited action must observe the released slot: {after_wait:?}"
        );
        release.join().expect("release thread");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn catalog_pack_is_a_verifiable_pack() {
        let dir = std::env::temp_dir().join(format!(
            "lekhok-catalog-test-{}-{}",
            std::process::id(),
            unix_now_nanos()
        ));
        fs::create_dir_all(&dir).expect("temp dir");
        let model = dir.join("model.gguf");
        let pack = dir.join("test.lekhokmodel");
        fs::write(&model, b"tiny model bytes").expect("write model");
        let bytes = b"tiny model bytes".len() as u64;
        let digest = Sha256::digest(b"tiny model bytes");
        let entry = CatalogModel {
            id: "test-catalog".into(),
            name: "Test".into(),
            family: "qwen2.5".into(),
            prompt_format: "chatml".into(),
            license: "Apache-2.0".into(),
            license_url: "https://www.apache.org/licenses/LICENSE-2.0".into(),
            parameters: "0".into(),
            quantization: "test".into(),
            quantized_mb: 0,
            min_ram_mb: 1024,
            languages: vec!["en".into()],
            capabilities: vec![
                "assist".into(),
                "rewrite".into(),
                "expand".into(),
                "shorten".into(),
                "grammar".into(),
                "translate".into(),
                "custom".into(),
            ],
            notes: "test".into(),
            url: "https://example.invalid/test.gguf".into(),
            bytes,
            sha256: hex_digest(digest.as_slice()),
        };
        write_catalog_pack(&entry, &model, &pack, None).expect("pack");
        let out = dir.join("out.gguf");
        let manifest = verify_archive(&pack, 8192, &out).expect("verify");
        assert_eq!(manifest.id, "test-catalog");
        assert_eq!(fs::read(&out).expect("read out"), b"tiny model bytes");
        let _ = fs::remove_dir_all(&dir);
    }
    use lekhok_core::ai::AiAction;
    use zip::write::{SimpleFileOptions, ZipWriter};

    fn test_root(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "lekhok-local-model-{label}-{}-{}",
            std::process::id(),
            unix_now_nanos()
        ))
    }

    fn manifest_json(id: &str, model: &[u8], min_ram_mb: u32) -> String {
        format!(
            r#"{{"schema":1,"id":"{id}","version":"1.0.0","sha256":"{}","bytes":{},"minRamMb":{min_ram_mb},"languages":["en","bn"],"capabilities":["rewrite","grammar","assist"]}}"#,
            hex_digest(&Sha256::digest(model)),
            model.len()
        )
    }

    fn make_pack(path: &Path, id: &str, model: &[u8], min_ram_mb: u32) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let file = File::create(path).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file(MANIFEST_ENTRY, SimpleFileOptions::default())
            .unwrap();
        zip.write_all(manifest_json(id, model, min_ram_mb).as_bytes())
            .unwrap();
        zip.start_file(MODEL_ENTRY, SimpleFileOptions::default())
            .unwrap();
        zip.write_all(model).unwrap();
        zip.finish().unwrap();
    }

    fn verify(pack: &Path, ram: u64) -> Result<ModelPackManifest, ModelPackError> {
        verify_archive(pack, ram, &pack.with_extension("gguf"))
    }

    #[test]
    fn parses_and_verifies_exact_pack_shape() {
        let root = test_root("verify");
        let pack = root.join("valid.lekhokmodel");
        fs::create_dir_all(&root).unwrap();
        make_pack(&pack, "qwen-test", b"GGUF-test-model", 512);
        let manifest = verify(&pack, 512).unwrap();
        assert_eq!(manifest.id, "qwen-test");
        assert_eq!(manifest.bytes, 15);
        assert!(manifest.supports_language("bn"));
        assert!(manifest.supports_capability("rewrite"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_wrong_schema_hash_size_ram_and_languages() {
        let root = test_root("invalid");
        fs::create_dir_all(&root).unwrap();
        let pack = root.join("pack.lekhokmodel");
        make_pack(&pack, "test", b"model", 512);
        assert!(matches!(
            verify(&pack, 256),
            Err(ModelPackError::InsufficientRam { .. })
        ));
        let mut value: serde_json::Value =
            serde_json::from_str(&manifest_json("test", b"model", 512)).unwrap();
        value["schema"] = serde_json::json!(2);
        assert!(parse_manifest(serde_json::to_vec(&value).unwrap().as_slice()).is_err());
        value["schema"] = serde_json::json!(1);
        value["sha256"] = serde_json::json!("00");
        assert!(parse_manifest(serde_json::to_vec(&value).unwrap().as_slice()).is_err());
        value["sha256"] = serde_json::json!(hex_digest(&Sha256::digest(b"model")));
        value["languages"] = serde_json::json!([]);
        assert!(parse_manifest(serde_json::to_vec(&value).unwrap().as_slice()).is_err());
        value["languages"] = serde_json::json!(["en"]);
        value["bytes"] = serde_json::json!(MAX_MODEL_BYTES + 1);
        assert!(parse_manifest(serde_json::to_vec(&value).unwrap().as_slice()).is_err());
        value["bytes"] = serde_json::json!(5);
        value["id"] = serde_json::json!("../escape");
        assert!(parse_manifest(serde_json::to_vec(&value).unwrap().as_slice()).is_err());
        value["id"] = serde_json::json!("test");
        value["capabilities"] = serde_json::json!([" "]);
        assert!(parse_manifest(serde_json::to_vec(&value).unwrap().as_slice()).is_err());

        let corrupt = root.join("corrupt.lekhokmodel");
        let file = File::create(&corrupt).unwrap();
        let mut zip = ZipWriter::new(file);
        let correct_hash = hex_digest(&Sha256::digest(b"model"));
        let bad_manifest =
            manifest_json("test", b"model", 512).replace(&correct_hash, &"00".repeat(32));
        zip.start_file(MANIFEST_ENTRY, SimpleFileOptions::default())
            .unwrap();
        zip.write_all(bad_manifest.as_bytes()).unwrap();
        zip.start_file(MODEL_ENTRY, SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"model").unwrap();
        zip.finish().unwrap();
        assert!(verify(&corrupt, 1024)
            .unwrap_err()
            .to_string()
            .contains("SHA-256"));

        let wrong_size = root.join("wrong-size.lekhokmodel");
        let file = File::create(&wrong_size).unwrap();
        let mut zip = ZipWriter::new(file);
        let wrong_manifest =
            manifest_json("test", b"model", 512).replace("\"bytes\":5", "\"bytes\":6");
        zip.start_file(MANIFEST_ENTRY, SimpleFileOptions::default())
            .unwrap();
        zip.write_all(wrong_manifest.as_bytes()).unwrap();
        zip.start_file(MODEL_ENTRY, SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"model").unwrap();
        zip.finish().unwrap();
        assert!(verify(&wrong_size, 1024)
            .unwrap_err()
            .to_string()
            .contains("size mismatch"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_extra_traversal_and_bomb_entries() {
        let root = test_root("entries");
        fs::create_dir_all(&root).unwrap();
        for extra in ["../model.bin", "extra.txt"] {
            let pack = root.join(format!("{}.lekhokmodel", extra.replace('/', "_")));
            let file = File::create(&pack).unwrap();
            let mut zip = ZipWriter::new(file);
            zip.start_file(MANIFEST_ENTRY, SimpleFileOptions::default())
                .unwrap();
            zip.write_all(manifest_json("test", b"model", 512).as_bytes())
                .unwrap();
            zip.start_file(MODEL_ENTRY, SimpleFileOptions::default())
                .unwrap();
            zip.write_all(b"model").unwrap();
            zip.start_file(extra, SimpleFileOptions::default()).unwrap();
            zip.write_all(b"x").unwrap();
            zip.finish().unwrap();
            assert!(verify(&pack, 1024).is_err(), "accepted {extra}");
        }

        let bomb = root.join("bomb.lekhokmodel");
        let file = File::create(&bomb).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file(MANIFEST_ENTRY, SimpleFileOptions::default())
            .unwrap();
        let model = vec![0u8; 1024 * 1024];
        zip.write_all(manifest_json("bomb", &model, 512).as_bytes())
            .unwrap();
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        zip.start_file(MODEL_ENTRY, options).unwrap();
        zip.write_all(&model).unwrap();
        zip.finish().unwrap();
        assert!(verify(&bomb, 1024).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn stores_multiple_packs_selects_and_removes() {
        let root = test_root("store");
        let store = ModelPackStore::new(root.clone());
        let a = root.join("a.lekhokmodel");
        let b = root.join("b.lekhokmodel");
        make_pack(&a, "pack-a", b"aaa", 512);
        make_pack(&b, "pack-b", b"bbbb", 512);
        store.install_with_limits(&a, 1024, u64::MAX).unwrap();
        store.install_with_limits(&b, 1024, u64::MAX).unwrap();
        let packs = store.list().unwrap();
        assert_eq!(packs.len(), 2);
        assert_eq!(store.active().unwrap().unwrap().manifest.id, "pack-b");
        store.select("pack-a", "1.0.0").unwrap();
        assert_eq!(store.active().unwrap().unwrap().manifest.id, "pack-a");
        store.remove("pack-a", "1.0.0").unwrap();
        let packs = store.list().unwrap();
        assert_eq!(packs.len(), 1);
        assert_eq!(packs[0].manifest.id, "pack-b");
        assert!(packs[0].active);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cached_model_file_is_reused_without_re_extracting() {
        let root = test_root("cache-reuse");
        let store = ModelPackStore::new(root.clone());
        let pack = root.join("pack.lekhokmodel");
        make_pack(&pack, "cache-test", b"GGUF-cache", 512);
        store.install_with_limits(&pack, 1024, u64::MAX).unwrap();
        let installed = store.active().unwrap().unwrap();
        let path = store
            .ensure_model_file_with_limits(&installed, Some(1024), u64::MAX)
            .unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"GGUF-cache");

        // A fresh process must hash the cache, not re-extract the archive. A
        // corrupt archive proves the cache path was used.
        fs::write(&installed.archive_path, b"not a zip").unwrap();
        let fresh = ModelPackStore::new(root.clone());
        let reused = fresh
            .ensure_model_file_with_limits(&installed, Some(1024), u64::MAX)
            .unwrap();
        assert_eq!(fs::read(&reused).unwrap(), b"GGUF-cache");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn tampered_or_partial_cache_is_re_extracted() {
        let root = test_root("cache-tamper");
        let store = ModelPackStore::new(root.clone());
        let pack = root.join("pack.lekhokmodel");
        make_pack(&pack, "cache-tamper", b"GGUF-cache", 512);
        store.install_with_limits(&pack, 1024, u64::MAX).unwrap();
        let installed = store.active().unwrap().unwrap();
        let path = store
            .ensure_model_file_with_limits(&installed, Some(1024), u64::MAX)
            .unwrap();

        fs::write(&path, b"wrong-bytes").unwrap();
        let fresh = ModelPackStore::new(root.clone());
        let repaired = fresh
            .ensure_model_file_with_limits(&installed, Some(1024), u64::MAX)
            .unwrap();
        assert_eq!(fs::read(&repaired).unwrap(), b"GGUF-cache");

        fs::write(&repaired, b"short").unwrap();
        let again = ModelPackStore::new(root.clone());
        let repaired_again = again
            .ensure_model_file_with_limits(&installed, Some(1024), u64::MAX)
            .unwrap();
        assert_eq!(fs::read(&repaired_again).unwrap(), b"GGUF-cache");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn disk_gate_and_fail_closed_runtime_never_fake_output() {
        let root = test_root("gates");
        let store = ModelPackStore::new(root.join("store"));
        let pack = root.join("pack.lekhokmodel");
        make_pack(&pack, "test", b"model", 512);
        assert!(matches!(
            store.install_with_limits(&pack, 1024, 1),
            Err(ModelPackError::InsufficientDisk { .. })
        ));
        let runtime = LocalModelRuntime::new(root.join("app"));
        let request = AiActionRequest {
            action: AiAction::Rewrite,
            text: "hello".into(),
            context: None,
            instruction: None,
        };
        assert!(matches!(
            runtime.run(&request),
            Err(ModelPackError::Invalid(_))
        ));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn local_prompt_matches_android_bengali_one_shot() {
        let prompt = local_prompt(AiAction::Rewrite, "আমি আজ খুব খুশি।", None).unwrap();
        assert!(prompt.starts_with("<|im_start|>system"));
        assert!(prompt.ends_with("<|im_start|>assistant\n"));
        assert!(prompt.contains("Example: input: আমি আজ খুব খুশি। output: আমি আজ অত্যন্ত আনন্দিত।"));
        assert_eq!(clean_local_output("  নতুন লেখা\n<|im_end|>"), "নতুন লেখা");
    }

    #[test]
    fn local_assist_honours_the_ghost_instruction_and_keeps_no_think_last() {
        let instruction = "Fix spelling, then continue with at most five words.";
        let assist = local_prompt_for_model(
            "qwen3-0.6b-q8_0",
            "chatml",
            AiAction::Assist,
            "teh report is",
            Some(instruction),
        )
        .unwrap();
        assert!(assist.contains(instruction));
        assert!(!assist.contains("Correct spelling, grammar and punctuation, then continue"));
        assert!(assist.contains("teh report is\n/no_think<|im_end|>"));
        assert_eq!(assist.matches("/no_think").count(), 1);

        // Continue keeps its built-in task and appends the requested variant.
        let cont = local_prompt_for_format(
            "chatml",
            AiAction::Continue,
            "The report is",
            Some("Offer a different continuation."),
        )
        .unwrap();
        assert!(cont.contains("Do not repeat, correct, or explain it."));
        assert!(cont.contains("Offer a different continuation."));

        // Without a custom instruction the built-in correction task remains.
        let default = local_prompt_for_format("chatml", AiAction::Assist, "hello", None).unwrap();
        assert!(default.contains("Correct spelling, grammar and punctuation, then continue"));
    }

    #[test]
    fn qwen3_prompt_disables_thinking_and_others_do_not() {
        let qwen3 = local_prompt_for_model(
            "qwen3-4b-q4_k_m",
            "chatml",
            AiAction::Rewrite,
            "hello",
            None,
        )
        .unwrap();
        assert!(
            qwen3.contains("hello\n/no_think<|im_end|>"),
            "Qwen3 must disable thinking at the end of the user turn: {qwen3:?}"
        );
        assert_eq!(qwen3.matches("/no_think").count(), 1);
        assert!(!qwen3.contains("\n/no_think\n\nhello"));
        let qwen25 = local_prompt_for_model(
            "qwen2.5-1.5b-instruct",
            "chatml",
            AiAction::Rewrite,
            "hello",
            None,
        )
        .unwrap();
        assert!(!qwen25.contains("/no_think"));
        let legacy = local_prompt(AiAction::Rewrite, "hello", None).unwrap();
        assert!(!legacy.contains("/no_think"));
    }

    #[test]
    fn clean_local_output_strips_think_blocks() {
        assert_eq!(
            clean_local_output("<think>\nplan\n</think>\nHello"),
            "Hello"
        );
        assert_eq!(clean_local_output("Hello <think>\nplan\n</think>"), "Hello");
        assert_eq!(clean_local_output("<think>\nonly reasoning"), "");
        assert_eq!(clean_local_output("Hello"), "Hello");
        assert_eq!(
            clean_local_output("<think>\nplan\n</think>\nFinal<|im_end|>"),
            "Final"
        );
        assert_eq!(clean_local_output("/no_think Final"), "Final");
    }

    #[test]
    fn prompt_formats_cover_qwen_llama_and_gemma() {
        let qwen = local_prompt_for_format("chatml", AiAction::Rewrite, "hello", None).unwrap();
        assert!(qwen.contains("<|im_start|>assistant"));
        let llama = local_prompt_for_format("llama3", AiAction::Rewrite, "hello", None).unwrap();
        assert!(llama.contains("<|start_header_id|>assistant<|end_header_id|>"));
        assert_eq!(
            clean_local_output_for("llama3", "answer<|eot_id|>trailing"),
            "answer"
        );
        let gemma = local_prompt_for_format("gemma3", AiAction::Rewrite, "hello", None).unwrap();
        assert!(gemma.contains("<start_of_turn>model"));
        assert_eq!(
            clean_local_output_for("gemma3", "answer<end_of_turn>trailing"),
            "answer"
        );
        assert!(local_prompt_for_format("unknown", AiAction::Rewrite, "hello", None).is_err());
    }

    #[test]
    fn manifest_prompt_format_is_optional_and_validated() {
        let model = b"model";
        let digest = hex_digest(&Sha256::digest(model));
        let with_format = format!(
            r#"{{"schema":1,"id":"qwen-test","version":"1.0.0","sha256":"{digest}","bytes":{},"minRamMb":512,"languages":["en"],"capabilities":["rewrite"],"promptFormat":"gemma3"}}"#,
            model.len()
        );
        let manifest = parse_manifest(with_format.as_bytes()).unwrap();
        assert_eq!(manifest.prompt_format, "gemma3");

        let legacy = format!(
            r#"{{"schema":1,"id":"legacy-llama3.2-1b","version":"1.0.0","sha256":"{digest}","bytes":{},"minRamMb":512,"languages":["en"],"capabilities":["rewrite"]}}"#,
            model.len()
        );
        assert_eq!(
            parse_manifest(legacy.as_bytes()).unwrap().prompt_format,
            "llama3"
        );

        let invalid = format!(
            r#"{{"schema":1,"id":"qwen-test","version":"1.0.0","sha256":"{digest}","bytes":{},"minRamMb":512,"languages":["en"],"capabilities":["rewrite"],"promptFormat":"bogus"}}"#,
            model.len()
        );
        assert!(parse_manifest(invalid.as_bytes()).is_err());
    }

    #[test]
    fn idle_timer_clears_loaded_state() {
        let root = test_root("idle");
        fs::create_dir_all(&root).unwrap();
        let runtime = LocalModelRuntime::new(root.clone());
        {
            let mut state = runtime.state.lock().unwrap();
            state.loaded_key = Some("old:1.0.0".into());
            state.last_used = Some(Instant::now() - IDLE_UNLOAD - Duration::from_secs(1));
        }
        runtime.unload_if_idle();
        let state = runtime.state.lock().unwrap();
        assert!(state.loaded_key.is_none());
        assert!(state.last_used.is_none());
        drop(state);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[ignore = "loads a real local GGUF pack; set LEKHOK_LLAMA_DIR and LEKHOK_TEST_MODEL_PACK"]
    fn native_runtime_english_bengali_smoke() {
        let runtime_dir = std::env::var_os("LEKHOK_LLAMA_DIR")
            .map(PathBuf::from)
            .expect("LEKHOK_LLAMA_DIR");
        let pack = std::env::var_os("LEKHOK_TEST_MODEL_PACK")
            .map(PathBuf::from)
            .expect("LEKHOK_TEST_MODEL_PACK");
        std::env::set_var("LEKHOK_LLAMA_DIR", &runtime_dir);
        let root = test_root("native-smoke");
        let runtime = LocalModelRuntime::new(root.clone());
        runtime.install(&pack).expect("install real pack");
        for text in ["I am very happy to meet you today.", "আমি আজ খুব খুশি।"]
        {
            let request = AiActionRequest {
                action: AiAction::Rewrite,
                text: text.into(),
                context: None,
                instruction: None,
            };
            let result = runtime.run(&request).expect("real local inference");
            assert!(!result.text.trim().is_empty());
            if text
                .chars()
                .any(|character| ('\u{0980}'..='\u{09ff}').contains(&character))
            {
                assert!(
                    result
                        .text
                        .chars()
                        .any(|character| ('\u{0980}'..='\u{09ff}').contains(&character)),
                    "Bengali input produced non-Bengali output: {}",
                    result.text
                );
            }
            println!("LOCAL {} => {}", text, result.text);
        }
        runtime.unload();
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[ignore = "loads a real local GGUF pack; set LEKHOK_TEST_MODEL_PACK and LEKHOK_LLAMA_DIR"]
    fn native_runtime_gpu_toggle_falls_back_without_vulkan() {
        let pack = std::env::var_os("LEKHOK_TEST_MODEL_PACK")
            .map(PathBuf::from)
            .expect("LEKHOK_TEST_MODEL_PACK");
        let cpu_dir = std::env::var_os("LEKHOK_LLAMA_DIR")
            .map(PathBuf::from)
            .expect("LEKHOK_LLAMA_DIR");
        std::env::remove_var("LEKHOK_LLAMA_VULKAN_DIR");
        std::env::set_var("LEKHOK_LLAMA_DIR", &cpu_dir);
        let root = test_root("native-fallback");
        let runtime = LocalModelRuntime::new(root.clone());
        runtime.install(&pack).expect("install real pack");
        runtime.set_gpu_enabled(true);
        let status = runtime.status().expect("runtime status");
        assert!(!status.gpu_runtime_available, "Vulkan must be unavailable");
        let request = AiActionRequest {
            action: AiAction::Rewrite,
            text: "I am very happy to meet you today.".into(),
            context: None,
            instruction: None,
        };
        let result = runtime.run(&request).expect("CPU fallback inference");
        assert!(!result.text.trim().is_empty());
        let after = runtime.status().expect("runtime status");
        assert!(!after.gpu_active, "fallback must not report an active GPU");
        println!("FALLBACK {} => {}", request.text, result.text);
        runtime.unload();
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[ignore = "loads a real local GGUF pack; set LEKHOK_TEST_MODEL_PACK plus LEKHOK_LLAMA_DIR or LEKHOK_LLAMA_VULKAN_DIR"]
    fn native_runtime_perf_probe() {
        let pack = std::env::var_os("LEKHOK_TEST_MODEL_PACK")
            .map(PathBuf::from)
            .expect("LEKHOK_TEST_MODEL_PACK");
        let backend = std::env::var("LEKHOK_MEASURE_BACKEND").unwrap_or_else(|_| "cpu".into());
        let gpu = backend.eq_ignore_ascii_case("vulkan");
        if gpu {
            let dir = std::env::var_os("LEKHOK_LLAMA_VULKAN_DIR")
                .map(PathBuf::from)
                .expect("LEKHOK_LLAMA_VULKAN_DIR");
            std::env::remove_var("LEKHOK_LLAMA_DIR");
            std::env::set_var("LEKHOK_LLAMA_VULKAN_DIR", &dir);
        } else {
            let dir = std::env::var_os("LEKHOK_LLAMA_DIR")
                .map(PathBuf::from)
                .expect("LEKHOK_LLAMA_DIR");
            std::env::set_var("LEKHOK_LLAMA_DIR", &dir);
        }
        let root = test_root("native-perf");
        let rss_before = process_memory_mb();
        let runtime = LocalModelRuntime::new(root.clone());
        let manifest = runtime.install(&pack).expect("install real pack");
        runtime.set_gpu_enabled(gpu);
        let status = runtime.status().expect("runtime status");
        assert_eq!(
            status.gpu_runtime_available, gpu,
            "GPU runtime detection mismatch: {status:?}"
        );
        let request = AiActionRequest {
            action: AiAction::Rewrite,
            text: "I am very happy to meet you today.".into(),
            context: None,
            instruction: None,
        };
        let mut first_run = None;
        let mut warm = Vec::new();
        let runs: usize = std::env::var("LEKHOK_PROBE_RUNS")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(4)
            .max(2);
        for run in 0..runs {
            let started = Instant::now();
            let mut first_token = None;
            let mut pieces = 0usize;
            let result = runtime
                .run_streaming(
                    &request,
                    &mut |_| {
                        if first_token.is_none() {
                            first_token = Some(started.elapsed());
                        }
                        pieces += 1;
                    },
                    &AtomicBool::new(false),
                )
                .expect("real local inference");
            let total = started.elapsed();
            assert!(!result.text.trim().is_empty());
            if run == 0 {
                first_run = Some((first_token, total));
            } else {
                warm.push((first_token.unwrap_or_default(), total, pieces));
            }
        }
        let (load_first, load_total) = first_run.expect("first run");
        let loaded_status = runtime.status().expect("loaded runtime status");
        assert_eq!(
            loaded_status.gpu_active, gpu,
            "requested backend was not active after load: {loaded_status:?}"
        );
        let rss_loaded = process_memory_mb();
        let mut firsts: Vec<u128> = warm.iter().map(|(f, _, _)| f.as_millis()).collect();
        let mut totals: Vec<u128> = warm.iter().map(|(_, t, _)| t.as_millis()).collect();
        let mut pieces: Vec<usize> = warm.iter().map(|(_, _, p)| *p).collect();
        firsts.sort_unstable();
        totals.sort_unstable();
        pieces.sort_unstable();
        let warm_first = firsts[firsts.len() / 2];
        let warm_total = totals[totals.len() / 2];
        let tokens = pieces[pieces.len() / 2];
        let decode_ms = warm_total.saturating_sub(warm_first);
        let tok_per_s = if decode_ms == 0 {
            0.0
        } else {
            tokens as f64 * 1000.0 / decode_ms as f64
        };
        runtime.unload();
        let rss_after_unload = process_memory_mb();
        let json = serde_json::json!({
            "backend": backend,
            "model": manifest.key(),
            "gpu_active": loaded_status.gpu_active,
            "load_first_token_ms": load_first.map(|value| value.as_millis()),
            "load_total_ms": load_total.as_millis(),
            "warm_first_token_ms": warm_first,
            "warm_total_ms": warm_total,
            "tokens": tokens,
            "decode_tok_per_s": (tok_per_s * 100.0).round() / 100.0,
            "rss_before_mb": rss_before.map(|(working, _)| working),
            "rss_loaded_mb": rss_loaded.map(|(working, _)| working),
            "peak_rss_mb": rss_loaded.map(|(_, peak)| peak),
            "rss_after_unload_mb": rss_after_unload.map(|(working, _)| working),
        });
        println!(
            "PROBE {}",
            serde_json::to_string(&json).expect("probe json")
        );
        fs::remove_dir_all(root).unwrap();
    }
}
