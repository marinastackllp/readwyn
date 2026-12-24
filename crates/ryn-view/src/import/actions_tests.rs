use std::path::PathBuf;

use parking_lot::Mutex;
use ryn_api::{ApiError, CalibreBook, FolderUse, LibraryStats, PartialBackend};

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

struct GoneFolder;

impl PartialBackend for GoneFolder {
    fn library_stats(&self, _: &LibraryId) -> ApiResult<LibraryStats> {
        Err(ApiError::other("The folder is gone."))
    }
}

#[test]
fn a_library_whose_books_cannot_be_counted_is_compared_before_the_import() {
    let home = LibraryInfo {
        id: LibraryId("home".into()),
        name: "Home".into(),
        data_folder: PathBuf::from("/Volumes/Shelf/Home"),
    };
    let scan = CalibreScan {
        source: PathBuf::from("/calibre"),
        books: 1,
        bytes: 0,
        seconds: 1,
        list: vec![CalibreBook {
            id: ryn_api::BookId(7),
            title: "Dune".into(),
            authors: vec!["Frank Herbert".into()],
            language: None,
            identifiers: Default::default(),
            series: None,
            comic: false,
            uuid: None,
            seconds: 1.0,
        }],
    };
    let mut form = ImportForm::new(false);
    form.begin_scan(None);
    form.apply_scan(Ok(scan), None);
    form.apply_libraries(count_libraries(&GoneFolder, vec![home.clone()]).unwrap());

    let compare = form.choose_library(Some(home.id));
    assert_eq!(
        form.start_request(""),
        None,
        "the import would add a second copy of each book"
    );
    let compare = compare.expect("the books are compared");
    form.apply_compare(compare.asked, Ok(vec![true]));
    assert_eq!(form.taken(), (0, 0), "the library has the book");
}
