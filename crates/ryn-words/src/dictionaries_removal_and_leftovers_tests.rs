use super::test_offline::Plain;
use super::*;

#[test]
fn a_removal_that_a_fault_stops_gives_the_message_of_the_fault() {
    use io::ErrorKind;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut cases = vec![
        (ErrorKind::PermissionDenied.into(), Fault::NoAccess),
        (ErrorKind::ReadOnlyFilesystem.into(), Fault::ReadOnly),
        (ErrorKind::StorageFull.into(), Fault::DiskFull),
    ];
    if cfg!(unix) {
        // EIO has no kind of its own.
        cases.push((io::Error::from_raw_os_error(5), Fault::DiskError));
    }
    for (stop, fault) in cases {
        let error = not_removed("Open English WordNet", dir.path(), &stop);
        assert_eq!(error.message, fault.message(), "{stop:?}");
    }
}

#[test]
fn a_removal_that_no_fault_stops_names_the_dictionary() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let stop = io::Error::other("something else");
    let error = not_removed("Open English WordNet", dir.path(), &stop);
    assert_eq!(
        error.message,
        "Open English WordNet was not removed. Try again."
    );
}

#[test]
fn the_files_of_a_download_that_ended_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let offline = Plain::new(&dir.path().join("download.part"));
    fs::write(&offline.partial, b"kept bytes").expect("the kept bytes");
    fs::write(url_file(&offline.partial), b"https://example.test/").expect("the address");
    remove_download_files(&offline);
    assert!(!offline.partial.exists());
    assert!(!url_file(&offline.partial).exists());
    remove_download_files(&offline);
}
