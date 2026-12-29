use super::*;
use ryn_api::{BookId, BookRow, FinishedBook, Format, LibraryId, ReviewBook, Streak, Timestamp};

#[test]
fn a_year_in_review_names_its_year_and_the_place_of_each_card() {
    assert_eq!(year_label(2026), "2026 in books");
    assert_eq!(year_title(2026), "Your 2026 in books");
    assert_eq!(card_place(0, 6), "1 of 6");
    assert_eq!(card_place(5, 6), "6 of 6");
}

#[test]
fn only_another_scope_loads_the_stats_again() {
    let mut state = StatsState::default();
    assert!(!state.choose_scope(false));
    assert!(state.choose_scope(true));
    assert!(state.all);
    assert!(!state.choose_scope(true));
    assert!(state.choose_scope(false));
    assert!(!state.all);
}

#[test]
fn a_new_range_holds_the_first_day_unless_the_range_holds_today() {
    let mut state = StatsState {
        stats: Some(stats(
            StatsRange::Month,
            Day::new(2026, 9, 1),
            Day::new(2026, 9, 30),
        )),
        ..StatsState::default()
    };
    state.choose_range(StatsRange::Week);
    assert_eq!(state.day, Some(Day::new(2026, 9, 1)));
    state.stats = Some(stats(
        StatsRange::Month,
        Day::new(2026, 10, 1),
        Day::new(2026, 10, 31),
    ));
    state.choose_range(StatsRange::Month);
    assert_eq!(state.day, None);
}

