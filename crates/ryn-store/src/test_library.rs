use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use ryn_api::{BookId, BookQuery, SortKey, Timestamp};

use crate::{Event, StepClock, Store, StoreError};

pub(crate) struct Dirs {
    pub root: tempfile::TempDir,
    pub data: PathBuf,
    pub cache: PathBuf,
}

pub(crate) fn dirs() -> Dirs {
    let root = tempfile::tempdir().unwrap();
    Dirs {
        data: root.path().join("data"),
        cache: root.path().join("cache/index.db"),
        root,
    }
}

pub(crate) fn clock() -> Arc<StepClock> {
    StepClock::at(1_000_000, 1000)
}

pub(crate) fn try_open(d: &Dirs) -> Result<Store, StoreError> {
    Store::open(&d.data, &d.cache, clock(), "owner-1")
}

pub(crate) fn open(d: &Dirs) -> Store {
    try_open(d).unwrap()
}

pub(crate) fn added(book: u64, title: &str) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: title.into(),
        authors: vec!["Somebody".into()],
        added_at: Timestamp(book as i64),
    }
}

pub(crate) fn titles(store: &Store) -> Vec<String> {
    let query = BookQuery {
        sort: SortKey::Title,
        ..BookQuery::default()
    };
    let books = store.cache().list_books(&query, store.blobs()).unwrap();
    books.into_iter().map(|b| b.title).collect()
}

pub(crate) fn sealed(rec: &str) -> String {
    let sum = crc32fast::hash(rec.as_bytes());
    format!("{{\"rec\":{rec},\"sum\":\"{sum:08x}\"}}\n")
}

pub(crate) type Files = BTreeMap<PathBuf, (Vec<u8>, SystemTime)>;

pub(crate) fn files(dir: &Path) -> Files {
    let mut files = Files::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.append(&mut self::files(&path));
        } else {
            let modified = fs::metadata(&path).unwrap().modified().unwrap();
            files.insert(path.clone(), (fs::read(&path).unwrap(), modified));
        }
    }
    files
}

/// A write soon after another one can leave the same time, so each file gets an old time first.
pub(crate) fn files_made_old(dir: &Path) -> Files {
    for path in files(dir).into_keys() {
        make_old(&path);
    }
    files(dir)
}

pub(crate) fn make_old(path: &Path) {
    let file = fs::File::options().write(true).open(path).unwrap();
    let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    file.set_modified(old).unwrap();
}
