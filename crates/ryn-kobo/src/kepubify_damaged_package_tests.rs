use super::*;
use ryn_fixtures::books::{BookSpec, epub};

/// The fixture book with each entry stored, and with one changed byte in the data of `damaged`.
fn damaged_book(dir: &Path, damaged: &str) -> std::path::PathBuf {
    let book = epub(&BookSpec::new("Piranesi", "Susanna Clarke"));
    let mut source = zip::ZipArchive::new(Cursor::new(book)).unwrap();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut data = Vec::new();
    for index in 0..source.len() {
        let mut entry = source.by_index(index).unwrap();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        zip.start_file(entry.name(), stored).unwrap();
        zip.write_all(&bytes).unwrap();
        if entry.name() == damaged {
            data = bytes;
        }
    }
    let mut bytes = zip.finish().unwrap().into_inner();
    assert!(!data.is_empty(), "the book has no {damaged}");
    let at = bytes.windows(data.len()).position(|w| w == data).unwrap();
    bytes[at + data.len() - 1] ^= 0x01;
    let path = dir.join("damaged.epub");
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn a_book_whose_container_or_package_file_is_damaged_does_not_go_to_the_device() {
    let dir = tempfile::tempdir().unwrap();
    let details = PackageDetails {
        title: "Piranesi".into(),
        ..PackageDetails::default()
    };
    for damaged in ["META-INF/container.xml", "OEBPS/content.opf"] {
        let path = damaged_book(dir.path(), damaged);
        for kepub in [true, false] {
            let error = device_book(&path, kepub, &details).map(|bytes| bytes.len());
            assert_eq!(
                error,
                Err(ryn_text::text!("core-file-does-not-read").to_owned()),
                "{damaged}"
            );
        }
        assert!(convert(&path).is_err(), "{damaged}");
    }
    let path = damaged_book(dir.path(), "OEBPS/text/chapter1.xhtml");
    assert!(device_book(&path, true, &details).is_ok());
}
