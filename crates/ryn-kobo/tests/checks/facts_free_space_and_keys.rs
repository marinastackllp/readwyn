#[cfg(unix)]
use std::ffi::CString;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

#[cfg(unix)]
use ryn_device::facts::space;
use ryn_kobo::KoboDevice;

#[cfg(unix)]
fn statvfs_bytes(path: &std::path::Path) -> (u64, u64) {
    let c_path = CString::new(path.as_os_str().as_bytes()).unwrap();
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `c_path` is a valid C string and `stat` a valid out parameter.
    assert_eq!(unsafe { libc::statvfs(c_path.as_ptr(), &mut stat) }, 0);
    let block = stat.f_frsize as u64;
    (stat.f_bavail as u64 * block, stat.f_blocks as u64 * block)
}

/// Other processes write between the reads, and on ZFS they also move the total. Two equal reads do
/// not prove that nothing changed between them, so a difference is no failure: the test tries
/// again.
#[cfg(unix)]
#[test]
fn mut_space_counts_free_bytes_not_free_blocks() {
    let dir = tempfile::tempdir().unwrap();
    let mut last = None;
    for _ in 0..10_000 {
        let before = statvfs_bytes(dir.path());
        let got = space(dir.path()).expect("a temporary folder has a file system");
        if statvfs_bytes(dir.path()) != before {
            continue;
        }
        if (got.free, got.total) == before {
            return;
        }
        last = Some(((got.free, got.total), before));
    }
    panic!(
        "no try gave (free, total) in bytes equal to statvfs: the last (space, statvfs) was \
         {last:?}"
    );
}

#[test]
fn mut_a_key_with_a_parent_step_or_an_empty_step_names_no_file() {
    let device = KoboDevice {
        mount: PathBuf::from("/Volumes/KOBOeReader"),
        name: "KOBOeReader".into(),
        card: Some(PathBuf::from("/Volumes/CARD")),
    };
    assert_eq!(
        device.file_of("Books/Dune.epub"),
        Some(PathBuf::from("/Volumes/KOBOeReader/Books/Dune.epub"))
    );
    assert_eq!(
        device.file_of("card:Books/Emma.epub"),
        Some(PathBuf::from("/Volumes/CARD/Books/Emma.epub"))
    );
    assert_eq!(device.file_of("Books/../.kobo/KoboReader.sqlite"), None);
    assert_eq!(device.file_of("Books/.."), None);
    assert_eq!(device.file_of("card:Books/../x.epub"), None);
    assert_eq!(device.file_of("Books//Dune.epub"), None);
    assert_eq!(device.file_of("Books/"), None);
}
