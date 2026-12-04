# Openbot Backuper

Openbot Backuper is an English-language terminal user interface (TUI) for creating portable Openbot workspace backups, restoring them, and sending archives to remote storage.

The first remote destination is Google Drive through [rclone](https://rclone.org/drive/). The application does not handle OAuth credentials itself: rclone owns authentication and remote configuration.

## Features

- TUI-only user experience.
- Portable `tar.zst` archives with zstd compression.
- SHA-256 archive checksums.
- Safe extraction that rejects absolute paths and parent-directory traversal.
- Default exclusions for `.git`, `node_modules`, and `target`.
- Reusable destination trait for future storage providers.
- Google Drive upload, download, and listing through rclone.

## Requirements

- Rust stable toolchain.
- `rclone` for Google Drive operations.
- A configured rclone remote.

## Installation

```bash
cargo install --path .
```

During development, run it with:

```bash
cargo run
```

## Google Drive setup

Install rclone using the official instructions, then configure a Drive remote. The default remote name expected by this application is `gdrive`.

```bash
rclone config
rclone lsf gdrive:
```

The application stores only the remote name and directory in its TOML configuration. OAuth tokens remain managed by rclone.

## Configuration

On Linux, the configuration is stored under the platform configuration directory provided by the `directories` crate. The default values are:

```toml
workspace = "."
backup_directory = "./backups"
google_drive_remote = "gdrive"
google_drive_directory = "openbot-backups"
```

The `Save configuration` action writes this file. Edit it before launching the TUI if the workspace or backup directory differs from the defaults.

## TUI controls

- `Up` / `Down`: select an action.
- `Enter`: execute the selected action.
- `Esc` or `q`: quit.

The initial TUI workflow is:

1. Set `workspace` and `backup_directory` in the configuration.
2. Choose `Create local backup`.
3. Choose `Upload latest backup to Google Drive`.
4. Keep the generated `.tar.zst` and `.manifest.toml` files as local recovery metadata.

## Restore

Restoration is available in the library API and is intentionally conservative: it creates the destination directory, validates the optional checksum, rejects unsafe archive paths, and extracts the archive.

For a Rust caller:

```rust
openbot_backuper::restore::restore_archive(
    std::path::Path::new("backups/openbot-example.tar.zst"),
    std::path::Path::new("restored-workspace"),
    Some("sha256-from-the-manifest"),
)?;
```

The restore screen is reserved for the next TUI iteration, where the user can explicitly choose an archive and destination rather than risking an accidental overwrite.

## Tests

Run the test suite with:

```bash
cargo test
```

The integration tests cover archive creation, compression, exclusions, checksum verification, and restoration.

## Security notes

- Do not put service-account keys or OAuth tokens in the project directory.
- Use a dedicated Google Drive folder for backups.
- Verify the checksum before restoring an archive obtained from a remote destination.
- Review exclusions before backing up a workspace that contains secrets.
- Archives may contain credentials from the workspace; protect the local backup directory and remote Drive folder.

## Project status

This is the first usable foundation. The next recommended improvements are an interactive workspace/archive path picker, an explicit restore screen with overwrite confirmation, progress reporting, resumable transfers, and additional destination implementations such as S3 and SSH.
