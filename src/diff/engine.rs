//! Core diff engine: takes v1 + v2 ImageFiles, outputs a DeltaPackage.

use anyhow::Result;

use crate::image::spec::ImageFiles;
use super::format::DeltaPackage;

/// Compare two flattened image file trees and produce a delta.
pub fn generate_delta(_base: &ImageFiles, _target: &ImageFiles) -> Result<DeltaPackage> {
    // TODO: iterate target files → classify as AddFile / ModifyFile / PatchFile
    // TODO: iterate base files → classify deletions
    anyhow::bail!("delta generation not yet implemented")
}
