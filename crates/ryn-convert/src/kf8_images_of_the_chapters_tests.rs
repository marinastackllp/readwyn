use super::*;
use crate::indx::tests::{TestEntry, index_records};
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

fn png() -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2, 2)
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("a PNG image");
    out.into_inner()
}

/// The chapter of a KF8 book of one part `part`, whose resource 1 is a PNG image.
fn chapter_of(part: &[u8]) -> String {
    let skeleton: TestEntry<'_> = ("", vec![(1, vec![0]), (6, vec![0, part.len() as u64])]);
    let mut records = vec![Vec::new(), part.to_vec()];
    records.extend(index_records(
        &[(1, 1, 0x01), (6, 2, 0x02)],
        &[skeleton],
        &[],
    ));
    let first_resource = records.len() as u32;
    records.push(png());
    let fields = [(0x24, 8), (0xFC, 2), (0x6C, first_resource)];
    records[0] = record0(1, part.len(), 1, &fields, &[]);
    let data = pdb("Zoo Book", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    let book = convert(&section, &data).expect("a converted book");
    assert!(
        book.resources
            .iter()
            .any(|r| r.path == "images/image00001.png"),
        "the book has no image file, so the test proves nothing"
    );
    book.chapters[0].doc.to_xhtml()
}

#[test]
fn a_kf8_chapter_keeps_the_images_whose_file_is_in_the_book() {
    let chapter = chapter_of(
        b"<html><body><p>Zoo</p><img src=\"kindle:embed:0001?mime=image/png\"/>\
          <img src=\"lost.png\"/></body></html>",
    );
    assert!(
        chapter.contains("src=\"../images/image00001.png\""),
        "the image is lost: {chapter}"
    );
    assert!(
        !chapter.contains("lost.png"),
        "an image without a file stays: {chapter}"
    );
}

#[test]
fn an_svg_of_a_kf8_chapter_keeps_the_images_whose_file_is_in_the_book() {
    let chapter = chapter_of(
        b"<html><body><p>Zoo</p><svg xmlns:xlink=\"http://www.w3.org/1999/xlink\">\
          <image width=\"2\" height=\"2\" xlink:href=\"kindle:embed:0001?mime=image/png\"/>\
          </svg></body></html>",
    );
    assert!(
        chapter.contains("xlink:href=\"../images/image00001.png\""),
        "the image is lost: {chapter}"
    );
}
