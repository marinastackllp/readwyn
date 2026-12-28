use ryn_api::{BookId, Day, LibraryId, ReadingStats, ReviewBook, ShelfMonth, StatsRange, TopLists};
use ryn_view::stats::{
    StoryCard, day_month_year_long, range_sub, range_title, shelf_label, story_card_spoken,
};

fn polish() {
    ryn_text::set_language(ryn_text::Decision {
        language: "pl".to_owned(),
        wanted: "pl".to_owned(),
    });
    assert_eq!(ryn_text::language(), "pl");
}

fn book(id: u64) -> ReviewBook {
    ReviewBook {
        library: LibraryId("l".into()),
        book: BookId(id),
        title: format!("Book {id}"),
        authors: Vec::new(),
        cover: None,
        finished: Some(Day::new(2026, 5, 20)),
    }
}

fn month_stats() -> ReadingStats {
    ReadingStats {
        range: StatsRange::Month,
        first: Day::new(2026, 5, 1),
        last: Day::new(2026, 5, 31),
        previous: None,
        next: None,
        today: Day::new(2026, 5, 22),
        elapsed_days: 22,
        seconds: 0,
        undated_seconds: 0,
        bars: Vec::new(),
        finished: Vec::new(),
        finished_count: 0,
        finished_before: Some(0),
        pages: 0,
        paged_books: 0,
        words: 0,
        counted_books: 0,
        current_streak: 0,
        longest_streak: None,
        words_per_minute: None,
        by_hour: vec![0; 24],
        by_weekday: vec![0; 7],
        total_seconds: 0,
        average_seconds: None,
        busiest_hour: None,
        busiest_weekday: None,
        authors: TopLists::default(),
        genres: TopLists::default(),
        series: TopLists::default(),
        average_rating: None,
        rated_books: 0,
        review_years: Vec::new(),
        finished_libraries: Vec::new(),
    }
}

#[test]
fn the_shelf_names_each_month_alone_in_the_nominative() {
    ryn_test_rules::own_process!();
    polish();
    let shelf = [
        ShelfMonth {
            month: 1,
            books: vec![book(1)],
            more: 0,
        },
        ShelfMonth {
            month: 5,
            books: vec![book(2)],
            more: 3,
        },
    ];
    assert_eq!(shelf_label(&shelf[0]), "styczeń");
    assert_eq!(shelf_label(&shelf[1]), "maj · i\u{a0}jeszcze 3");
    let spoken = story_card_spoken(2026, &StoryCard::Shelf(&shelf), 0, 1);
    assert!(
        spoken.contains("miesiąc po miesiącu: styczeń, maj · i\u{a0}jeszcze 3."),
        "{spoken}"
    );
}

#[test]
fn the_title_of_a_month_names_the_month_alone_and_a_date_keeps_the_genitive() {
    ryn_test_rules::own_process!();
    polish();
    let stats = month_stats();
    assert_eq!(range_title(&stats), "maj 2026");
    assert_eq!(range_sub(&stats), "1\u{2060}–31\u{a0}maja");
    assert_eq!(
        day_month_year_long(Day::new(2026, 5, 20)),
        "20\u{a0}maja\u{a0}2026"
    );
}