pub(crate) fn stats(range: StatsRange, first: Day, last: Day) -> ReadingStats {
    ReadingStats {
        range,
        first,
        last,
        previous: None,
        next: None,
        today: Day::new(2026, 10, 22),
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
fn times_read_read_as_hours_and_minutes() {
    assert_eq!(hours_minutes(0), "0 min");
    assert_eq!(hours_minutes(46 * 60 + 59), "46 min");
    assert_eq!(hours_minutes(21 * 3600 + 46 * 60), "21 h 46 min");
    assert_eq!(hours_minutes(22 * 3600), "22 h");
    assert_eq!(hours_minutes(1168 * 3600 + 44 * 60), "1,169 h");
}

#[test]
fn ranges_have_titles() {
    let week = stats(
        StatsRange::Week,
        Day::new(2026, 10, 19),
        Day::new(2026, 10, 25),
    );
    assert_eq!(range_title(&week), "19\u{2060}–25\u{a0}October\u{a0}2026");
    assert_eq!(range_sub(&week), "This week");
    let last = stats(
        StatsRange::Week,
        Day::new(2026, 10, 12),
        Day::new(2026, 10, 18),
    );
    assert_eq!(range_sub(&last), "Last week");
    let split = stats(
        StatsRange::Week,
        Day::new(2026, 9, 28),
        Day::new(2026, 10, 4),
    );
    assert_eq!(
        range_title(&split),
        "28\u{a0}September – 4\u{a0}October\u{a0}2026"
    );
    let month = stats(
        StatsRange::Month,
        Day::new(2026, 10, 1),
        Day::new(2026, 10, 31),
    );
    assert_eq!(range_title(&month), "October 2026");
    assert_eq!(range_sub(&month), "1\u{2060}–31\u{a0}October");
    let all = stats(
        StatsRange::AllTime,
        Day::new(2022, 3, 4),
        Day::new(2026, 10, 22),
    );
    assert_eq!(range_title(&all), "All time");
    assert_eq!(range_sub(&all), "Since March 2022");
}

#[test]
fn the_figures_say_what_they_count() {
    let mut s = stats(
        StatsRange::Month,
        Day::new(2026, 10, 1),
        Day::new(2026, 10, 31),
    );
    s.finished_count = 4;
    s.finished_before = Some(2);
    s.pages = 1286;
    s.paged_books = 4;
    s.words = 391_200;
    s.counted_books = 3;
    s.current_streak = 7;
    s.longest_streak = Some(Streak {
        days: 11,
        first: Day::new(2026, 10, 1),
        last: Day::new(2026, 10, 11),
    });
    s.words_per_minute = Some(284);
    s.average_rating = Some(4.375);
    s.rated_books = 4;
    let f = figures(&s);
    assert_eq!(f[0].line, "Up from 2 in September");
    assert_eq!(
        (f[1].value.as_str(), f[1].line.as_str()),
        ("1,286", "391,000 words in 3 of 4 books")
    );
    assert_eq!(
        (f[2].value.as_str(), f[2].line.as_str()),
        ("7 days", "Longest 11 days · 1\u{2060}–11\u{a0}Oct")
    );
    assert_eq!(f[3].value, "284");
    assert_eq!((f[4].value.as_str(), f[4].star), ("4.4", true));
    let empty = figures(&stats(
        StatsRange::Week,
        Day::new(2026, 10, 12),
        Day::new(2026, 10, 18),
    ));
    assert_eq!(empty[0].line, "None this week");
    assert_eq!(empty[2].line, "Read 5 minutes to start one");
    assert_eq!(empty[3].line, "Not enough reading this week");
    assert_eq!(words(3_640_000), "3.6 million");
}

#[test]
fn the_pages_and_the_button_of_books_finished_name_what_they_count_and_open() {
    let mut s = stats(
        StatsRange::Year,
        Day::new(2026, 1, 1),
        Day::new(2026, 12, 31),
    );
    assert_eq!(figures(&s)[1].label, "Pages of finished books");
    assert_eq!(all_finished(&s, 7), None);
    s.finished_count = 38;
    assert_eq!(all_finished(&s, 7).as_deref(), Some("All finished books"));
}

fn finished_book(id: u64) -> FinishedBook {
    FinishedBook {
        library: LibraryId("home".into()),
        row: BookRow {
            id: BookId(id),
            title: format!("Book {id}"),
            authors: vec![],
            series: None,
            status: None,
            shelves: vec![],
            rating: None,
            percent_read: None,
            last_read: None,
            date_added: Timestamp(0),
            languages: vec![],
            formats: vec![Format::Epub],
            readable: true,
            cover_path: None,
            thumb_path: None,
            highlights: 0,
            notes: 0,
            reviewed: false,
            series_group: None,
        },
        finished: Day::new(2026, 3, 1),
        rating: None,
        pages: None,
    }
}

#[test]
fn all_finished_shows_whenever_the_pane_shows_fewer_covers_than_the_range_has() {
    let mut s = stats(
        StatsRange::Year,
        Day::new(2026, 1, 1),
        Day::new(2026, 12, 31),
    );
    s.finished = (1..=12).map(finished_book).collect();
    s.finished_count = 12;
    assert_eq!(finished_shown(&s, 7), 12);
    assert_eq!(all_finished(&s, 7), None);
    assert_eq!(finished_shown(&s, 5), 10);
    assert_eq!(all_finished(&s, 5).as_deref(), Some("All finished books"));
    assert_eq!(finished_shown(&s, 0), 2);
    s.finished = (1..=20).map(finished_book).collect();
    s.finished_count = 20;
    assert_eq!(finished_shown(&s, 10), FINISHED_TILES);
    assert_eq!(all_finished(&s, 10).as_deref(), Some("All finished books"));
}

#[test]
fn bars_have_labels() {
    let bars: Vec<StatsBar> = (0..7)
        .map(|i| StatsBar {
            first: Day::new(2026, 10, 19).plus(i),
            seconds: 0,
        })
        .collect();
    assert_eq!(bar_labels(StatsRange::Week, &bars)[0], "Mon\u{a0}19");
    let months: Vec<StatsBar> = [(2022, 3), (2022, 4), (2023, 1)]
        .iter()
        .map(|(y, m)| StatsBar {
            first: Day::new(*y, *m, 1),
            seconds: 0,
        })
        .collect();
    assert_eq!(
        bar_labels(StatsRange::AllTime, &months),
        ["Mar\u{a0}2022", "", "2023"]
    );
    let mut s = stats(
        StatsRange::Week,
        Day::new(2026, 10, 19),
        Day::new(2026, 10, 25),
    );
    assert_eq!((hour_caption(&s), weekday_caption(&s)), (None, None));
    s.busiest_hour = Some(2);
    s.busiest_weekday = Some(4);
    assert_eq!(hour_caption(&s).unwrap(), "Most at 2 am");
    assert_eq!(weekday_caption(&s).unwrap(), "Most on Fridays");
    assert_eq!(average(&s), None);
    s.average_seconds = Some(59 * 60);
    assert_eq!(average(&s).unwrap(), "Daily average 59 min");
    s.range = StatsRange::Year;
    s.average_seconds = Some(19 * 3600);
    assert_eq!(average(&s).unwrap(), "Monthly average 19 h");
    s.average_seconds = Some(20);
    assert_eq!(average(&s).unwrap(), "Monthly average under 1 min");
    s.range = StatsRange::Month;
    assert_eq!(average(&s).unwrap(), "Daily average under 1 min");
    s.average_seconds = Some(0);
    assert_eq!(average(&s).unwrap(), "Daily average 0 min");
}

#[test]
fn the_card_of_the_library_and_the_cards_of_the_story() {
    let card = ReviewTeaser {
        year: 2026,
        seconds: 214 * 3600 + 100,
        finished: 38,
        top_author: Some("Kazuo Ishiguro".into()),
        closed: false,
        covers: Vec::new(),
    };
    assert_eq!(
        card_line(&card),
        "38 books, 214 hours for an average reader, and your top author. A short story of \
         your year."
    );
    let totals = ReviewCard::Totals {
        seconds: 214 * 3600,
        finished: 38,
        pages: 12_904,
        covers: Vec::new(),
    };
    let text = card_text(2026, &totals);
    assert_eq!(text.big.as_deref(), Some("214"));
    assert_eq!(text.headline, "hours of reading");
    assert_eq!(
        text.line.as_deref(),
        Some("That is how long an average reader takes for your 38 books and their 12,904 pages.")
    );
    let unpaged = ReviewCard::Totals {
        seconds: 64 * 3600,
        finished: 8,
        pages: 0,
        covers: Vec::new(),
    };
    assert_eq!(
        card_text(2026, &unpaged).line.as_deref(),
        Some("That is how long an average reader takes for your 8 books.")
    );
    let book = ReviewBook {
        library: ryn_api::LibraryId("l".into()),
        book: ryn_api::BookId(1),
        title: "Project Hail Mary".into(),
        authors: Vec::new(),
        cover: None,
        finished: Some(Day::new(2026, 9, 14)),
    };
    let fastest = ReviewCard::FastestFinish {
        book,
        days: 4,
        started: Day::new(2026, 9, 11),
        pages: Some(476),
    };
    let text = card_text(2026, &fastest);
    assert_eq!(text.headline, "days for Project Hail Mary");
    assert_eq!(
        text.line.as_deref(),
        Some("476 pages, from 11 to 14\u{a0}September")
    );
    assert_eq!(stars_text(18), "★★★★½");
    assert_eq!(stars_text(17), "★★★★¼");
    assert_eq!(hour_name(22), "10 pm");
    assert_eq!(image_name(2026), "Readwyn 2026 in books.png");
    assert!(on_accent(0, &StoryCard::Review(&totals)));
    assert!(!on_accent(1, &StoryCard::Review(&totals)));
    assert!(on_accent(2, &StoryCard::Framing(Framing::Rain)));
    assert!(!on_accent(3, &StoryCard::Framing(Framing::Rain)));
    let summary = ReviewCard::Summary {
        seconds: 0,
        finished: 1,
        pages: 0,
        longest_streak: None,
        top_author: None,
        top_genre: None,
        covers: Vec::new(),
    };
    assert!(
        !on_accent(8, &StoryCard::Review(&summary)),
        "the summary is on the panel"
    );
    let words = ReviewCard::MostHighlighted {
        book: ReviewBook {
            library: ryn_api::LibraryId("home".into()),
            book: ryn_api::BookId(1),
            title: "Piranesi".into(),
            authors: vec!["Susanna Clarke".into()],
            cover: None,
            finished: None,
        },
        highlights: 3,
        quote: "The beauty of the house is immeasurable".into(),
        made: ryn_api::Day::new(2026, 3, 1),
    };
    assert!(
        on_accent(1, &StoryCard::Review(&words)),
        "the words that stayed are always on the accent"
    );
}

#[test]
fn the_story_moves_card_by_card() {
    let mut s = StatsState::default();
    s.open_story(2026);
    let story = s.story.as_mut().unwrap();
    assert!(!story.forward(), "no cards yet");
    story.review = Some(YearReview {
        year: 2026,
        shelf: Vec::new(),
        authors: None,
        cards: vec![
            ReviewCard::LongestStreak {
                streak: Streak {
                    days: 2,
                    first: Day::new(2026, 1, 1),
                    last: Day::new(2026, 1, 2),
                },
            };
            3
        ],
    });
    assert_eq!(story.count(), 7);
    for _ in 0..6 {
        assert!(story.forward());
    }
    assert!(story.is_last());
    assert!(!story.forward());
    assert!(story.back());
    assert_eq!(story.index, 5);
}

fn october() -> ReadingStats {
    stats(
        StatsRange::Month,
        Day::new(2026, 10, 1),
        Day::new(2026, 10, 31),
    )
}

fn september() -> ReadingStats {
    stats(
        StatsRange::Month,
        Day::new(2026, 9, 1),
        Day::new(2026, 9, 30),
    )
}

#[test]
fn a_count_needs_a_library_unless_it_counts_all_libraries() {
    let mut state = StatsState::default();
    assert_eq!(state.load_request(None), None);
    assert_eq!(state.counts_asked.last(), 0, "no count started");
    state.all = true;
    let request = state.load_request(None).unwrap();
    assert_eq!(request.query.scope, StatsScope::All);
    assert_eq!(request.turn, 1);
}

#[test]
fn a_count_shows_the_kept_figures_of_its_query_at_once() {
    let id = ryn_api::LibraryId("l".into());
    let mut state = StatsState::default();
    let first = state.load_request(Some(&id)).unwrap();
    assert!(!first.kept_shows);
    assert_eq!(state.stats, None);
    assert!(!state.stale);

    assert_eq!(
        state.apply_stats(october(), first.clone()),
        StatsApplied::Shown
    );
    state.stats = Some(september());

    let again = state.load_request(Some(&id)).unwrap();
    assert!(again.kept_shows);
    assert_eq!(again.turn, first.turn + 1);
    assert_eq!(state.stats, Some(october()));
    assert!(state.stale);
}

fn counted(library: &LibraryId, figures: ReadingStats) -> StatsState {
    let mut state = StatsState::default();
    let request = state.load_request(Some(library)).unwrap();
    state.apply_stats(figures, request);
    state
}

#[test]
fn a_failed_count_of_another_scope_leaves_no_figures() {
    let home = LibraryId("home".into());
    let kids = LibraryId("kids".into());

    let mut state = counted(&home, october());
    let request = state.load_request(Some(&kids)).unwrap();
    assert_eq!(state.stats, Some(october()), "until the reply");
    state.fail_count(&request);
    assert_eq!(state.stats, None, "another library");

    let mut state = counted(&home, october());
    state.choose_scope(true);
    let request = state.load_request(Some(&home)).unwrap();
    state.fail_count(&request);
    assert_eq!(state.stats, None, "all libraries");

    let mut state = StatsState::default();
    state.choose_scope(true);
    let request = state.load_request(Some(&home)).unwrap();
    state.apply_stats(october(), request);
    let of_imac = LibraryId("imac".into());
    let request = state.load_request(Some(&of_imac)).unwrap();
    state.fail_count(&request);
    assert_eq!(state.stats, None, "all libraries of another Mac");
}

#[test]
fn a_failed_count_keeps_the_figures_of_its_own_scope() {
    let home = LibraryId("home".into());
    let kids = LibraryId("kids".into());

    let mut state = counted(&home, october());
    state.choose_range(StatsRange::Week);
    let request = state.load_request(Some(&home)).unwrap();
    state.fail_count(&request);
    assert_eq!(state.stats, Some(october()), "another range");

    let of_kids = state.load_request(Some(&kids)).unwrap();
    state.choose_range(StatsRange::Month);
    let of_home = state.load_request(Some(&home)).unwrap();
    state.fail_count(&of_kids);
    assert_eq!(state.stats, Some(october()), "an older count");
    state.fail_count(&of_home);
    assert_eq!(state.stats, Some(october()), "the kept figures");
}

#[test]
fn an_older_count_is_kept_and_does_not_show() {
    let id = ryn_api::LibraryId("l".into());
    let mut state = StatsState::default();
    let older = state.load_request(Some(&id)).unwrap();
    state.all = true;
    let newer = state.load_request(Some(&id)).unwrap();

    assert_eq!(
        state.apply_stats(september(), older.clone()),
        StatsApplied::Stale
    );
    assert_eq!(state.stats, None);
    assert_eq!(state.kept(&older.query), Some(&september()));

    state.stale = true;
    assert_eq!(state.apply_stats(october(), newer), StatsApplied::Shown);
    assert_eq!(state.stats, Some(october()));
    assert!(!state.stale);
}

#[test]
fn a_story_is_of_one_library() {
    let id = ryn_api::LibraryId("l".into());
    let one = StoryRequest::new(2025, &id);
    assert_eq!(one.year, 2025);
    assert_eq!(one.query.scope, StatsScope::Library(id));
    assert_eq!(one.query.range, StatsRange::Year);
}

#[test]
fn the_cards_go_only_to_the_story_of_their_year() {
    let review = YearReview {
        year: 2026,
        shelf: Vec::new(),
        authors: None,
        cards: Vec::new(),
    };
    let mut state = StatsState::default();
    let mut asked = StoryRequest::new(2026, &ryn_api::LibraryId("home".into()));
    state.apply_story(review.clone(), &asked);
    assert_eq!(state.story, None);
    state.open_story(2025);
    state.apply_story(review.clone(), &asked);
    assert_eq!(state.story.as_ref().unwrap().review, None);
    asked.seq = state.open_story(2026);
    state.apply_story(review.clone(), &asked);
    assert_eq!(state.story.as_ref().unwrap().review, Some(review));
}

#[test]
fn the_card_of_the_library_closes_once() {
    let home = LibraryId("home".into());
    let mut state = StatsState::default();
    assert!(!state.story_closes_card(2026));
    assert_eq!(state.close_card(&home), None);
    state.apply_review_card(
        &home,
        Some(ReviewTeaser {
            year: 2026,
            seconds: 0,
            finished: 1,
            top_author: None,
            closed: false,
            covers: Vec::new(),
        }),
    );
    assert!(state.story_closes_card(2026));
    assert!(!state.story_closes_card(2025));
    assert_eq!(state.close_card(&home), Some(2026));
    assert_eq!(state.shown_card(), None);
    assert_eq!(state.close_card(&home), None);
    assert!(!state.story_closes_card(2026));
}

#[test]
fn the_row_of_the_sidebar_stays_for_the_season_after_the_card_closes() {
    let home = LibraryId("home".into());
    let mut state = StatsState::default();
    assert_eq!(
        state.season_card().map(|c| c.year),
        None,
        "outside the season"
    );
    let teaser = ReviewTeaser {
        year: 2026,
        seconds: 3600,
        finished: 1,
        top_author: None,
        closed: false,
        covers: Vec::new(),
    };
    state.apply_review_card(&home, Some(teaser.clone()));
    assert_eq!(state.season_card().map(|c| c.year), Some(2026));
    assert_eq!(state.close_card(&home), Some(2026));
    assert_eq!(
        state.season_card().map(|c| c.year),
        Some(2026),
        "after the card closes"
    );
    state.apply_review_card(
        &home,
        Some(ReviewTeaser {
            closed: true,
            ..teaser
        }),
    );
    assert_eq!(state.shown_card(), None);
    assert_eq!(state.season_card().map(|c| c.year), Some(2026));
    state.apply_review_card(&home, None);
    assert_eq!(state.season_card().map(|c| c.year), None, "8\u{a0}January");
}

fn finished_cover(id: u64) -> ReviewBook {
    ReviewBook {
        library: LibraryId("home".into()),
        book: BookId(id),
        title: format!("Book {id}"),
        authors: Vec::new(),
        cover: None,
        finished: Some(Day::new(2026, 11, id as u8)),
    }
}

fn season(finished: u32, covers: Vec<ReviewBook>) -> ReviewTeaser {
    ReviewTeaser {
        year: 2026,
        seconds: 3600,
        finished,
        top_author: None,
        closed: false,
        covers,
    }
}

#[test]
fn a_reply_asked_before_the_close_leaves_the_card_closed() {
    let home = LibraryId("home".into());
    let kids = LibraryId("kids".into());
    let open = season(1, Vec::new());
    let mut state = StatsState::default();
    state.apply_review_card(&home, Some(open.clone()));
    assert_eq!(state.close_card(&home), Some(2026));

    state.apply_review_card(&home, Some(season(2, Vec::new())));
    assert_eq!(state.shown_card(), None);
    assert_eq!(
        state.season_card().map(|c| (c.year, c.finished)),
        Some((2026, 2)),
        "the row of the sidebar takes the new figures"
    );

    state.apply_review_card(&kids, Some(open.clone()));
    assert_eq!(
        state.shown_card(),
        Some(&open),
        "the card of another library"
    );
    let next = ReviewTeaser { year: 2027, ..open };
    state.apply_review_card(&home, Some(next.clone()));
    assert_eq!(state.shown_card(), Some(&next), "the card of the next year");
}

#[test]
fn the_row_of_the_sidebar_stacks_the_book_finished_last_in_front() {
    let card = season(
        5,
        vec![finished_cover(5), finished_cover(4), finished_cover(3)],
    );
    let back_to_front: Vec<u64> = row_stack(&card).iter().map(|b| b.book.0).collect();
    assert_eq!(back_to_front, vec![3, 4, 5]);
    assert_eq!(row_line(&card), "5 books · See your year");
    assert_eq!(
        row_description(&card),
        "5 books finished. A short story of your year, card by card. Every year is in Stats."
    );

    let one = season(1, vec![finished_cover(1)]);
    assert_eq!(row_stack(&one).len(), 1);
    assert_eq!(row_line(&one), "1 book · See your year");
    assert_eq!(
        row_description(&one),
        "1 book finished. A short story of your year, card by card. Every year is in Stats."
    );

    let none = season(0, Vec::new());
    assert!(row_stack(&none).is_empty());
    assert_eq!(row_line(&none), "See your year");
    assert_eq!(
        row_description(&none),
        "A short story of your year, card by card. Every year is in Stats."
    );
}

#[test]
fn the_empty_lines_name_the_range() {
    assert_eq!(
        no_finished_text(StatsRange::Week),
        "No books finished this week."
    );
    assert_eq!(
        no_finished_text(StatsRange::AllTime),
        "No books finished this time."
    );
    assert_eq!(
        no_reading_text(StatsRange::Month),
        "No reading in Readwyn this month"
    );
    assert_eq!(
        no_reading_text(StatsRange::AllTime),
        "No reading in Readwyn yet"
    );
}

#[test]
fn the_saved_image_shows_the_summary_card() {
    let mut s = StatsState::default();
    s.open_story(2026);
    let story = s.story.as_mut().expect("the story is open");
    assert_eq!(story.image_card(), None, "no cards yet");
    let streak = ReviewCard::LongestStreak {
        streak: Streak {
            days: 2,
            first: Day::new(2026, 1, 1),
            last: Day::new(2026, 1, 2),
        },
    };
    story.review = Some(YearReview {
        year: 2026,
        shelf: Vec::new(),
        authors: None,
        cards: vec![streak.clone()],
    });
    assert_eq!(story.image_card(), None, "no summary card");
    let summary = ReviewCard::Summary {
        seconds: 0,
        finished: 1,
        pages: 0,
        longest_streak: None,
        top_author: None,
        top_genre: None,
        covers: Vec::new(),
    };
    story.review = Some(YearReview {
        year: 2026,
        shelf: Vec::new(),
        authors: None,
        cards: vec![streak.clone(), summary.clone(), streak],
    });
    assert_eq!(story.image_card(), Some(&summary));
}

#[test]
fn a_section_of_stats_shows_only_with_its_figures() {
    let mut s = stats(
        StatsRange::Month,
        Day::new(2026, 10, 1),
        Day::new(2026, 10, 31),
    );
    assert_eq!(
        sections(&s),
        StatsSections {
            when: false,
            tops: false,
            years: false,
        }
    );
    s.seconds = 60;
    s.genres.by_books.push(TopEntry {
        key: "fantasy".into(),
        name: "Fantasy".into(),
        seconds: 0,
        books: 1,
        libraries: Vec::new(),
    });
    assert_eq!(
        sections(&s),
        StatsSections {
            when: true,
            tops: false,
            years: false,
        }
    );
    s.series.by_time.push(TopEntry {
        key: "Discworld".into(),
        name: "Discworld".into(),
        seconds: 60,
        books: 0,
        libraries: Vec::new(),
    });
    s.review_years.push(2025);
    assert_eq!(
        sections(&s),
        StatsSections {
            when: true,
            tops: true,
            years: true,
        }
    );
}

#[test]
fn the_period_has_words_for_a_screen_reader() {
    let month = stats(
        StatsRange::Month,
        Day::new(2026, 10, 1),
        Day::new(2026, 10, 31),
    );
    assert_eq!(
        period_spoken(&month),
        "October 2026, 1\u{2060}–31\u{a0}October"
    );
    let year = stats(
        StatsRange::Year,
        Day::new(2025, 1, 1),
        Day::new(2025, 12, 31),
    );
    assert_eq!(period_spoken(&year), "2025, January to December");
}

#[test]
fn the_books_and_the_top_lists_have_words_for_a_screen_reader() {
    assert_eq!(time_spoken(45 * 60), "45 minutes");
    assert_eq!(time_spoken(2 * 3600), "2 hours");
    assert_eq!(time_spoken(69 * 3600 + 23 * 60), "69 hours 23 minutes");
    assert_eq!(time_spoken(3600 + 60), "1 hour 1 minute");
    assert_eq!(rating_spoken(20), "5 stars");
    assert_eq!(rating_spoken(18), "4 and a half stars");
    assert_eq!(rating_spoken(4), "1 star");
    assert_eq!(rating_spoken(2), "half a star");
    assert_eq!(rating_spoken(15), "3.75 of 5 stars");
    assert_eq!(
        finished_spoken("Dune", Day::new(2024, 3, 1), None, Some(20)),
        "Dune, finished 1\u{a0}March\u{a0}2024, 5 stars"
    );
    assert_eq!(
        finished_spoken("Walden", Day::new(2026, 10, 3), None, None),
        "Walden, finished 3\u{a0}October\u{a0}2026"
    );
    assert_eq!(
        finished_spoken("Walden", Day::new(2025, 3, 14), Some(0), Some(0)),
        "Walden, finished 14\u{a0}March\u{a0}2025"
    );
    let entry = TopEntry {
        key: "Frank Herbert".into(),
        name: "Frank Herbert".into(),
        seconds: 69 * 3600 + 23 * 60,
        books: 1,
        libraries: Vec::new(),
    };
    assert_eq!(
        top_spoken(1, &entry),
        "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished"
    );
    let none = TopEntry { books: 0, ..entry };
    assert_eq!(
        top_spoken(2, &none),
        "2. Frank Herbert: 69 hours 23 minutes read, 0 books finished"
    );
}

#[test]
fn the_status_of_stats_says_the_period_and_its_figures() {
    let mut year = stats(
        StatsRange::Year,
        Day::new(2025, 1, 1),
        Day::new(2025, 12, 31),
    );
    year.seconds = 523 * 3600;
    year.total_seconds = year.seconds;
    year.finished_count = 3;
    year.pages = 1286;
    assert_eq!(
        summary_spoken(&year),
        "523 hours read, 3 books finished, 1,286 pages of finished books"
    );
    assert_eq!(
        period_status_spoken(&year),
        "2025, January to December. 523 hours read, 3 books finished, 1,286 pages of finished books"
    );
    year.seconds = 45 * 60;
    year.total_seconds = year.seconds;
    year.finished_count = 1;
    year.pages = 1;
    assert_eq!(
        summary_spoken(&year),
        "45 minutes read, 1 book finished, 1 page of finished books"
    );
}

#[test]
fn the_status_of_all_time_says_the_time_of_the_headline() {
    let mut all = stats(
        StatsRange::AllTime,
        Day::new(2022, 3, 4),
        Day::new(2026, 10, 22),
    );
    all.undated_seconds = 64 * 3600;
    all.total_seconds = 64 * 3600;
    assert_eq!(total_time(&all), "64 h");
    assert_eq!(
        summary_spoken(&all),
        "64 hours read, 0 books finished, 0 pages of finished books"
    );
}

#[test]
fn a_card_of_the_story_has_one_text_with_the_right_plural() {
    let one = ReviewCard::Totals {
        seconds: 0,
        finished: 1,
        pages: 1,
        covers: Vec::new(),
    };
    assert_eq!(
        card_text(2022, &one).line.as_deref(),
        Some("That is 1 page.")
    );
    assert_eq!(
        card_spoken(2022, &one, 0, 4),
        "2022 in books. 1 book finished. That is 1 page. 1 of 4."
    );
    let totals = ReviewCard::Totals {
        seconds: 214 * 3600,
        finished: 1,
        pages: 1,
        covers: Vec::new(),
    };
    assert_eq!(
        card_text(2026, &totals).line.as_deref(),
        Some("That is how long an average reader takes for your book and its 1 page.")
    );
    let book = |title: &str, day: u8| ReviewBook {
        library: ryn_api::LibraryId("l".into()),
        book: ryn_api::BookId(1),
        title: title.into(),
        authors: vec!["Ann Lee".into()],
        cover: None,
        finished: Some(Day::new(2026, 1, day)),
    };
    let first_last = ReviewCard::FirstLast {
        first: book("Dune", 3),
        last: book("Walden", 30),
    };
    assert_eq!(
        card_spoken(2026, &first_last, 1, 6),
        "From January to December. Your first book and your last. \
         Dune, First · finished 3\u{a0}January. Walden, Last · finished 30\u{a0}January. 2 of 6."
    );
}

#[test]
fn a_finished_book_says_its_length() {
    assert_eq!(
        finished_spoken("Walden", Day::new(2025, 11, 30), Some(352), None),
        "Walden, finished 30\u{a0}November\u{a0}2025, 352 pages"
    );
    assert_eq!(
        finished_spoken("Middlemarch", Day::new(2025, 6, 21), Some(1024), Some(18)),
        "Middlemarch, finished 21\u{a0}June\u{a0}2025, 1,024 pages, 4 and a half stars"
    );
    assert_eq!(
        finished_spoken("A Leaflet", Day::new(2025, 2, 9), Some(1), None),
        "A Leaflet, finished 9\u{a0}February\u{a0}2025, 1 page"
    );
}

#[test]
fn today_shows_away_from_today_and_goes_back_to_it() {
    let mut state = StatsState {
        stats: Some(stats(
            StatsRange::Week,
            Day::new(2024, 12, 30),
            Day::new(2025, 1, 5),
        )),
        day: Some(Day::new(2024, 12, 30)),
        ..StatsState::default()
    };
    assert!(state.today_shows());
    state.go_today();
    assert_eq!(state.day, None);
    state.stats = Some(stats(
        StatsRange::Week,
        Day::new(2026, 10, 19),
        Day::new(2026, 10, 25),
    ));
    assert!(!state.today_shows(), "the week holds today");
    state.stats = Some(stats(
        StatsRange::AllTime,
        Day::new(2022, 3, 4),
        Day::new(2026, 10, 22),
    ));
    assert!(!state.today_shows(), "All time always holds today");
    state.stats = None;
    assert!(!state.today_shows());
}

#[test]
fn the_streak_of_today_over_a_range_without_a_streak_names_the_longest() {
    let mut s = stats(
        StatsRange::Week,
        Day::new(2024, 12, 30),
        Day::new(2025, 1, 5),
    );
    s.current_streak = 1;
    let f = figures(&s);
    assert_eq!(
        (f[2].value.as_str(), f[2].line.as_str()),
        ("1 day", "Longest this week: none")
    );
    s.range = StatsRange::Year;
    assert_eq!(figures(&s)[2].line, "Longest this year: none");
}

#[test]
fn the_time_without_a_date_is_named_in_every_range() {
    let mut all = stats(
        StatsRange::AllTime,
        Day::new(2025, 3, 1),
        Day::new(2026, 10, 22),
    );
    all.undated_seconds = 231 * 3600;
    all.total_seconds = 231 * 3600;
    assert_eq!(
        empty_chart_text(&all),
        "231 h from the e-reader without a date. The bars show only the time from the Readwyn \
         reader."
    );
    assert_eq!(undated_note(&all), None, "the place of the chart says it");
    assert!(
        !reader_label_shows(&all),
        "the headline is not only from the reader"
    );
    all.seconds = 3600;
    all.total_seconds += 3600;
    assert_eq!(
        undated_note(&all).as_deref(),
        Some(
            "1 h from the Readwyn reader by month, and 231 h from the e-reader without a date. \
             The bars show the time with a date."
        )
    );
    let mut year = stats(
        StatsRange::Year,
        Day::new(2025, 1, 1),
        Day::new(2025, 12, 31),
    );
    assert_eq!(undated_note(&year), None);
    assert_eq!(empty_chart_text(&year), "No reading in Readwyn this year");
    assert!(reader_label_shows(&year));
    year.undated_seconds = 231 * 3600;
    assert_eq!(
        undated_note(&year).as_deref(),
        Some("The time from the e-reader has no dates, so only All time counts it.")
    );
    assert_eq!(empty_chart_text(&year), "No reading in Readwyn this year");
    assert!(
        reader_label_shows(&year),
        "the headline is the time of the reader"
    );
    year.seconds = 3600;
    assert_eq!(
        undated_note(&year),
        None,
        "the headline is the time of the reader"
    );
    let empty = stats(
        StatsRange::AllTime,
        Day::new(2026, 11, 1),
        Day::new(2026, 11, 24),
    );
    assert_eq!(empty_chart_text(&empty), "No reading in Readwyn yet");
    assert!(reader_label_shows(&empty));
}

#[test]
fn the_summary_shows_a_time_under_an_hour_in_minutes() {
    let summary = |seconds: u64| ReviewCard::Summary {
        seconds,
        finished: 8,
        pages: 0,
        longest_streak: None,
        top_author: Some("Isaac Asimov".into()),
        top_genre: None,
        covers: Vec::new(),
    };
    let values = |seconds: u64| -> Vec<String> {
        summary_figures(&summary(seconds))
            .into_iter()
            .map(|(value, _)| value)
            .collect()
    };
    assert_eq!(values(1800), ["30 min", "8", "Isaac Asimov"]);
    assert_eq!(values(30), ["8", "Isaac Asimov"]);
    let some = summary_figures(&summary(214 * 3600));
    assert_eq!(some[0], ("214 h".to_owned(), "for an average reader"));
    assert_eq!(some.len(), 3);
}

#[test]
fn the_author_and_the_genre_say_that_the_time_is_for_an_average_reader() {
    let author = |seconds: u64, books: u32| ReviewCard::TopAuthor {
        name: "Kazuo Ishiguro".into(),
        seconds,
        books,
        covers: Vec::new(),
    };
    let line = |card: &ReviewCard| card_text(2026, card).line.unwrap_or_default();
    assert_eq!(
        line(&author(22 * 3600 + 600, 4)),
        "22 hours for an average reader, with 4 of their books"
    );
    assert_eq!(
        line(&author(3600, 1)),
        "1 hour for an average reader, with 1 of their books"
    );
    assert_eq!(
        line(&author(45 * 60, 1)),
        "45 minutes for an average reader, with 1 of their books"
    );
    assert_eq!(line(&author(0, 3)), "3 of their books finished");
    assert_eq!(line(&author(30, 1)), "1 of their books finished");
    let genre = ReviewCard::TopGenre {
        name: "Literary fiction".into(),
        seconds: 88 * 3600,
        books: 14,
        share: 41,
        top: Vec::new(),
    };
    assert_eq!(
        line(&genre),
        "41% of your time for an average reader, in 14 books"
    );
}

#[test]
fn a_top_genre_without_a_finished_book_names_no_count() {
    let genre = ReviewCard::TopGenre {
        name: "Fantasy".into(),
        seconds: 40 * 60,
        books: 0,
        share: 86,
        top: Vec::new(),
    };
    let line = card_text(2026, &genre).line.unwrap_or_default();
    assert_eq!(line, "86% of your time for an average reader");
}

#[test]
fn the_totals_of_a_time_under_a_minute_show_the_books() {
    let totals = |seconds: u64| ReviewCard::Totals {
        seconds,
        finished: 2,
        pages: 0,
        covers: Vec::new(),
    };
    let text = card_text(2026, &totals(30));
    assert_eq!(text.big.as_deref(), Some("2"));
    assert_eq!(text.headline, "books finished");
    let text = card_text(2026, &totals(45 * 60));
    assert_eq!(text.big.as_deref(), Some("45"));
    assert_eq!(text.headline, "minutes of reading");
}
