use std::fs;

use ryn_fixtures::calibre;

use crate::support::import_written;

#[test]
fn a_calibre_book_with_a_mobi_and_an_azw3_file_keeps_both_or_says_so() {
    let stem = "Children of Dune - Frank Herbert";
    let mut files = [Vec::new(), Vec::new()];
    let imported = import_written(|source| {
        calibre::write_standard_library(source);
        let folder = source.join("Frank Herbert/Children of Dune (2)");
        let mobi = fs::read(folder.join(format!("{stem}.mobi"))).unwrap();
        let mut azw3 = mobi.clone();
        azw3.extend_from_slice(b"the AZW3 copy of the book");
        fs::write(folder.join(format!("{stem}.azw3")), &azw3).unwrap();
        ryn_fixtures::sqlite::execute(
            &source.join("metadata.db"),
            &format!(
                "INSERT INTO data (book, format, uncompressed_size, name)
                 VALUES (2, 'AZW3', {}, '{stem}')",
                azw3.len()
            ),
        );
        files = [mobi, azw3];
    });
    let detail = imported.book(2);
    let [mobi, azw3] = files;
    let kept: Vec<Vec<u8>> = detail
        .files
        .iter()
        .filter(|f| f.converted_from.is_none())
        .map(|f| fs::read(&f.path).unwrap())
        .collect();
    for (format, bytes) in [("MOBI", &mobi), ("AZW3", &azw3)] {
        let file_name = format!("{stem}.{}", format.to_lowercase());
        let in_library = kept.iter().any(|k| k == bytes);
        let warned = imported.summary.warnings.iter().any(|w| {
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
            imported.summary.warnings
        );
    }
}
