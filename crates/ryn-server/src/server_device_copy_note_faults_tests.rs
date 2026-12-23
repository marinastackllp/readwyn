use super::server_upload_space_and_cleanup_tests::{MAC, server};
use super::*;

/// `/proc/<pid>/mem` opens, and its read fails with a disk error.
#[cfg(target_os = "linux")]
#[test]
fn a_card_that_does_not_read_stops_the_call() {
    let home = tempfile::tempdir().unwrap();
    let server = server(home.path());
    let folder = server.uploads.join("macs").join(MAC).join("upload-1");
    let device = folder.join("KOBOeReader");
    let card = folder.join("card");
    fs::create_dir_all(device.join("Books")).unwrap();
    fs::write(device.join("Books/Dune.kepub.epub"), b"book").unwrap();
    fs::create_dir_all(card.join("Books")).unwrap();
    let memory = PathBuf::from(format!("/proc/{}/mem", std::process::id()));
    std::os::unix::fs::symlink(&memory, card.join("Books/Emma.epub")).unwrap();

    let error = server.note_device_copy(&device).unwrap_err();
    assert_eq!(error.message, ryn_api::fault::Fault::DiskError.message());
}

#[test]
fn a_copy_that_reads_is_noted_with_its_card() {
    let home = tempfile::tempdir().unwrap();
    let server = server(home.path());
    let folder = server.uploads.join("macs").join(MAC).join("upload-1");
    let device = folder.join("KOBOeReader");
    let card = folder.join("card");
    fs::create_dir_all(device.join("Books")).unwrap();
    fs::write(device.join("Books/Dune.kepub.epub"), b"book").unwrap();
    fs::create_dir_all(card.join("Books")).unwrap();
    fs::write(card.join("Books/Emma.epub"), b"book").unwrap();
    server.note_device_copy(&device).unwrap();
    let copies = server.device_copies.lock();
    assert!(copies.contains_key(&device) && copies.contains_key(&card));
}

#[test]
fn a_volume_outside_a_copy_folder_is_not_noted() {
    let home = tempfile::tempdir().unwrap();
    let server = server(home.path());
    let device = server.uploads.join("macs").join(MAC).join("KOBOeReader");
    fs::create_dir_all(device.join("Books")).unwrap();
    fs::write(device.join("Books/Dune.kepub.epub"), b"book").unwrap();
    server.note_device_copy(&device).unwrap();
    assert!(server.device_copies.lock().is_empty());
    let error = server.device_changes(&device).unwrap_err();
    assert_eq!(error.message, text!("server-device-copy-unknown"));
}

#[test]
fn the_changes_of_a_device_copy_are_the_changed_new_and_removed_files() {
    let home = tempfile::tempdir().unwrap();
    let server = server(home.path());
    let device = server
        .uploads
        .join("macs")
        .join(MAC)
        .join("upload-1")
        .join("device");
    fs::create_dir_all(device.join("sub")).unwrap();
    fs::write(device.join("a.txt"), b"one").unwrap();
    fs::write(device.join("b.txt"), b"two").unwrap();
    fs::write(device.join("sub/c.txt"), b"three").unwrap();
    server.note_device_copy(&device).unwrap();
    fs::write(device.join("b.txt"), b"two, changed").unwrap();
    fs::rename(device.join("sub/c.txt"), device.join("d.txt")).unwrap();
    assert_eq!(
        server.device_changes(&device).unwrap(),
        ["b.txt", "d.txt", "sub/c.txt"]
    );
}
