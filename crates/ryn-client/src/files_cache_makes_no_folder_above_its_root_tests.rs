//! The file cache of the server of another Mac makes its missing folders up to the cache
//! root, but never a folder above the cache root: the home of the user (`docs/storage.md`,
//! "A folder that is gone").

use super::*;

#[test]
fn a_cache_whose_cache_root_is_gone_makes_it_again() {
    let base = tempfile::tempdir().unwrap();
    // The cache root `readwyn` went away; the folder above it is there.
    let dir = base.path().join(".cache/readwyn/Remote/server/files");
    fs::create_dir(base.path().join(".cache")).unwrap();
    let cache = FileCache::new(dir);
    let local = cache.local(Path::new("/books/cover.jpg"));

    cache.store(&local, b"cover").unwrap();

    assert_eq!(fs::read(&local).unwrap(), b"cover");
}

#[test]
fn a_cache_never_makes_a_folder_above_the_cache_root() {
    let base = tempfile::tempdir().unwrap();
    // The home of the user is gone: the folder above the cache root.
    let home = base.path().join("home");
    let cache = FileCache::new(home.join(".cache/readwyn/Remote/server/files"));
    let local = cache.local(Path::new("/books/cover.jpg"));

    let error = cache.store(&local, b"cover").unwrap_err();

    assert_eq!(error.message, ryn_api::fault::Fault::FolderGone.message());
    assert!(!home.exists(), "a folder above the cache root was made");
}
