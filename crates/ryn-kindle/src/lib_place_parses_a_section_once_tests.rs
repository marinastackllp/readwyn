use super::*;

use std::sync::mpsc;
use std::time::Duration;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{kindle_html, kindle_mobi};

/// The number of paragraphs of the book: about 1 MB of HTML in one section (no page break).
const PARAGRAPHS: usize = 20_000;
const HIGHLIGHTS: usize = 3_000;

fn annotation(path: &str, start: u64, end: u64) -> DeviceAnnotation {
    DeviceAnnotation {
        id: annotation_id(path, Some(7), start, Some(end)),
        book_path: path.to_owned(),
        on_card: false,
        kind: AnnotationKind::Highlight,
        // A KRDS highlight never has its text: `place` reads it from the book.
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
    }
}

#[test]
fn sec_place_parses_a_large_section_once_for_many_highlights() {
    let dir = std::env::temp_dir().join(format!(
        "ryn-kindle-sec-s31-2-{}-place-many-highlights",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();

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
    assert!(html.len() > 1_000_000, "{}", html.len());
    let file = dir.join("Big.mobi");
    fs::write(&file, kindle_mobi(&spec, 7)).unwrap();

    let starts: Vec<usize> = html.match_indices("<p>").map(|(i, _)| i + 3).collect();
    assert_eq!(starts.len(), PARAGRAPHS);
    let step = PARAGRAPHS / HIGHLIGHTS;
    let path = "documents/Big.mobi";
    let annotations: Vec<DeviceAnnotation> = starts
        .iter()
        .step_by(step)
        .take(HIGHLIGHTS)
        .map(|&s| annotation(path, s as u64, s as u64 + 9))
        .collect();
    assert_eq!(annotations.len(), HIGHLIGHTS);

    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let mut annotations = annotations;
        place_checked(&file, &mut annotations).expect("the book reads");
        let _ = send.send(annotations);
    });
    let placed = receive.recv_timeout(Duration::from_secs(10)).expect(
        "placing 3,000 highlights in a book of one 1 MB section must finish within 10 s \
         (each annotation parses the whole section again)",
    );
    assert_eq!(placed.len(), HIGHLIGHTS);
    assert!(
        placed.iter().all(|a| a.text.starts_with("Paragraph")),
        "{:?}",
        placed[0].text
    );
    assert!(placed.iter().all(|a| a.chapter_index == Some(0)));
}
