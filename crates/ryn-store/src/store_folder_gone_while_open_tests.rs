//! The folder of a library goes away while the library opens (`docs/storage.md`, "A folder
//! that is gone"): a log that is gone is no empty log.

use super::*;
use crate::StepClock;

fn clock() -> Arc<dyn Clock> {
    StepClock::at(1_000_000, 1000)
}

/// The cache is new (a cache that the app makes again), and the folder of the library goes
/// away after the open of the cache. The open fails: it does not open the library as a
/// library without books. When the folder comes back, the next open gives the book.
#[test]
fn an_open_whose_folder_goes_away_fails() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let cache = dir.path().join("cache/index.db");
    {
        let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
        store
            .append(vec![crate::Event::BookAdded {
                book: BookId(1),
                title: "Dune".into(),
                authors: vec!["Frank Herbert".into()],
                added_at: Timestamp(5),
            }])
            .unwrap();
    }
    fs::remove_dir_all(dir.path().join("cache")).unwrap();
    let away = dir.path().join("away");
    let (from, to) = (data.clone(), away.clone());
    during_open::set(move || fs::rename(&from, &to).unwrap());
    let error = Store::open(&data, &cache, clock(), "owner-1").err();
    assert!(error.is_some(), "the open gave a library without its log");
    assert!(
        !data.exists(),
        "the open made the folder of the library again"
    );
    fs::rename(&away, &data).unwrap();
    let store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    assert_eq!(store.cache().applied().unwrap(), 1);
}
