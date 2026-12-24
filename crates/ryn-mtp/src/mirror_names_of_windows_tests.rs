use super::*;

/// The path on the device, and the path on the disk of the test: Windows cannot hold the names of
/// the device.
const NAMES: [(&str, &str); 3] = [
    ("documents/King Jr.", "documents/King Jr-"),
    ("documents/NUL.mobi", "documents/NUL-.mobi"),
    ("documents/What If?.mobi", "documents/What If-.mobi"),
];

const IN_THE_FOLDER: &str = "documents/King Jr./Dream.mobi";

fn stored(path: &str) -> String {
    NAMES
        .iter()
        .find_map(|(name, stored)| Some(format!("{stored}{}", path.strip_prefix(name)?)))
        .unwrap_or_else(|| path.to_owned())
}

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
    fn close(&mut self) -> Result<(), MtpError> {
        self.inner.close()
    }
}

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

fn without_the_names_that_windows_changes(dir: &Path) -> std::io::Result<Vec<(String, Found)>> {
    let mut found = read_folder(dir)?;
    found.retain(|(name, _)| !name.ends_with('.') && name != "NUL.mobi");
    Ok(found)
}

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
