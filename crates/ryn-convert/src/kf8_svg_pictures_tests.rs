//! The pictures that a KF8 book keeps in an SVG flow, as a cover page has it: the page has
//! an `img` of the flow, and the SVG of the flow wraps an image record.

use std::io::Cursor;

use ryn_api::RenderBlock;

use super::*;
use crate::indx::tests::index_records;
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

const WRAPPED: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" \
    xmlns:xlink=\"http://www.w3.org/1999/xlink\" viewBox=\"0 0 16 16\" width=\"100%\">\
    <title>Cover</title><image width=\"16\" height=\"16\" \
    xlink:href=\"kindle:embed:0001?mime=image/png\"/></svg>";

fn png() -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image::RgbImage::new(16, 16)
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("a PNG");
    out.into_inner()
}

/// A converted KF8 book with one part of this body, the flow `svg`, and one PNG record.
fn convert_book(body: &str, svg: &str) -> Book {
    let part = format!("<html><body>{body}</body></html>");
    let text = format!("{part}{svg}");
    let mut records = vec![Vec::new(), text.clone().into_bytes()];
    records.extend(index_records(
        &[(1, 1, 0x01), (6, 2, 0x02)],
        &[("S", vec![(1, vec![0]), (6, vec![0, part.len() as u64])])],
        &[],
    ));
    let first_image = records.len() as u32;
    records.push(png());
    let fdst_record = records.len() as u32;
    let mut fdst = b"FDST".to_vec();
    for n in [12, 2, 0, part.len(), part.len(), text.len()] {
        fdst.extend_from_slice(&(n as u32).to_be_bytes());
    }
    records.push(fdst);
    let fields = [
        (0x24, 8),
        (0xFC, 2),
        (0x6C, first_image),
        (0xC0, fdst_record),
    ];
    records[0] = record0(1, text.len(), 1, &fields, &[]);
    let data = pdb("Zoo Book", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    convert(&section, &data).expect("a converted book")
}

/// The count of the pictures that the reader shows in the first chapter, and its text.
fn in_the_reader(book: Book) -> (usize, String) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let path = dir.path().join("book.epub");
    std::fs::write(&path, book.into_package().write().expect("an EPUB")).expect("a file");
    let doc = ryn_reader::ReaderDoc::open(&path, &dir.path().join("images")).expect("a book");
    let chapter = doc.chapter(0).expect("a chapter");
    let pictures = chapter
        .blocks
        .iter()
        .filter(|b| matches!(b, RenderBlock::Image(_)))
        .count();
    (pictures, doc.chapter_text(0).expect("a text").text())
}

#[test]
fn a_picture_in_an_svg_flow_shows_in_the_reader() {
    let body = "<p>Zoo</p><div><img alt=\"The cover\" \
        src=\"kindle:flow:0001?mime=image/svg+xml\"/></div>";
    let book = convert_book(body, WRAPPED);
    let has_svg = book.chapters[0].has_svg;
    let xhtml = book.chapters[0].doc.to_xhtml();
    assert_eq!(in_the_reader(book), (1, "Zoo".to_owned()));
    assert!(has_svg);
    assert!(xhtml.contains("aria-label=\"The cover\""), "{xhtml}");
}

#[test]
fn an_svg_flow_with_text_adds_no_text_to_the_chapter() {
    let svg = WRAPPED.replace("</svg>", "<text>Sold out</text></svg>");
    let body = "<p>Zoo</p><img src=\"kindle:flow:0001?mime=image/svg+xml\"/>";
    let (_, text) = in_the_reader(convert_book(body, &svg));
    assert_eq!(text, "Zoo");
}

#[test]
fn sec_many_references_to_one_svg_flow_do_not_copy_it_each() {
    let svg = WRAPPED.replace(
        "</svg>",
        &format!("<path d='{}'/></svg>", "M0 0".repeat(100_000)),
    );
    let body = "<img src=\"kindle:flow:0001\"/>".repeat(1_000);
    let book = convert_book(&body, &svg);
    let xhtml = book.chapters[0].doc.to_xhtml().len();
    assert!(
        xhtml < 16 << 20,
        "a book of {} bytes gives a chapter of {xhtml} bytes",
        svg.len() + body.len()
    );
}
