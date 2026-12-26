use super::*;
use ryn_api::{AnnotationKind, HighlightColor};

fn version(id: &str, note: &str) -> Event {
    Event::AnnotationSet {
        book: BookId(1),
        id: id.into(),
        kind: AnnotationKind::Note,
        text: "The beauty of the house".into(),
        note: Some(note.into()),
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        position: String::new(),
        created: None,
        modified: None,
        source: "mac".into(),
        color: HighlightColor::Yellow,
        context: None,
        anchor: None,
        location: None,
    }
}

fn log_of(segments: &[&[(u64, Event)]]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log");
    std::fs::create_dir_all(&log).unwrap();
    for (index, records) in segments.iter().enumerate() {
        let lines: String = records
            .iter()
            .map(|(seq, event)| log::encode_line(*seq, Timestamp(1), "owner-1", event))
            .collect();
        std::fs::write(log.join(format!("{:06}.jsonl", index + 1)), lines).unwrap();
    }
    dir
}

fn notes(dir: &Path) -> Vec<String> {
    let versions = highlight_versions(dir, "h1").unwrap();
    let note = |event| match event {
        Event::AnnotationSet { note, .. } => note.unwrap(),
        other => panic!("{other:?}"),
    };
    versions.into_iter().map(note).collect()
}

#[test]
fn the_versions_of_a_highlight_are_its_records_the_oldest_first() {
    let dir = log_of(&[
        &[(1, version("h1", "A")), (2, version("h2", "other"))],
        &[(4, version("h1", "C")), (3, version("h1", "B"))],
    ]);
    assert_eq!(notes(dir.path()), ["A", "B", "C"]);
}

#[test]
fn a_damaged_line_hides_no_other_version_of_a_highlight() {
    let dir = log_of(&[
        &[
            (1, version("h1", "A")),
            (2, version("h1", "damaged")),
            (3, version("h1", "C")),
        ],
        &[(4, version("h1", "D"))],
    ]);
    let path = dir.path().join("log/000001.jsonl");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, text.replace("damaged", "Damaged")).unwrap();
    assert!(log::read_segment(&path).is_err(), "the line is damaged");
    assert_eq!(notes(dir.path()), ["A", "C", "D"]);
}

#[test]
fn of_two_records_with_one_number_the_first_is_the_version_as_in_the_cache() {
    let dir = log_of(&[
        &[(1, version("h1", "A")), (2, version("h2", "other"))],
        &[(1, version("h1", "again")), (2, version("h1", "again"))],
    ]);
    assert_eq!(notes(dir.path()), ["A"]);
}
