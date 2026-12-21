// The removal of a dictionary under a fault of the computer gives the message of the fault,
// and a download that ended leaves no file of the download (`docs/reading/dictionaries.md`,
// "Open English WordNet: the download"; `docs/storage.md`, "Messages").

use super::*;

use std::time::SystemTime;

/// A dictionary whose download goes to `partial`.
struct Plain {
    partial: PathBuf,
}

impl Offline for Plain {
    fn urls(&self) -> Vec<String> {
        vec!["https://example.test/dictionary.bin".to_owned()]
    }

    fn download_size(&self) -> u64 {
        1
    }

    fn disk_size(&self) -> u64 {
        1
    }

    fn partial_path(&self) -> PathBuf {
        self.partial.clone()
    }

    fn installed_at(&self) -> Option<SystemTime> {
        None
    }

    fn install(&self, _data: &mut dyn Read) -> Result<(), String> {
        Ok(())
    }

    fn remove(&self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_removal_that_a_fault_stops_gives_the_message_of_the_fault() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = dir.path();
    let cases = [
        (io::ErrorKind::PermissionDenied, Fault::NoAccess),
        (io::ErrorKind::ReadOnlyFilesystem, Fault::ReadOnly),
        (io::ErrorKind::StorageFull, Fault::DiskFull),
    ];
    for (kind, fault) in cases {
        let error = not_removed(
            "Open English WordNet",
            folder,
            &io::Error::new(kind, "words"),
        );
        assert_eq!(error.message, fault.message());
    }
}

#[cfg(unix)]
#[test]
fn a_removal_that_a_disk_error_stops_gives_the_message_of_the_fault() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // EIO, EACCES, EPERM, and EROFS on Linux and macOS.
    let cases = [
        (5, Fault::DiskError),
        (13, Fault::NoAccess),
        (1, Fault::NoAccess),
        (30, Fault::ReadOnly),
    ];
    for (code, fault) in cases {
        let error = not_removed(
            "Open English WordNet",
            dir.path(),
            &io::Error::from_raw_os_error(code),
        );
        assert_eq!(error.message, fault.message(), "os error {code}");
    }
}

#[test]
fn a_removal_that_no_fault_stops_names_the_dictionary() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let error = not_removed(
        "Open English WordNet",
        dir.path(),
        &io::Error::other("something else"),
    );
    assert_eq!(
        error.message,
        text!("core-dictionary-not-removed", name = "Open English WordNet")
    );
}

#[test]
fn the_files_of_a_download_that_ended_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let offline = Plain {
        partial: dir.path().join("download.part"),
    };
    fs::write(&offline.partial, b"kept bytes").expect("the kept bytes");
    fs::write(url_file(&offline.partial), b"https://example.test/").expect("the address");
    remove_download_files(&offline);
    assert!(!offline.partial.exists());
    assert!(!url_file(&offline.partial).exists());
    // No file is no error.
    remove_download_files(&offline);
}
