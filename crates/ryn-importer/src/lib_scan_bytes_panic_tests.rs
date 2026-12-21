use super::*;

use ryn_fixtures::calibre;

/// The largest power of two, from 2^62 down to 2^40, that the file system gives a sparse
/// file. APFS gives 2^54; ext4 gives at most 2^44.
fn largest_sparse(file: &std::fs::File) -> Option<u32> {
    (40..=62u32).rev().find(|p| file.set_len(1u64 << p).is_ok())
}

/// The most sparse files that a test makes: 1,025 on APFS (2^54 bytes each). ext4 would
/// need 2^20 files of 2^44 bytes to reach the largest number, too many for a test.
const MAX_FILES: i64 = 4096;

/// The standard library, with the EPUB file of Dune made sparse and as large as the file
/// system allows (`size` of the power of two that the file system allows), and as many
/// EPUB files of Dune of that size as `files` asks for that power. Each file is another
/// file: the scan counts each real file once, as the import copies it once. `None` if the
/// file system holds no large sparse file, or if the sum needs more than [`MAX_FILES`].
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
    // The hole takes no room on disk.
    let power = largest_sparse(&file)?;
    if files(power) > MAX_FILES {
        return None;
    }
    file.set_len(size(power)).unwrap();
    // The table of calibre allows one row for each format of a book. A crafted database
    // has no such rule.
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

fn dune_bytes(library: &CalibreLibrary) -> u64 {
    library
        .books()
        .iter()
        .find(|b| b.id == BookId(1))
        .unwrap()
        .bytes
}

#[test]
#[cfg_attr(
    windows,
    ignore = "a file of NTFS has holes only with the sparse flag, which the standard library does not set"
)]
fn files_whose_sizes_sum_over_the_largest_number_count_as_the_largest_size() {
    let dir = tempfile::tempdir().unwrap();
    // 2^(64 - p) + 1 files of 2^p bytes: more than the largest number.
    let Some(source) = library_with_a_huge_dune(dir.path(), |p| 1 << p, |p| (1i64 << (64 - p)) + 1)
    else {
        ryn_test_rules::skip(
            "the file system of the test holds no sparse file large enough for the case",
        );
        return;
    };
    let library = CalibreLibrary::open(&source).unwrap();
    assert_eq!(dune_bytes(&library), u64::MAX);
    assert_eq!(library.bytes(), u64::MAX);
}

#[test]
#[cfg_attr(
    windows,
    ignore = "a file of NTFS has holes only with the sparse flag, which the standard library does not set"
)]
fn a_cover_after_files_that_fill_the_largest_number_counts_as_the_largest_size() {
    let dir = tempfile::tempdir().unwrap();
    // 2^(64 - p) files of 2^p - 1 bytes leave 2^(64 - p) bytes to the largest number: 1 KiB
    // on APFS. The cover of Dune is larger.
    let Some(source) = library_with_a_huge_dune(dir.path(), |p| (1 << p) - 1, |p| 1i64 << (64 - p))
    else {
        ryn_test_rules::skip(
            "the file system of the test holds no sparse file large enough for the case",
        );
        return;
    };
    let library = CalibreLibrary::open(&source).unwrap();
    assert_eq!(dune_bytes(&library), u64::MAX);
    assert_eq!(library.bytes(), u64::MAX);
}

/// Many rows of `data` that name one file count its size once.
#[test]
fn rows_that_name_one_file_count_it_once() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    let before = dune_bytes(&CalibreLibrary::open(&source).unwrap());
    let conn = Connection::open(source.join("metadata.db")).unwrap();
    conn.execute_batch(
        "CREATE TABLE data_copy (id INTEGER PRIMARY KEY, book INTEGER, format TEXT,
             uncompressed_size INTEGER, name TEXT);
         INSERT INTO data_copy SELECT id, book, format, uncompressed_size, name FROM data;
         DROP TABLE data;
         ALTER TABLE data_copy RENAME TO data;
         INSERT INTO data (id, book, format, uncompressed_size, name)
             SELECT id + 1000, book, format, uncompressed_size, name FROM data
             WHERE book = 1 AND format = 'EPUB';",
    )
    .unwrap();
    drop(conn);
    assert_eq!(dune_bytes(&CalibreLibrary::open(&source).unwrap()), before);
}
