use std::sync::Arc;

use super::*;

use crate::test_zip::{FailingRange, break_checksums, file_of, stored_zip};

const FIRST: &str = "The first chapter.";
const SECOND: &str = "The second chapter.";

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image::RgbImage::new(width, height)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

fn book() -> Vec<u8> {
    let opf = r#"<package version="3.0"><manifest>
<item id="a" href="a.xhtml" media-type="application/xhtml+xml"/>
<item id="b" href="b.xhtml" media-type="application/xhtml+xml"/>
<item id="i" href="front.png" media-type="image/png" properties="cover-image"/>
<item id="s" href="spine.png" media-type="image/png"/>
</manifest><spine><itemref idref="a"/><itemref idref="b"/></spine></package>"#;
    let chapter = |text: &str| format!("<html><body><p>{text}</p></body></html>").into_bytes();
    stored_zip(&[
        ("OPS/content.opf".to_owned(), opf.into()),
        ("OPS/a.xhtml".to_owned(), chapter(FIRST)),
        ("OPS/b.xhtml".to_owned(), chapter(SECOND)),
        ("OPS/front.png".to_owned(), png(20, 30)),
        ("OPS/spine.png".to_owned(), png(10, 100)),
    ])
}

fn name_at(bytes: &[u8], entry: &str) -> usize {
    let mut windows = bytes.windows(entry.len());
    windows.position(|w| w == entry.as_bytes()).unwrap()
}

fn header_of(bytes: &[u8], entry: &str) -> usize {
    name_at(bytes, entry) - 30
}

fn data_of(bytes: &[u8], entry: &str) -> usize {
    name_at(bytes, entry) + entry.len()
}

fn failing_at(bytes: &[u8], at: usize) -> Book {
    let source = FailingRange {
        bytes: Cursor::new(bytes.to_vec()),
        range: at as u64..at as u64 + 1,
        faults: Arc::new(usize::MAX.into()),
    };
    let book = Book::entries_of(Box::new(source)).unwrap();
    book.with_package().unwrap()
}

#[test]
fn a_disk_error_in_the_data_of_an_entry_is_no_damage() {
    let mut bytes = book();
    let mut failing = failing_at(&bytes, data_of(&bytes, "OPS/b.xhtml"));
    let read = failing.read_entry("OPS/b.xhtml");
    assert!(
        matches!(&read, Err(FormatError::Io(e)) if e.raw_os_error() == Some(5)),
        "{read:?}"
    );
    assert!(failing.read_entry("OPS/a.xhtml").unwrap().is_some());

    break_checksums(&mut bytes, SECOND.as_bytes());
    let read = Book::from_bytes(bytes).unwrap().read_entry("OPS/b.xhtml");
    assert!(matches!(read, Err(FormatError::Malformed(_))), "{read:?}");
}

#[test]
fn a_cover_or_a_spine_image_that_the_disk_does_not_read_is_not_absent() {
    let bytes = book();
    for place in [header_of, data_of] {
        let cover = failing_at(&bytes, place(&bytes, "OPS/front.png")).cover();
        assert!(matches!(cover, Err(FormatError::Io(_))));
        let spine = failing_at(&bytes, place(&bytes, "OPS/spine.png")).spine_image();
        assert!(matches!(spine, Err(FormatError::Io(_))));
    }
    let mut whole = Book::from_bytes(bytes).unwrap();
    assert!(whole.cover().unwrap().is_some());
    assert!(whole.spine_image().unwrap().is_some());
}

#[test]
fn the_text_of_a_book_needs_each_chapter_that_the_disk_does_not_read() {
    let bytes = book();
    for place in [header_of, data_of] {
        let failing = failing_at(&bytes, place(&bytes, "OPS/b.xhtml"));
        let text = text_of(failing, MAX_SPINE_SIZE, MAX_TEXT_SIZE);
        assert!(matches!(text, Err(FormatError::Io(_))), "{text:?}");
    }
}

#[test]
fn a_chapter_that_is_damaged_or_past_the_end_of_the_file_is_left_out() {
    let mut damaged = book();
    break_checksums(&mut damaged, SECOND.as_bytes());
    let mut cut = book();
    let name = b"OPS/b.xhtml";
    let central = cut.windows(name.len()).rposition(|w| w == name).unwrap() - 46;
    cut[central + 42..central + 46].copy_from_slice(&0x7FFF_FFF0u32.to_le_bytes());
    for bytes in [damaged, cut] {
        assert_eq!(extract_text(file_of(&bytes).path()).unwrap(), FIRST);
    }
}
