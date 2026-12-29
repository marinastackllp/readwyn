use std::io::Write;

use crate::common::write_temp;
use ryn_api::Format;
use ryn_formats::detect_format;

fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, bytes) in entries {
        zip.start_file(*name, stored).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn a_package_file_beside_comic_info_and_pages_is_a_comic() {
    let bytes = zip_of(&[
        (
            "ComicInfo.xml",
            b"<ComicInfo><Title>Zoo Comic</Title></ComicInfo>",
        ),
        ("001.jpg", b"page"),
        ("metadata.opf", b"<package/>"),
    ]);
    let (_d, path) = write_temp("Stray Package.cbz", &bytes);
    assert_eq!(detect_format(&path), Some(Format::Cbz));
    let bytes = zip_of(&[("001.jpg", b"page"), ("metadata.opf", b"<package/>")]);
    let (_d, path) = write_temp("book.zip", &bytes);
    assert_eq!(detect_format(&path), Some(Format::Oeb));
}

#[test]
fn a_zip_with_bookmobi_at_offset_60_is_no_mobi_book() {
    for (kind, file, format) in [
        ("jpg", "Palm Shadow.cbz", Format::Cbz),
        ("txt", "Palm Shadow.oeb", Format::Oeb),
    ] {
        let name = format!("{}BOOKMOBI-cover.{kind}", "a".repeat(30));
        let bytes = zip_of(&[(name.as_str(), b"page"), ("chap01.htm", b"<p>One.</p>")]);
        assert_eq!(&bytes[60..68], b"BOOKMOBI");
        let (_d, path) = write_temp(file, &bytes);
        assert_eq!(detect_format(&path), Some(format), "{file}");
    }
}

#[test]
fn a_zip_with_a_pdf_signature_in_a_name_is_a_comic() {
    let bytes = zip_of(&[("%PDF-1.7.jpg", b"page")]);
    let (_d, path) = write_temp("comic.cbz", &bytes);
    assert_eq!(detect_format(&path), Some(Format::Cbz));
}
