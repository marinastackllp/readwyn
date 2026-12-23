use super::*;
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

fn png() -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2, 2)
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("a PNG image");
    out.into_inner()
}

/// The first chapter of a MOBI 6 book of the text `text`, whose record 2 is a PNG image.
fn chapter_of(text: &[u8]) -> String {
    let records = vec![
        record0(1, text.len(), 1, &[(0x6C, 2)], &[]),
        text.to_vec(),
        png(),
    ];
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
fn a_chapter_keeps_the_images_whose_file_is_in_the_book() {
    let chapter = chapter_of(
        b"<html><body><p>Zoo</p><img recindex=\"00001\"/><img src=\"lost.png\"/></body></html>",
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
