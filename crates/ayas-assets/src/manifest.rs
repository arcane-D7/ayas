//! Public directory scanning, hashing, copy and manifest JSON.

use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::error::AssetError;

/// One public asset with its content hash and hashed URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    /// Path relative to `public/` with `/` separators.
    pub path: String,
    /// Original URL (`/logo.png`).
    pub url: String,
    /// Hashed file name (`logo.0123456789ab.png`).
    pub hashed_name: String,
    /// Hashed URL (`/assets/logo.0123456789ab.png`).
    pub hashed_url: String,
    /// Full SHA-256 in lowercase hex.
    pub hash: String,
    /// File size in bytes.
    pub size: u64,
    /// MIME type derived from the extension.
    pub content_type: &'static str,
}

/// The manifest of every asset under `public/`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
    assets: Vec<Asset>,
}

impl Manifest {
    /// Every asset, sorted by relative path.
    pub fn assets(&self) -> &[Asset] {
        &self.assets
    }

    /// Looks up an asset by relative path or original URL (leading `/` optional).
    pub fn get(&self, path: &str) -> Option<&Asset> {
        let normalized = path.trim_start_matches('/');
        self.assets.iter().find(|asset| asset.path == normalized)
    }

    /// Hashed URL for a relative path or original URL.
    pub fn hashed_url(&self, path: &str) -> Option<&str> {
        self.get(path).map(|asset| asset.hashed_url.as_str())
    }

    /// True when no public file exists.
    pub fn is_empty(&self) -> bool {
        self.assets.is_empty()
    }

    /// Stable JSON manifest.
    pub fn to_json(&self) -> String {
        let mut out = String::from("{\"assets\":[");
        for (index, asset) in self.assets.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str("{\"path\":");
            push_json_string(&asset.path, &mut out);
            out.push_str(",\"url\":");
            push_json_string(&asset.url, &mut out);
            out.push_str(",\"hashed\":");
            push_json_string(&asset.hashed_url, &mut out);
            out.push_str(",\"hash\":");
            push_json_string(&asset.hash, &mut out);
            out.push_str(&format!(",\"size\":{},\"content_type\":", asset.size));
            push_json_string(asset.content_type, &mut out);
            out.push('}');
        }
        out.push_str("]}");
        out
    }
}

/// Scans `public_dir` recursively and builds the manifest; a missing directory is empty.
pub fn scan_public(public_dir: &Path) -> Result<Manifest, AssetError> {
    let mut files = Vec::new();
    if public_dir.is_dir() {
        collect_files(public_dir, public_dir, &mut files)?;
    }
    files.sort();
    let mut assets = Vec::with_capacity(files.len());
    for relative in files {
        let source = public_dir.join(&relative);
        let bytes = fs::read(&source)?;
        let hash = sha256_hex(&bytes);
        let hashed_name = hashed_name(&relative, &hash);
        assets.push(Asset {
            url: format!("/{relative}"),
            hashed_url: format!("/assets/{hashed_name}"),
            hashed_name,
            hash,
            size: bytes.len() as u64,
            content_type: content_type_for(&relative),
            path: relative,
        });
    }
    Ok(Manifest { assets })
}

/// Copies the manifest files into `out_dir/assets` and writes `manifest.json`.
pub fn copy_public(public_dir: &Path, out_dir: &Path) -> Result<Manifest, AssetError> {
    let manifest = scan_public(public_dir)?;
    let assets_dir = out_dir.join("assets");
    fs::create_dir_all(&assets_dir)?;
    for asset in manifest.assets() {
        let source = public_dir.join(&asset.path);
        let target = assets_dir.join(&asset.hashed_name);
        fs::copy(&source, &target)?;
    }
    fs::write(assets_dir.join("manifest.json"), manifest.to_json())?;
    Ok(manifest)
}

/// MIME type for a file path, by lowercase extension.
pub fn content_type_for(path: &str) -> &'static str {
    let extension = path
        .rsplit('.')
        .next()
        .filter(|_| path.contains('.'))
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    match extension.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "ico" => "image/x-icon",
        "txt" => "text/plain; charset=utf-8",
        "xml" => "application/xml",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "mp4" => "video/mp4",
        _ => "application/octet-stream",
    }
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), AssetError> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out)?;
        } else if path.is_file() {
            let relative = path.strip_prefix(root).unwrap_or(&path);
            out.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn hashed_name(path: &str, hash: &str) -> String {
    let short = &hash[..hash.len().min(12)];
    let file_name = path.rsplit('/').next().unwrap_or(path);
    match file_name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() && !extension.is_empty() => {
            format!("{stem}.{short}.{extension}")
        }
        _ => format!("{file_name}.{short}"),
    }
}

fn push_json_string(value: &str, out: &mut String) {
    out.push('"');
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if (other as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", other as u32));
            }
            other => out.push(other),
        }
    }
    out.push('"');
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "ayas-assets-{tag}-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn scans_and_hashes_public_files() {
        let root = temp_dir("scan");
        fs::create_dir_all(root.join("img")).expect("dir");
        fs::write(root.join("logo.svg"), "<svg/>").expect("write");
        fs::write(root.join("img/photo.png"), "png-bytes").expect("write");
        let manifest = scan_public(&root).expect("manifest");
        assert_eq!(manifest.assets().len(), 2);
        assert_eq!(manifest.assets()[0].path, "img/photo.png");
        assert!(manifest.assets()[0].hashed_name.starts_with("photo."));
        assert!(manifest.assets()[0].hashed_name.ends_with(".png"));
        assert_eq!(manifest.assets()[1].url, "/logo.svg");
        assert_eq!(
            manifest.hashed_url("/logo.svg").expect("url"),
            manifest.assets()[1].hashed_url
        );
        let json = manifest.to_json();
        assert!(json.contains("\"path\":\"img/photo.png\""));
        assert!(json.contains("\"content_type\":\"image/png\""));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn missing_public_dir_is_empty() {
        let root = temp_dir("missing").join("public");
        let manifest = scan_public(&root).expect("manifest");
        assert!(manifest.is_empty());
        assert_eq!(manifest.to_json(), "{\"assets\":[]}");
    }

    #[test]
    fn copies_files_and_writes_manifest() {
        let root = temp_dir("copy");
        let public = root.join("public");
        fs::create_dir_all(&public).expect("public");
        fs::write(public.join("app.js"), "console.log(1)").expect("write");
        let out = root.join(".ayas/public");
        let manifest = copy_public(&public, &out).expect("copy");
        let asset = &manifest.assets()[0];
        assert!(out.join("assets").join(&asset.hashed_name).exists());
        let written = fs::read_to_string(out.join("assets/manifest.json")).expect("manifest");
        assert_eq!(written, manifest.to_json());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn same_content_gives_same_hash() {
        let root = temp_dir("stable");
        fs::write(root.join("a.txt"), "same").expect("write");
        fs::write(root.join("b.txt"), "same").expect("write");
        let manifest = scan_public(&root).expect("manifest");
        assert_eq!(manifest.assets()[0].hash, manifest.assets()[1].hash);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn maps_content_types() {
        assert_eq!(content_type_for("a.css"), "text/css; charset=utf-8");
        assert_eq!(content_type_for("dir/b.WASM"), "application/wasm");
        assert_eq!(content_type_for("noext"), "application/octet-stream");
    }
}
