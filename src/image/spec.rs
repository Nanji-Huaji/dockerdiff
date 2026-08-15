use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Parsed representation of a `docker save` image.
pub struct Image {
    pub manifest: Manifest,
    pub config: ImageConfig,
    /// Layer tar data, ordered from bottom (base) to top.
    pub layers: Vec<Layer>,
}

/// Unwrapped, flattened view of all files across all layers.
///
/// Whiteout files (`.wh.xxx`) are resolved during flattening:
/// if a `.wh.foo` entry is found in a layer, `foo` is removed
/// from the merged view.
pub struct ImageFiles {
    pub files: BTreeMap<String, FileEntry>,
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: String,
    pub size: u64,
    pub sha256: Vec<u8>,
    /// Raw file content (empty for directories).
    pub content: Vec<u8>,
    /// Full POSIX mode: 高 4 位是文件类型位（S_IFDIR/S_IFREG），低 12 位是权限位。
    pub mode: u32,
    /// Which layer this file first appeared in (bottom=0).
    pub layer_idx: usize,
}

impl FileEntry {
    /// 是否目录：取 mode 的文件类型位（0o170000 = S_IFMT），与 0o040000（S_IFDIR）比较。
    pub fn is_dir(&self) -> bool {
        self.mode & 0o170000 == 0o040000
    }
}

// ── Manifest ────────────────────────────────────────────

/// Top-level `manifest.json` (array with single element for docker save).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestEntry {
    #[serde(rename = "Config")]
    pub config_path: String,
    #[serde(rename = "RepoTags")]
    pub repo_tags: Vec<String>,
    #[serde(rename = "Layers")]
    pub layer_paths: Vec<String>,
}

/// We always work with the first entry.
pub type Manifest = ManifestEntry;

// ── Image Config ────────────────────────────────────────

/// Docker image config (the JSON blob referenced by manifest.Config).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageConfig {
    #[serde(default)]
    pub created: String,
    #[serde(default)]
    pub config: ConfigSection,
    #[serde(default)]
    pub rootfs: Rootfs,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConfigSection {
    #[serde(default)]
    #[serde(rename = "Env")]
    pub env: Vec<String>,
    #[serde(default)]
    #[serde(rename = "Cmd")]
    pub cmd: Vec<String>,
    #[serde(default)]
    #[serde(rename = "WorkingDir")]
    pub working_dir: String,
    #[serde(default)]
    #[serde(rename = "Entrypoint")]
    pub entrypoint: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Rootfs {
    #[serde(rename = "type")]
    pub fs_type: String,
    #[serde(default)]
    pub diff_ids: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HistoryEntry {
    #[serde(default)]
    pub created: String,
    #[serde(default)]
    pub comment: String,
}

// ── Layer ───────────────────────────────────────────────

/// A single image layer.
pub struct Layer {
    /// The original tar path (e.g. `<hex>/layer.tar`).
    pub path: String,
    /// Decompressed content (gzip → tar).
    pub raw: Vec<u8>,
}
