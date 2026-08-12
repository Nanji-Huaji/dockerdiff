//! Delta package format definition (the "输入2" in the spec).
//!
//! Serialized with MessagePack for compactness.

use serde::{Deserialize, Serialize};
use crate::image::spec::ImageConfig;

/// A self-contained incremental update package.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaPackage {
    /// Format version for forward compatibility.
    pub version: u32,
    /// Digest of the base image this delta applies to.
    pub base_image_id: String,
    /// The full v2 image config (replaces v1 config).
    pub target_image_config: ImageConfig,
    /// Ordered list of operations to apply.
    pub operations: Vec<DeltaOp>,
}

/// A single filesystem mutation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DeltaOp {
    /// Add a new file (content embedded for small files).
    AddFile {
        path: String,
        content: Vec<u8>,
        mode: u32,
    },
    /// Delete a file by path.
    DeleteFile {
        path: String,
    },
    /// Replace a small file entirely.
    ModifyFile {
        path: String,
        new_content: Vec<u8>,
        new_sha256: Vec<u8>,
    },
    /// Apply a binary patch (bsdiff) to a large modified file.
    PatchFile {
        path: String,
        old_sha256: Vec<u8>,
        new_sha256: Vec<u8>,
        bsdiff_patch: Vec<u8>,
    },
    /// Change file permissions.
    Chmod {
        path: String,
        new_mode: u32,
    },
}

impl DeltaPackage {
    /// Serialize to a MessagePack byte vector.
    pub fn to_bytes(&self) -> Vec<u8> {
        rmp_serde::to_vec(self).expect("delta serialization should never fail")
    }

    /// Deserialize from MessagePack bytes.
    pub fn from_bytes(data: &[u8]) -> Result<Self, rmp_serde::decode::Error> {
        rmp_serde::from_slice(data)
    }
}
