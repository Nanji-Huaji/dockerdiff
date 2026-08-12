//! Difference generation: compare two Docker images and produce a delta package.

pub mod engine;
pub mod file_diff;
pub mod block_diff;
pub mod format;
