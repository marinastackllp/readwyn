use super::*;
use ryn_api::{BookId, Day, LibraryId, Streak, TopEntry};

fn book(id: u64, author: Option<&str>, finished: Option<Day>) -> ReviewBook {
    ReviewBook {
        library: LibraryId("l".into()),
        book: BookId(id),
        title: format!("Book {id}"),
        authors: author.map(str::to_owned).into_iter().collect(),
        cover: None,
        finished,
    }
}

fn genre(name: &str, seconds: u64, books: u32) -> TopEntry {
    TopEntry {
        key: name.to_lowercase(),
        name: name.into(),
        seconds,
        books,
    }
}

fn streak(days: u32) -> ReviewCard {
    ReviewCard::LongestStreak {
        streak: Streak {
            days,
            first: Day::new(2026, 3, 1),
            last: Day::new(2026, 3, 2),
        },
    }
}

#[test]
fn the_covers_of_the_totals_and_the_summary_have_limits() {
    let covers: Vec<ReviewBook> = (1..=6).map(|id| book(id, None, None)).collect();
    let totals = ReviewCard::Totals {
        seconds: 3600,
        finished: 6,
        pages: 0,
        covers: covers.clone(),
    };
    assert_eq!(card_visual(&totals), Some(CardVisual::Covers(&covers[..3])));
    let none = ReviewCard::TopAuthor {
        name: "A".into(),
        seconds: 0,
        books: 0,
        covers: Vec::new(),
    };
    assert_eq!(card_visual(&none), None, "no covers, no row");
    let many: Vec<ReviewBook> = (1..=30).map(|id| book(id, None, None)).collect();
    let summary = ReviewCard::Summary {
        seconds: 0,
        finished: 30,
        pages: 0,
        longest_streak: None,
        top_author: None,
        top_genre: None,
        covers: many.clone(),
    };
    assert_eq!(
        card_visual(&summary),
        Some(CardVisual::Summary(&many[..27]))
    );
    assert_eq!(
        image_covers(&summary).len(),
        27,
        "the image has the same covers"
    );
}

#[test]
fn the_first_and_the_last_book_say_when_they_were_finished() {
    let card = ReviewCard::FirstLast {
        first: book(1, None, Some(Day::new(2026, 1, 4))),
        last: book(2, None, None),
    };
    let Some(CardVisual::FirstLast { first, last }) = card_visual(&card) else {
        panic!("the card shows two books");
    };
    assert_eq!(first.title, "Book 1");
    assert_eq!(first.line, "First · finished 4\u{a0}January");
    assert_eq!(last.line, "Last");
}

#[test]
fn the_genre_bars_count_time_and_else_books() {
    let by_time = ReviewCard::TopGenre {
        name: "Fantasy".into(),
        seconds: 7200,
        books: 2,
        share: 60,
        top: vec![genre("Fantasy", 7200, 2), genre("Poetry", 3600, 5)],
    };
    assert_eq!(
        card_visual(&by_time),
        Some(CardVisual::Genres(vec![
            GenreBar {
                name: "Fantasy".into(),
                share: 1.0,
                value: "2 h".into(),
            },
            GenreBar {
                name: "Poetry".into(),
                share: 0.5,
                value: "1 h".into(),
            },
        ]))
    );
    let by_books = ReviewCard::TopGenre {
        name: "Poetry".into(),
        seconds: 0,
        books: 4,
        share: 80,
        top: vec![genre("Poetry", 0, 4), genre("Fantasy", 0, 1)],
    };
    assert_eq!(
        card_visual(&by_books),
        Some(CardVisual::Genres(vec![
            GenreBar {
                name: "Poetry".into(),
                share: 1.0,
                value: "4 books".into(),
            },
            GenreBar {
                name: "Fantasy".into(),
                share: 0.25,
                value: "1 book".into(),
            },
        ]))
    );
}

/// A genre under an hour shows its minutes, not "0 h" (`docs/reading/stats.md`, "The time
/// of the story").
#[test]
fn a_genre_under_an_hour_shows_its_minutes() {
    let card = ReviewCard::TopGenre {
        name: "Fantasy".into(),
        seconds: 3 * 3600,
        books: 2,
        share: 80,
        top: vec![
            genre("Fantasy", 3 * 3600, 2),
            genre("Poetry", 20 * 60, 1),
            genre("Essays", 30, 1),
            genre("Comics", 0, 1),
        ],
    };
    let Some(CardVisual::Genres(bars)) = card_visual(&card) else {
        panic!("the card shows bars");
    };
    let values: Vec<&str> = bars.iter().map(|b| b.value.as_str()).collect();
    assert_eq!(values, ["3 h", "20 min", "1 book", "1 book"]);
}

