#![no_main]

use std::ops::Range;

use libfuzzer_sys::fuzz_target;
use ryn_api::{Annotation, AnnotationKind, HighlightColor, Timestamp};
use ryn_device::DeviceBook;
use ryn_formats::{BookText, make_anchor};
use ryn_kobo::KoboDevice;
use ryn_kobo::position::Placer;

// Input: the bytes of a book file on the Kobo (an EPUB or a KEPUB). The target places
// library highlights in it, as a sync to the device does (`Placer::open` and
// `Placer::bookmark`). The library EPUB is the same bytes, so that the highlight text is
// in the book on the device and the placement reaches the koboSpan and `point(...)`
// conversions. The device has no database, so each placement ends with an error after the
// conversions. The device folder is one folder in the temporary folder, overwritten on
// each run and never deleted.

fn device_book(path: &str) -> DeviceBook {
    DeviceBook {
        path: path.to_owned(),
        on_card: false,
        title: "B".to_owned(),
        attribution: None,
        read_status: 0,
        percent_read: None,
        last_read: None,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: String::new(),
    }
}

fn highlight(chapter_path: &str, text: &str, anchor: ryn_api::AnnotationAnchor) -> Annotation {
    Annotation {
        id: "0f6b2c1e-8d0a-4b8e-9a51-2f3c4d5e6f70".to_owned(),
        source: "mac".to_owned(),
        kind: AnnotationKind::Note,
        color: HighlightColor::Blue,
        text: text.to_owned(),
        note: Some(format!("A note in {chapter_path}.")),
        chapter_title: None,
        chapter_index: Some(0),
        chapter_progress: 0.0,
        created: Some(Timestamp(1_790_000_000_000)),
        modified: None,
        context: None,
        anchor: Some(anchor),
        location: None,
        page: None,
    }
}

fn ranges(len: usize) -> Vec<Range<usize>> {
    let mut out = vec![
        0..len.min(24),
        len / 2..(len / 2 + 16).min(len),
        len.saturating_sub(10)..len,
    ];
    out.retain(|r| r.start < r.end);
    out
}

fuzz_target!(|data: &[u8]| {
    let root = std::env::temp_dir().join(format!(
        "ryn-kobo-fuzz-{}-position_placer",
        std::process::id()
    ));
    let mount = root.join("KOBOeReader");
    let books = mount.join("Books");
    if std::fs::create_dir_all(&books).is_err() {
        return;
    }
    let kepub_name = "Books/A - B.kepub.epub";
    let epub_name = "Books/A - B.epub";
    if std::fs::write(mount.join(kepub_name), data).is_err()
        || std::fs::write(mount.join(epub_name), data).is_err()
    {
        return;
    }
    let library = mount.join(epub_name);
    let Ok(library_text) = BookText::open(&library) else {
        return;
    };
    let device = KoboDevice {
        mount: mount.clone(),
        name: "KOBOeReader".to_owned(),
        card: None,
    };
    let hashes: [&str; 1] = ["hash"];
    for name in [kepub_name, epub_name] {
        let book = device_book(name);
        let Ok(mut placer) = Placer::open(&device, &book, (&library, &hashes[..])) else {
            continue;
        };
        let _ = placer.volume_id();
        for path in library_text.spine().iter().take(3) {
            let Some(chapter) = library_text.chapter(path) else {
                continue;
            };
            for range in ranges(chapter.len()) {
                let text = chapter.slice(range.clone());
                let anchor = make_anchor(path, chapter, range, "hash");
                let _ = placer.bookmark(&highlight(path, &text, anchor));
            }
        }
    }
});
