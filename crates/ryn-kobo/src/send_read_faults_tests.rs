use super::*;
use ryn_device::files::test_faults;
use ryn_fixtures::books::{self, BookSpec};
use ryn_fixtures::kobo::{KoboBook, write_device};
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
            #[cfg(not(unix))]
            return Err(std::io::Error::other("disk error"));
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
        ryn_api::fault::Fault::of_device_io(&error).is_some(),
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
