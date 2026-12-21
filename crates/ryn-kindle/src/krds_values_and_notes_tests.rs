use super::tests::{annotation, cache, file, long, object, string};
use super::*;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, kindle_mobi};

const QUOTE: &str = "Fear is the mind-killer.";
const PATH: &str = "documents/Dune.azw3";

#[test]
fn mut_a_short_value_parses() {
    let data = file(&[vec![0x05, 0xFF, 0xFE]]);
    assert_eq!(parse(&data), Some(vec![Value::Short(-2)]));
}

#[test]
fn mut_a_float_value_parses() {
    let mut float = vec![0x06];
    float.extend(1.5f32.to_be_bytes());
    let data = file(&[float]);
    assert_eq!(parse(&data), Some(vec![Value::Float(1.5)]));
}

#[test]
fn mut_a_char_value_parses() {
    let data = file(&[vec![0x09, b'x']]);
    assert_eq!(parse(&data), Some(vec![Value::Char(b'x')]));
}

#[test]
fn mut_a_bool_value_keeps_its_truth() {
    let data = file(&[vec![0x00, 0x01], vec![0x00, 0x00]]);
    assert_eq!(
        parse(&data),
        Some(vec![Value::Bool(true), Value::Bool(false)])
    );
}

#[test]
fn mut_a_negative_last_read_time_is_no_time() {
    let data = file(&[object("lpr", &[vec![0x07, 0x02], string("98"), long(-1)])]);
    let entries = parse(&data).unwrap();
    assert_eq!(last_read(&entries), Some(("98".into(), None)));
}

#[test]
fn mut_a_negative_annotation_time_is_no_time() {
    let data = file(&[cache(&[(
        1,
        vec![annotation("highlight", "100", "124", -1, None)],
    )])]);
    let found = annotations(&parse(&data).unwrap());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].created, None);
    assert_eq!(found[0].modified, None);
}

/// Dune as a MOBI book, with a sentence that comes twice.
fn dune() -> KindleBook {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![
        vec!["The first paragraph.".into()],
        vec![
            "I must not fear. Fear is the mind-killer.".into(),
            "Fear is the mind-killer. Again.".into(),
        ],
        vec!["The end.".into()],
    ];
    KindleBook::new(PATH, spec, 0x0000_ABCD)
}

/// Writes `book` into `root` with a `.sdr` folder whose second file holds `groups`, and
/// gives the path of the book file.
fn write_book(root: &Path, book: &KindleBook, groups: &[(i32, Vec<Vec<u8>>)]) -> PathBuf {
    let path = root.join("Dune.azw3");
    std::fs::write(&path, kindle_mobi(&book.spec, book.uid)).unwrap();
    let sdr = root.join("Dune.sdr");
    std::fs::create_dir_all(&sdr).unwrap();
    std::fs::write(sdr.join("Dune.azw3r"), file(&[cache(groups)])).unwrap();
    path
}

#[test]
fn mut_a_note_that_ends_with_a_highlight_becomes_its_note() {
    let root = tempfile::tempdir().unwrap();
    let book = dune();
    let start = u64::from(book.position_of(QUOTE, 1));
    let end = start + QUOTE.len() as u64;
    // The note starts inside the highlight ("the mind-killer.") and ends where it ends.
    let note_start = start + 8;
    let file_path = write_book(
        root.path(),
        &book,
        &[
            (
                1,
                vec![annotation(
                    "highlight",
                    &start.to_string(),
                    &end.to_string(),
                    1_791_201_600_000,
                    None,
                )],
            ),
            (
                2,
                vec![annotation(
                    "note",
                    &note_start.to_string(),
                    &end.to_string(),
                    1_791_201_810_000,
                    Some("Said once."),
                )],
            ),
        ],
    );
    let state = book_state(&file_path, PATH).unwrap();
    assert_eq!(state.annotations.len(), 1, "{:?}", state.annotations);
    let found = &state.annotations[0];
    assert_eq!(found.position, format!("{start}-{end}"));
    assert_eq!(
        found.id,
        annotation_id(PATH, Some(book.uid), start, Some(end))
    );
    assert_eq!(found.book_path, PATH);
    assert_eq!(found.kind, AnnotationKind::Note);
    assert_eq!(found.note.as_deref(), Some("Said once."));
    assert_eq!(found.created, Some(Timestamp(1_791_201_600_000)));
    assert_eq!(found.modified, Some(Timestamp(1_791_201_810_000)));
}

#[test]
fn mut_a_note_with_another_end_stays_apart_from_the_highlight() {
    let root = tempfile::tempdir().unwrap();
    let book = dune();
    let start = u64::from(book.position_of(QUOTE, 1));
    let end = start + QUOTE.len() as u64;
    // The note starts after the start of the highlight but ends at another place.
    let note_start = u64::from(book.position_of("Again.", 0));
    let note_end = note_start + 6;
    assert!(note_start > start && note_end != end);
    let file_path = write_book(
        root.path(),
        &book,
        &[
            (
                1,
                vec![annotation(
                    "highlight",
                    &start.to_string(),
                    &end.to_string(),
                    1_791_201_600_000,
                    None,
                )],
            ),
            (
                2,
                vec![annotation(
                    "note",
                    &note_start.to_string(),
                    &note_end.to_string(),
                    1_791_201_810_000,
                    Some("Said twice."),
                )],
            ),
        ],
    );
    let state = book_state(&file_path, PATH).unwrap();
    assert_eq!(state.annotations.len(), 2, "{:?}", state.annotations);
    let highlight = &state.annotations[0];
    assert_eq!(highlight.position, format!("{start}-{end}"));
    assert_eq!(highlight.kind, AnnotationKind::Highlight);
    assert_eq!(highlight.note, None);
    let note = &state.annotations[1];
    assert_eq!(note.position, format!("{note_start}-{note_end}"));
    assert_eq!(note.kind, AnnotationKind::Note);
    assert_eq!(note.note.as_deref(), Some("Said twice."));
}
