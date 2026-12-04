use crate::error::AppError;
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use tar::Builder;
use walkdir::WalkDir;

const MANIFEST_NAME: &str = "openbot-backup-manifest.toml";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub format_version: u32,
    pub created_at: DateTime<Utc>,
    pub source: PathBuf,
    pub archive_sha256: String,
}

pub fn create_archive(workspace: &Path, output_directory: &Path) -> Result<(PathBuf, Manifest)> {
    if !workspace.is_dir() {
        return Err(AppError::WorkspaceNotFound(workspace.display().to_string()).into());
    }
    fs::create_dir_all(output_directory)?;
    let timestamp = Utc::now();
    let archive_path = output_directory.join(format!(
        "openbot-{}.tar.zst",
        timestamp.format("%Y%m%dT%H%M%SZ")
    ));
    let file = File::create(&archive_path)?;
    let encoder = zstd::Encoder::new(file, 3)?;
    let mut builder = Builder::new(encoder.auto_finish());

    for entry in WalkDir::new(workspace).follow_links(false) {
        let entry = entry?;
        let relative = entry.path().strip_prefix(workspace)?;
        if relative.as_os_str().is_empty() || should_skip(relative) {
            continue;
        }
        builder.append_path_with_name(entry.path(), relative)?;
    }
    let manifest = Manifest {
        format_version: 1,
        created_at: timestamp,
        source: workspace.to_path_buf(),
        archive_sha256: String::new(),
    };
    let manifest_content = toml::to_string_pretty(&manifest)?;
    let mut header = tar::Header::new_gnu();
    header.set_path(MANIFEST_NAME)?;
    header.set_size(manifest_content.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    builder.append(&header, manifest_content.as_bytes())?;
    builder.finish()?;
    drop(builder);

    let checksum = sha256_file(&archive_path)?;
    let manifest = Manifest {
        archive_sha256: checksum,
        ..manifest
    };
    Ok((archive_path, manifest))
}

pub fn sha256_file(path: &Path) -> Result<String> {
    let mut file =
        File::open(path).with_context(|| format!("could not open {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let bytes = file.read(&mut buffer)?;
        if bytes == 0 {
            break;
        }
        hasher.update(&buffer[..bytes]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn should_skip(path: &Path) -> bool {
    path.components().any(|component| {
        let name = component.as_os_str().to_string_lossy();
        matches!(name.as_ref(), ".git" | "node_modules" | "target")
    })
}

pub fn write_manifest(archive: &Path, manifest: &Manifest) -> Result<PathBuf> {
    let path = archive.with_extension("manifest.toml");
    let mut file = File::create(&path)?;
    file.write_all(toml::to_string_pretty(manifest)?.as_bytes())?;
    Ok(path)
}
