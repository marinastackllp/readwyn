//! A PNG page goes into the pages folder without the chunks that the window keeps beside
//! the pixels (`ryn_formats::raster::png_for_window`, `docs/security.md`): the window
//! inflates the colour profile of a PNG and keeps each of its text chunks.

use std::io::Write;

use super::*;

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&[0; 4]);
}

/// A PNG of 16 x 24 pixels of RGBA: its header, the chunks `extra`, and its end.
fn png(extra: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend(16u32.to_be_bytes());
    header.extend(24u32.to_be_bytes());
    header.extend([8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);
    for (kind, data) in extra {
        chunk(&mut out, kind, data);
    }
    chunk(&mut out, b"IEND", &[]);
    out
}

#[test]
fn sec_a_png_page_with_a_colour_profile_is_kept_without_it() {
    let dir = tempfile::tempdir().unwrap();
    let cbz = dir.path().join("profile.cbz");
    let profile: &[u8] = b"zoo profile\0\0\x78\x9c\x03\x00\x00\x00\x00\x01";
    {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&cbz).unwrap());
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        zip.start_file("001.png", stored).unwrap();
        zip.write_all(&png(&[(b"iCCP", profile)])).unwrap();
        zip.start_file("002.png", stored).unwrap();
        zip.write_all(&png(&[(b"tEXt", b"Comment\0zoo".as_slice())]))
            .unwrap();
        zip.finish().unwrap();
    }
    let scan = ryn_formats::comic::scan(&cbz, Format::Cbz).unwrap();
    let table = ComicTable::of(&scan);
    let archive = Mutex::new(ZipPages::open(&cbz).unwrap());
    let folder = dir.path().join("pages");
    let first = extract_page(&table, &archive, &folder, 0).unwrap();
    assert_eq!(std::fs::read(first).unwrap(), png(&[]));
    // A page that the window decodes as it is keeps its bytes.
    let second = extract_page(&table, &archive, &folder, 1).unwrap();
    assert_eq!(
        std::fs::read(second).unwrap(),
        png(&[(b"tEXt", b"Comment\0zoo".as_slice())])
    );
}
