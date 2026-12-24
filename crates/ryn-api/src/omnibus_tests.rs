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
    let entry = |words_before| SplitEntry {
        label: String::new(),
        depth: 0,
        words_before,
        splittable: true,
        front_page: false,
    };
    let outline = SplitOutline {
        entries: vec![entry(0), entry(100), entry(100), entry(700)],
        words: 1000,
        words_per_page: 250,
    };
    assert_eq!(outline.words_of(1, &[1, 3]), 600);
    assert_eq!(outline.words_of(3, &[1, 3]), 300);
    assert_eq!(outline.words_of(0, &[0, 2]), 100);
    assert_eq!(outline.pages(600), 3);
}

#[test]
fn a_new_book_of_only_a_picture_ends_at_the_next_checked_entry() {
    let entry = |words_before| SplitEntry {
        label: String::new(),
        depth: 0,
        words_before,
        splittable: true,
        front_page: false,
    };
    let outline = SplitOutline {
        entries: vec![entry(0), entry(0), entry(700)],
        words: 1000,
        words_per_page: 250,
    };
    assert_eq!(outline.words_of(0, &[0, 1, 2]), 0);
    assert_eq!(outline.words_of(1, &[0, 1, 2]), 700);
    assert_eq!(outline.words_of(0, &[0, 2]), 700);
}

#[test]
fn an_entry_from_a_peer_without_front_pages_is_no_front_page() {
    let entry: SplitEntry =
        serde_json::from_str(r#"{"label":"Cover","depth":0,"words_before":0,"splittable":true}"#)
            .unwrap();
    assert!(!entry.front_page);
}
