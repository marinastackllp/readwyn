use super::*;

use super::support::{change, library, scanned};
use ryn_fixtures::calibre;

fn largest_sparse(file: &std::fs::File) -> Option<u32> {
    (40..=62u32).rev().find(|p| file.set_len(1u64 << p).is_ok())
}

/// APFS needs 1,025 files of 2^54 bytes. ext4 would need 2^20 files of 2^44 bytes.
const MAX_FILES: i64 = 4096;

fn library_with_a_huge_dune(
    dir: &Path,
    size: impl Fn(u32) -> u64,
    files: impl Fn(u32) -> i64,
) -> Option<PathBuf> {
    let source = dir.join("Calibre Library");
    calibre::write_standard_library(&source);
    let folder = source.join("Frank Herbert/Dune (1)");
    let epub = folder.join("Dune - Frank Herbert.epub");
    let file = std::fs::OpenOptions::new().write(true).open(&epub).unwrap();
    let power = largest_sparse(&file)?;
    if files(power) > MAX_FILES {
        return None;
    }
    file.set_len(size(power)).unwrap();
    let conn = Connection::open(source.join("metadata.db")).unwrap();
    conn.execute_batch(
        "CREATE TABLE data_copy (id INTEGER PRIMARY KEY, book INTEGER, format TEXT,
             uncompressed_size INTEGER, name TEXT);
         INSERT INTO data_copy SELECT id, book, format, uncompressed_size, name FROM data;
         DROP TABLE data;
         ALTER TABLE data_copy RENAME TO data;",
    )
    .unwrap();
    for copy in 1..files(power) {
        let name = format!("Dune - Frank Herbert {copy}");
        let other = std::fs::File::create(folder.join(format!("{name}.epub"))).unwrap();
        other.set_len(size(power)).unwrap();
        conn.execute(
            "INSERT INTO data (id, book, format, uncompressed_size, name)
             SELECT id + ?1, book, format, uncompressed_size, ?2 FROM data
             WHERE book = 1 AND format = 'EPUB' AND id < 1000",
            rusqlite::params![copy * 1000, name],
        )
        .unwrap();
    }
    Some(source)
}

#[test]
#[cfg_attr(
    windows,
    ignore = "a file of NTFS has holes only with the sparse flag, which the standard library does not set"
)]
fn sizes_whose_sum_is_over_the_largest_number_count_as_the_largest_size() {
    type Case = (&'static str, fn(u32) -> u64, fn(u32) -> i64);
    let cases: [Case; 2] = [
        ("the files", |p| 1 << p, |p| (1i64 << (64 - p)) + 1),
        (
            "the cover after the files",
            |p| (1 << p) - 1,
            |p| 1i64 << (64 - p),
        ),
    ];
    for (what, size, files) in cases {
        let dir = tempfile::tempdir().unwrap();
        let Some(source) = library_with_a_huge_dune(dir.path(), size, files) else {
            ryn_test_rules::skip(
                "the file system of the test holds no sparse file large enough for the case",
            );
            return;
        };
        let library = CalibreLibrary::open(&source).unwrap();
        assert_eq!(scanned(&library, 1).bytes, u64::MAX, "{what}");
        assert_eq!(library.bytes(), u64::MAX, "{what}");
    }
}

#[test]
fn rows_that_name_one_file_count_it_once() {
    let (_dir, source) = library();
    let before = scanned(&CalibreLibrary::open(&source).unwrap(), 1).bytes;
    change(
        &source,
        "CREATE TABLE data_copy (id INTEGER PRIMARY KEY, book INTEGER, format TEXT,
             uncompressed_size INTEGER, name TEXT);
         INSERT INTO data_copy SELECT id, book, format, uncompressed_size, name FROM data;
         DROP TABLE data;
         ALTER TABLE data_copy RENAME TO data;
         INSERT INTO data (id, book, format, uncompressed_size, name)
             SELECT id + 1000, book, format, uncompressed_size, name FROM data
             WHERE book = 1 AND format = 'EPUB';",
    );
    assert_eq!(
        scanned(&CalibreLibrary::open(&source).unwrap(), 1).bytes,
        before
    );
}
