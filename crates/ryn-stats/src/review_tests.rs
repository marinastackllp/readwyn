use super::super::figures::tests::{at, finish, october, session};
use super::super::figures::{FactHighlight, FactWord};
use super::super::zone::Fixed;
use super::*;
use ryn_api::{BookId, LibraryId};

fn book_of(facts: &Facts) -> impl Fn(usize, Option<Day>) -> ReviewBook + '_ {
    move |i, finished| ReviewBook {
        library: LibraryId("home".into()),
        book: BookId(i as u64),
        title: facts.books[i].title.clone(),
        authors: facts.books[i].authors.clone(),
        cover: None,
        finished,
    }
}

fn kinds(review: &YearReview) -> Vec<&'static str> {
    review
        .cards
        .iter()
        .map(|c| match c {
            ReviewCard::Totals { .. } => "totals",
            ReviewCard::FirstLast { .. } => "first-last",
            ReviewCard::TopAuthor { .. } => "author",
            ReviewCard::TopGenre { .. } => "genre",
            ReviewCard::LongestBook { .. } => "longest",
            ReviewCard::FastestFinish { .. } => "fastest",
            ReviewCard::HighestRated { .. } => "rated",
            ReviewCard::MostHighlighted { .. } => "highlights",
            ReviewCard::LongestStreak { .. } => "streak",
            ReviewCard::When { .. } => "when",
            ReviewCard::WordsSaved { .. } => "words",
            ReviewCard::Summary { .. } => "summary",
        })
        .collect()
}

#[test]
fn the_season_runs_from_december_to_the_seventh_of_january() {
    assert_eq!(season(Day::new(2026, 11, 30)), None);
    assert_eq!(season(Day::new(2026, 12, 1)), Some(2026));
    assert_eq!(season(Day::new(2027, 1, 7)), Some(2026));
    assert_eq!(season(Day::new(2027, 1, 8)), None);
}

#[test]
fn a_card_without_data_is_left_out() {
    let facts = october();
    let today = Day::new(2026, 12, 2);
    let r = review(&Fixed(0), &facts, &[], &[], 2026, today, &book_of(&facts)).unwrap();
    assert_eq!(
        kinds(&r),
        [
            "totals",
            "first-last",
            "author",
            "genre",
            "longest",
            "rated",
            "streak",
            "when",
            "summary"
        ]
    );
    let ReviewCard::Totals {
        seconds,
        finished,
        pages,
        covers,
    } = &r.cards[0]
    else {
        panic!()
    };
    // The time of an average reader: 85,000 words of Piranesi, 303 pages of 250 words of
    // Klara and the Sun, and nothing of The Remains of the Day, which has no counts.
    assert_eq!(
        (*seconds, *finished, *pages),
        (85_000 * 60 / 250 + 303 * 60, 3, 575)
    );
    assert_eq!(covers.len(), 3);
    let ReviewCard::FirstLast { first, last } = &r.cards[1] else {
        panic!()
    };
    assert_eq!(
        (first.title.as_str(), last.title.as_str()),
        ("The Remains of the Day", "Klara and the Sun")
    );
    let ReviewCard::TopAuthor { name, books, .. } = &r.cards[2] else {
        panic!()
    };
    // By the time of an average reader: 5 h 40 min for Piranesi, 5 h 3 min for Klara.
    assert_eq!((name.as_str(), *books), ("Susanna Clarke", 1));
    let ReviewCard::LongestBook { pages, book } = &r.cards[4] else {
        panic!()
    };
    assert_eq!((*pages, book.title.as_str()), (303, "Klara and the Sun"));
    let ReviewCard::HighestRated { rating, others, .. } = &r.cards[5] else {
        panic!()
    };
    assert_eq!((*rating, *others), (20, 0));
    let ReviewCard::When {
        busiest_month,
        favourite_hour,
        ..
    } = &r.cards[7]
    else {
        panic!()
    };
    assert_eq!((*busiest_month, *favourite_hour), (10, 21));
}

#[test]
fn highlights_words_and_the_fastest_finish() {
    let mut facts = october();
    facts.reads[0].started = Some(at("2026-10-08T09:00:00Z"));
    let highlights = vec![
        FactHighlight {
            book: 0,
            created: at("2026-03-01T10:00:00Z"),
            text: "Short.".into(),
        },
        FactHighlight {
            book: 0,
            created: at("2026-03-02T10:00:00Z"),
            text: "The Beauty of the House is immeasurable;   its Kindness infinite.".into(),
        },
        FactHighlight {
            book: 1,
            created: at("2026-03-03T10:00:00Z"),
            text: "One.".into(),
        },
        FactHighlight {
            book: 1,
            created: at("2025-03-03T10:00:00Z"),
            text: "Old.".into(),
        },
    ];
    let words = vec![
        FactWord {
            term: "vellichor".into(),
            saved_at: at("2026-04-01T10:00:00Z"),
            book_title: None,
        },
        FactWord {
            term: "liminal".into(),
            saved_at: at("2026-02-01T10:00:00Z"),
            book_title: Some("Piranesi".into()),
        },
        FactWord {
            term: "old".into(),
            saved_at: at("2025-02-01T10:00:00Z"),
            book_title: None,
        },
    ];
    let today = Day::new(2027, 1, 3);
    let r = review(
        &Fixed(0),
        &facts,
        &highlights,
        &words,
        2026,
        today,
        &book_of(&facts),
    )
    .unwrap();
    let fastest = r.cards.iter().find_map(|c| match c {
        ReviewCard::FastestFinish { days, book, .. } => Some((*days, book.title.clone())),
        _ => None,
    });
    assert_eq!(fastest, Some((4, "Piranesi".into())));
    let highlight = r.cards.iter().find_map(|c| match c {
        ReviewCard::MostHighlighted {
            highlights,
            quote,
            book,
            ..
        } => Some((*highlights, quote.clone(), book.title.clone())),
        _ => None,
    });
    assert_eq!(
        highlight,
        Some((
            2,
            "The Beauty of the House is immeasurable; its Kindness infinite.".into(),
            "Piranesi".into()
        ))
    );
    let words = r.cards.iter().find_map(|c| match c {
        ReviewCard::WordsSaved {
            count,
            first,
            first_book,
            ..
        } => Some((*count, first.clone(), first_book.clone())),
        _ => None,
    });
    assert_eq!(words, Some((2, "liminal".into(), Some("Piranesi".into()))));
    assert!(matches!(r.cards.last(), Some(ReviewCard::Summary { .. })));
}

