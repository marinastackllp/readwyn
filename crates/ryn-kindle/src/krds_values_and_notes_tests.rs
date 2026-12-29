use super::tests::{annotation, cache, file, long, object, string};
use super::*;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, kindle_mobi};

const QUOTE: &str = "Fear is the mind-killer.";
const PATH: &str = "documents/Dune.azw3";

#[test]
fn each_value_type_of_the_format_parses() {
    let cases: [(&[u8], Value); 12] = [
        (&[0x00, 0x01], Value::Bool(true)),
        (&[0x00, 0x00], Value::Bool(false)),
        (&[0x01, 0xFF, 0xFF, 0xFF, 0xFE], Value::Int(-2)),
        (&[0x02, 0, 0, 0, 1, 0, 0, 0, 0], Value::Long(1 << 32)),
        (
            &[0x03, 0x00, 0x00, 0x02, b'h', b'i'],
            Value::Str(Some("hi".into())),
        ),
        (&[0x03, 0x01], Value::Str(None)),
        (&[0x04, 0x3F, 0xF8, 0, 0, 0, 0, 0, 0], Value::Double(1.5)),
        (&[0x05, 0xFF, 0xFE], Value::Short(-2)),
        (&[0x06, 0x3F, 0xC0, 0, 0], Value::Float(1.5)),
        (&[0x07, 0xFE], Value::Byte(-2)),
        (&[0x09, b'x'], Value::Char(b'x')),
        (
            &[0xFE, 0x00, 0x00, 0x01, b'o', 0x07, 0x03, 0xFF],
            Value::Object {
                name: "o".into(),
                values: vec![Value::Byte(3)],
            },
        ),
    ];
    for (bytes, value) in cases {
        assert_eq!(
            parse(&file(&[bytes.to_vec()])),
            Some(vec![value]),
            "{bytes:02X?}"
        );
    }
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
    let note_start = start + 8;
    let highlight = (
        1,
        vec![annotation(
            "highlight",
            &start.to_string(),
            &end.to_string(),
            1_791_201_600_000,
            None,
        )],
    );
    let alone = write_book(root.path(), &book, std::slice::from_ref(&highlight));
    let id_without_the_note = book_state(&alone, PATH).unwrap().annotations[0].id.clone();
    let file_path = write_book(
        root.path(),
        &book,
        &[
            highlight,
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
    assert_eq!(found.id, id_without_the_note);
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
