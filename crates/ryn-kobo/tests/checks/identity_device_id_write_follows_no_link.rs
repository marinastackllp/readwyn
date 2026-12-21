#![cfg(unix)]

use std::fs;

use ryn_device::identity::write_device_id_at;

const ID: &str = "6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d";

#[test]
fn sec_device_id_write_never_follows_a_link_out_of_the_device() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    fs::create_dir_all(mount.join(".readwyn")).unwrap();

    let victim = root.path().join("home").join(".zshrc");
    fs::create_dir_all(victim.parent().unwrap()).unwrap();
    fs::write(&victim, b"export SECRET=keep me\n").unwrap();

    std::os::unix::fs::symlink(&victim, mount.join(".readwyn/.device-id.partial")).unwrap();

    // The write may fail or succeed on the device; it must not touch the file outside.
    let _ = write_device_id_at(&mount, ID);

    assert_eq!(
        fs::read(&victim).unwrap(),
        b"export SECRET=keep me\n",
        "the device ID write followed the link and overwrote a file outside the device"
    );
}
