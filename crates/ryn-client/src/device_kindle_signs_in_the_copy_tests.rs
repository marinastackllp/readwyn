use super::*;

#[test]
fn the_copy_of_a_kindle_with_only_the_search_index_is_a_kindle() {
    let base = tempfile::tempdir().unwrap();
    // Windows gives no name: the root of a drive has none.
    let mount = base.path().join("E");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system/Search Indexes")).unwrap();
    assert!(ryn_kindle::is_kindle(&mount));
    let copy = DeviceCopy::make(
        &mount,
        &base.path().join("Device copies"),
        &base.path().join("backups"),
    )
    .unwrap();
    assert!(ryn_kindle::is_kindle(copy.root()));
}
