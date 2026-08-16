//! Block-level diff: bsdiff for large files with partial modifications.
//!
//! Enabled via the `block-diff` feature flag.

pub fn diff_block(old: &[u8], new: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut patch: Vec<u8> = Vec::new();
    bsdiff::diff(old, new, &mut patch)?;
    Ok(patch)
}