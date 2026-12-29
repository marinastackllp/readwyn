use ryn_api::{
    BookId, BookRow, Day, Format, LibraryId, ReadingStats, ReviewAuthors, ReviewBook, ShelfMonth,
    StatsRange, Timestamp, TopLists,
};
use ryn_view::stats::{StoryCard, authors_text, range_title, story_card_spoken};

fn chinese() {
    ryn_text::set_language(ryn_text::Decision {
        language: "zh-Hans".to_owned(),
        wanted: "zh-Hans".to_owned(),
    });
    assert_eq!(ryn_text::language(), "zh-Hans");
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn each_list_joins_its_items_with_the_chinese_separator() {
    ryn_test_rules::own_process!();
    chinese();
    let authors = ReviewAuthors {
        count: 23,
        names: names(&["Kazuo Ishiguro", "Susanna Clarke", "Ted Chiang"]),
    };
    let tile = BookRow {
        id: BookId(1),
        title: "Good Omens".into(),
        authors: names(&["Neil Gaiman", "Terry Pratchett"]),
        series: None,
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: Vec::new(),
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    };
    let month = |month: u8, id: u64| ShelfMonth {
        month,
        books: vec![ReviewBook {
            library: LibraryId("l".into()),
            book: BookId(id),
            title: format!("Book {id}"),
            authors: Vec::new(),
            cover: None,
            finished: Some(Day::new(2026, 5, 20)),
        }],
        more: 0,
    };
    let shelf = [month(1, 1), month(5, 2)];
    for (what, text, list) in [
        (
            "the authors of a year in review",
            authors_text(&authors).line.unwrap_or_default(),
            "Kazuo Ishiguro、Susanna Clarke、Ted Chiang",
        ),
        (
            "the spoken months of the shelf",
            story_card_spoken(2026, &StoryCard::Shelf(&shelf), 0, 1),
            "1月、5月",
        ),
        (
            "a list with \"and\"",
            ryn_view::book::join_and(&names(&["甲", "乙", "丙"])),
            "甲、乙",
        ),
        (
            "the authors of a tile",
            ryn_view::library::tile_authors(&tile),
            "Neil Gaiman、Terry Pratchett",
        ),
    ] {
        assert!(text.contains(list), "{what}: {text}");
        assert!(!text.contains(", "), "{what}: {text}");
    }
}

#[test]
fn the_title_of_a_month_writes_the_year_first_in_chinese() {
    ryn_test_rules::own_process!();
    chinese();
    let stats = ReadingStats {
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
    };
    assert_eq!(range_title(&stats), "2026\u{2060}年\u{2060}5\u{2060}月");
}
