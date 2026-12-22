//! The load of the books of an e-reader while the file manager ejects it
//! (`owner-kindle-eject-on-linux-shows-read-only-alert-any`): the read fails with EACCES, and
//! the probe of the e-reader tells an e-reader that left from a read-only one
//! (`ryn_device::files::device_fault`). Root opens each folder anyway, so the tests check
//! only as another user.

use std::fs;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use ryn_api::fault::Fault;

use crate::DeviceSync;
use crate::test_host::TestDeviceSyncHost;

/// A host with a Kindle in its mount root, and the mount of the Kindle.
fn kindle_host() -> (tempfile::TempDir, TestDeviceSyncHost, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let mut host = ryn_host::TestHost::new();
    host.paths.mount_roots = vec![dir.path().join("media")];
    let mount = host.paths.mount_roots[0].join("Kindle");
    ryn_fixtures::kindle::write_kindle(&mount, &[]);
    (dir, TestDeviceSyncHost::new(host), mount)
}

/// Whether the test runs as the superuser: a new folder belongs to the user of the
/// process.
fn superuser(dir: &tempfile::TempDir) -> bool {
    fs::metadata(dir.path()).unwrap().uid() == 0
}

/// The message of the load of the books of the Kindle at `mount` after `change` changed
/// the mount, and the mode of `folder` before `change` again.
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

/// The moment of the eject of udisks: the folder of the mount is the bare folder that udisks
/// made (`drwx------ root`), so it takes no new file and gives no list. The e-reader left.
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

/// A Kindle that is still there but takes no new file, and whose `documents` does not
/// read: the e-reader gives its list, so it stays read-only.
#[test]
fn a_load_of_a_read_only_kindle_that_gives_its_list_says_read_only() {
    let (dir, host, mount) = kindle_host();
    let documents = mount.join("documents");
    let message = load_after(&host, &mount, &documents, || {
        fs::set_permissions(&documents, fs::Permissions::from_mode(0o000)).unwrap();
        fs::set_permissions(&mount, fs::Permissions::from_mode(0o555)).unwrap();
    });
    if !superuser(&dir) {
        assert_eq!(message, Some(Fault::DeviceReadOnly.message()));
    }
}
