use super::*;
use crate::Timestamp;

fn row(title: &str, author: &str, series: Option<(&str, f64)>) -> BookRow {
    BookRow {
        id: BookId(1),
        title: title.into(),
        authors: vec![author.into()],
        series: series.map(|(name, index)| SeriesRef {
            name: name.into(),
            index,
        }),
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: Vec::new(),
        formats: Vec::new(),
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

#[test]
fn books_of_one_series_take_the_series_and_the_range() {
    let books = [
        row(
            "Caliban's War",
            "James S. A. Corey",
            Some(("The Expanse", 2.0)),
        ),
        row(
            "Leviathan Wakes",
            "James S. A. Corey",
            Some(("The Expanse", 1.0)),
        ),
        row(
            "Abaddon's Gate",
            "James S. A. Corey",
            Some(("The Expanse", 3.0)),
        ),
    ];
    let d = merge_defaults(&books);
    assert_eq!(d.title, "The Expanse 1\u{2013}3");
    assert_eq!(d.authors, ["James S. A. Corey"]);
}

#[test]
fn other_books_take_their_titles_and_every_author_once() {
    let two = [
        row("The Remains of the Day", "Kazuo Ishiguro", None),
        row("Klara and the Sun", "Kazuo Ishiguro", None),
    ];
    assert_eq!(
        merge_defaults(&two).title,
        "The Remains of the Day & Klara and the Sun"
    );
    let three = [
        row("Persuasion", "Jane Austen", Some(("Novels", 1.0))),
        row("Jane Eyre", "Charlotte Brontë", None),
        row("Emma", "jane austen", None),
    ];
    let d = merge_defaults(&three);
    assert_eq!(d.title, "Persuasion, Jane Eyre & Emma");
    assert_eq!(d.authors, ["Jane Austen", "Charlotte Brontë"]);
}

#[test]
fn a_new_book_runs_to_the_next_checked_entry() {
    let outline = |words_before: &[u64]| SplitOutline {
        entries: words_before
            .iter()
            .map(|&words_before| SplitEntry {
                label: String::new(),
                depth: 0,
                words_before,
                splittable: true,
                front_page: false,
            })
            .collect(),
        words: 1000,
        words_per_page: 250,
    };
    let text = outline(&[0, 100, 100, 700]);
    let picture_first = outline(&[0, 0, 700]);
    for (name, outline, from, checked, words) in [
        ("the second entry", &text, 1, &[1, 3][..], 600),
        ("the last entry", &text, 3, &[1, 3], 300),
        (
            "an entry before an entry of a picture",
            &text,
            0,
            &[0, 2],
            100,
        ),
        ("a picture alone", &picture_first, 0, &[0, 1, 2], 0),
        (
            "the text after a picture",
            &picture_first,
            1,
            &[0, 1, 2],
            700,
        ),
        ("a picture with its text", &picture_first, 0, &[0, 2], 700),
    ] {
        assert_eq!(outline.words_of(from, checked), words, "{name}");
    }
    assert_eq!(text.pages(600), 3);
}

#[test]
fn an_entry_from_a_peer_without_front_pages_is_no_front_page() {
    let entry: SplitEntry =
        serde_json::from_str(r#"{"label":"Cover","depth":0,"words_before":0,"splittable":true}"#)
            .unwrap();
    assert!(!entry.front_page);
}
