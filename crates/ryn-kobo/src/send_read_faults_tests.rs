//! A disk error in the read of the old file of a book stops the send: the old file is never
//! taken as a file that does not open as an EPUB (`docs/devices/kobo.md`, "The details of a sent book"). A
//! folder of the Kobo that does not read stops a removal: it is never a book that is gone.

use super::*;
use ryn_device::files::test_faults;
use ryn_fixtures::books::{self, BookSpec};
use ryn_fixtures::kobo::{KoboBook, write_device};
use std::io::{Cursor, Read, Seek, SeekFrom};

/// The bytes of an archive whose reads before the byte `from` fail with a disk error: the
/// end of the archive (its central directory) reads, and the entries do not.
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
    // An archive that reads whole has its entries, and bytes that are no archive have none.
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
    // The name in another letter case on the device: the lookup reads the folder.
    fs::rename(
        books.join("Herbert - Dune.kepub.epub"),
        books.join("herbert - dune.kepub.epub"),
    )
    .unwrap();
    // A volume that ignores case (APFS, FAT) finds the file under the name of the book
    // itself: the lookup reads no folder, so the fault of the folder does not apply.
    let ignores_case = books.join("Herbert - Dune.kepub.epub").exists();
    {
        let _fault = test_faults::fail_reads_of(&books);
        let result = device.remove_book("Books/Herbert - Dune.kepub.epub");
        let error = result.unwrap_err();
        if !ignores_case {
            assert!(error.fault().is_some(), "{error}");
        }
    }
    // The removal stops before it deletes the file: the name of the file is not the name
    // that the Kobo database holds.
    assert!(books.join("herbert - dune.kepub.epub").is_file());
}
