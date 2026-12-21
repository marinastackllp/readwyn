use super::*;

/// A folder of the device that is a link to its parent folder: the walk of the books for
/// the placeholders of the copy does not follow it, so it neither loops nor writes a
/// placeholder under the name of the link (`docs/security.md`, "Outbound connections").
#[cfg(unix)]
#[test]
fn a_folder_link_of_the_device_is_not_walked() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    fs::create_dir_all(mount.join("Books")).unwrap();
    fs::write(mount.join("Books/a.epub"), b"a book").unwrap();
    std::os::unix::fs::symlink("..", mount.join("Books/loop")).unwrap();
    std::os::unix::fs::symlink("..", mount.join("Books/again")).unwrap();
    let copy = DeviceCopy::make(
        &mount,
        &base.path().join("copies"),
        &base.path().join("backups"),
    )
    .unwrap();
    assert!(copy.root().join("Books/a.epub").exists());
    assert!(fs::symlink_metadata(copy.root().join("Books/loop")).is_err());
    assert!(fs::symlink_metadata(copy.root().join("Books/again")).is_err());
}
