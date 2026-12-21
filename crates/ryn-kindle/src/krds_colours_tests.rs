//! The highlight colour of firmware 5.18.1 and later: an optional string after the tags and
//! flags of the highlight.
use super::tests::{annotation, cache, file, object, string};
use super::*;

fn colours(groups: &[(i32, Vec<Vec<u8>>)]) -> Vec<Option<HighlightColor>> {
    let entries = parse(&file(&[cache(groups)])).unwrap();
    annotations(&entries).iter().map(|a| a.color).collect()
}

#[test]
fn a_highlight_brings_the_colour_that_the_library_has() {
    let found = colours(&[(
        1,
        vec![
            annotation("highlight", "100", "120", 5, Some("yellow")),
            annotation("highlight", "200", "220", 5, Some("pink")),
            annotation("highlight", "300", "320", 5, Some("blue")),
            annotation("highlight", "400", "420", 5, Some("green")),
        ],
    )]);
    assert_eq!(
        found,
        [
            Some(HighlightColor::Yellow),
            Some(HighlightColor::Pink),
            Some(HighlightColor::Blue),
            Some(HighlightColor::Green),
        ]
    );
}

#[test]
fn a_highlight_without_a_colour_or_with_another_colour_has_no_colour() {
    // No value: firmware before 5.18.1, or a highlight without a stored colour. Another
    // value (`orange`, `gray`, `default`, ...) has no library colour.
    let found = colours(&[(
        1,
        vec![
            annotation("highlight", "100", "120", 5, None),
            annotation("highlight", "200", "220", 5, Some("orange")),
            annotation("highlight", "300", "320", 5, Some("default")),
            annotation("highlight", "400", "420", 5, Some("Pink")),
        ],
    )]);
    assert_eq!(found, [None, None, None, None]);
}

#[test]
fn a_note_has_no_colour_and_other_kinds_stay_out() {
    // Kinds 10 to 18 (handwritten notes, circles, underlines, pins) are not highlights
    // or notes of the library: the reader skips them, also with a colour value.
    let found = colours(&[
        (2, vec![annotation("note", "100", "120", 5, Some("A note"))]),
        (
            13,
            vec![annotation("underline", "100", "120", 5, Some("blue"))],
        ),
        (
            17,
            vec![object(
                "annotation.personal.pin",
                &[string("1"), string("1")],
            )],
        ),
    ]);
    assert_eq!(found, [None]);
}

#[test]
fn a_book_state_gives_the_colour_to_the_device_highlight() {
    let mut spec = ryn_fixtures::books::BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec![
        "I must not fear. Fear is the mind-killer.".into(),
        "Fear is the little-death.".into(),
    ]];
    let book = ryn_fixtures::kindle::KindleBook::new("documents/Dune.azw3", spec, 0x0000_ABCD);
    let range = |quote: &str| {
        let start = u64::from(book.position_of(quote, 0));
        (start.to_string(), (start + quote.len() as u64).to_string())
    };
    let (blue_start, blue_end) = range("I must not fear.");
    let (plain_start, plain_end) = range("Fear is the little-death.");
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("Dune.azw3");
    std::fs::write(
        &path,
        ryn_fixtures::kindle::kindle_mobi(&book.spec, book.uid),
    )
    .unwrap();
    let sdr = root.path().join("Dune.sdr");
    std::fs::create_dir_all(&sdr).unwrap();
    let highlights = vec![
        annotation("highlight", &blue_start, &blue_end, 5, Some("blue")),
        annotation("highlight", &plain_start, &plain_end, 5, None),
    ];
    std::fs::write(sdr.join("Dune.azw3r"), file(&[cache(&[(1, highlights)])])).unwrap();
    let state = book_state(&path, "documents/Dune.azw3").unwrap();
    let mut found: Vec<_> = state
        .annotations
        .iter()
        .map(|a| (a.text.clone(), a.color))
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        found,
        [
            ("Fear is the little-death.".to_owned(), None),
            ("I must not fear.".to_owned(), Some(HighlightColor::Blue)),
        ]
    );
}
