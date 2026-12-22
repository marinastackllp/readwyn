use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use ryn_api::{ApiResult, DeviceInfo, FolderUse, PartialBackend};

use super::*;

/// A backend in the App Sandbox that keeps each folder that the app remembers, with the
/// access that the app asks for.
#[derive(Default)]
struct Remembered(Mutex<Vec<(PathBuf, FolderUse)>>);

impl PartialBackend for Remembered {
    fn sandboxed(&self) -> bool {
        true
    }

    fn remember_folder(&self, folder: &Path, with: FolderUse) -> ApiResult<()> {
        self.0.lock().push((folder.to_owned(), with));
        Ok(())
    }

    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        Ok(Vec::new())
    }
}

/// The sync writes books and its files to an e-reader, so the app keeps a read-write
/// bookmark of the volume.
#[test]
fn an_e_reader_gets_read_write_access() {
    let backend = Remembered::default();
    let volume = Path::new("/Volumes/READER");
    choose_device_access(&backend, volume, volume).unwrap();
    assert_eq!(
        *backend.0.lock(),
        vec![(volume.to_owned(), FolderUse::ReadWrite)]
    );
}
