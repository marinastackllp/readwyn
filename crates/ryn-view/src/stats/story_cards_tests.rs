//! The cards of the story (`docs/reading/stats.md`, "The cards"): their order, the lead-ins,
//! the time of each card, the lines of a framing card, and the shelf.

use std::time::Duration;

use ryn_api::{BookId, Day, LibraryId, ReviewAuthors, Streak};

use super::*;

fn book(id: u64) -> ReviewBook {
    ReviewBook {
        library: LibraryId("home".into()),
        book: BookId(id),
        title: format!("Book {id}"),
        authors: vec!["An Author".into()],
        cover: None,
        finished: Some(Day::new(2026, 3, 1)),
    }
}

fn totals() -> ReviewCard {
    ReviewCard::Totals {
        seconds: 3600,
        finished: 2,
        pages: 400,
        covers: vec![book(1)],
    }
}

fn summary() -> ReviewCard {
    ReviewCard::Summary {
        seconds: 3600,
        finished: 2,
        pages: 400,
        longest_streak: None,
        top_author: None,
        top_genre: None,
        covers: vec![book(1)],
    }
}

/// One card of each kind, in the order of the core.
fn all_cards() -> Vec<ReviewCard> {
    vec![
        totals(),
        ReviewCard::FirstLast {
            first: book(1),
            last: book(2),
        },
        ReviewCard::TopAuthor {
            name: "An Author".into(),
            seconds: 3600,
            books: 2,
            covers: vec![book(1)],
        },
        ReviewCard::TopGenre {
            name: "Fantasy".into(),
            seconds: 3600,
            books: 2,
            share: 100,
            top: Vec::new(),
        },
        ReviewCard::LongestBook {
            book: book(1),
            pages: 300,
        },
        ReviewCard::FastestFinish {
            book: book(2),
            days: 2,
            started: Day::new(2026, 2, 27),
            pages: None,
        },
        ReviewCard::HighestRated {
            book: book(1),
            rating: 9,
            others: 0,
            covers: Vec::new(),
        },
        ReviewCard::MostHighlighted {
            book: book(1),
            highlights: 4,
            quote: "A line".into(),
            made: Day::new(2026, 2, 1),
        },
        ReviewCard::LongestStreak {
            streak: Streak {
                days: 3,
                first: Day::new(2026, 2, 1),
                last: Day::new(2026, 2, 3),
            },
        },
        ReviewCard::When {
            busiest_month: 2,
            month_seconds: vec![0; 12],
            favourite_hour: 21,
            by_hour: vec![0; 24],
        },
        ReviewCard::WordsSaved {
            count: 3,
            first: "liminal".into(),
            first_book: None,
            sample: Vec::new(),
        },
        summary(),
    ]
}

fn shelf() -> Vec<ShelfMonth> {
    vec![
        ShelfMonth {
            month: 1,
            books: vec![book(1), book(2)],
            more: 0,
        },
        ShelfMonth {
            month: 5,
            books: (3..13).map(book).collect(),
            more: 3,
        },
    ]
}

fn authors(count: u32) -> Option<ReviewAuthors> {
    let names = ["Kazuo Ishiguro", "Susanna Clarke", "Ted Chiang"];
    Some(ReviewAuthors {
        count,
        names: names
            .iter()
            .take(count.min(3) as usize)
            .map(|n| (*n).to_owned())
            .collect(),
    })
}

fn full() -> YearReview {
    YearReview {
        year: 2026,
        cards: all_cards(),
        shelf: shelf(),
        authors: authors(23),
    }
}

