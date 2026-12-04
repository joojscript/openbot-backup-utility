use crate::error::AppError;
use anyhow::{Context, Result};
use std::{path::Path, process::Command};

pub trait Destination {
    fn upload(&self, local_path: &Path) -> Result<()>;
    fn download(&self, remote_name: &str, local_path: &Path) -> Result<()>;
    fn list(&self) -> Result<Vec<String>>;
}

pub struct GoogleDrive {
    pub remote: String,
    pub directory: String,
}

impl GoogleDrive {
    fn target(&self) -> String {
        format!("{}:{}/", self.remote, self.directory)
    }

    fn run(&self, args: &[&str]) -> Result<std::process::Output> {
        Command::new("rclone")
            .args(args)
            .output()
            .context("rclone is required for Google Drive integration")
    }
}

impl Destination for GoogleDrive {
    fn upload(&self, local_path: &Path) -> Result<()> {
        let target = self.target();
        let output = self.run(&[
            "copyto",
            local_path.to_str().context("invalid archive path")?,
            &format!(
                "{}{}",
                target,
                local_path.file_name().unwrap().to_string_lossy()
            ),
        ])?;
        if !output.status.success() {
            return Err(AppError::Destination(
                String::from_utf8_lossy(&output.stderr).trim().to_string(),
            )
            .into());
        }
        Ok(())
    }

    fn download(&self, remote_name: &str, local_path: &Path) -> Result<()> {
        let remote = format!("{}{}", self.target(), remote_name);
        let output = self.run(&[
            "copyto",
            &remote,
            local_path.to_str().context("invalid local path")?,
        ])?;
        if !output.status.success() {
            return Err(AppError::Destination(
                String::from_utf8_lossy(&output.stderr).trim().to_string(),
            )
            .into());
        }
        Ok(())
    }

    fn list(&self) -> Result<Vec<String>> {
        let output = self.run(&["lsf", &self.target()])?;
        if !output.status.success() {
            return Err(AppError::Destination(
                String::from_utf8_lossy(&output.stderr).trim().to_string(),
            )
            .into());
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::to_owned)
            .collect())
    }
}
