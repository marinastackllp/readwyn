use std::fs;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use ryn_api::fault::Fault;

use crate::DeviceSync;
use crate::test_host::TestDeviceSyncHost;

fn kindle_host() -> (tempfile::TempDir, TestDeviceSyncHost, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let mut host = ryn_host::TestHost::new();
    host.paths.mount_roots = vec![dir.path().join("media")];
    let mount = host.paths.mount_roots[0].join("Kindle");
    ryn_fixtures::kindle::write_kindle(&mount, &[]);
    (dir, TestDeviceSyncHost::new(host), mount)
}

fn superuser(dir: &tempfile::TempDir) -> bool {
    fs::metadata(dir.path()).unwrap().uid() == 0
}

fn load_after(
    host: &TestDeviceSyncHost,
    mount: &Path,
    folder: &Path,
    change: impl FnOnce(),
) -> Option<String> {
    let core = DeviceSync::new(host);
    let device = core.ereader_at(mount).unwrap();
    change();
    let result = core.books_on(&device);
    for folder in [mount, folder] {
        fs::set_permissions(folder, fs::Permissions::from_mode(0o755)).unwrap();
    }
    result.err().map(|e| e.message)
}

#[test]
fn a_load_of_a_kindle_that_udisks_just_unmounted_says_that_it_left() {
    let (dir, host, mount) = kindle_host();
    let message = load_after(&host, &mount, &mount, || {
        fs::set_permissions(&mount, fs::Permissions::from_mode(0o000)).unwrap();
    });
    if !superuser(&dir) {
        assert_eq!(message, Some(Fault::DeviceGone.message()));
    }
}

#[test]
fn a_load_of_a_read_only_kindle_whose_books_do_not_read_says_that_it_does_not_read() {
    let (dir, host, mount) = kindle_host();
    let documents = mount.join("documents");
    let message = load_after(&host, &mount, &documents, || {
        fs::set_permissions(&documents, fs::Permissions::from_mode(0o000)).unwrap();
        fs::set_permissions(&mount, fs::Permissions::from_mode(0o555)).unwrap();
    });
    if !superuser(&dir) {
        assert_eq!(message, Some(Fault::DeviceUnreadable.message()));
    }
}

#[test]
fn a_load_of_a_kindle_whose_calibre_list_does_not_read_says_that_it_does_not_read() {
    let (dir, host, mount) = kindle_host();
    let list = mount.join("metadata.calibre");
    fs::write(&list, b"[]").unwrap();
    let message = load_after(&host, &mount, &mount.join("documents"), || {
        fs::set_permissions(&list, fs::Permissions::from_mode(0o000)).unwrap();
    });
    if !superuser(&dir) {
        assert_eq!(message, Some(Fault::DeviceUnreadable.message()));
    }
}
