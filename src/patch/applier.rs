//! Apply a DeltaPackage to a base image, producing a valid v2 docker-save tar.

use anyhow::Result;
use std::path::Path;

use crate::diff::format::DeltaPackage;
use crate::image::spec::Image;

/// Patch a base image with a delta, writing the result to `output_path`.
pub fn apply_delta(
    _base: &Image,
    _delta: &DeltaPackage,
    _output_path: &Path,
) -> Result<()> {
    // TODO:
    // 1. Copy unchanged layers from base
    // 2. Apply AddFile / DeleteFile / ModifyFile / PatchFile operations
    // 3. Write updated config
    // 4. Generate new manifest.json
    // 5. Write tar
    anyhow::bail!("patch application not yet implemented")
}
