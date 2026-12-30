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
        headings: None,
    }
}

#[test]
fn sec_clippings_of_a_short_repeated_text_end_in_bounded_time() {
    use ryn_fixtures::books::{BookSpec, epub};

    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    let pages = 10_000usize;
    spec.chapters = vec![
        vec![vec!["e"; 10_000].join(" ")],
        vec!["Qwzyx glyph quark.".into()],
        vec!["x".into()],
    ];
    spec.page_breaks = (0..pages).map(|n| (2, 0, format!("{}", n + 1))).collect();

    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), epub(&spec)).unwrap();
    let library = BookText::open(file.path()).unwrap();
    let mut clippings = vec![clip("anchor", 500, "Qwzyx glyph quark.")];
    clippings.extend((0..80u32).map(|n| clip(&format!("e{n}"), 1 + 2 * n, "e")));
    let found = ryn_test_rules::cpu::within(
        Duration::from_secs(1),
        "80 clippings of a text with 10,000 places",
        move || {
            let wanted: Vec<&DeviceAnnotation> = clippings.iter().collect();
            capture_by_text(&library, "e0e0", &wanted)
        },
    );
    assert_eq!(found.keys().collect::<Vec<_>>(), ["anchor"]);
}
