//! Layer traversal and file extraction utilities.

use std::collections::BTreeMap;
use std::io::Read;

use super::spec::{Image, ImageFiles};

use sha2::Digest;
use tar::Archive;

fn normalize(raw: &str) -> String {
    raw
    .strip_prefix("./")
    .unwrap_or(raw)
    .strip_suffix("/")
    .unwrap_or(raw)
    .to_string()
}

fn split_path(path: &str) -> (String, String) {
    let mut parts = path.rsplitn(2, '/');
    let file_name = parts.next().unwrap_or("").to_string();
    let dir_name = parts.next().unwrap_or("").to_string();
    (dir_name, file_name)
}

/// Flatten all layers into a single `ImageFiles` view, resolving whiteout entries.
/*
输入：_image: &Image { [layer1, layer2, layer3, ...] }
*/
pub fn flatten_image(_image: &Image) -> anyhow::Result<ImageFiles> {
    let mut files: BTreeMap<String, super::spec::FileEntry> = BTreeMap::new();

    for (layer_idx, layer) in _image.layers.iter().enumerate() {
        let mut archive = Archive::new(&layer.raw[..]);

        let mut normal: BTreeMap<String, super::spec::FileEntry> = BTreeMap::new();
        let mut whiteouts: Vec<(String, String)> = Vec::new();
        let mut opaques: Vec<String> = Vec::new();

        for entry in archive.entries()? {
            let mut entry = entry?;
            let raw: String = entry.path()?.to_string_lossy().to_string();
            let path = normalize(&raw);

            if path.is_empty() {
                continue;
            } 

            // 是不是 whiteout 文件
            let (dir, base) = split_path(&path);
            
            if base == ".wh..wh..opq" {
                opaques.push(dir.clone());
                continue;
            }
            if let Some(name) = base.strip_prefix(".wh.") {
                whiteouts.push((dir, name.to_string()));
                continue;
            }

            let is_dir = entry.header().entry_type().is_dir();
            let (content, sha) = if is_dir {
                (Vec::new(), Vec::new())
            } else {
                let mut content = Vec::new();
                entry.read_to_end(&mut content)?;
                let sha = sha2::Sha256::digest(&content).to_vec();
                (content, sha)
            };
            let mode = entry.header().mode()? | if is_dir { 0o040000 } else { 0o100000 };
            normal.insert(
                path.clone(),
                super::spec::FileEntry {
                    path,
                    size: entry.header().size()?,
                    sha256: sha,
                    content,
                    mode,
                    layer_idx,
                },
            );
        }
        // 开始清算
        for (dir, name) in &whiteouts {
            let target = if dir.is_empty() {
                name.to_string()
            } else {
                format!("{dir}/{name}")
            };
            files.retain(
                |k, _| k != &target && !k.starts_with(&format!("{target}/")),
            );
        }
        for dir in &opaques {
            let prefix = if dir.is_empty() {
                "".to_string()
            } else {
                format!("{}/", dir)
            };
            files.retain(|k, _| !k.starts_with(&prefix));
                
        }
        files.extend(normal);
    }
    Ok(ImageFiles { files })
}

// ── Tests ──────────────────────────────────────────────────────────
// AI大人编写
#[cfg(test)]
mod tests {
    use super::*;
    use crate::image::spec::{
        ConfigSection, FileEntry, ImageConfig, Layer, ManifestEntry, Rootfs,
    };
    use std::collections::BTreeMap;

