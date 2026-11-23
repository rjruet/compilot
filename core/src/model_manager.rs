//! Model lifecycle for the optional neural tier.
//!
//! The deterministic Tier 0 engine never depends on this module. A shell may
//! load a model only when the manifest is verified, the device has enough
//! memory, and the backend is supported. Idle models unload; a failed check
//! always falls back to Tier 0.
//!
//! This module deliberately does not download anything. A model asset is bytes
//! supplied by the caller (bundled, imported by the user, or fetched by an
//! explicit update action); integrity and lifecycle live here.

use serde::{Deserialize, Serialize};

use crate::digest::sha256_hex;
use crate::runtime::Backend;

/// Everything a shell needs to know before using a model asset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelManifest {
    pub id: String,
    pub version: u32,
    pub backend: Backend,
    /// Exact asset length. A mismatch is a hard failure, not a warning.
    pub bytes: usize,
    /// Lowercase hexadecimal SHA-256 of the asset.
    pub sha256: String,
    /// Refuse to load below this much available process/system memory.
    pub min_memory_mb: u32,
    /// Informational latency budget the backend must respect.
    pub max_latency_ms: u32,
    /// Model file inside the app's model directory.
    pub file_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    UnsupportedBackend(Backend),
    InsufficientMemory { required_mb: u32, available_mb: u32 },
    SizeMismatch { expected: usize, actual: usize },
    ChecksumMismatch { expected: String, actual: String },
}

impl std::fmt::Display for ModelError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedBackend(backend) => {
                write!(
                    formatter,
                    "backend {backend:?} is not available on this shell"
                )
            }
            Self::InsufficientMemory {
                required_mb,
                available_mb,
            } => write!(
                formatter,
                "model needs {required_mb} MB but only {available_mb} MB is available"
            ),
            Self::SizeMismatch { expected, actual } => {
                write!(
                    formatter,
                    "model is {actual} bytes, manifest says {expected}"
                )
            }
            Self::ChecksumMismatch { expected, actual } => {
                write!(
                    formatter,
                    "model checksum {actual} does not match {expected}"
                )
            }
        }
    }
}

impl std::error::Error for ModelError {}

/// Which backends the current build can actually execute. A shell passes its
/// own list; the core never guesses that a platform has a GPU or NNAPI.
pub fn backend_supported(backend: Backend, available: &[Backend]) -> bool {
    backend == Backend::None || available.contains(&backend)
}

/// Runtime state of one model. The asset bytes are owned by the backend, not by
/// this state object, so the lifecycle can be tested without a model runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelState {
    Unloaded,
    Loaded,
    /// A previous load failed. The shell keeps using Tier 0.
    Failed,
}

#[derive(Debug, Clone)]
pub struct ModelManager {
    manifest: ModelManifest,
    state: ModelState,
    last_used_ms: Option<u64>,
    idle_unload_ms: u64,
}

impl ModelManager {
    pub fn new(manifest: ModelManifest, idle_unload_ms: u64) -> Self {
        Self {
            manifest,
            state: ModelState::Unloaded,
            last_used_ms: None,
            idle_unload_ms,
        }
    }

    pub fn manifest(&self) -> &ModelManifest {
        &self.manifest
    }

    pub fn state(&self) -> ModelState {
        self.state
    }

    pub fn is_loaded(&self) -> bool {
        self.state == ModelState::Loaded
    }

    /// Verify length and checksum without loading the model.
    pub fn verify(&self, bytes: &[u8]) -> Result<(), ModelError> {
        if bytes.len() != self.manifest.bytes {
            return Err(ModelError::SizeMismatch {
                expected: self.manifest.bytes,
                actual: bytes.len(),
            });
        }
        let actual = sha256_hex(bytes);
        if actual != self.manifest.sha256.to_ascii_lowercase() {
            return Err(ModelError::ChecksumMismatch {
                expected: self.manifest.sha256.clone(),
                actual,
            });
        }
        Ok(())
    }

