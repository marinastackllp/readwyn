use ryn_api::{BookId, Day, LibraryId, ReviewBook, ReviewCard};
use ryn_view::stats::card_text;

#[test]
fn a_fastest_finish_that_started_a_year_before_names_that_year() {
    let book = ReviewBook {
        library: LibraryId("l".into()),
        book: BookId(1),
        title: "Middlemarch".into(),
        authors: Vec::new(),
        cover: None,
        finished: Some(Day::new(2026, 11, 24)),
    };
    let card = ReviewCard::FastestFinish {
        book,
        days: 370,
        started: Day::new(2025, 11, 20),
        pages: Some(880),
    };
    let text = card_text(2026, &card);
    assert_eq!(text.big.as_deref(), Some("370"));
    let line = text.line.unwrap_or_default();
    assert!(
        !line.contains("from 20 to 24 November"),
        "a read of 370 days reads as a read from 20 to 24 November of one month: {line:?}"
    );
    assert!(
        line.contains("2025"),
        "the line of a read that started in 2025 does not name 2025: {line:?}"
    );
}
