use std::fs;
use std::sync::Arc;

use ryn_api::BookId;
use ryn_fixtures::calibre;
use ryn_store::{Store, SystemClock};

#[test]
fn a_calibre_book_with_a_mobi_and_an_azw3_file_keeps_both_or_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    let folder = source.join("Frank Herbert/Children of Dune (2)");
    let stem = "Children of Dune - Frank Herbert";
    let mobi = fs::read(folder.join(format!("{stem}.mobi"))).unwrap();
    let mut azw3 = mobi.clone();
    azw3.extend_from_slice(b"the AZW3 copy of the book");
    fs::write(folder.join(format!("{stem}.azw3")), &azw3).unwrap();
    {
        let conn = rusqlite::Connection::open(source.join("metadata.db")).unwrap();
        conn.execute(
            "INSERT INTO data (book, format, uncompressed_size, name) VALUES (2, 'AZW3', ?1, ?2)",
            rusqlite::params![azw3.len() as i64, stem],
        )
        .unwrap();
    }

    let mut store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    let report = ryn_importer::import_library(&source, &mut store).unwrap();

    let detail = store
        .cache()
        .book(BookId(2), store.blobs())
        .unwrap()
        .expect("book 2 was imported");
    let kept: Vec<Vec<u8>> = detail
        .files
        .iter()
        .filter(|f| f.converted_from.is_none())
        .map(|f| fs::read(&f.path).unwrap())
        .collect();
    for (format, bytes) in [("MOBI", &mobi), ("AZW3", &azw3)] {
        let file_name = format!("{stem}.{}", format.to_lowercase());
        let in_library = kept.iter().any(|k| k == bytes);
        let warned = report.warnings.iter().any(|w| {
            w.contains("Children of Dune") && (w.contains(&file_name) || w.contains(format))
        });
        assert!(
            in_library || warned,
            "the {format} file of \"Children of Dune\" is not in the library, and no warning \
             names it: the import lost it silently. Files kept: {:?}. Warnings: {:?}",
            detail
                .files
                .iter()
                .map(|f| f.original_name.clone())
                .collect::<Vec<_>>(),
            report.warnings
        );
    }
}