/// The name of each card of the story, for the order tests.
fn names(review: &YearReview) -> Vec<&'static str> {
    story_cards(review)
        .iter()
        .map(|card| match card {
            StoryCard::Framing(Framing::Opening) => "opening",
            StoryCard::Framing(Framing::OtherPlaces) => "places",
            StoryCard::Framing(Framing::Rain) => "rain",
            StoryCard::Framing(Framing::Moments) => "moments",
            StoryCard::Framing(Framing::Conversation { one_voice: false }) => "conversation",
            StoryCard::Framing(Framing::Conversation { one_voice: true }) => "conversation-one",
            StoryCard::Framing(Framing::Closing) => "closing",
            StoryCard::Shelf(_) => "shelf",
            StoryCard::Authors(_) => "authors",
            StoryCard::Review(card) => match card {
                ReviewCard::Totals { .. } => "totals",
                ReviewCard::FirstLast { .. } => "first-last",
                ReviewCard::TopAuthor { .. } => "top-author",
                ReviewCard::TopGenre { .. } => "top-genre",
                ReviewCard::LongestBook { .. } => "longest",
                ReviewCard::FastestFinish { .. } => "fastest",
                ReviewCard::HighestRated { .. } => "rated",
                ReviewCard::MostHighlighted { .. } => "words-stayed",
                ReviewCard::LongestStreak { .. } => "streak",
                ReviewCard::When { .. } => "when",
                ReviewCard::WordsSaved { .. } => "my-words",
                ReviewCard::Summary { .. } => "summary",
            },
        })
        .collect()
}

#[test]
fn each_kind_of_card_has_its_place() {
    let cards = all_cards();
    for card in &cards {
        let places = kinds().iter().filter(|is| is(card)).count();
        assert_eq!(places, 1, "{card:?} has one place in the order");
    }
    let review = full();
    let shown = story_cards(&review)
        .iter()
        .filter(|c| matches!(c, StoryCard::Review(_)))
        .count();
    assert_eq!(shown, cards.len(), "the story shows each card of the core");
}

#[test]
fn a_full_year_has_twenty_cards_in_the_order_of_the_table() {
    assert_eq!(
        names(&full()),
        [
            "opening",
            "totals",
            "places",
            "top-author",
            "top-genre",
            "rain",
            "when",
            "streak",
            "shelf",
            "first-last",
            "longest",
            "fastest",
            "rated",
            "moments",
            "words-stayed",
            "conversation",
            "authors",
            "my-words",
            "closing",
            "summary",
        ]
    );
}

#[test]
fn a_thin_year_has_nine_cards() {
    let thin = YearReview {
        year: 2026,
        cards: vec![totals(), summary()],
        shelf: vec![ShelfMonth {
            month: 3,
            books: vec![book(1)],
            more: 0,
        }],
        authors: authors(1),
    };
    assert_eq!(
        names(&thin),
        [
            "opening",
            "totals",
            "rain",
            "shelf",
            "moments",
            "conversation-one",
            "authors",
            "closing",
            "summary",
        ]
    );
}

#[test]
fn a_lead_in_goes_with_its_cards() {
    let review = YearReview {
        year: 2026,
        cards: vec![totals(), summary()],
        shelf: Vec::new(),
        authors: None,
    };
    assert_eq!(
        names(&review),
        ["opening", "totals", "rain", "moments", "closing", "summary"],
        "no top author or genre: no \"Other places\"; no authors: no \"Conversation\"; no \
         shelf: no breather"
    );
    let empty_shelf = YearReview {
        shelf: vec![ShelfMonth {
            month: 2,
            books: Vec::new(),
            more: 0,
        }],
        ..review.clone()
    };
    assert!(!names(&empty_shelf).contains(&"shelf"));
    let no_cards = YearReview {
        cards: Vec::new(),
        ..full()
    };
    assert!(story_cards(&no_cards).is_empty(), "no review, no story");
}

#[test]
fn each_card_has_its_time() {
    let review = full();
    let cards = story_cards(&review);
    assert_eq!(card_time(&cards[0]), FRAMING_TIME);
    assert_eq!(card_time(&cards[1]), CARD_TIME);
    let shelf = cards
        .iter()
        .find(|c| matches!(c, StoryCard::Shelf(_)))
        .expect("the shelf");
    // 12 covers: 4 s of breath, 1.6 s for each cover, 0.8 s of fade, 6 s of last words.
    assert_eq!(
        card_time(shelf),
        Duration::from_millis(4000 + 12 * 1600 + 800 + 6000)
    );
    let authors = cards
        .iter()
        .find(|c| matches!(c, StoryCard::Authors(_)))
        .expect("the authors");
    assert_eq!(card_time(authors), CARD_TIME);
}

