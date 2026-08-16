//! File-level diff: add, delete, or whole-file replace.

/// Threshold below which a modified file is replaced wholesale
/// rather than block-diffed. Default: 64 KiB.
pub const SMALL_FILE_THRESHOLD: u64 = 64 * 1024;

