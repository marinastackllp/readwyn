use super::*;

#[test]
fn the_device_namespace_of_windows_is_refused_in_both_slashes() {
    for path in [
        r"\\.\PhysicalDrive0",
        "//./pipe/x",
        r"\\?\GLOBALROOT\Device\Harddisk0",
        r"\\?\globalroot\x",
        r"\??\C:\x",
    ] {
        assert!(windows_device_namespace(path), "{path}");
    }
    for path in [
        r"C:\books\a.epub",
        r"\\?\C:\books\a.epub",
        r"\\nas\books\a.epub",
        "/tmp/a.epub",
    ] {
        assert!(!windows_device_namespace(path), "{path}");
    }
}

#[test]
fn a_regular_file_opens_and_a_link_does_not_read_as_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.txt");
    std::fs::write(&file, b"x").unwrap();
    assert!(read_no_wait(&file).unwrap().metadata().unwrap().is_file());
    let mut options = no_follow();
    options.read(true);
    assert!(open(&options, &file).unwrap().metadata().unwrap().is_file());
    #[cfg(unix)]
    {
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert!(open(&options, &link).is_err());
    }
}
