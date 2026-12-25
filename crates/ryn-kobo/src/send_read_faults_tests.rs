use super::*;
use ryn_device::files::test_faults;
use ryn_fixtures::books::{self, BookSpec};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};
use std::io::{Cursor, Read, Seek, SeekFrom};

struct FailingStart {
    bytes: Cursor<Vec<u8>>,
    from: u64,
}

impl Read for FailingStart {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.bytes.position() < self.from {
            #[cfg(unix)]
            return Err(std::io::Error::from_raw_os_error(libc::EIO));
            // ERROR_IO_DEVICE.
            #[cfg(windows)]
            return Err(std::io::Error::from_raw_os_error(1117));
        }
        self.bytes.read(buf)
    }
}

impl Seek for FailingStart {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.bytes.seek(to)
    }
}

#[test]
fn a_disk_error_in_the_read_of_an_entry_is_an_error() {
    let epub = books::epub(&BookSpec::new("Piranesi", "Susanna Clarke"));
    let from = epub.len() as u64 / 2;
    let read = entries(FailingStart {
        bytes: Cursor::new(epub.clone()),
        from,
    });
    let error = read.unwrap_err();
    assert!(
        ryn_api::fault::Fault::of_device_io(&error, ryn_api::fault::Access::Read).is_some(),
        "{error}"
    );
    assert!(entries(Cursor::new(epub)).unwrap().is_some());
    assert!(
        entries(Cursor::new(b"no archive".to_vec()))
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_removal_stops_when_the_folder_of_the_book_does_not_read() {
    let root = tempfile::tempdir().unwrap();
    let dune = KoboBook::new("Books/Herbert - Dune.kepub.epub", "Dune", "Herbert");
    write_device(&root.path().join("KOBOeReader"), &[dune]);
    let device = crate::detect(root.path()).remove(0);
    let books = device.mount.join("Books");
    fs::rename(
        books.join("Herbert - Dune.kepub.epub"),
        books.join("herbert - dune.kepub.epub"),
    )
    .unwrap();
    // A volume that ignores case (APFS, FAT) finds the file without a read of the folder, so the
    // fault of the folder does not apply.
    let ignores_case = books.join("Herbert - Dune.kepub.epub").exists();
    {
        let _fault = test_faults::fail_reads_of(&books);
        let result = device.remove_book("Books/Herbert - Dune.kepub.epub");
        let error = result.unwrap_err();
        if !ignores_case {
            assert!(error.fault().is_some(), "{error}");
        }
    }
    assert!(books.join("herbert - dune.kepub.epub").is_file());
}

#[test]
fn a_sync_stops_when_the_folder_of_the_book_does_not_read() {
    let root = tempfile::tempdir().unwrap();
    let spec = BookSpec::new("Dune", "Herbert");
    let mut dune = KoboBook::new("Books/Herbert - Dune.kepub.epub", "Dune", "Herbert");
    dune.opf_folder = Some("OEBPS".into());
    dune.file = Some(books::kepub(&spec, "OEBPS"));
    let mut highlight = KoboHighlight::new(
        "h",
        "text/chapter1.xhtml",
        "This is the text of Dune.",
        None,
    );
    highlight.start = Some(("kobo.1.1".into(), 0));
    highlight.end = Some(("kobo.1.1".into(), 25));
    dune.highlights = vec![highlight];
    write_device(&root.path().join("KOBOeReader"), &[dune]);
    let library = root.path().join("library.epub");
    fs::write(&library, books::epub(&spec)).unwrap();
    let device = crate::detect(root.path()).remove(0);
    let folder = device.mount.join("Books");
    fs::rename(
        folder.join("Herbert - Dune.kepub.epub"),
        folder.join("herbert - dune.kepub.epub"),
    )
    .unwrap();
    let ignores_case = folder.join("Herbert - Dune.kepub.epub").exists();
    let book = device.read_books().unwrap().remove(0);
    let found = device.read_annotations().unwrap();
    let version = || device.book_version_checked(&book);
    let capture = || device.capture_checked(&[&found[0]], None);
    let place = || {
        crate::position::Placer::open(&device, &book, (&library, &["hash"][..]))
            .map(|_| ())
            .unwrap_err()
    };
    if !ignores_case {
        let _fault = test_faults::fail_reads_of(&folder);
        let fault = version().unwrap_err().fault();
        assert!(fault.is_some());
        let fault = capture().unwrap_err().fault();
        assert!(fault.is_some());
        assert_ne!(place(), ryn_text::text!("kobo-book-not-on-device"));
    }
    assert_eq!(version().unwrap().as_deref(), Some("2.0"));
    assert_eq!(capture().unwrap().len(), 1);
}

#[test]
fn a_new_title_stays_out_while_a_folder_that_can_hold_a_new_book_does_not_read() {
    let root = tempfile::tempdir().unwrap();
    let path = "Books/Clarke - Piranesi.kepub.epub";
    let book = KoboBook::new(path, "Piranesi", "Susanna Clarke");
    write_device(&root.path().join("KOBOeReader"), &[book]);
    let device = crate::detect(root.path()).remove(0);
    let spec = BookSpec::new("Piranesi", "Susanna Clarke");
    let (_, first) = super::tests::sent(root.path(), &spec, "Piranesi");
    let (_, second) = super::tests::sent(root.path(), &spec, "Piranesi: A Novel");
    fs::write(device.mount.join(path), &first).unwrap();
    fs::create_dir(device.mount.join("New")).unwrap();
    let send = || {
        device.send_book(
            &second,
            path,
            &super::tests::details("Piranesi: A Novel"),
            &root.path().join("backups"),
            Timestamp(1),
            &mut SentFiles::default(),
        )
    };
    let before = fs::read(device.database()).unwrap();
    {
        let _fault = test_faults::fail_reads_of(&device.mount.join("New"));
        let error = send().unwrap_err();
        assert!(error.fault().is_some(), "{error}");
    }
    assert_eq!(fs::read(device.mount.join(path)).unwrap(), first);
    assert_eq!(fs::read(device.database()).unwrap(), before);
    assert!(send().unwrap());
    assert_eq!(fs::read(device.mount.join(path)).unwrap(), second);
}

#[cfg(unix)]
#[test]
fn a_database_that_the_system_does_not_let_the_app_read_is_a_refused_read() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let dune = KoboBook::new("Books/Herbert - Dune.kepub.epub", "Dune", "Herbert");
    write_device(&root.path().join("KOBOeReader"), &[dune]);
    let device = crate::detect(root.path()).remove(0);
    let database = device.database();
    fs::set_permissions(&database, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&database).is_ok() {
        ryn_test_rules::skip("the test runs as the superuser, who reads a file without permission");
        return;
    }
    let error = device.list_books().unwrap_err();
    assert_eq!(
        error.fault(),
        Some(ryn_api::fault::Fault::DeviceUnreadable),
        "{error}"
    );
}
