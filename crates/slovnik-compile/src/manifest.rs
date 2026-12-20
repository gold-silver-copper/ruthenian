//! SHA-256 manifest parsing and verification for pinned Kaikki Wiktionary dumps.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::CompileError;

/// One verified (or inspected) dump file recorded in `colophon.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestFileHash {
    pub filename: String,
    pub expected_sha256: Option<String>,
    pub actual_sha256: Option<String>,
    pub bytes: u64,
    pub matched: bool,
}

/// Complete manifest audit across `dumps_dir`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestReport {
    pub manifest_present: bool,
    pub verified: bool,
    pub files: Vec<ManifestFileHash>,
}

/// Parse standard `sha256sum` format (`<64-hex>  <filename>`) into a sorted map.
pub fn parse_manifest_str(content: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        if let (Some(hash), Some(name)) = (parts.next(), parts.next()) {
            let clean_name = name.trim_start_matches('*').to_owned();
            map.insert(clean_name, hash.to_ascii_lowercase());
        }
    }
    map
}

/// Stream-hash a file with SHA-256 and return `(lowercase_hex, byte_len)`.
pub fn sha256_file(path: &Path) -> Result<(String, u64), CompileError> {
    let file = File::open(path).map_err(|e| CompileError::Io {
        path: path.display().to_string(),
        source: e,
    })?;
    let mut reader = BufReader::with_capacity(64 * 1024, file);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total: u64 = 0;

    loop {
        let n = reader.read(&mut buf).map_err(|e| CompileError::Io {
            path: path.display().to_string(),
            source: e,
        })?;
        if n == 0 {
            break;
        }
        if let Some(chunk) = buf.get(..n) {
            hasher.update(chunk);
        }
        total += n as u64;
    }

    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    Ok((hex, total))
}

/// Verify every file listed in `MANIFEST.sha256` inside `dumps_dir`.
///
/// When `strict` is `true` (`--verify-manifest`), any missing manifest, missing
/// dump file, or SHA-256 mismatch aborts compilation with `CompileError::ManifestMismatch`.
pub fn verify_manifest(dumps_dir: &Path, strict: bool) -> Result<ManifestReport, CompileError> {
    let manifest_path = dumps_dir.join("MANIFEST.sha256");
    if !manifest_path.exists() {
        if strict {
            return Err(CompileError::ManifestMismatch(format!(
                "MANIFEST.sha256 not found in {}",
                dumps_dir.display()
            )));
        }
        return Ok(ManifestReport {
            manifest_present: false,
            verified: false,
            files: Vec::new(),
        });
    }

    let content = std::fs::read_to_string(&manifest_path).map_err(|e| CompileError::Io {
        path: manifest_path.display().to_string(),
        source: e,
    })?;
    let expected_map = parse_manifest_str(&content);

    let mut files = Vec::with_capacity(expected_map.len());
    let mut all_ok = !expected_map.is_empty();

    for (filename, expected_hash) in expected_map {
        let file_path = dumps_dir.join(&filename);
        if !file_path.exists() {
            all_ok = false;
            if strict {
                return Err(CompileError::ManifestMismatch(format!(
                    "manifest file missing: {}",
                    file_path.display()
                )));
            }
            files.push(ManifestFileHash {
                filename,
                expected_sha256: Some(expected_hash),
                actual_sha256: None,
                bytes: 0,
                matched: false,
            });
            continue;
        }

        let (actual_hash, bytes) = sha256_file(&file_path)?;
        let matched = actual_hash == expected_hash;
        if !matched {
            all_ok = false;
            if strict {
                return Err(CompileError::ManifestMismatch(format!(
                    "SHA-256 mismatch for {filename}: expected {expected_hash}, got {actual_hash}"
                )));
            }
        }
        files.push(ManifestFileHash {
            filename,
            expected_sha256: Some(expected_hash),
            actual_sha256: Some(actual_hash),
            bytes,
            matched,
        });
    }

    Ok(ManifestReport {
        manifest_present: true,
        verified: all_ok,
        files,
    })
}
