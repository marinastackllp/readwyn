use std::io::Write;
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_formats::{BookText, ChapterText, carry_range};

fn within_ten_seconds<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(work());
    });
    receiver.recv_timeout(Duration::from_secs(10)).ok()
}

/// A reversed range (start after end) must not make `carry_range` subtract past zero.
/// The texts share 3 characters at the start and none at the end; the range 10..4 has its
/// end after the shared start and its start in the (empty) shared end, so the shift of
/// its end is 4 + 3 - 10.
#[test]
fn fuzz_carry_range_rejects_a_reversed_range() {
    let from = ChapterText::parse("<p>abcdefghij</p>");
    let to = ChapterText::parse("<p>abc</p>");
    assert_eq!(from.len(), 10);
    assert_eq!(to.len(), 3);
    let result = catch_unwind(AssertUnwindSafe(|| {
        carry_range(&from, &to, Range { start: 10, end: 4 })
    }));
    let carried = result.expect("carry_range panicked on a reversed range");
    if let Some(range) = carried {
        assert!(
            range.start <= to.len() && range.end <= to.len(),
            "carry_range gave {range:?}, outside a text of {} characters",
            to.len()
        );
    }
}

fn two_chapter_book() -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut zip = zip::ZipWriter::new(file.reopen().unwrap());
    let options = zip::write::SimpleFileOptions::default();
    let files: [(&str, &str); 4] = [
        (
            "META-INF/container.xml",
            "<container><rootfiles><rootfile full-path=\"OPS/content.opf\" \
             media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        (
            "OPS/content.opf",
            "<package><manifest>\
             <item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/>\
             <item id=\"b\" href=\"b.xhtml\" media-type=\"application/xhtml+xml\"/>\
             </manifest><spine><itemref idref=\"a\"/><itemref idref=\"b\"/></spine></package>",
        ),
        (
            "OPS/a.xhtml",
            "<html><body><p>The first chapter.</p></body></html>",
        ),
        (
            "OPS/b.xhtml",
            "<html><body><p>The second chapter.</p></body></html>",
        ),
    ];
    for (name, content) in files {
        zip.start_file(name, options).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    file
}

/// A position near `usize::MAX` in the second chapter must not overflow the sum with the
/// text before the chapter.
#[test]
fn fuzz_location_with_a_huge_position_does_not_overflow() {
    let file = two_chapter_book();
    let book = BookText::open(file.path()).unwrap();
    assert_eq!(book.spine().len(), 2);
    let second = book.spine()[1].clone();
    assert!(book.chapter(&second).is_some());
    let result = catch_unwind(AssertUnwindSafe(|| book.location(&second, usize::MAX)));
    let location = result.expect("location panicked on a huge position");
    if let Some(location) = location {
        assert!(
            (0.0..=1.0).contains(&location.position),
            "position {} is outside 0 to 1",
            location.position
        );
    }
}

/// An end tag that matches no open element must not scan the whole stack of open
/// elements each time. 120,000 unclosed `<i>` and 120,000 stray `</x>` (about 840 KB, a
/// normal size for a chapter) take about 1.4e10 name comparisons.
#[test]
fn fuzz_stray_end_tags_under_deep_nesting_finish_in_time() {
    let count = 120_000;
    let mut html = String::with_capacity(count * 7 + 32);
    html.push_str("<body>");
    for _ in 0..count {
        html.push_str("<i>");
    }
    for _ in 0..count {
        html.push_str("</x>");
    }
    html.push_str("text");
    let text = within_ten_seconds(move || ChapterText::parse_for_reading(&html).text());
    assert_eq!(
        text.as_deref(),
        Some("text"),
        "the parse of stray end tags did not finish within 10 s"
    );
}

/// The note of a block that holds many links must not search all links for each
/// character. A body with an ID and 200,000 links (about 3.6 MB) takes about 2e10 link
/// checks in `render`.
#[test]
fn fuzz_a_note_over_many_links_finishes_in_time() {
    let count = 200_000;
    let mut html = String::with_capacity(count * 18 + 32);
    html.push_str("<body id=\"n\">");
    for _ in 0..count {
        html.push_str("<a href=\"#x\">y</a>");
    }
    html.push_str("</body>");
    let chapter = ChapterText::parse_for_reading(&html);
    assert_eq!(chapter.len(), count);
    assert_eq!(chapter.links().len(), count);
    let note = within_ten_seconds(move || chapter.note("n", None));
    let note = note.expect("the note did not finish within 10 s");
    assert!(note.is_some_and(|text| text.ends_with('…')));
}
