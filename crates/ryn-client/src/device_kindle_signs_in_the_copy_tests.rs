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

#[test]
fn the_copy_of_a_kindle_on_a_drive_without_a_file_name_has_the_name_of_a_kindle() {
    let base = tempfile::tempdir().unwrap();
    fs::create_dir_all(base.path().join("documents")).unwrap();
    fs::create_dir_all(base.path().join("system/Search Indexes")).unwrap();
    // As `E:\` on Windows.
    let mount = base.path().join("documents/..");
    assert_eq!(mount.file_name(), None);
    let copies = tempfile::tempdir().unwrap();
    let copy = DeviceCopy::make(
        &mount,
        &copies.path().join("Device copies"),
        &copies.path().join("backups"),
    )
    .unwrap();
    assert_eq!(copy.root().file_name(), Some("Kindle".as_ref()));
}

#[test]
fn the_copy_gives_the_highlights_of_a_kf8_book_of_a_classic_kindle() {
    use ryn_fixtures::books::BookSpec;
    use ryn_fixtures::kindle::{KindleBook, write_kindle};

    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("Kindle");
    let dune = BookSpec::new("Dune", "Frank Herbert");
    write_kindle(&mount, &[KindleBook::new("documents/Dune.azw3", dune, 7)]);
    fs::write(mount.join("documents/Dune.han"), b"state").unwrap();
    let clipping = "Dune (Frank Herbert)\r\n- Your Highlight on Location 1-2 | Added on Monday, September 28, 2026 1:03:31 AM\r\n\r\nThe spice.\r\n==========\r\n";
    fs::write(mount.join("documents/My Clippings.txt"), clipping).unwrap();
    let copy = DeviceCopy::make(
        &mount,
        &base.path().join("Device copies"),
        &base.path().join("backups"),
    )
    .unwrap();
    for folder in [mount.as_path(), copy.root()] {
        let device = ryn_kindle::KindleDevice::at(folder).unwrap();
        let texts: Vec<String> = device
            .read_annotations()
            .into_iter()
            .map(|a| a.text)
            .collect();
        assert_eq!(texts, ["The spice."], "{}", folder.display());
    }
}