#[test]
fn the_lines_of_a_framing_card_appear_one_after_another() {
    let ms = Duration::from_millis;
    assert_eq!(
        line_alpha(0, Duration::ZERO, false),
        0.0,
        "the card starts blank"
    );
    assert_eq!(
        line_alpha(0, ms(900), false),
        1.0,
        "the first line in 0.9 s"
    );
    assert_eq!(line_alpha(1, ms(900), false), 0.0, "the second line waits");
    assert!((line_alpha(1, ms(1650), false) - 0.5).abs() < 1e-3);
    let lines = framing_lines(Framing::Rain).len();
    assert_eq!(lines, 3);
    assert!(
        (0..lines).all(|i| line_alpha(i, FRAMING_TIME - ms(1500), false) == 1.0),
        "every line shows well before the card turns"
    );
    assert_eq!(
        line_alpha(2, Duration::ZERO, true),
        1.0,
        "with less motion, every line shows at once"
    );
}

#[test]
fn the_conversation_of_one_author_says_so() {
    let line = |one_voice| {
        framing_lines(Framing::Conversation { one_voice })[1]
            .text
            .clone()
    };
    assert_eq!(line(false), "This year, you listened to a lot of people.");
    assert_eq!(line(true), "This year, one voice had your full attention.");
}

#[test]
fn the_authors_card_names_the_authors() {
    let line = |count| authors_text(&authors(count).unwrap()).line.unwrap();
    assert_eq!(line(1), "Kazuo Ishiguro, and nobody else. Loyal.");
    assert_eq!(line(2), "Kazuo Ishiguro and Susanna Clarke");
    assert_eq!(line(3), "Kazuo Ishiguro, Susanna Clarke, and Ted Chiang");
    assert_eq!(
        line(23),
        "Kazuo Ishiguro, Susanna Clarke, Ted Chiang, and 20 more"
    );
    let one = authors_text(&authors(1).unwrap());
    assert_eq!(
        (
            one.kicker.as_str(),
            one.big.as_deref(),
            one.headline.as_str()
        ),
        ("Voices this year", Some("1"), "author you read")
    );
    assert_eq!(
        authors_text(&authors(23).unwrap()).headline,
        "authors you read"
    );
}

#[test]
fn the_shelf_names_the_last_book_of_each_month() {
    let shelf = shelf();
    let books = shelf_books(&shelf);
    assert_eq!(books.len(), 12);
    let labels: Vec<(usize, &str)> = books
        .iter()
        .enumerate()
        .filter_map(|(i, b)| b.label.as_deref().map(|l| (i, l)))
        .collect();
    assert_eq!(labels, [(1, "January"), (11, "May · and 3 more")]);
    assert_eq!(
        books[5].month, 1,
        "the books of May are of the second month"
    );
    assert_eq!(shelf_first_month(&shelf), "January");
    assert_eq!(shelf_lines(&shelf).1[0], "That was January.");
}

#[test]
fn the_shelf_card_breathes_glides_and_ends() {
    let shelf = shelf();
    let ms = Duration::from_millis;
    let ShelfPhase::Breath { lines, covers } = shelf_phase(&shelf, ms(0), false) else {
        panic!("the card starts with the breath");
    };
    assert_eq!((lines, covers), ([0.0, 0.0], 1.0));
    assert!(matches!(
        shelf_phase(&shelf, ms(2200), false),
        ShelfPhase::Breath { lines: [1.0, a], .. } if a > 0.0
    ));
    assert_eq!(
        shelf_phase(&shelf, ms(4000), false),
        ShelfPhase::Glide {
            progress: 0.0,
            alpha: 1.0
        },
        "the glide starts with the latest book"
    );
    assert_eq!(
        shelf_phase(&shelf, ms(4000 + 12 * 1600), false),
        ShelfPhase::Glide {
            progress: 1.0,
            alpha: 1.0
        },
        "the glide ends at the first book"
    );
    assert!(matches!(
        shelf_phase(&shelf, ms(4000 + 12 * 1600 + 800), false),
        ShelfPhase::End { lines: [0.0, 0.0] }
    ));
    assert!(matches!(
        shelf_phase(&shelf, ms(4000 + 12 * 1600 + 800), true),
        ShelfPhase::End { lines: [1.0, 1.0] }
    ));
    // With less motion, the months show one after another, the last first.
    assert_eq!(shelf_month_shown(&shelf, 0.0), 1);
    assert_eq!(shelf_month_shown(&shelf, 0.99), 0);
}
