use std::sync::mpsc;
use std::time::Duration;

use ryn_device::DeviceAnnotation;
use ryn_formats::BookText;
use ryn_kindle::capture::capture_by_text;

fn clip(id: &str, location: u32, text: &str) -> DeviceAnnotation {
    DeviceAnnotation {
        id: id.into(),
        book_path: "documents/Dune.kfx".into(),
        on_card: false,
        kind: ryn_api::AnnotationKind::Highlight,
        text: text.into(),
        note: None,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        position: format!("loc:{location}-{location}"),
        created: None,
        modified: None,
        chapter_entry: None,
        start: None,
        end: None,
        color: None,
        points: None,
    }
}

#[test]
fn sec_clippings_of_a_short_repeated_text_end_in_bounded_time() {
    use ryn_fixtures::books::{BookSpec, epub};

    // Chapter 1: 10,000 occurrences of "e". Chapter 2: one text found once, which gives
    // the ratio of a location to a place. Chapter 3: 10,000 printed-page markers, which
    // each `BookText::location` call of a place in chapter 1 scans.
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    let pages = 10_000usize;
    spec.chapters = vec![
        vec![vec!["e"; 10_000].join(" ")],
        vec!["Qwzyx glyph quark.".into()],
        vec!["x".into()],
    ];
    spec.page_breaks = (0..pages).map(|n| (2, 0, format!("{}", n + 1))).collect();

    let dir = std::env::temp_dir().join(format!(
        "ryn-kindle-sec-s31-1-{}-sec_clippings_of_a_short_repeated_text_end_in_bounded_time",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("dune.epub");
    std::fs::write(&path, epub(&spec)).unwrap();

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let library = BookText::open(&path).unwrap();
        let mut clippings = vec![clip("anchor", 500, "Qwzyx glyph quark.")];
        // 80 highlights of "e", each at its own location, as a crafted My Clippings.txt
        // gives them (their ranges do not overlap, so no older form goes).
        clippings.extend((0..80u32).map(|n| clip(&format!("e{n}"), 1 + 2 * n, "e")));
        let wanted: Vec<&DeviceAnnotation> = clippings.iter().collect();
        let found = capture_by_text(&library, "e0e0", &wanted);
        let _ = tx.send(found.len());
    });
    let result = rx.recv_timeout(Duration::from_secs(10));
    assert!(
        result.is_ok(),
        "capture_by_text of 80 clippings of a text with 10,000 places did not end in 10 s: \
         the work grows with clippings x places x page markers without a limit"
    );
}
