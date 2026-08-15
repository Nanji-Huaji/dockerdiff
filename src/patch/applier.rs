//! Apply a DeltaPackage to a base image, producing a valid v2 docker-save tar.

use anyhow::Result;
use std::path::Path;

use sha2::Digest;

use crate::diff::format::{DeltaPackage, DeltaOp};
use crate::image::spec::Image;
use crate::image::layer::flatten_image;

use crate::utils::write_image_tar;

/// Patch a base image with a delta, writing the result to `output_path`.
pub fn apply_delta(
    base: &Image,
    mut delta: DeltaPackage,
    output_path: &Path,
) -> Result<()> {
    // TODO:
    // 1. Copy unchanged layers from base
    // 2. Apply AddFile / DeleteFile / ModifyFile / PatchFile operations
    // 3. Write updated config
    // 4. Generate new manifest.json
    // 5. Write tar
    let mut files = flatten_image(base)?.files;

    let ops = std::mem::take(&mut delta.operations);

    for op in ops {
        match op {
            DeltaOp::AddFile { path, content, mode } => {
                files.insert(path.clone(), crate::image::spec::FileEntry {
                    path: path.clone(),
                    size: content.len() as u64,
                    sha256: sha2::Sha256::digest(&content).to_vec(),
                    content,
                    mode,
                    layer_idx: 0,
                });
            }
            DeltaOp::DeleteFile { path } => {
                files.remove(&path);
            }
            DeltaOp::ModifyFile { path, new_content, new_sha256 } => {
                if let Some(file) = files.get_mut(&path) {
                    file.content = new_content;
                    file.size = file.content.len() as u64;
                    file.sha256 = new_sha256;
                }
            }
            DeltaOp::Chmod { path, new_mode } => {
                if let Some(file) = files.get_mut(&path) {
                    file.mode = new_mode;
                }
            }
            DeltaOp::PatchFile { path, old_sha256, new_sha256, bsdiff_patch } => {
                if let Some(file) = files.get(&path) {
                    if file.sha256 != old_sha256 {
                        return  Err(anyhow::anyhow!("sha256 mismatch for file {}: expected {:x?}, got {:x?}", path, old_sha256, file.sha256));
                    }
                    // Apply bsdiff patch
                    let mut new_content: Vec<u8> = Vec::new();
                    let mut patch_reader = bsdiff_patch.as_slice();
                    bsdiff::patch(&file.content, &mut patch_reader, &mut new_content)?;
                    let new_sha = sha2::Sha256::digest(&new_content).to_vec();
                    if new_sha != new_sha256 {
                        return Err(anyhow::anyhow!("sha256 mismatch after patch for file {}: expected {:x?}, got {:x?}", path, new_sha256, new_sha));
                    }
                    // Update file entry
                    if let Some(file) = files.get_mut(&path) {
                        file.content = new_content;
                        file.sha256 = new_sha256;
                        file.size = file.content.len() as u64;
                    }
            }
        }
    }
    }

    write_image_tar(output_path, delta, files)?;

    Ok(())
}
