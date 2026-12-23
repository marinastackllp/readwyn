use std::path::PathBuf;

use parking_lot::Mutex;
use ryn_api::{FolderUse, PartialBackend};

use super::*;

struct Sandbox(bool);

impl PartialBackend for Sandbox {
    fn sandboxed(&self) -> bool {
        self.0
    }

    fn default_calibre_library(&self) -> PathBuf {
        PathBuf::from("/home/u/Calibre Library")
    }
}

#[test]
fn outside_the_sandbox_the_form_does_not_wait_for_a_folder() {
    let form = import_form(&Sandbox(false));
    assert!(!form.sandboxed);
    assert!(!form.waits_for_folder());
    assert_eq!(form.source_path(), PathBuf::from("/home/u/Calibre Library"));
}

#[test]
fn in_the_sandbox_the_form_waits_for_a_folder() {
    let form = import_form(&Sandbox(true));
    assert!(form.sandboxed);
    assert!(form.waits_for_folder());
    assert_eq!(
        form.default_source,
        PathBuf::from("/home/u/Calibre Library")
    );
}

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
}

#[test]
fn the_calibre_library_of_the_import_gets_read_only_access() {
    let backend = Remembered::default();
    let library = Path::new("/Users/me/Calibre Library");
    choose_import_folder(&backend, library).unwrap();
    assert_eq!(
        *backend.0.lock(),
        vec![(library.to_owned(), FolderUse::Read)]
    );
}
