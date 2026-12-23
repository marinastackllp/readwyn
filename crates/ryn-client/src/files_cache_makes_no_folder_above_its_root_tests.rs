use super::*;

#[test]
fn a_cache_whose_cache_root_is_gone_makes_it_again() {
    let base = tempfile::tempdir().unwrap();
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
    let home = base.path().join("home");
    let cache = FileCache::new(home.join(".cache/readwyn/Remote/server/files"));
    let local = cache.local(Path::new("/books/cover.jpg"));

    let error = cache.store(&local, b"cover").unwrap_err();

    assert_eq!(error.message, ryn_api::fault::Fault::FolderGone.message());
    assert!(!home.exists(), "a folder above the cache root was made");
}
