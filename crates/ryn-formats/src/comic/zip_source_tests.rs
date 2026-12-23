use std::io::{Cursor, Write};

use super::*;

fn zip_of(names: &[&str]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for name in names {
        zip.start_file(*name, stored).unwrap();
        zip.write_all(name.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn file_of(bytes: &[u8]) -> tempfile::NamedTempFile {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(bytes).unwrap();
    file.flush().unwrap();
    file
}

fn names(archive: &zip::ZipArchive<ZipSource>) -> Vec<String> {
    archive.file_names().map(str::to_owned).collect()
}

#[test]
fn an_end_record_with_an_offset_past_the_end_opens_at_the_true_offset() {
    let mut bytes = zip_of(&["001.jpg", "002.jpg"]);
    let end = bytes.len() - 22;
    bytes[end + 16..end + 20].copy_from_slice(&0xFFFF_FF00u32.to_le_bytes());
    let file = file_of(&bytes);
    assert!(zip::ZipArchive::new(File::open(file.path()).unwrap()).is_err());

    let mut archive = open_archive(file.path()).unwrap();
    let mut found = names(&archive);
    found.sort();
    assert_eq!(found, ["001.jpg", "002.jpg"]);
    let mut text = String::new();
    archive
        .by_name("002.jpg")
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    assert_eq!(text, "002.jpg");
}

#[test]
fn an_end_record_that_counts_65535_entries_opens_with_the_true_count() {
    let mut bytes = zip_of(&["001.jpg", "002.jpg", "003.jpg"]);
    let end = bytes.len() - 22;
    bytes[end + 8..end + 12].copy_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);
    let file = file_of(&bytes);
    let archive = open_archive(file.path()).unwrap();
    assert_eq!(archive.len(), 3);
}

#[test]
fn a_directory_that_does_not_end_at_the_end_record_is_not_repaired() {
    let mut bytes = zip_of(&["001.jpg", "002.jpg"]);
    let end = bytes.len() - 22;
    bytes[end + 16..end + 20].copy_from_slice(&0xFFFF_FF00u32.to_le_bytes());
    let size = u32::from_le_bytes(bytes[end + 12..end + 16].try_into().unwrap());
    bytes[end + 12..end + 16].copy_from_slice(&(size - 1).to_le_bytes());
    let file = file_of(&bytes);
    let error = open_archive(file.path()).err().unwrap();
    assert!(matches!(error, FormatError::Malformed(_)), "{error:?}");
}

#[test]
fn a_whole_archive_opens_without_a_repair() {
    let file = file_of(&zip_of(&["a.jpg"]));
    let archive = open_archive(file.path()).unwrap();
    assert!(archive.len() == 1);
}

#[test]
fn an_offset_that_no_file_can_have_is_damage_and_no_disk_error() {
    let file = file_of(&zip_of(&["a.jpg"]));
    let mut source = ZipSource::new(File::open(file.path()).unwrap(), None);
    let error = source.seek(SeekFrom::Start(u64::MAX)).unwrap_err();
    assert_eq!(error.raw_os_error(), None);
}
