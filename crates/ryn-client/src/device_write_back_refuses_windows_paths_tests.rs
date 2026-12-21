//! The write-back of a device copy refuses a path of the server with a drive letter
//! (`C:/…`), a backslash, or a UNC prefix, on every system. On Windows, `Path::join` makes
//! such a path absolute, so the server of another Mac could write or delete a file of the
//! PC outside the device, or send it to a network share.
//!
//! `docs/security.md`, "Outbound connections": "Each path of `DeviceChanges` must be
//! plain: no empty, absolute, `.`, or `..` part, and no NUL."

use super::*;

#[test]
fn sec_a_path_with_a_drive_or_a_backslash_is_no_path_of_the_device() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("mount").join("KOBOeReader");
    let root = base.path().join("copies").join("x").join("KOBOeReader");
    fs::create_dir_all(&mount).unwrap();
    fs::create_dir_all(&root).unwrap();
    let copy = DeviceCopy {
        mount,
        root,
        card: None,
        on_card: false,
        hashes: BTreeMap::new(),
        server: None,
        backups: base.path().join("backups"),
        backup: None,
        kindle: false,
        empty: Default::default(),
        name_limit: ryn_device::files::MAX_NAME_BYTES,
        left: LeftOut::default(),
        listing: false,
    };
    // A book that a send writes: the write-back takes it.
    assert!(
        copy.accepts("Books/Frank Herbert - Dune.kepub.epub", true),
        "the write-back refused a book of a send"
    );
    // A FAT volume (a Kobo, a Kindle) has no `:` and no `\` in a name, so each of these
    // paths names no file of the device. On Windows, each one leaves the device:
    // `C:/…` and `C:\…` are absolute, `\\host\share\…` is a share on the network, and
    // `D:…` is a path on another drive.
    for path in [
        "C:/Users/reader/Documents/Thesis.pdf",
        "C:\\Users\\reader\\Documents\\Thesis.pdf",
        "\\\\host\\share\\Thesis.pdf",
        "D:Thesis.pdf",
        "Books\\..\\..\\Thesis.pdf",
    ] {
        assert!(
            !copy.accepts(path, true),
            "the write-back of a device copy takes the path {path:?} of the server; \
             on Windows it names a file outside the device"
        );
    }
}
