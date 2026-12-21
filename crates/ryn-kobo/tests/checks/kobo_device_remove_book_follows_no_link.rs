#![cfg(unix)]

use std::fs;

use ryn_fixtures::kobo::write_device;

#[test]
fn sec_remove_book_never_deletes_through_a_link_folder_out_of_the_device() {
    let root = tempfile::tempdir().unwrap();
    let volumes = root.path().join("Volumes");
    let mount = volumes.join("KOBOeReader");
    write_device(&mount, &[]);

    let home = root.path().join("home");
    let victim = home.join("Downloads").join("Dune.epub");
    fs::create_dir_all(victim.parent().unwrap()).unwrap();
    fs::write(&victim, b"the user's own book").unwrap();

    fs::create_dir_all(mount.join("Books")).unwrap();
    std::os::unix::fs::symlink(&home, mount.join("Books/home")).unwrap();

    let device = ryn_kobo::detect(&volumes)
        .into_iter()
        .next()
        .expect("the prepared volume looks like a Kobo");

    // The removal may fail or report that the file is not there; it must not delete the
    // file outside the device.
    let _ = device.remove_book("Books/home/Downloads/Dune.epub");

    assert!(
        victim.is_file(),
        "remove_book followed the link folder and deleted a file outside the device"
    );
    assert_eq!(fs::read(&victim).unwrap(), b"the user's own book");
}
