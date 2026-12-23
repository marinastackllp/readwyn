//! A name of the device that Windows changes or refuses. The storage of the device is ext4,
//! so a folder `King Jr.` or a book `What If?.mobi` of a Mac or a Linux computer is there.

use super::*;

/// The books of the device, by their paths on the device and by the paths in the folder of
/// the test device: Windows, where the tests also run, cannot hold the names of the device.
const NAMES: [(&str, &str); 3] = [
    ("documents/King Jr.", "documents/King Jr-"),
    ("documents/NUL.mobi", "documents/NUL-.mobi"),
    ("documents/What If?.mobi", "documents/What If-.mobi"),
];

const IN_THE_FOLDER: &str = "documents/King Jr./Dream.mobi";

/// The path in the folder of the test device of the path `path` of the device.
fn stored(path: &str) -> String {
    NAMES
        .iter()
        .find_map(|(name, stored)| Some(format!("{stored}{}", path.strip_prefix(name)?)))
        .unwrap_or_else(|| path.to_owned())
}

/// The device with the names of [`NAMES`]. It keeps the paths that a delete names, and
/// deletes nothing.
struct NamesOfLinux<'a> {
    inner: &'a mut dyn Responder,
    deleted: Vec<String>,
}

impl Responder for NamesOfLinux<'_> {
    fn model(&mut self) -> Option<String> {
        self.inner.model()
    }
    fn space(&mut self) -> Result<ryn_device::facts::Space, MtpError> {
        self.inner.space()
    }
    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError> {
        let mut entries = self.inner.list(&stored(folder))?;
        for entry in &mut entries {
            let path = format!("{folder}/{}", entry.name);
            if let Some((name, _)) = NAMES.iter().find(|(_, stored)| *stored == path) {
                entry.name = split(name).1.to_owned();
            }
        }
        Ok(entries)
    }
    fn forget(&mut self) {
        self.inner.forget();
    }
    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError> {
        self.inner.read(&stored(path), size)
    }
    fn read_range(&mut self, path: &str, offset: u64, len: u32) -> Result<Vec<u8>, MtpError> {
        self.inner.read_range(&stored(path), offset, len)
    }
    fn reads_parts(&self) -> bool {
        self.inner.reads_parts()
    }
    fn write(&mut self, path: &str, bytes: Vec<u8>, modified: Option<i64>) -> Result<(), MtpError> {
        self.inner.write(&stored(path), bytes, modified)
    }
    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        self.deleted.push(path.to_owned());
        Ok(())
    }
    fn busy(&self) -> bool {
        self.inner.busy()
    }
    fn close(&mut self) {
        self.inner.close();
    }
}

/// A Kindle with a book at each path of [`NAMES`].
fn kindle() -> Setup {
    let s = setup(Band::Kindle5_17_1, true);
    let book = s.device.join(band_fixtures::OTHER_PATH);
    for path in [IN_THE_FOLDER, NAMES[1].0, NAMES[2].0] {
        let file = s.device.join(stored(path));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::copy(&book, file).unwrap();
    }
    assert!(s.bus.rescan(7));
    s
}

/// A folder of the mirror as Windows holds it after a refresh. Windows drops the period at
/// the end of `King Jr.`, so the refresh removes the folder `King Jr`, which is no folder of
/// the device. A write to `NUL.mobi` goes to the null device and makes no file.
fn without_the_names_that_windows_changes(dir: &Path) -> std::io::Result<Vec<(String, Found)>> {
    let mut found = read_folder(dir)?;
    found.retain(|(name, _)| !name.ends_with('.') && name != "NUL.mobi");
    Ok(found)
}

/// A preview of a sync refreshes the mirror and writes it back. On Windows the mirror took
/// the books, the write-back did not find their names in the folder of the mirror, took them
/// as removed books, and deleted them from the device without a backup.
#[test]
fn a_write_back_on_windows_deletes_no_book_whose_name_windows_changes() {
    let mut s = kindle();
    s.mirror.read_folder = without_the_names_that_windows_changes;
    let _windows = crate::select::names_of_windows::on_this_thread();
    let mut device = NamesOfLinux {
        inner: &mut s.responder,
        deleted: Vec::new(),
    };
    s.mirror.refresh(&mut device).unwrap();
    let report = s.mirror.write_back(&mut device, &s.backups).unwrap();
    assert_eq!(device.deleted, Vec::<String>::new());
    assert_eq!(report, WriteReport::default());
    assert_eq!(s.mirror.left_out(), NAMES.map(|(name, _)| name));
    assert!(s.mirror.partial(band_fixtures::OTHER_PATH));
}

/// macOS and Linux hold these names as they are, so the books stay in the sync there.
#[cfg(not(windows))]
#[test]
fn a_mirror_on_macos_and_linux_holds_the_names_that_windows_changes() {
    let mut s = kindle();
    let mut device = NamesOfLinux {
        inner: &mut s.responder,
        deleted: Vec::new(),
    };
    s.mirror.refresh(&mut device).unwrap();
    let report = s.mirror.write_back(&mut device, &s.backups).unwrap();
    assert_eq!(device.deleted, Vec::<String>::new());
    assert_eq!(report, WriteReport::default());
    assert_eq!(s.mirror.left_out(), Vec::<String>::new());
    for path in [IN_THE_FOLDER, NAMES[1].0, NAMES[2].0] {
        assert!(s.mirror.volume().join(path).is_file(), "{path}");
    }
}
