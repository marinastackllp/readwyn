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
    assert_eq!(
        text.line.as_deref(),
        Some("880 pages, from 20\u{a0}November\u{a0}2025 to 24\u{a0}November")
    );
}
