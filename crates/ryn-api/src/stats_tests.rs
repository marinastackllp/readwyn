use super::*;

#[test]
fn days_count_from_the_epoch() {
    assert_eq!(Day::new(1970, 1, 1).days_from_epoch(), 0);
    assert_eq!(Day::new(2026, 10, 22).days_from_epoch(), 20_748);
    assert_eq!(Day::from_epoch_days(20_748), Day::new(2026, 10, 22));
    assert_eq!(Day::new(2024, 2, 28).plus(1), Day::new(2024, 2, 29));
    assert_eq!(Day::new(2024, 12, 31).plus(1), Day::new(2025, 1, 1));
    assert_eq!(Day::from_epoch_days(-1), Day::new(1969, 12, 31));
}

#[test]
fn weekdays_start_on_monday() {
    // 22 October 2026 is a Thursday; 19 October a Monday.
    assert_eq!(Day::new(2026, 10, 22).weekday(), 3);
    assert_eq!(Day::new(2026, 10, 19).weekday(), 0);
    assert_eq!(Day::new(2026, 10, 25).weekday(), 6);
}

#[test]
fn months_have_their_days() {
    assert_eq!(Day::new(2026, 2, 10).days_in_month(), 28);
    assert_eq!(Day::new(2024, 2, 10).days_in_month(), 29);
    assert_eq!(Day::new(2026, 12, 1).days_in_month(), 31);
    assert_eq!(Day::new(2026, 11, 1).days_in_month(), 30);
    assert_eq!(Day::new(2000, 2, 1).days_in_month(), 29);
    assert_eq!(Day::new(1900, 2, 1).days_in_month(), 28);
    assert_eq!(Day::new(-4, 2, 1).days_in_month(), 29);
}

#[test]
fn the_days_of_a_month_agree_with_the_days_from_the_epoch() {
    for year in [1600, 1900, 1969, 1970, 2000, 2024, 2026, 2100] {
        for month in 1..=12u8 {
            let first = Day::new(year, month, 1);
            let next = if month == 12 {
                Day::new(year + 1, 1, 1)
            } else {
                Day::new(year, month + 1, 1)
            };
            let days = next.days_from_epoch() - first.days_from_epoch();
            assert_eq!(i64::from(first.days_in_month()), days, "{year}-{month}");
        }
    }
}

/// A client sends the day of a query: the count of its month must not overflow at
/// the last year or at a month that does not exist.
#[test]
fn the_days_of_a_month_never_overflow() {
    assert_eq!(Day::new(i32::MAX, 12, 1).days_in_month(), 31);
    assert_eq!(Day::new(i32::MIN, 1, 1).days_in_month(), 31);
    assert_eq!(Day::new(i32::MAX, 2, 1).days_in_month(), 28);
    assert_eq!(Day::new(2026, 255, 1).days_in_month(), 31);
    assert_eq!(Day::new(2026, 0, 1).days_in_month(), 31);
    assert_eq!(Day::new(2026, 13, 1).days_in_month(), 31);
}

#[test]
fn a_year_has_a_review_with_time_read_or_a_book_finished() {
    assert!(!has_review(0, 0));
    assert!(has_review(60, 0) && has_review(0, 1));
}

#[test]
fn the_card_of_the_library_takes_the_figures_of_the_summary_card() {
    let empty = YearReview {
        year: 2025,
        shelf: Vec::new(),
        authors: None,
        cards: Vec::new(),
    };
    assert_eq!(teaser_of(&empty, false), None);
    let review = YearReview {
        year: 2025,
        shelf: Vec::new(),
        authors: None,
        cards: vec![ReviewCard::Summary {
            seconds: 7200,
            finished: 4,
            pages: 900,
            longest_streak: None,
            top_author: Some("Kazuo Ishiguro".into()),
            top_genre: None,
            covers: Vec::new(),
        }],
    };
    assert_eq!(
        teaser_of(&review, false),
        Some(ReviewTeaser {
            year: 2025,
            seconds: 7200,
            finished: 4,
            closed: false,
            top_author: Some("Kazuo Ishiguro".into()),
            covers: Vec::new(),
        })
    );
    assert!(teaser_of(&review, true).is_some_and(|card| card.closed));
}

