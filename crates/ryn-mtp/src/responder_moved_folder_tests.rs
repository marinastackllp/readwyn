use std::path::Path;

use mtp_rs::virtual_device as hooks;
use ryn_fixtures::mtp::{self as band_fixtures, Band};

use super::*;
use crate::Maker;
use crate::mirror::Mirror;

const HIGHLIGHTS: [&str; 2] = [
    band_fixtures::DUNE_ANNOTATIONS,
    "documents/My Clippings.txt",
];

struct Kindle {
    _dir: tempfile::TempDir,
    device: std::path::PathBuf,
    mirror: Mirror,
    responder: MtpResponder,
    serial: String,
}

impl Kindle {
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

fn rekey(serial: &str, paths: &[&str]) {
    for path in paths {
        assert!(
            hooks::rekey_virtual_object(serial, Path::new(path)).is_some(),
            "{path}"
        );
    }
}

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
    fn close(&mut self) -> Result<(), MtpError> {
        self.inner.close()
    }
}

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

#[test]
fn a_refresh_of_a_storage_that_left_stops() {
    let mut kindle = Kindle::new();
    let (_, handle) = hooks::rekey_virtual_object(&kindle.serial, Path::new("documents")).unwrap();
    const INVALID_STORAGE_ID: u16 = 0x2008;
    assert!(hooks::force_object_info_error(
        &kindle.serial,
        handle.into(),
        Some(INVALID_STORAGE_ID)
    ));
    let refreshed = kindle.mirror.refresh(&mut kindle.responder);
    kindle.assert_mirror_holds_the_highlights(&format!("{refreshed:?}"));
    assert_eq!(refreshed, Err(MtpError::Busy));
    kindle.mirror.refresh(&mut kindle.responder).unwrap();
}

#[test]
fn a_file_or_a_folder_that_the_device_does_not_let_readwyn_read_is_not_a_refused_change() {
    let message = |name: &str| format!("The e-reader did not let Readwyn read {name}.");
    let mut kindle = Kindle::new();
    let clippings = "documents/My Clippings.txt";
    let (_, handle) = hooks::rekey_virtual_object(&kindle.serial, Path::new(clippings)).unwrap();
    kindle.responder.forget();
    kindle.responder.list("").unwrap();
    const ACCESS_DENIED: u16 = 0x200F;
    assert!(hooks::force_object_info_error(
        &kindle.serial,
        handle.into(),
        Some(ACCESS_DENIED)
    ));
    let listed = kindle.responder.list("documents").unwrap_err();
    assert_eq!(listed.message("Kindle"), message("documents"));

    let refreshed = kindle.mirror.refresh(&mut kindle.responder);
    kindle.assert_mirror_holds_the_highlights(&format!("{refreshed:?}"));
    let unnamed = ryn_text::text!("mtp-other", device = "Kindle");
    assert_eq!(refreshed.unwrap_err().message("Kindle"), unnamed);

    let answers = [(clippings, message("My Clippings.txt")), ("", unnamed)];
    for (path, expected) in answers {
        let read = kindle
            .responder
            .worker
            .run(Limits::default().call, move |session, deadline| {
                session.reading(deadline, |_| {
                    Err::<(), _>(MtpError::of(mtp_rs::Error::AccessDenied, path))
                })
            });
        assert_eq!(read.unwrap_err().message("Kindle"), expected, "{path:?}");
    }
}

#[test]
fn a_device_without_a_storage_is_not_busy() {
    assert_eq!(user_storage(Vec::new()).err(), Some(MtpError::NoStorage));
}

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
