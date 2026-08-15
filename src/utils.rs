//! Utility functions for tar, hashing, and general helpers.
//!
//! Will be filled in as needed during implementation.
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;

use anyhow::Result;

use crate::diff::format::DeltaPackage;
use crate::image::spec::{FileEntry, ManifestEntry};

/// Pack a set of files into a tar archive bytestream.
pub fn pack_file_into_tar(files: BTreeMap<String, FileEntry>) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    {
        let mut tar_builder = tar::Builder::new(&mut buf);
        for (path, entry) in files {
        let mut header = tar::Header::new_gnu();
        header.set_mode(entry.mode);
            if entry.is_dir() {
                header.set_entry_type(tar::EntryType::Directory);
                header.set_size(0);
                tar_builder.append_data(&mut header, path, &[][..])?;
            }
            else {
                header.set_entry_type(tar::EntryType::Regular);
                header.set_size(entry.size);
                tar_builder.append_data(&mut header, path, entry.content.as_slice())?;
            }
        }
        tar_builder.finish()?;
    }
    Ok(buf)
}

// Convert tar bytestream to gzip bytestream
pub fn gzip(data: &[u8]) -> Result<Vec<u8>> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data)?;
    let compressed_data = encoder.finish()?;
    Ok(compressed_data)
}

// Dump files.
pub fn write_image_tar(output_path: &std::path::Path, delta: DeltaPackage, files: BTreeMap<String, FileEntry>) -> Result<()> {
    let file = File::create(output_path)?;
    let mut tar_builder = tar::Builder::new(file);
    
    let tar_bytestream = pack_file_into_tar(files)?;
    let gz_bytestream = gzip(&tar_bytestream)?;

    append_text(&mut tar_builder, "manifest.json", &serde_json::to_string(&vec![ManifestEntry {
        config_path: "config.json".to_string(),
        repo_tags: vec![],
        layer_paths: vec!["layer.tar".to_string()],
    }])?)?;

    append_text(&mut tar_builder, "config.json", &serde_json::to_string(&delta.target_image_config)?)?;
    append_bytes(&mut tar_builder, "layer.tar", &gz_bytestream)?;

    tar_builder.finish()?;

    Ok(())


}

pub fn append_text<W: Write>(b: &mut tar::Builder<W>, name: &str, content: &str) -> Result<()> {
    let bytes = content.as_bytes();
    let mut header = tar::Header::new_gnu();
    header.set_size(bytes.len() as u64);
    header.set_mode(0o644);
    b.append_data(&mut header, name, bytes)?;
    Ok(())
}

pub fn append_bytes<W: Write>(b: &mut tar::Builder<W>, name: &str, content: &[u8]) -> Result<()> {
    let mut header = tar::Header::new_gnu();
    header.set_size(content.len() as u64);
    header.set_mode(0o644);
    b.append_data(&mut header, name, content)?;
    Ok(())
}