fn finished_book(pages: Option<u32>) -> FinishedBook {
    FinishedBook {
        library: LibraryId("home".into()),
        row: BookRow {
            id: BookId(7),
            title: "Walden".into(),
            authors: vec!["Henry David Thoreau".into()],
            series: None,
            status: None,
            shelves: Vec::new(),
            rating: None,
            percent_read: None,
            last_read: None,
            date_added: crate::Timestamp(0),
            languages: Vec::new(),
            formats: Vec::new(),
            readable: true,
            cover_path: None,
            thumb_path: None,
            highlights: 0,
            notes: 0,
            reviewed: false,
            series_group: None,
        },
        finished: Day::new(2025, 11, 30),
        rating: None,
        pages,
    }
}

/// A screen reader says the length of a book finished. The page count goes over the wire,
/// and a book without one sends none.
#[test]
fn a_finished_book_carries_its_page_count() {
    let paged = finished_book(Some(352));
    let json = serde_json::to_value(&paged).unwrap();
    assert_eq!(json["pages"], 352);
    assert_eq!(serde_json::from_value::<FinishedBook>(json).unwrap(), paged);
    // JSON without a page count is a book without one.
    let mut old = serde_json::to_value(finished_book(Some(352))).unwrap();
    old.as_object_mut().unwrap().remove("pages");
    assert_eq!(
        serde_json::from_value::<FinishedBook>(old).unwrap(),
        finished_book(None)
    );
    let unpaged = serde_json::to_value(finished_book(None)).unwrap();
    assert!(unpaged.get("pages").is_none(), "{unpaged}");
}

fn review_book(id: u64, cover: Option<&str>) -> ReviewBook {
    ReviewBook {
        library: LibraryId("home".into()),
        book: BookId(id),
        title: format!("Book {id}"),
        authors: Vec::new(),
        cover: cover.map(PathBuf::from),
        finished: Some(Day::new(2025, 12, id as u8)),
    }
}

fn summary_with(finished: u32, covers: Vec<ReviewBook>) -> YearReview {
    YearReview {
        year: 2025,
        shelf: Vec::new(),
        authors: None,
        cards: vec![ReviewCard::Summary {
            seconds: 7200,
            finished,
            pages: 900,
            longest_streak: None,
            top_author: None,
            top_genre: None,
            covers,
        }],
    }
}

#[test]
fn the_row_of_the_sidebar_takes_the_3_books_finished_last_the_latest_first() {
    // The summary card holds the covers the latest finished first: book 5 is the last.
    let covers = (1..=5)
        .rev()
        .map(|i| review_book(i, Some("c.jpg")))
        .collect();
    let teaser = teaser_of(&summary_with(5, covers), false).expect("a review");
    let ids: Vec<u64> = teaser.covers.iter().map(|b| b.book.0).collect();
    assert_eq!(ids, vec![5, 4, 3]);
    let one = teaser_of(&summary_with(1, vec![review_book(1, None)]), false).expect("a review");
    assert_eq!(one.covers, vec![review_book(1, None)]);
    let none = teaser_of(&summary_with(0, Vec::new()), false).expect("a review");
    assert!(none.covers.is_empty());
}

/// A Mac that does not know the shelf sends a review without it: the review reads with an
/// empty shelf and without authors, and a review with neither writes no field.
#[test]
fn a_review_without_a_shelf_reads_with_an_empty_shelf() {
    let review: YearReview = serde_json::from_str(r#"{"year":2026,"cards":[]}"#).unwrap();
    assert!(review.shelf.is_empty());
    assert_eq!(review.authors, None);
    assert_eq!(
        serde_json::to_string(&review).unwrap(),
        r#"{"year":2026,"cards":[]}"#
    );
    let with = YearReview {
        shelf: vec![ShelfMonth {
            month: 5,
            books: Vec::new(),
            more: 3,
        }],
        authors: Some(ReviewAuthors {
            count: 2,
            names: vec!["Ann Leckie".into(), "Ted Chiang".into()],
        }),
        ..review
    };
    let json = serde_json::to_string(&with).unwrap();
    assert_eq!(serde_json::from_str::<YearReview>(&json).unwrap(), with);
}
