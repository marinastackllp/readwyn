use super::*;

use std::io::Cursor;
use std::sync::Arc;

use crate::test_zip::{FailingRange, break_checksums, stored_zip};

const SECOND: &str = "The second chapter.";

fn book() -> Vec<u8> {
    let opf = r#"<package version="3.0"><manifest>
<item id="a" href="a.xhtml" media-type="application/xhtml+xml"/>
<item id="b" href="b.xhtml" media-type="application/xhtml+xml"/>
<item id="nav" href="nav.html" properties="nav" media-type="text/html"/>
<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
</manifest><spine toc="ncx"><itemref idref="a"/><itemref idref="b"/></spine></package>"#;
    let ncx = r#"<ncx><pageList><pageTarget><navLabel><text>7</text></navLabel>
<content src="a.xhtml"/></pageTarget></pageList></ncx>"#;
    let chapter = |text: &str| format!("<html><body><p>{text}</p></body></html>").into_bytes();
    stored_zip(&[
        ("OPS/content.opf".to_owned(), opf.into()),
        ("OPS/a.xhtml".to_owned(), chapter("The first chapter.")),
        ("OPS/b.xhtml".to_owned(), chapter(SECOND)),
        ("OPS/nav.html".to_owned(), chapter("Contents")),
        ("OPS/toc.ncx".to_owned(), ncx.into()),
    ])
}

fn open_with_a_fault_at(bytes: &[u8], at: usize) -> Result<Book, FormatError> {
    Book::entries_of(Box::new(FailingRange {
        bytes: Cursor::new(bytes.to_vec()),
        range: at as u64..at as u64 + 1,
        faults: Arc::new(usize::MAX.into()),
    }))
}

#[test]
fn a_book_does_not_open_without_an_entry_that_the_disk_does_not_read() {
    let bytes = book();
    for entry in ["OPS/b.xhtml", "OPS/toc.ncx"] {
        let mut windows = bytes.windows(entry.len());
        let name = windows.position(|w| w == entry.as_bytes()).unwrap();
        for at in [name - 30, name + entry.len()] {
            let text = BookText::read(&|| open_with_a_fault_at(&bytes, at), true);
            assert!(
                matches!(&text, Err(FormatError::Io(e)) if e.raw_os_error() == Some(5)),
                "{entry}: {text:?}"
            );
        }
    }
}

#[test]
fn a_book_whose_disk_leaves_after_the_first_read_does_not_open() {
    let bytes = book();
    let opened = AtomicBool::new(false);
    let open = || {
        if opened.swap(true, Ordering::Relaxed) {
            return Err(FormatError::Io(std::io::Error::from_raw_os_error(5)));
        }
        Book::entries_of(Box::new(Cursor::new(bytes.clone())))
    };
    let text = BookText::read(&open, true);
    assert!(matches!(text, Err(FormatError::Io(_))), "{text:?}");
}

#[test]
fn a_book_with_a_damaged_chapter_opens_without_it() {
    let mut bytes = book();
    break_checksums(&mut bytes, SECOND.as_bytes());
    let open = || Book::entries_of(Box::new(Cursor::new(bytes.clone())));
    let text = BookText::read(&open, true).unwrap();
    assert!(text.chapter("OPS/a.xhtml").is_some());
    assert!(text.chapter("OPS/b.xhtml").is_none());
    let place = text.location("OPS/a.xhtml", 0).unwrap();
    assert_eq!(place.print_page.as_deref(), Some("7"));
}
