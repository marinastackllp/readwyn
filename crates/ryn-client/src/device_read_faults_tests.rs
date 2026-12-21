//! A folder of the e-reader that does not read stops the step of another Mac with the
//! fault: a book is never left out of a copy because its folder did not read
//! (`docs/storage.md`, "Faults of the computer"). A folder fault comes from `ryn_device::files::test_faults`:
//! root reads a folder without permission.

use super::*;

#[test]
fn a_copy_stops_when_a_folder_of_the_device_does_not_read() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("Volumes").join("KOBOeReader");
    let books = mount.join("Books");
    fs::create_dir_all(&books).unwrap();
    // The name in another letter case on the device: the copy finds it in the names of
    // the folder.
    fs::write(books.join("dune.kepub.epub"), b"book").unwrap();
    let mut copy = DeviceCopy::empty(
        &mount,
        &base.path().join("copies").join("one"),
        &base.path().join("backups"),
        false,
        ryn_device::files::MAX_NAME_BYTES,
    )
    .unwrap();
    let paths = ["Books/Dune.kepub.epub".to_owned()];
    let copied = {
        let _fault = ryn_device::files::test_faults::fail_reads_of(&books);
        copy.copy_books(&paths)
    };
    let error = copied.unwrap_err();
    assert!(
        [Fault::DiskError, Fault::DeviceGone]
            .iter()
            .any(|fault| fault.message() == error.message),
        "{error:?}"
    );
    copy.copy_books(&paths).unwrap();
    assert!(copy.hashes.contains_key("Books/dune.kepub.epub"));
}
