//! A device that gives its objects new handles, or takes its storage away, after a listing
//! named a folder: the folder did not read, so it is not an empty folder and not a folder
//! that left. A mirror that takes it as one of these drops its files, and a sync then
//! removes their highlights from the library (`docs/process.md`, "The data of the user").

use std::path::Path;

use mtp_rs::virtual_device as hooks;
use ryn_fixtures::mtp::{self as band_fixtures, Band};

use super::*;
use crate::Maker;
use crate::mirror::Mirror;

/// The files of the device whose loss removes highlights.
const HIGHLIGHTS: [&str; 2] = [
    band_fixtures::DUNE_ANNOTATIONS,
    "documents/My Clippings.txt",
];

/// The Kindle of a test: its folder, its responder, and the serial number for the hooks of
/// `mtp-rs`.
struct Kindle {
    _dir: tempfile::TempDir,
    device: std::path::PathBuf,
    mirror: Mirror,
    responder: MtpResponder,
    serial: String,
}

impl Kindle {
    /// A Kindle whose mirror holds its files.
    fn new() -> Kindle {
        let dir = tempfile::tempdir().unwrap();
        let device = dir.path().join("device");
        band_fixtures::write_device(Band::Kindle5_16_6, &device).unwrap();
        let config =
            crate::testing::VirtualDevice::new(crate::KINDLE, 1, "Kindle", device.clone()).config();
        let serial = config.serial.clone();
        let opener: Opener = Box::new(move || {
            use futures::FutureExt;
            mtp_rs::MtpDeviceBuilder::new()
                .open_virtual(config.clone())
                .boxed_local()
        });
        let mut kindle = Kindle {
            mirror: Mirror::open(&dir.path().join("mirror"), Maker::Kindle),
            responder: MtpResponder::open(opener, Limits::default()).unwrap(),
            _dir: dir,
            device,
            serial,
        };
        kindle.mirror.refresh(&mut kindle.responder).unwrap();
        kindle.assert_mirror_holds_the_highlights("the first refresh");
        kindle
    }

    fn assert_mirror_holds_the_highlights(&self, after: &str) {
        for file in HIGHLIGHTS {
            assert!(
                self.mirror.volume().join(file).is_file(),
                "{after}: the mirror lost {file}"
            );
        }
    }
}

/// Gives each object at `paths` a new handle, as a media scan of the device does.
fn rekey(serial: &str, paths: &[&str]) {
    for path in paths {
        assert!(
            hooks::rekey_virtual_object(serial, Path::new(path)).is_some(),
            "{path}"
        );
    }
}

/// A responder that calls `before` before the first list of `at`.
struct Moving<'a> {
    inner: &'a mut MtpResponder,
    at: &'a str,
    before: Option<Box<dyn FnOnce() + Send>>,
}

impl Responder for Moving<'_> {
    fn model(&mut self) -> Option<String> {
        self.inner.model()
    }
    fn space(&mut self) -> Result<Space, MtpError> {
        self.inner.space()
    }
    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError> {
        if folder == self.at
            && let Some(before) = self.before.take()
        {
            before();
        }
        self.inner.list(folder)
    }
    fn forget(&mut self) {
        self.inner.forget();
    }
    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError> {
        self.inner.read(path, size)
    }
    fn read_range(&mut self, path: &str, offset: u64, len: u32) -> Result<Vec<u8>, MtpError> {
        self.inner.read_range(path, offset, len)
    }
    fn reads_parts(&self) -> bool {
        self.inner.reads_parts()
    }
    fn write(&mut self, path: &str, bytes: Vec<u8>, modified: Option<i64>) -> Result<(), MtpError> {
        self.inner.write(path, bytes, modified)
    }
    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        self.inner.delete(path)
    }
    fn busy(&self) -> bool {
        self.inner.busy()
    }
    fn close(&mut self) {
        self.inner.close();
    }
}

/// The device gives new handles between the list of `documents/` and the list of the folder
/// of a book, of that folder alone and of `documents/` too: the refresh finds the folder
/// again, and the mirror keeps the highlights.
#[test]
fn a_refresh_finds_a_folder_whose_handle_changed_during_the_walk() {
    let mut kindle = Kindle::new();
    let (folder, _) = split(band_fixtures::DUNE_ANNOTATIONS);
    for moved in [vec![folder], vec![folder, "documents"]] {
        let serial = kindle.serial.clone();
        let paths = moved.clone();
        let mut moving = Moving {
            inner: &mut kindle.responder,
            at: folder,
            before: Some(Box::new(move || rekey(&serial, &paths))),
        };
        let refreshed = kindle.mirror.refresh(&mut moving);
        assert!(moving.before.is_none(), "the walk lists the folder");
        kindle.assert_mirror_holds_the_highlights(&format!("{moved:?}, {refreshed:?}"));
        refreshed.unwrap();
    }
}

/// A folder that left the device after the list of its parent is not there: the list of the
/// parent, made again, no longer names it.
#[test]
fn a_folder_that_left_after_the_list_of_its_parent_is_not_there() {
    let mut kindle = Kindle::new();
    let (folder, _) = split(band_fixtures::DUNE_ANNOTATIONS);
    kindle.responder.forget();
    kindle.responder.list("documents").unwrap();
    std::fs::remove_dir_all(kindle.device.join(folder)).unwrap();
    hooks::rescan_virtual_device(&kindle.serial).unwrap();
    assert_eq!(
        kindle.responder.list(folder),
        Err(MtpError::NotFound(folder.to_owned()))
    );
    assert!(!kindle.responder.list("documents").unwrap().is_empty());
}

/// The device no longer knows its storage (`InvalidStorageID`) when a refresh lists the
/// root: the refresh stops, and the mirror keeps its files.
#[test]
fn a_refresh_of_a_storage_that_left_stops() {
    let mut kindle = Kindle::new();
    let (_, handle) = hooks::rekey_virtual_object(&kindle.serial, Path::new("documents")).unwrap();
    // The virtual device keeps its storage: the description of one object of the root gives
    // the answer.
    const INVALID_STORAGE_ID: u16 = 0x2008;
    assert!(hooks::force_object_info_error(
        &kindle.serial,
        handle.into(),
        Some(INVALID_STORAGE_ID)
    ));
    let refreshed = kindle.mirror.refresh(&mut kindle.responder);
    kindle.assert_mirror_holds_the_highlights(&format!("{refreshed:?}"));
    assert_eq!(refreshed, Err(MtpError::Busy));
    // The next refresh opens a new session.
    kindle.mirror.refresh(&mut kindle.responder).unwrap();
}

/// A device that shows no storage (the user turned the file transfer off) is busy, not a
/// device without files. The virtual device always has a storage, so the test gives the
/// list.
#[test]
fn a_device_without_a_storage_is_busy() {
    assert_eq!(user_storage(Vec::new()).err(), Some(MtpError::Busy));
}

/// A delete of a file whose handle changed after the list of its folder deletes the file:
/// the write-back takes [`MtpError::NotFound`] as a file that is gone.
#[test]
fn a_delete_finds_a_file_whose_handle_changed() {
    let mut kindle = Kindle::new();
    let file = band_fixtures::DUNE_ANNOTATIONS;
    rekey(&kindle.serial, &[file]);
    let deleted = kindle.responder.delete(file);
    assert!(
        !kindle.device.join(file).exists(),
        "the device keeps the file, and the delete gave {deleted:?}"
    );
    deleted.unwrap();
    assert_eq!(
        kindle.responder.delete(file),
        Err(MtpError::NotFound(file.to_owned()))
    );
}
