use ryn_kindle::KindleDevice;

#[test]
fn mut_a_device_without_a_collections_file_gives_none() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).unwrap();
    std::fs::create_dir_all(mount.join("system")).unwrap();
    std::fs::write(mount.join("documents/Dune.mobi"), b"not a mobi book").unwrap();
    let device = KindleDevice::at(&mount).unwrap();
    assert_eq!(device.read_collections(), None);
}
