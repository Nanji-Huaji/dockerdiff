//! End-to-end round-trip test: v1 → diff → delta → patch → v2_rebuilt, then verify.

use std::io::Write;

use dockerdiff::diff::engine::generate_delta;
use dockerdiff::image::layer::flatten_image;
use dockerdiff::image::reader::parse_image;
use dockerdiff::patch::applier::apply_delta;

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(data).unwrap();
    enc.finish().unwrap()
}

/// Build a gzip'd layer tar from a list of `(path, content)` regular files.
fn make_layer(files: &[(&str, &str)]) -> Vec<u8> {
    let mut tar_buf = Vec::new();
    {
        let mut b = tar::Builder::new(&mut tar_buf);
        for (path, content) in files {
            let mut h = tar::Header::new_gnu();
            h.set_size(content.len() as u64);
            h.set_mode(0o644);
            h.set_entry_type(tar::EntryType::Regular);
            b.append_data(&mut h, *path, content.as_bytes()).unwrap();
        }
        b.finish().unwrap();
    }
    gzip(&tar_buf)
}

fn append_bytes<W: Write>(b: &mut tar::Builder<W>, name: &str, content: &[u8]) {
    let mut h = tar::Header::new_gnu();
    h.set_size(content.len() as u64);
    h.set_mode(0o644);
    b.append_data(&mut h, name, content).unwrap();
}

/// Build a full docker-save tar (manifest.json + config.json + layer.tar).
fn make_image_tar(files: &[(&str, &str)], tag: &str) -> Vec<u8> {
    let mut buf = Vec::new();
    {
        let mut b = tar::Builder::new(&mut buf);

        let manifest = serde_json::json!([{
            "Config": "config.json",
            "RepoTags": [tag],
            "Layers": ["layer.tar"]
        }]);
        append_bytes(&mut b, "manifest.json", manifest.to_string().as_bytes());

        let config = serde_json::json!({
            "created": "2025-01-01T00:00:00Z",
            "config": { "Env": [], "Cmd": ["demo"], "WorkingDir": "/" },
            "rootfs": { "type": "layers", "diff_ids": ["sha256:aa"] },
            "history": []
        });
        append_bytes(&mut b, "config.json", config.to_string().as_bytes());

        let layer = make_layer(files);
        append_bytes(&mut b, "layer.tar", &layer);

        b.finish().unwrap();
    }
    buf
}

#[test]
fn roundtrip_diff_patch_reconstructs_v2() {
    let dir = tempfile::tempdir().unwrap();

    // v1: hello.txt = "hello v1", keep.txt present
    // v2: hello.txt = "hello v2 (modified!)" (different length), new.txt added, keep.txt deleted
    let v1_files = [("app/hello.txt", "hello v1"), ("app/keep.txt", "keep me")];
    let v2_files = [
        ("app/hello.txt", "hello v2 (modified!)"),
        ("app/new.txt", "brand new file"),
    ];

    let v1_path = dir.path().join("v1.tar");
    let v2_path = dir.path().join("v2.tar");
    let out_path = dir.path().join("v2_rebuilt.tar");

    std::fs::write(&v1_path, make_image_tar(&v1_files, "test:v1")).unwrap();
    std::fs::write(&v2_path, make_image_tar(&v2_files, "test:v2")).unwrap();

    // ── diff: v1 → v2 ──
    let base = parse_image(v1_path.to_str().unwrap()).unwrap();
    let target = parse_image(v2_path.to_str().unwrap()).unwrap();
    let delta = generate_delta(base, target).unwrap();

    // ── patch: base + delta → v2_rebuilt ──
    let base2 = parse_image(v1_path.to_str().unwrap()).unwrap();
    apply_delta(&base2, delta, &out_path).unwrap();

    // ── verify: flatten(v2_rebuilt) == flatten(v2) ──
    let target2 = parse_image(v2_path.to_str().unwrap()).unwrap();
    let want = flatten_image(&target2).unwrap();

    let rebuilt = parse_image(out_path.to_str().unwrap()).unwrap();
    let got = flatten_image(&rebuilt).unwrap();

    assert_eq!(want.files.len(), got.files.len());
    for (path, want_entry) in &want.files {
        let got_entry = got.files.get(path).unwrap_or_else(|| panic!("missing file: {path}"));
        assert_eq!(want_entry.content, got_entry.content, "content mismatch: {path}");
        assert_eq!(want_entry.sha256, got_entry.sha256, "sha256 mismatch: {path}");
        assert_eq!(want_entry.mode, got_entry.mode, "mode mismatch: {path}");
        assert_eq!(want_entry.size, got_entry.size, "size mismatch: {path}");
    }
}
