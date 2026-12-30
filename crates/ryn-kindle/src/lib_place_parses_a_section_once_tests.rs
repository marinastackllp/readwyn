use super::*;

use std::time::Duration;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{kindle_html, kindle_mobi};

const PARAGRAPHS: usize = 5_000;
const HIGHLIGHTS: usize = 1_000;

fn annotation(path: &str, start: u64, end: u64) -> DeviceAnnotation {
    DeviceAnnotation {
        id: annotation_id(path, Some(7), start, Some(end)),
        book_path: path.to_owned(),
        on_card: false,
        kind: AnnotationKind::Highlight,
        text: String::new(),
        note: None,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        position: format!("{start}-{end}"),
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
fn sec_place_parses_a_large_section_once_for_many_highlights() {
    let dir = tempfile::tempdir().unwrap();
    let mut spec = BookSpec::new("Big", "An Author");
    spec.chapters = vec![
        (0..PARAGRAPHS)
            .map(|i| format!("Paragraph {i:05} of the one long section of this big book."))
            .collect(),
    ];
    let html = kindle_html(&spec);
    assert!(
        !html.contains("<mbp:pagebreak"),
        "the book must have one section"
    );
    assert!(html.len() > 250_000, "{}", html.len());
    let file = dir.path().join("Big.mobi");
    fs::write(&file, kindle_mobi(&spec, 7)).unwrap();

    let starts: Vec<usize> = html.match_indices("<p>").map(|(i, _)| i + 3).collect();
    assert_eq!(starts.len(), PARAGRAPHS);
    let step = PARAGRAPHS / HIGHLIGHTS;
    let path = "documents/Big.mobi";
    let mut annotations: Vec<DeviceAnnotation> = starts
        .iter()
        .step_by(step)
        .take(HIGHLIGHTS)
        .map(|&s| annotation(path, s as u64, s as u64 + 9))
        .collect();
    assert_eq!(annotations.len(), HIGHLIGHTS);

    let placed = ryn_test_rules::cpu::within(
        Duration::from_secs(2),
        "the places of 1,000 highlights in one large section",
        move || {
            place_checked(&file, &mut annotations).expect("the book reads");
            annotations
        },
    );
    assert_eq!(placed.len(), HIGHLIGHTS);
    assert!(
        placed.iter().all(|a| a.text.starts_with("Paragraph")),
        "{:?}",
        placed[0].text
    );
    assert!(placed.iter().all(|a| a.chapter_index == Some(0)));
}
