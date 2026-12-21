#[cfg(unix)]
use std::ffi::CString;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

#[cfg(unix)]
use ryn_device::facts::space;
use ryn_kobo::KoboDevice;

/// The free space for this user and the total space of the volume of `path`, in bytes, as
/// `statvfs` gives them.
#[cfg(unix)]
fn statvfs_bytes(path: &std::path::Path) -> (u64, u64) {
    let c_path = CString::new(path.as_os_str().as_bytes()).unwrap();
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `c_path` is a valid C string and `stat` a valid out parameter.
    assert_eq!(unsafe { libc::statvfs(c_path.as_ptr(), &mut stat) }, 0);
    let block = stat.f_frsize as u64;
    (stat.f_bavail as u64 * block, stat.f_blocks as u64 * block)
}

/// `space` gives the bytes of `f_bavail` and of `f_blocks`, exactly. Other processes write
/// between two reads, and ZFS moves the total too: it gives a dataset the size of its used
/// and its available space, so a write of another dataset of the pool changes both (a work
/// container of the build server). So the test reads `statvfs` before and after `space`,
/// and passes when `space` equals both reads. Two equal reads do not prove that nothing
/// changed between them: on 2026-12-18, under 8 writers of large files in the same
/// container, the space dropped by 128 KiB and came back between the two reads. So a
/// difference is not a failure either: the test tries again, and fails only if no try of
/// 10,000 gave an equal value. A correct `space` equals its reads at the first quiet try.
/// A count of blocks in place of bytes, or the two values swapped, never equals them, and
/// `f_bfree` in place of `f_bavail` neither on a file system that keeps blocks for root
/// (ext4; ZFS gives the two the same value).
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
