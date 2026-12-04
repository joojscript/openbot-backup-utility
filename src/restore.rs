use crate::{backup::sha256_file, error::AppError};
use anyhow::{Context, Result};
use std::{
    fs::{self, File},
    path::Path,
};
use tar::Archive;

pub fn restore_archive(
    archive_path: &Path,
    destination: &Path,
    expected_sha256: Option<&str>,
) -> Result<()> {
    if let Some(expected) = expected_sha256 {
        let actual = sha256_file(archive_path)?;
        if actual != expected {
            return Err(AppError::InvalidArchive(format!(
                "checksum mismatch: expected {expected}, got {actual}"
            ))
            .into());
        }
    }
    fs::create_dir_all(destination)?;
    let file = File::open(archive_path)
        .with_context(|| format!("could not open {}", archive_path.display()))?;
    let decoder = zstd::Decoder::new(file)?;
    let mut archive = Archive::new(decoder);
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        if path.is_absolute()
            || path
                .components()
                .any(|component| component == std::path::Component::ParentDir)
        {
            return Err(AppError::InvalidArchive(format!(
                "unsafe archive path: {}",
                path.display()
            ))
            .into());
        }
        entry.unpack_in(destination)?;
    }
    Ok(())
}
