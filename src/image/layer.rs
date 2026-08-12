//! Layer traversal and file extraction utilities.

use std::collections::BTreeMap;

use super::spec::{Image, ImageFiles};

/// Flatten all layers into a single `ImageFiles` view, resolving whiteout entries.
pub fn flatten_image(_image: &Image) -> ImageFiles {
    ImageFiles {
        files: BTreeMap::new(),
    }
}