#[test]
fn most_highlighted_names_a_book_with_a_highlight_text() {
    let facts = october();
    let mark = |book, day: &str, text: &str| FactHighlight {
        book,
        created: at(&format!("2026-{day}T10:00:00Z")),
        text: text.into(),
    };
    // Klara has three marks without text; Piranesi has one highlight with text.
    let highlights = vec![
        mark(1, "03-01", ""),
        mark(1, "03-02", "  "),
        mark(1, "03-03", ""),
        mark(0, "03-04", "A highlight of Piranesi with a text."),
    ];
    let r = review(
        &Fixed(0),
        &facts,
        &highlights,
        &[],
        2026,
        Day::new(2027, 1, 3),
        &book_of(&facts),
    )
    .unwrap();
    let highlight = r.cards.iter().find_map(|c| match c {
        ReviewCard::MostHighlighted {
            highlights, book, ..
        } => Some((*highlights, book.title.clone())),
        _ => None,
    });
    assert_eq!(highlight, Some((1, "Piranesi".into())));
}

#[test]
fn a_year_without_reading_has_no_review() {
    let facts = october();
    assert!(
        review(
            &Fixed(0),
            &facts,
            &[],
            &[],
            2025,
            Day::new(2026, 10, 22),
            &book_of(&facts)
        )
        .is_none()
    );
    // A year with only a book finished (a Goodreads date) has a short review.
    let mut facts = october();
    facts.sessions.clear();
    facts.reads = vec![finish(0, "2019-05-30T00:00:00Z", Some(7))];
    let r = review(
        &Fixed(0),
        &facts,
        &[],
        &[],
        2019,
        Day::new(2026, 10, 22),
        &book_of(&facts),
    )
    .unwrap();
    assert_eq!(
        kinds(&r),
        ["totals", "author", "genre", "longest", "rated", "summary"]
    );
    let _ = session(0, "2026-01-01T00:00:00Z", 1);
}

#[test]
fn long_quotes_are_cut_at_a_word() {
    let long = "word ".repeat(100);
    let q = quote(&long);
    assert!(q.chars().count() <= QUOTE_MAX);
    assert!(q.ends_with("word…"));
}

/// The card of the top author shows up to 12 of their books, the latest first: the grid of
/// the card (`docs/reading/stats.md`, "The grid of a card").
#[test]
fn the_top_author_card_shows_up_to_12_of_their_books() {
    let mut facts = Facts::default();
    for i in 0..15 {
        facts.books.push(super::super::figures::tests::book(
            &format!("Book {i}"),
            "An Author",
        ));
        facts
            .reads
            .push(finish(i, &format!("2026-04-{:02}T12:00:00Z", i + 1), None));
    }
    let today = Day::new(2026, 12, 2);
    let r = review(&Fixed(0), &facts, &[], &[], 2026, today, &book_of(&facts)).unwrap();
    let Some(ReviewCard::TopAuthor { covers, books, .. }) = r
        .cards
        .iter()
        .find(|c| matches!(c, ReviewCard::TopAuthor { .. }))
    else {
        panic!("the year has a top author")
    };
    assert_eq!(*books, 15);
    let titles: Vec<&str> = covers.iter().map(|c| c.title.as_str()).collect();
    let want: Vec<String> = (3..15).rev().map(|i| format!("Book {i}")).collect();
    assert_eq!(titles, want);
}

#[test]
fn a_year_of_30_finished_books_gives_27_covers_on_the_summary_card() {
    let mut facts = Facts::default();
    for i in 0..30 {
        facts.books.push(super::super::figures::tests::book(
            &format!("Book {i}"),
            "An Author",
        ));
        let day = Day::new(2026, 1, 1).plus(i as i64 * 7);
        facts.reads.push(finish(
            i,
            &format!("{:04}-{:02}-{:02}T12:00:00Z", day.year, day.month, day.day),
            None,
        ));
    }
    // Book 0 is read again in December: it shows once, as the latest finished.
    facts.reads.push(finish(0, "2026-12-01T12:00:00Z", None));
    let today = Day::new(2026, 12, 2);
    let r = review(&Fixed(0), &facts, &[], &[], 2026, today, &book_of(&facts)).unwrap();
    let Some(ReviewCard::Summary { covers, .. }) = r.cards.last() else {
        panic!("the last card is the summary")
    };
    let titles: Vec<&str> = covers.iter().map(|c| c.title.as_str()).collect();
    let mut want = vec!["Book 0".to_string()];
    want.extend((4..30).rev().map(|i| format!("Book {i}")));
    assert_eq!(want.len(), 27);
    assert_eq!(titles, want);
}
