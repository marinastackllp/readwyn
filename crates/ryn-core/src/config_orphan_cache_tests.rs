//! The start removes the cache folder of a library that the list of libraries does not name
//! (`docs/storage.md`, "SQLite cache").

use super::*;

#[test]
fn the_cache_of_a_library_that_the_list_does_not_name_goes() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    let kept = "0123456789abcdef0123456789abcdef";
    let orphan = "fedcba9876543210fedcba9876543210";
    for name in [kept, orphan, "Remote", "opened-files"] {
        fs::create_dir_all(paths.cache_root.join(name)).unwrap();
        fs::write(paths.cache_root.join(name).join("index.db"), b"x").unwrap();
    }
    // A file with the name of an ID is no cache folder: it stays.
    let file_id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    fs::write(paths.cache_root.join(file_id), b"x").unwrap();
    let registry = Registry {
        libraries: vec![LibraryInfo {
            id: LibraryId(kept.into()),
            name: "Shelf".into(),
            data_folder: home.path().join("Shelf"),
        }],
        ..Registry::default()
    };
    sweep_orphan_caches(&paths, &registry);
    assert!(paths.cache_root.join(kept).is_dir());
    assert!(!paths.cache_root.join(orphan).exists());
    assert!(paths.cache_root.join("Remote").is_dir());
    assert!(paths.cache_root.join("opened-files").is_dir());
    assert!(paths.cache_root.join(file_id).is_file());
}

#[test]
fn a_missing_cache_root_is_no_error() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    sweep_orphan_caches(&paths, &Registry::default());
    assert!(!paths.cache_root.exists());
}

/// An entry of the list that does not read names its library: the cache of that library
/// stays, because a newer version of the app opens it again.
#[test]
fn the_cache_of_a_library_that_does_not_read_stays() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    let unread = "0123456789abcdef0123456789abcdef";
    fs::create_dir_all(paths.cache_root.join(unread)).unwrap();
    fs::create_dir_all(paths.registry_file().parent().unwrap()).unwrap();
    let list = format!(r#"{{"libraries": [{{"id": "{unread}", "name": "Shelf"}}]}}"#);
    fs::write(paths.registry_file(), list).unwrap();
    let registry = Registry::load(&paths).unwrap();
    assert!(registry.libraries.is_empty());
    sweep_orphan_caches(&paths, &registry);
    assert!(paths.cache_root.join(unread).is_dir());
}