    /// Load only when the backend is supported and memory is sufficient. The
    /// caller supplies the verified bytes and the currently available memory.
    pub fn load(
        &mut self,
        bytes: &[u8],
        available_mb: u32,
        supported: &[Backend],
        now_ms: u64,
    ) -> Result<(), ModelError> {
        if !backend_supported(self.manifest.backend, supported) {
            self.state = ModelState::Failed;
            return Err(ModelError::UnsupportedBackend(self.manifest.backend));
        }
        if available_mb < self.manifest.min_memory_mb {
            self.state = ModelState::Failed;
            return Err(ModelError::InsufficientMemory {
                required_mb: self.manifest.min_memory_mb,
                available_mb,
            });
        }
        if let Err(error) = self.verify(bytes) {
            self.state = ModelState::Failed;
            return Err(error);
        }
        self.state = ModelState::Loaded;
        self.last_used_ms = Some(now_ms);
        Ok(())
    }

    /// Mark a successful inference so idle unload does not fire too early.
    pub fn touch(&mut self, now_ms: u64) {
        if self.state == ModelState::Loaded {
            self.last_used_ms = Some(now_ms);
        }
    }

    /// Unload after the configured idle window and report whether it unloaded.
    /// The shell must fall back to Tier 0 immediately.
    pub fn maybe_unload(&mut self, now_ms: u64) -> bool {
        if self.state != ModelState::Loaded {
            return false;
        }
        let Some(last) = self.last_used_ms else {
            return false;
        };
        if now_ms.saturating_sub(last) >= self.idle_unload_ms {
            self.state = ModelState::Unloaded;
            self.last_used_ms = None;
            true
        } else {
            false
        }
    }

    /// Force an unload, e.g. when the user disables the neural tier or the
    /// process receives a low-memory signal.
    pub fn unload(&mut self) {
        if self.state == ModelState::Loaded {
            self.state = ModelState::Unloaded;
            self.last_used_ms = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(bytes: &[u8]) -> ModelManifest {
        ModelManifest {
            id: "tier1-linear".into(),
            version: 1,
            backend: Backend::Ort,
            bytes: bytes.len(),
            sha256: sha256_hex(bytes),
            min_memory_mb: 64,
            max_latency_ms: 40,
            file_name: "tier1.onnx".into(),
        }
    }

    #[test]
    fn checksum_and_size_are_enforced() {
        let bytes = b"model-bytes";
        let manager = ModelManager::new(manifest(bytes), 60_000);
        assert!(manager.verify(bytes).is_ok());
        assert!(matches!(
            manager.verify(b"model-bytes!"),
            Err(ModelError::SizeMismatch { .. })
        ));
        let mut wrong = manifest(bytes);
        wrong.sha256 = "00".repeat(32);
        let manager = ModelManager::new(wrong, 60_000);
        assert!(matches!(
            manager.verify(bytes),
            Err(ModelError::ChecksumMismatch { .. })
        ));
    }

    #[test]
    fn unsupported_backend_and_low_memory_fail_closed() {
        let bytes = b"model";
        let mut manager = ModelManager::new(manifest(bytes), 60_000);
        assert!(matches!(
            manager.load(bytes, 512, &[Backend::LlamaCpp], 0),
            Err(ModelError::UnsupportedBackend(Backend::Ort))
        ));
        assert_eq!(manager.state(), ModelState::Failed);
        let mut manager = ModelManager::new(manifest(bytes), 60_000);
        assert!(matches!(
            manager.load(bytes, 32, &[Backend::Ort], 0),
            Err(ModelError::InsufficientMemory { .. })
        ));
        assert_eq!(manager.state(), ModelState::Failed);
    }

    #[test]
    fn loads_touches_and_unloads_when_idle() {
        let bytes = b"model";
        let mut manager = ModelManager::new(manifest(bytes), 5_000);
        manager
            .load(bytes, 512, &[Backend::Ort], 1_000)
            .expect("valid model");
        assert!(manager.is_loaded());
        manager.touch(4_000);
        assert!(!manager.maybe_unload(8_000));
        assert!(manager.maybe_unload(9_000));
        assert_eq!(manager.state(), ModelState::Unloaded);
        manager.unload();
        assert_eq!(manager.state(), ModelState::Unloaded);
    }

    #[test]
    fn none_backend_is_always_supported() {
        assert!(backend_supported(Backend::None, &[]));
        assert!(!backend_supported(Backend::Nnapi, &[Backend::Ort]));
    }
}