#[test]
fn the_longest_book_and_the_quote_name_their_author() {
    let longest = ReviewCard::LongestBook {
        book: book(1, Some("Ann Leckie"), Some(Day::new(2026, 5, 20))),
        pages: 900,
    };
    let Some(CardVisual::LongestBook(shown)) = card_visual(&longest) else {
        panic!("the card shows the book");
    };
    assert_eq!(shown.title, "Ann Leckie");
    assert_eq!(shown.line, "Finished 20\u{a0}May");
    let unfinished = ReviewCard::LongestBook {
        book: book(1, None, None),
        pages: 900,
    };
    let Some(CardVisual::LongestBook(shown)) = card_visual(&unfinished) else {
        panic!("the card shows the book");
    };
    assert_eq!((shown.title.as_str(), shown.line.as_str()), ("", ""));
    let quote = ReviewCard::MostHighlighted {
        book: book(2, Some("Ursula K. Le Guin"), None),
        highlights: 12,
        quote: "To light a candle".into(),
        made: Day::new(2026, 8, 3),
    };
    // "Words that stayed with you": the quote and its book are words, without a cover and
    // without the count.
    assert!(card_visual(&quote).is_none());
    let text = super::super::card_text(2026, &quote);
    assert_eq!(text.kicker, "Words that stayed with you");
    assert_eq!(text.headline, "“To light a candle”");
    assert_eq!(text.line.as_deref(), Some("— Book 2, Ursula K. Le Guin"));
}

#[test]
fn the_highest_rated_shows_its_book_first_then_the_others_of_its_rating() {
    let card = ReviewCard::HighestRated {
        book: book(1, None, None),
        rating: 10,
        others: 2,
        covers: vec![book(2, None, None), book(3, None, None)],
    };
    let Some(CardVisual::Grid(shown)) = card_visual(&card) else {
        panic!("the card shows the grid");
    };
    let ids: Vec<BookId> = shown.iter().map(|b| b.book).collect();
    assert_eq!(ids, [BookId(1), BookId(2), BookId(3)]);
}

#[test]
fn the_grids_of_the_top_author_and_the_highest_rated_hold_12_covers() {
    let many: Vec<ReviewBook> = (1..=20).map(|id| book(id, None, None)).collect();
    let author = ReviewCard::TopAuthor {
        name: "A".into(),
        seconds: 0,
        books: 20,
        covers: many.clone(),
    };
    let Some(CardVisual::Grid(shown)) = card_visual(&author) else {
        panic!("the card shows the grid");
    };
    assert_eq!(shown.len(), CARD_GRID_COVERS);
    assert_eq!(shown[0].book, BookId(1), "the latest first");
    let rated = ReviewCard::HighestRated {
        book: book(100, None, None),
        rating: 10,
        others: 20,
        covers: many,
    };
    let Some(CardVisual::Grid(shown)) = card_visual(&rated) else {
        panic!("the card shows the grid");
    };
    assert_eq!(shown.len(), CARD_GRID_COVERS);
    assert_eq!(shown[0].book, BookId(100));
    assert_eq!(shown[11].book, BookId(11));
}

#[test]
fn the_streak_fills_whole_rows_of_dots() {
    let dots = |days| match card_visual(&streak(days)) {
        Some(CardVisual::Streak { slots, filled }) => (slots, filled),
        _ => panic!("the card shows dots"),
    };
    assert_eq!(dots(1), (15, 1));
    assert_eq!(dots(15), (15, 15));
    assert_eq!(dots(16), (30, 16));
    assert_eq!(dots(60), (60, 60));
    assert_eq!(dots(75), (60, 60), "four rows at most");
}

#[test]
fn the_when_card_marks_the_busiest_month_and_hour() {
    let card = ReviewCard::When {
        busiest_month: 3,
        month_seconds: vec![1; 12],
        favourite_hour: 22,
        by_hour: vec![1; 24],
    };
    let Some(CardVisual::When {
        busiest_month,
        month_letters,
        favourite_hour,
        hour_labels,
        ..
    }) = card_visual(&card)
    else {
        panic!("the card shows bars");
    };
    assert_eq!(busiest_month, 2);
    assert_eq!(favourite_hour, 22);
    assert_eq!(month_letters.concat(), "JFMAMJJASOND");
    assert_eq!(hour_labels, ["12 am", "6 am", "12 pm", "6 pm"]);
}

#[test]
fn the_saved_image_has_every_cover_of_the_summary() {
    let mut covers: Vec<ReviewBook> = (1..=6).map(|id| book(id, None, None)).collect();
    covers[1].cover = Some(PathBuf::from("/c/2.jpg"));
    let summary = ReviewCard::Summary {
        seconds: 0,
        finished: 6,
        pages: 0,
        longest_streak: None,
        top_author: None,
        top_genre: None,
        covers: covers.clone(),
    };
    let pictures: Vec<Option<PathBuf>> = image_covers(&summary)
        .into_iter()
        .map(|c| c.picture)
        .collect();
    let mut expected = vec![None; 6];
    expected[1] = Some(PathBuf::from("/c/2.jpg"));
    assert_eq!(pictures, expected);
    let titles: Vec<String> = image_covers(&summary)
        .into_iter()
        .map(|c| c.title)
        .collect();
    assert_eq!(
        titles[0], "Book 1",
        "a cover without a picture shows its title"
    );
    let totals = ReviewCard::Totals {
        seconds: 0,
        finished: 6,
        pages: 0,
        covers,
    };
    assert!(image_covers(&totals).is_empty(), "only the summary");
}
