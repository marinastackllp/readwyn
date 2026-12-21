//! Two entries of one name, for example two package files: the first one counts.

use std::io::{Cursor, Read, Write};

use super::*;

/// A ZIP archive of the entries, deflated. The names of `rename` (an entry name, and the
/// name of the same length that it gets) change after the archive is written, in the local
/// headers and in the central directory, so that two entries can have one name.
fn zip_with_names(entries: &[(&str, &[u8])], rename: (&str, &str)) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    for (name, data) in entries {
        zip.start_file(*name, options).unwrap();
        zip.write_all(data).unwrap();
    }
    let mut bytes = zip.finish().unwrap().into_inner();
    let (from, to) = (rename.0.as_bytes(), rename.1.as_bytes());
    assert_eq!(from.len(), to.len());
    let mut at = 0;
    while !from.is_empty()
        && let Some(found) = bytes[at..].windows(from.len()).position(|w| w == from)
    {
        let start = at + found;
        bytes[start..start + to.len()].copy_from_slice(to);
        at = start + to.len();
    }
    bytes
}

fn read(archive: &mut ZipArchive<FirstEntries<Cursor<Vec<u8>>>>, name: &str) -> String {
    let mut text = String::new();
    archive
        .by_name(name)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    text
}

#[test]
fn the_first_entry_of_a_name_counts() {
    let bytes = zip_with_names(
        &[
            ("mimetype", b"application/epub+zip"),
            ("OEBPS/content.opf", b"<title>Honest Title</title>"),
            (
                "OEBPS/content.zzz",
                b"<title>Other Title, a longer text</title>",
            ),
            ("OEBPS/a.xhtml", b"The honest chapter."),
        ],
        ("OEBPS/content.zzz", "OEBPS/content.opf"),
    );
    // The cause: the `zip` crate alone gives the data of the last entry of the name.
    let mut plain = ZipArchive::new(Cursor::new(bytes.clone())).unwrap();
    let mut text = String::new();
    plain
        .by_name("OEBPS/content.opf")
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    assert!(text.contains("Other Title"), "{text}");

    let mut archive = open_zip(Cursor::new(bytes)).unwrap();
    assert_eq!(archive.len(), 3);
    assert_eq!(
        read(&mut archive, "OEBPS/content.opf"),
        "<title>Honest Title</title>"
    );
    assert_eq!(read(&mut archive, "OEBPS/a.xhtml"), "The honest chapter.");
    // Each index gives the same data as its name.
    let index = archive.index_for_name("OEBPS/content.opf").unwrap();
    let mut text = String::new();
    archive
        .by_index(index)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    assert_eq!(text, "<title>Honest Title</title>");
}

#[test]
fn an_archive_without_repeated_names_reads_as_before() {
    let bytes = zip_with_names(&[("a.txt", b"one"), ("b.txt", b"two")], ("", ""));
    let mut archive = open_zip(Cursor::new(bytes)).unwrap();
    assert_eq!(archive.len(), 2);
    assert_eq!(read(&mut archive, "a.txt"), "one");
    assert_eq!(read(&mut archive, "b.txt"), "two");
}

#[test]
fn a_read_across_a_patch_gives_the_replaced_bytes() {
    let mut source = FirstEntries::new(Cursor::new(b"0123456789".to_vec()));
    source.patches = vec![(2, b"ab".to_vec()), (6, b"xyz".to_vec())];
    let mut out = [0u8; 4];
    source.read_exact(&mut out).unwrap();
    assert_eq!(&out, b"01ab");
    let mut rest = Vec::new();
    source.read_to_end(&mut rest).unwrap();
    assert_eq!(rest, b"45xyz9");
    source.seek(SeekFrom::Start(7)).unwrap();
    let mut tail = Vec::new();
    source.read_to_end(&mut tail).unwrap();
    assert_eq!(tail, b"yz9");
}
