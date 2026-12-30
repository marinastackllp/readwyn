use super::*;

#[test]
fn a_copy_stops_when_a_folder_of_the_device_does_not_read() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("Volumes").join("KOBOeReader");
    let books = mount.join("Books");
    fs::create_dir_all(&books).unwrap();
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

#[test]
fn a_copy_stops_when_the_folder_of_a_book_without_highlights_does_not_read() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("Volumes").join("KOBOeReader");
    let books = mount.join("Books");
    fs::create_dir_all(&books).unwrap();
    fs::write(books.join("Dune.kepub.epub"), b"book").unwrap();
    let make = || {
        DeviceCopy::make(
            &mount,
            &base.path().join("copies"),
            &base.path().join("backups"),
        )
    };
    let copied = {
        let _fault = ryn_device::files::test_faults::fail_reads_of(&books);
        make()
    };
    let error = copied.map(|_| "a copy without the book").unwrap_err();
    assert!(
        [Fault::DiskError, Fault::DeviceGone]
            .iter()
            .any(|fault| fault.message() == error.message),
        "{error:?}"
    );
    let copy = make().unwrap();
    assert!(copy.root().join("Books/Dune.kepub.epub").is_file());
}

#[test]
fn a_copy_leaves_out_the_folder_of_windows_that_nobody_may_read() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("Volumes").join("KOBOeReader");
    let of_windows = mount.join("System Volume Information");
    fs::create_dir_all(&of_windows).unwrap();
    fs::write(mount.join("Dune.kepub.epub"), b"book").unwrap();
    let _fault = ryn_device::files::test_faults::fail_reads_of(&of_windows);
    let copy = DeviceCopy::make(
        &mount,
        &base.path().join("copies"),
        &base.path().join("backups"),
    )
    .unwrap();
    assert!(copy.root().join("Dune.kepub.epub").is_file());
}

#[cfg(unix)]
#[test]
fn a_folder_with_an_error_that_names_no_fault_is_no_empty_folder() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("Volumes").join("KOBOeReader");
    fs::create_dir_all(&mount).unwrap();
    let copy = DeviceCopy::make(
        &mount,
        &base.path().join("copies"),
        &base.path().join("backups"),
    )
    .unwrap();
    let to_itself = mount.join("loop");
    std::os::unix::fs::symlink(&to_itself, &to_itself).unwrap();
    let error = fs::read_dir(&to_itself).unwrap_err();
    assert_eq!(
        Fault::of_device_io(&error, ryn_api::fault::Access::Read),
        None,
        "control: {error:?}"
    );
    copy.folder_entries(&to_itself).unwrap_err();
    assert!(
        copy.folder_entries(&mount.join("Books"))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn an_unknown_error_of_an_e_reader_shows_no_words_of_the_system() {
    let base = tempfile::tempdir().unwrap();
    let unknown = || ryn_device::DeviceError::Io {
        path: "/x/a.sqlite".into(),
        source: std::io::Error::other("the words of the system"),
        access: Access::Read,
    };
    for error in [
        kobo_error(base.path(), unknown().into()),
        kindle_error(base.path(), unknown().into()),
        device_write_error(base.path(), unknown()),
    ] {
        assert_eq!(error.message, Fault::FileFailed.message());
    }
}
