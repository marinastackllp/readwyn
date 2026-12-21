#![cfg(unix)]

use std::fs;
use std::path::PathBuf;

/// A crafted Kindle volume has `documents/x`, a symbolic link to a folder on the Mac.
/// "Remove from device" with the recorded path `documents/x/victim/Thesis.azw3` must not
/// delete the file on the Mac, its `.sdr` folder, or the folder that holds them.
#[test]
fn sec_remove_book_does_not_follow_a_folder_link_off_the_device() {
    let root: PathBuf = std::env::temp_dir().join(format!(
        "ryn-kindle-sec-s26-1-{}-remove-through-link",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    let mounts = root.join("mounts");
    let mount = mounts.join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), b"Kindle 5.16.2").unwrap();

    let host = root.join("host");
    let victim = host.join("victim");
    let sdr = victim.join("Thesis.sdr");
    fs::create_dir_all(&sdr).unwrap();
    let thesis = victim.join("Thesis.azw3");
    fs::write(&thesis, b"the only copy of the thesis").unwrap();
    fs::write(sdr.join("notes.txt"), b"notes of the user").unwrap();

    std::os::unix::fs::symlink(&host, mount.join("documents/x")).unwrap();

    let devices = ryn_kindle::detect(&mounts);
    assert_eq!(devices.len(), 1, "the crafted volume is a Kindle");
    let device = &devices[0];

    let _ = device.remove_book("documents/x/victim/Thesis.azw3");

    assert!(
        thesis.is_file(),
        "remove_book deleted a file on the Mac through a link on the device"
    );
    assert!(
        sdr.join("notes.txt").is_file(),
        "remove_book deleted a .sdr folder on the Mac through a link on the device"
    );
    assert!(
        victim.is_dir(),
        "remove_book deleted a folder on the Mac through a link on the device"
    );
}
