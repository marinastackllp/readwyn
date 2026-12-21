//! The size of a library folder stays in a `u64`: a file system can report files whose
//! sizes add up to more (sparse files, a network volume).

use super::*;

/// The largest size, from 2^62 down to 2^40, that the file system gives the sparse file.
fn largest_sparse(file: &fs::File) -> Option<u64> {
    (40..=62)
        .rev()
        .map(|p| 1u64 << p)
        .find(|size| file.set_len(*size).is_ok())
}

#[test]
#[cfg_attr(
    windows,
    ignore = "a file of NTFS has holes only with the sparse flag, which the standard library does not set"
)]
fn the_size_of_a_folder_of_huge_files_stops_at_the_largest_size() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("0");
    let file = fs::File::create(&first).unwrap();
    // A file system without large sparse files cannot hold the case: the test has nothing
    // to check there.
    let Some(size) = largest_sparse(&file) else {
        ryn_test_rules::skip(
            "the file system of the test holds no sparse file of 2^40 bytes or more",
        );
        return;
    };
    // Each hard link counts as one more file of the same size. APFS takes 2^54 bytes:
    // 1,024 files of that size are 2^64 bytes.
    let count = u64::MAX / size + 1;
    if count > 4096 {
        ryn_test_rules::skip(
            "the case needs more than 4,096 sparse files on the file system of the test",
        );
        return;
    }
    for i in 1..count {
        if fs::hard_link(&first, dir.path().join(i.to_string())).is_err() {
            ryn_test_rules::skip("the file system of the test makes no hard link");
            return;
        }
    }
    assert_eq!(folder_size(dir.path()), u64::MAX);
}
