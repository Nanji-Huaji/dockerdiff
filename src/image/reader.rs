//! Parse a `docker save` tar archive into an `Image`.

use std::io::Read;

use anyhow::{Context, Result};
use flate2::read::GzDecoder;

use super::spec::{Image, ImageConfig, Layer, ManifestEntry};

/// Parse a docker-save tar archive at `path` and return a structured `Image`.
pub fn parse_image(path: &str) -> Result<Image> {
    let file = std::fs::File::open(path).context("failed to open image tar")?;
    let mut outer = tar::Archive::new(file);

    let mut manifest: Option<ManifestEntry> = None;
    let mut config: Option<ImageConfig> = None;
    let mut layer_data: Vec<(String, Vec<u8>)> = Vec::new();

    for entry in outer.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.to_string_lossy().to_string();

        if path == "manifest.json" {
            let mut buf = String::new();
            entry.read_to_string(&mut buf)?;
            let entries: Vec<ManifestEntry> = serde_json::from_str(&buf)?;
            manifest = Some(entries.into_iter().next().context("manifest.json is empty")?);
        }

        else if path.ends_with(".json") {
            let mut buf = String::new();
            entry.read_to_string(&mut buf)?;
            config = Some(serde_json::from_str(&buf)?);
        }
        
        else if path.ends_with(".tar") {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf)?;
            layer_data.push((path, buf));
        }

    }

        // Unzip each layer
        let mut layers: Vec<Layer> = Vec::new();
        for (path, raw) in layer_data {
            let mut decoder = GzDecoder::new(&raw[..]);
            let mut decompressed = Vec::new();
            decoder.read_to_end(&mut decompressed)?;
            layers.push(Layer { path, raw: decompressed });
        }

        Ok(Image {
            manifest: manifest.context("missing manifest.json")?,
            config: config.context("missing config json")?,
            layers,
        })

}

// ── Tests ──────────────────────────────────────────────────────────
// AI Generated tests for the `parse_image` function and related functionality.
#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;

    /// Build a minimal synthetic `docker save` tar in a temp dir and return
    /// the (TempDir handle, path to tar).
    ///
    /// Structure:
    /// ```text
    /// test.tar
    /// ├── manifest.json          → [{"Config":"abc123.json","RepoTags":["test:v1"],"Layers":["abc123/layer.tar"]}]
    /// ├── abc123.json            → Config with Cmd=["hello"]
    /// └── abc123/layer.tar       → gzip'd tar containing app/hello.txt ("hello world")
    /// ```
    fn create_test_tar() -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::TempDir::new().unwrap();
        let tar_path = dir.path().join("test.tar");

        let file = std::fs::File::create(&tar_path).unwrap();
        let mut outer = tar::Builder::new(file);

        // ── manifest.json ──
        add_text(
            &mut outer,
            "manifest.json",
            &serde_json::json!([{
                "Config": "abc123.json",
                "RepoTags": ["test:v1"],
                "Layers": ["abc123/layer.tar"]
            }])
            .to_string(),
        );

        // ── Config ──
        add_text(
            &mut outer,
            "abc123.json",
            &serde_json::json!({
                "created": "2025-01-01T00:00:00Z",
                "config": {
                    "Env": ["PATH=/usr/bin"],
                    "Cmd": ["hello"],
                    "WorkingDir": "/"
                },
                "rootfs": { "type": "layers", "diff_ids": ["sha256:aa"] },
                "history": []
            })
            .to_string(),
        );

        // ── Layer (gzip'd inner tar) ──
        let gz = build_gz_layer();
        let mut header = tar::Header::new_gnu();
        header.set_size(gz.len() as u64);
        header.set_mode(0o644);
        outer
            .append_data(&mut header, "abc123/layer.tar", &gz[..])
            .unwrap();

        outer.finish().unwrap();
        (dir, tar_path)
    }

    fn add_text<W: Write>(builder: &mut tar::Builder<W>, name: &str, content: &str) {
        let bytes = content.as_bytes();
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o644);
        builder
            .append_data(&mut header, name, bytes)
            .unwrap();
    }

    fn build_gz_layer() -> Vec<u8> {
        let mut gz_buf = Vec::new();
        {
            let mut gz = GzEncoder::new(&mut gz_buf, Compression::default());
            {
                let mut inner = tar::Builder::new(&mut gz);

                // Directory
                let mut dir_h = tar::Header::new_gnu();
                dir_h.set_entry_type(tar::EntryType::Directory);
                dir_h.set_mode(0o755);
                dir_h.set_size(0);
                inner
                    .append_data(&mut dir_h, "app/", &[][..])
                    .unwrap();

                // Regular file
                let mut file_h = tar::Header::new_gnu();
                file_h.set_entry_type(tar::EntryType::Regular);
                file_h.set_mode(0o644);
                file_h.set_size(11);
                inner
                    .append_data(&mut file_h, "app/hello.txt", &b"hello world"[..])
                    .unwrap();

                inner.finish().unwrap();
            }
            gz.finish().unwrap();
        }
        gz_buf
    }

    #[test]
    fn extracts_manifest_and_config() {
        let (_dir, path) = create_test_tar();
        let image = parse_image(path.to_str().unwrap()).unwrap();

        assert_eq!(image.manifest.config_path, "abc123.json");
        assert_eq!(image.manifest.repo_tags, vec!["test:v1"]);
        assert_eq!(image.manifest.layer_paths, vec!["abc123/layer.tar"]);
        assert_eq!(image.config.config.cmd, vec!["hello"]);
    }

    #[test]
    fn decompresses_layers_correctly() {
        let (_dir, path) = create_test_tar();
        let image = parse_image(path.to_str().unwrap()).unwrap();

        assert_eq!(image.layers.len(), 1);
        assert_eq!(image.layers[0].path, "abc123/layer.tar");
        assert!(!image.layers[0].raw.is_empty());

        // inner tar should contain our test file
        let mut inner = tar::Archive::new(&image.layers[0].raw[..]);
        let names: Vec<String> = inner
            .entries()
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.path().unwrap().to_string_lossy().to_string())
            .collect();
        assert!(names.contains(&"app/hello.txt".to_string()));
        assert!(names.contains(&"app/".to_string()));
    }

    #[test]
    fn missing_file_returns_error() {
        assert!(parse_image("/nonexistent/path.tar").is_err());
    }
}
