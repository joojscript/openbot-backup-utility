use openbot_backuper::{backup, restore};
use std::fs;
use tempfile::tempdir;

#[test]
fn creates_and_restores_a_compressed_workspace() {
    let source = tempdir().unwrap();
    fs::create_dir(source.path().join("nested")).unwrap();
    fs::write(source.path().join("nested/data.txt"), "backup data").unwrap();
    let output = tempdir().unwrap();

    let (archive, manifest) = backup::create_archive(source.path(), output.path()).unwrap();
    assert!(archive.exists());
    assert_eq!(manifest.archive_sha256.len(), 64);

    let restored = tempdir().unwrap();
    restore::restore_archive(&archive, restored.path(), Some(&manifest.archive_sha256)).unwrap();
    assert_eq!(
        fs::read_to_string(restored.path().join("nested/data.txt")).unwrap(),
        "backup data"
    );
}

#[test]
fn excludes_generated_directories() {
    let source = tempdir().unwrap();
    fs::create_dir(source.path().join("node_modules")).unwrap();
    fs::write(source.path().join("node_modules/ignored"), "ignored").unwrap();
    fs::write(source.path().join("kept"), "kept").unwrap();
    let output = tempdir().unwrap();
    let (archive, _) = backup::create_archive(source.path(), output.path()).unwrap();

    let restored = tempdir().unwrap();
    restore::restore_archive(&archive, restored.path(), None).unwrap();
    assert!(restored.path().join("kept").exists());
    assert!(!restored.path().join("node_modules").exists());
}
