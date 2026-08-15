//! Core diff engine: takes v1 + v2 ImageFiles, outputs a DeltaPackage.

use anyhow::{Ok, Result};
use crate::diff::format::DeltaOp;
use crate::image::spec::{ImageFiles, Image};
use super::format::DeltaPackage;
use crate::image::layer::flatten_image;

pub fn diff_files(base: &ImageFiles, target: &ImageFiles) -> Vec<DeltaOp> {
    let mut ops: Vec<DeltaOp> = Vec::new();

    // 1. Iterate target files
    for (path, entry) in &target.files {
        match base.files.get(path) {
            Some(base_entry) => {
                if base_entry.sha256 != entry.sha256 {
                    ops.push(DeltaOp::ModifyFile { path: path.clone(),
                                                    new_content: entry.content.clone(),
                                                    new_sha256: entry.sha256.clone(), });
            }

                if base_entry.mode != entry.mode {
                    ops.push(DeltaOp::Chmod { path: path.clone(),
                                            new_mode: entry.mode });
                }
            }
            None => {
                ops.push(DeltaOp::AddFile { path: path.clone(),
                                            content: entry.content.clone(), 
                                            mode: entry.mode });
            }
        }
    }

    // 2. Iterate base files
    for (path, _) in &base.files {
        if !target.files.contains_key(path) {
            ops.push(DeltaOp::DeleteFile { path: path.clone() });
        }
    }

    ops
}

/// Compare two flattened image file trees and produce a delta.
pub fn generate_delta(base: Image, target: Image) -> Result<DeltaPackage> {
    let base_files = flatten_image(&base)?;
    let target_files = flatten_image(&target)?;
    let delta_ops = diff_files(&base_files, &target_files);
    Ok(DeltaPackage { version: 1,
                base_image_id: base.manifest.repo_tags.into_iter().next().unwrap_or("unknown".to_string()),
                target_image_config: target.config,
                operations: delta_ops })
}