    /// Build an uncompressed tar (one layer's `raw` content) from a list of
    /// `(path, content)` regular-file entries.
    fn build_layer(entries: &[(&str, &str)]) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut buf);
            for (path, content) in entries {
                let mut header = tar::Header::new_gnu();
                header.set_size(content.len() as u64);
                header.set_mode(0o644);
                header.set_entry_type(tar::EntryType::Regular);
                builder
                    .append_data(&mut header, *path, content.as_bytes())
                    .unwrap();
            }
            builder.finish().unwrap();
        }
        buf
    }

    /// Like `build_layer`, but also prepends an explicit directory entry
    /// (so we can assert on directory handling).
    fn build_layer_with_dir(dir: &str, entries: &[(&str, &str)]) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut buf);
            let mut dir_header = tar::Header::new_gnu();
            dir_header.set_entry_type(tar::EntryType::Directory);
            dir_header.set_mode(0o755);
            dir_header.set_size(0);
            builder.append_data(&mut dir_header, dir, &[][..]).unwrap();
            for (path, content) in entries {
                let mut header = tar::Header::new_gnu();
                header.set_size(content.len() as u64);
                header.set_mode(0o644);
                header.set_entry_type(tar::EntryType::Regular);
                builder
                    .append_data(&mut header, *path, content.as_bytes())
                    .unwrap();
            }
            builder.finish().unwrap();
        }
        buf
    }

    /// Assemble an `Image` whose layers are the given raw tars
    /// (manifest/config are irrelevant to `flatten_image`).
    fn image_with_layers(layers: Vec<Vec<u8>>) -> Image {
        Image {
            manifest: ManifestEntry {
                config_path: "config.json".to_string(),
                repo_tags: vec![],
                layer_paths: vec![],
            },
            config: ImageConfig {
                created: String::new(),
                config: ConfigSection::default(),
                rootfs: Rootfs::default(),
                history: vec![],
            },
            layers: layers
                .into_iter()
                .enumerate()
                .map(|(i, raw)| Layer {
                    path: format!("layer-{i}/layer.tar"),
                    raw,
                })
                .collect(),
        }
    }

    /// Flatten `n` layers (bottom → top) and return the merged file map.
    fn flatten(layers: Vec<Vec<u8>>) -> BTreeMap<String, FileEntry> {
        flatten_image(&image_with_layers(layers)).unwrap().files
    }

    // ── merge / override ──────────────────────────────────────────

    #[test]
    fn upper_layer_overrides_lower() {
        let l0 = build_layer(&[("app/config.txt", "old")]);
        let l1 = build_layer(&[("app/config.txt", "new!")]);
        let files = flatten(vec![l0, l1]);

        assert_eq!(files.len(), 1);
        assert_eq!(files["app/config.txt"].size, 4);
        assert_eq!(files["app/config.txt"].layer_idx, 1);
    }

    #[test]
    fn new_file_in_upper_layer_appears() {
        let l0 = build_layer(&[("app/a.txt", "a")]);
        let l1 = build_layer(&[("app/b.txt", "b")]);
        let files = flatten(vec![l0, l1]);

        assert_eq!(files.len(), 2);
        assert!(files.contains_key("app/a.txt"));
        assert!(files.contains_key("app/b.txt"));
        assert_eq!(files["app/b.txt"].layer_idx, 1);
    }

    // ── whiteout ──────────────────────────────────────────────────

    #[test]
    fn whiteout_deletes_single_file() {
        let l0 = build_layer(&[("app/foo.txt", "x"), ("app/keep.txt", "y")]);
        let l1 = build_layer(&[("app/.wh.foo.txt", "")]);
        let files = flatten(vec![l0, l1]);

        assert!(!files.contains_key("app/foo.txt"));
        assert!(files.contains_key("app/keep.txt"));
    }

    #[test]
    fn whiteout_deletes_directory_subtree() {
        let l0 = build_layer(&[("app/dir/a.txt", "a"), ("app/dir/b.txt", "b")]);
        let l1 = build_layer(&[("app/.wh.dir", "")]);
        let files = flatten(vec![l0, l1]);

        assert!(!files.contains_key("app/dir/a.txt"));
        assert!(!files.contains_key("app/dir/b.txt"));
    }

    #[test]
    fn whiteout_deletes_root_level_file() {
        let l0 = build_layer(&[("top.txt", "x")]);
        let l1 = build_layer(&[(".wh.top.txt", "")]);
        let files = flatten(vec![l0, l1]);

        assert!(!files.contains_key("top.txt"));
    }

    // ── opaque directory ──────────────────────────────────────────

    #[test]
    fn opaque_wipes_directory_but_keeps_new_entries() {
        let l0 = build_layer(&[("data/x.txt", "x"), ("data/y.txt", "y")]);
        let l1 = build_layer(&[("data/.wh..wh..opq", ""), ("data/z.txt", "z")]);
        let files = flatten(vec![l0, l1]);

        assert!(!files.contains_key("data/x.txt"));
        assert!(!files.contains_key("data/y.txt"));
        assert!(files.contains_key("data/z.txt"));
    }

    // ── hashing / metadata ────────────────────────────────────────

    #[test]
    fn sha256_matches_known_digest() {
        let l0 = build_layer(&[("hello.txt", "hello world")]);
        let files = flatten(vec![l0]);

        // sha256("hello world")
        let expected: Vec<u8> = vec![
            0xb9, 0x4d, 0x27, 0xb9, 0x93, 0x4d, 0x3e, 0x08,
            0xa5, 0x2e, 0x52, 0xd7, 0xda, 0x7d, 0xab, 0xfa,
            0xc4, 0x84, 0xef, 0xe3, 0x7a, 0x53, 0x80, 0xee,
            0x90, 0x88, 0xf7, 0xac, 0xe2, 0xef, 0xcd, 0xe9,
        ];
        assert_eq!(files["hello.txt"].sha256, expected);
    }

    #[test]
    fn file_content_is_stored() {
        let l0 = build_layer(&[("greeting.txt", "hello content")]);
        let files = flatten(vec![l0]);

        assert_eq!(files["greeting.txt"].content, b"hello content");
    }

    #[test]
    fn directory_entries_have_empty_sha256() {
        let l0 = build_layer_with_dir("app/", &[("app/foo.txt", "foo")]);
        let files = flatten(vec![l0]);

        assert!(files["app"].sha256.is_empty());
        assert!(files["app"].content.is_empty());
        assert!(!files["app/foo.txt"].sha256.is_empty());
    }
}
