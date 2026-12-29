use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::{BookDetail, BookId};
use ryn_fixtures::calibre::{self, CalibreBook, CustomColumn};
use ryn_importer::ImportSummary;
use ryn_store::{Store, SystemClock};

pub struct Imported {
    _dir: tempfile::TempDir,
    pub source: PathBuf,
    pub store: Store,
    pub summary: ImportSummary,
}

impl Imported {
    pub fn book(&self, id: u64) -> BookDetail {
        self.store
            .cache()
            .book(BookId(id), self.store.blobs())
            .unwrap()
            .unwrap_or_else(|| panic!("book {id} was not imported"))
    }
}

pub fn import() -> Imported {
    import_written(|source| {
        calibre::write_standard_library(source);
    })
}

pub fn import_with(
    columns: Vec<CustomColumn>,
    change: impl FnOnce(&mut Vec<CalibreBook>),
) -> Imported {
    import_written(|source| {
        let mut all = calibre::standard_columns();
        all.extend(columns);
        let mut books = calibre::standard_books();
        change(&mut books);
        calibre::write_library(source, &all, &books);
    })
}

pub fn import_written(write: impl FnOnce(&Path)) -> Imported {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    write(&source);
    let mut store = open_store(dir.path());
    let summary = ryn_importer::import_library(&source, &mut store).unwrap();
    Imported {
        _dir: dir,
        source,
        store,
        summary,
    }
}

pub fn open_store(dir: &Path) -> Store {
    Store::open(
        &dir.join("data"),
        &dir.join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap()
}

pub fn pubdates_in_zone(zone: &str, dates: &[(i64, &str)]) -> Vec<Option<String>> {
    // SAFETY: the test has a process of its own, and no other thread reads the environment while
    // it changes.
    unsafe { std::env::set_var("TZ", zone) };
    let imported = import_with(Vec::new(), |books| {
        for (id, date) in dates {
            books.iter_mut().find(|b| b.id == *id).unwrap().pubdate = (*date).to_owned();
        }
    });
    dates
        .iter()
        .map(|(id, _)| imported.book(*id as u64).pubdate)
        .collect()
}
