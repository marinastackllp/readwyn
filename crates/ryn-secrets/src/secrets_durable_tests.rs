//! The write of a secret file is durable or fails (`docs/storage.md`, "Temporary files"):
//! if the sync of the folder after the rename fails, the change of the secrets fails.

use super::*;

#[cfg(unix)]
#[test]
fn a_secret_write_whose_folder_sync_fails_gives_the_fault() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("secrets.json");
    let failed = write_private_with(&file, b"{}", |_| {
        Err(std::io::Error::from_raw_os_error(libc::EIO))
    })
    .unwrap_err();
    assert_eq!(failed, ryn_api::fault::Fault::DiskError.message());
    let failed = write_private_with(&file, b"{}", |_| {
        Err(std::io::Error::from_raw_os_error(libc::ENOSPC))
    })
    .unwrap_err();
    assert_eq!(failed, ryn_api::fault::Fault::DiskFull.message());
}

#[test]
fn a_secret_write_syncs_the_folder_of_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("secrets.json");
    let synced = std::sync::Mutex::new(Vec::new());
    write_private_with(&file, b"{\"a\":\"b\"}", |folder| {
        synced.lock().unwrap().push(folder.to_path_buf());
        Ok(())
    })
    .unwrap();
    assert_eq!(*synced.lock().unwrap(), vec![dir.path().to_path_buf()]);
    assert_eq!(std::fs::read(&file).unwrap(), b"{\"a\":\"b\"}");
}

#[test]
fn a_secret_write_on_a_disk_that_works_keeps_the_secrets() {
    let dir = tempfile::tempdir().unwrap();
    let secrets = FileSecrets::new(dir.path().join("secrets.json"));
    secrets.set("token", "s3cret").unwrap();
    secrets.delete("token").unwrap();
    assert_eq!(secrets.get("token").unwrap(), None);
}
