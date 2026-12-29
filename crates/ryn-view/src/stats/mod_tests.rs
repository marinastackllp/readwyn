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
    assert_eq!(hours_minutes(99 * 3600 + 59 * 60), "99 h 59 min");
    assert_eq!(hours_minutes(100 * 3600 + 29 * 60), "100 h");
    assert_eq!(hours_minutes(1168 * 3600 + 44 * 60), "1,169 h");
}

#[test]
fn ranges_have_titles() {
    use StatsRange::{AllTime, Month, Week, Year};
    for (range, first, last, title, sub) in [
        (
            Week,
            (2026, 10, 19),
            (2026, 10, 25),
            "19\u{2060}–25\u{a0}October\u{a0}2026",
            "This week",
        ),
        (
            Week,
            (2026, 10, 12),
            (2026, 10, 18),
            "12\u{2060}–18\u{a0}October\u{a0}2026",
            "Last week",
        ),
        (
            Week,
            (2026, 9, 28),
            (2026, 10, 4),
            "28\u{a0}September – 4\u{a0}October\u{a0}2026",
            "Monday to Sunday",
        ),
        (
            Week,
            (2024, 12, 30),
            (2025, 1, 5),
            "30\u{a0}December\u{a0}2024 – 5\u{a0}January\u{a0}2025",
            "Monday to Sunday",
        ),
        (
            Month,
            (2026, 10, 1),
            (2026, 10, 31),
            "October 2026",
            "1\u{2060}–31\u{a0}October",
        ),
        (
            Year,
            (2026, 1, 1),
            (2026, 12, 31),
            "2026",
            "January to December",
        ),
        (
            AllTime,
            (2022, 3, 4),
            (2026, 10, 22),
            "All time",
            "Since March 2022",
        ),
    ] {
        let day = |(year, month, day)| Day::new(year, month, day);
        let shown = stats(range, day(first), day(last));
        assert_eq!(range_title(&shown), title);
        assert_eq!(range_sub(&shown), sub, "{title}");
    }
}

#[test]
fn a_date_in_words_names_each_month() {
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    for (month, name) in (1..).zip(months) {
        let first = Day::new(2025, month, 1);
        let title = range_title(&stats(StatsRange::Month, first, first.plus(27)));
        assert_eq!(title, format!("{name} 2025"));
        assert_eq!(
            day_month_year_long(Day::new(2025, month, 3)),
            format!("3\u{a0}{name}\u{a0}2025")
        );
    }
}

fn week() -> ReadingStats {
    stats(
        StatsRange::Week,
        Day::new(2026, 10, 19),
        Day::new(2026, 10, 25),
    )
}

fn year() -> ReadingStats {
    stats(
        StatsRange::Year,
        Day::new(2026, 1, 1),
        Day::new(2026, 12, 31),
    )
}

fn all_time() -> ReadingStats {
    stats(
        StatsRange::AllTime,
        Day::new(2022, 3, 4),
        Day::new(2026, 10, 22),
    )
}

#[test]
fn books_finished_compares_with_the_range_before() {
    for (range, count, before, line) in [
        (october(), 4, Some(2), "Up from 2 in September"),
        (october(), 1, Some(3), "Down from 3 in September"),
        (year(), 38, Some(31), "Up from 31 in 2025"),
        (week(), 1, Some(0), "Up from 0 the week before"),
        (week(), 2, Some(2), "As many as the week before"),
        (week(), 0, Some(0), "None this week"),
        (all_time(), 38, None, "Since 2022"),
        (all_time(), 0, None, "None yet"),
    ] {
        let figure = &figures(&ReadingStats {
            finished_count: count,
            finished_before: before,
            ..range
        })[0];
        assert_eq!(figure.label, "Books finished");
        assert_eq!(
            (figure.value.as_str(), figure.line.as_str()),
            (count.to_string().as_str(), line)
        );
    }
}

#[test]
fn the_pages_say_how_many_words_or_books_they_count() {
    for (finished, paged, counted, words, line) in [
        (0, 0, 0, 0, "No books finished"),
        (1, 1, 1, 93_000, "93,000 words"),
        (4, 4, 3, 391_200, "391,000 words in 3 of 4 books"),
        (38, 38, 33, 3_640_000, "3.6 million words in 33 of 38 books"),
        (4, 4, 0, 0, "In 4 books"),
        (4, 3, 0, 0, "In 3 of 4 books"),
    ] {
        let figure = &figures(&ReadingStats {
            finished_count: finished,
            pages: 1286,
            paged_books: paged,
            counted_books: counted,
            words,
            ..october()
        })[1];
        assert_eq!(figure.label, "Pages of finished books");
        assert_eq!(
            (figure.value.as_str(), figure.line.as_str()),
            ("1,286", line)
        );
    }
    assert_eq!(words(999), "999");
    assert_eq!(words(1000), "1,000");
    assert_eq!(words(1_000_000), "1 million");
}

#[test]
fn the_streak_names_the_longest_streak_and_its_days() {
    let longest = |days, first: (i32, u8, u8), last: (i32, u8, u8)| {
        Some(Streak {
            days,
            first: Day::new(first.0, first.1, first.2),
            last: Day::new(last.0, last.1, last.2),
        })
    };
    for (range, streak, line) in [
        (
            october(),
            longest(11, (2026, 10, 1), (2026, 10, 11)),
            "Longest 11 days · 1\u{2060}–11\u{a0}Oct",
        ),
        (
            year(),
            longest(7, (2026, 9, 28), (2026, 10, 4)),
            "Longest 7 days · 28\u{a0}Sep – 4\u{a0}Oct",
        ),
        (
            all_time(),
            longest(23, (2026, 8, 3), (2026, 8, 25)),
            "Longest 23 days · 3\u{2060}–25\u{a0}Aug\u{a0}2026",
        ),
        (
            week(),
            longest(1, (2026, 10, 20), (2026, 10, 20)),
            "Longest 1 day",
        ),
    ] {
        let figure = &figures(&ReadingStats {
            current_streak: 7,
            longest_streak: streak,
            ..range
        })[2];
        assert_eq!(
            (figure.value.as_str(), figure.line.as_str()),
            ("7 days", line)
        );
    }
    assert_eq!(figures(&week())[2].line, "Read 5 minutes to start one");
}

#[test]
fn the_speed_and_the_rating_say_when_they_have_no_value() {
    let shown = figures(&ReadingStats {
        words_per_minute: Some(284),
        average_rating: Some(4.375),
        rated_books: 4,
        ..week()
    });
    let text = |figure: &Figure| (figure.value.clone(), figure.star, figure.line.clone());
    assert_eq!(
        shown[3..].iter().map(text).collect::<Vec<_>>(),
        [
            ("284".into(), false, "words per minute".into()),
            ("4.4".into(), true, "4 books rated".into()),
        ]
    );
    assert_eq!(
        figures(&week())[3..].iter().map(text).collect::<Vec<_>>(),
        [
            ("—".into(), false, "Not enough reading this week".into()),
            ("—".into(), false, "No books rated".into()),
        ]
    );
}

#[test]
fn the_date_under_a_finished_cover_fits_the_range() {
    let day = Day::new(2026, 10, 20);
    for (range, date) in [
        (StatsRange::Week, "Finished 20\u{a0}Oct"),
        (StatsRange::Month, "Finished 20\u{a0}Oct"),
        (StatsRange::Year, "20\u{a0}Oct"),
        (StatsRange::AllTime, "20\u{a0}Oct\u{a0}2026"),
    ] {
        assert_eq!(finished_date(range, day), date, "{range:?}");
    }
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
    for (finished, columns, shown, button) in [
        (0, 7, 0, false),
        (12, 7, 12, false),
        (12, 5, 10, true),
        (12, 0, 2, true),
        (14, 10, 14, false),
        (38, 10, 14, true),
    ] {
        let s = ReadingStats {
            finished: (1..=finished).map(finished_book).collect(),
            finished_count: u32::try_from(finished).unwrap(),
            ..year()
        };
        let case = format!("{finished} books in {columns} columns");
        assert_eq!(finished_shown(&s, columns), shown, "{case}");
        assert_eq!(
            all_finished(&s, columns).as_deref(),
            button.then_some("All finished books"),
            "{case}"
        );
    }
}

fn bars(firsts: impl IntoIterator<Item = (i32, u8, u8)>) -> Vec<StatsBar> {
    firsts
        .into_iter()
        .map(|(year, month, day)| StatsBar {
            first: Day::new(year, month, day),
            seconds: 60,
        })
        .collect()
}

#[test]
fn bars_have_labels() {
    assert_eq!(
        bar_labels(StatsRange::Week, &bars((19..=25).map(|d| (2026, 10, d)))),
        [
            "Mon\u{a0}19",
            "Tue\u{a0}20",
            "Wed\u{a0}21",
            "Thu\u{a0}22",
            "Fri\u{a0}23",
            "Sat\u{a0}24",
            "Sun\u{a0}25"
        ]
    );
    let month = bar_labels(StatsRange::Month, &bars((1..=31).map(|d| (2026, 10, d))));
    let labelled: Vec<(usize, &str)> = month
        .iter()
        .enumerate()
        .filter(|(_, label)| !label.is_empty())
        .map(|(i, label)| (i + 1, label.as_str()))
        .collect();
    assert_eq!(
        labelled,
        [
            (1, "1"),
            (5, "5"),
            (10, "10"),
            (15, "15"),
            (20, "20"),
            (25, "25"),
            (30, "30")
        ]
    );
    assert_eq!(
        bar_labels(StatsRange::Year, &bars((1..=12).map(|m| (2026, m, 1)))),
        [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"
        ]
    );
    assert_eq!(
        bar_labels(
            StatsRange::AllTime,
            &bars([(2022, 3, 1), (2022, 4, 1), (2023, 1, 1)])
        ),
        ["Mar\u{a0}2022", "", "2023"]
    );
}

#[test]
fn a_short_all_time_keeps_the_place_of_a_year_of_bars() {
    let chart = |months: u8, range| {
        time_chart(&ReadingStats {
            range,
            bars: bars((1..=months).map(|m| (2026, m, 1))),
            ..all_time()
        })
    };
    let (values, labels) = chart(2, StatsRange::AllTime);
    assert_eq!(values, [60, 60, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(labels[0], "2026");
    assert_eq!(labels[1..], [""; 11]);
    assert_eq!(chart(12, StatsRange::AllTime).0.len(), 12);
    assert_eq!(chart(2, StatsRange::Year).0.len(), 2, "only All time");
}

#[test]
fn the_charts_of_the_hours_and_the_weekdays_name_the_busiest() {
    let mut s = week();
    assert_eq!((hour_caption(&s), weekday_caption(&s)), (None, None));
    s.busiest_hour = Some(2);
    s.busiest_weekday = Some(4);
    assert_eq!(hour_caption(&s).unwrap(), "Most at 2 am");
    assert_eq!(weekday_caption(&s).unwrap(), "Most on Fridays");
    assert_eq!(hour_name(22), "10 pm");

    let hours = hour_labels();
    assert_eq!(hours.len(), 24);
    let labelled: Vec<(usize, &str)> = hours
        .iter()
        .enumerate()
        .filter(|(_, label)| !label.is_empty())
        .map(|(hour, label)| (hour, label.as_str()))
        .collect();
    assert_eq!(
        labelled,
        [(0, "12 am"), (6, "6 am"), (12, "12 pm"), (18, "6 pm")]
    );
    assert_eq!(
        weekday_labels(),
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
    );
}

#[test]
fn the_average_is_of_a_day_or_of_a_month() {
    let average = |range, seconds| {
        average(&ReadingStats {
            average_seconds: seconds,
            range,
            ..week()
        })
    };
    assert_eq!(average(StatsRange::Week, None), None);
    for (range, seconds, text) in [
        (StatsRange::Week, 59 * 60, "Daily average 59 min"),
        (StatsRange::Month, 0, "Daily average 0 min"),
        (StatsRange::Month, 1, "Daily average under 1 min"),
        (StatsRange::Month, 59, "Daily average under 1 min"),
        (StatsRange::Month, 60, "Daily average 1 min"),
        (StatsRange::Year, 19 * 3600, "Monthly average 19 h"),
        (StatsRange::AllTime, 20, "Monthly average under 1 min"),
    ] {
        assert_eq!(average(range, Some(seconds)).as_deref(), Some(text));
    }
}

fn piranesi() -> ReviewBook {
    ReviewBook {
        library: LibraryId("home".into()),
        book: BookId(1),
        title: "Piranesi".into(),
        authors: vec!["Susanna Clarke".into()],
        cover: None,
        finished: Some(Day::new(2026, 9, 14)),
    }
}

fn totals(seconds: u64, finished: u32, pages: u64) -> ReviewCard {
    ReviewCard::Totals {
        seconds,
        finished,
        pages,
        covers: Vec::new(),
    }
}

#[test]
fn the_card_of_the_library_names_the_figures_of_the_year() {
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
}

#[test]
fn the_totals_say_that_the_time_is_of_an_average_reader() {
    let text = card_text(2026, &totals(214 * 3600, 38, 12_904));
    assert_eq!(text.big.as_deref(), Some("214"));
    assert_eq!(text.headline, "hours of reading");
    assert_eq!(
        text.line.as_deref(),
        Some("That is how long an average reader takes for your 38 books and their 12,904 pages.")
    );
    let unpaged = card_text(2026, &totals(64 * 3600, 8, 0));
    assert_eq!(
        unpaged.line.as_deref(),
        Some("That is how long an average reader takes for your 8 books.")
    );
}

#[test]
fn the_fastest_finish_names_its_days_and_its_pages() {
    let fastest = ReviewCard::FastestFinish {
        book: piranesi(),
        days: 4,
        started: Day::new(2026, 9, 11),
        pages: Some(476),
    };
    let text = card_text(2026, &fastest);
    assert_eq!(text.big.as_deref(), Some("4"));
    assert_eq!(text.headline, "days for Piranesi");
    assert_eq!(
        text.line.as_deref(),
        Some("476 pages, from 11 to 14\u{a0}September")
    );
}

#[test]
fn a_rating_in_quarters_shows_its_last_star_in_part() {
    assert_eq!(stars_text(18), "★★★★½");
    assert_eq!(stars_text(17), "★★★★¼");
}

#[test]
fn the_saved_image_has_the_year_in_its_name() {
    assert_eq!(image_name(2026), "Readwyn 2026 in books.png");
}

#[test]
fn every_second_card_is_on_the_accent_but_the_words_that_stayed_always_and_the_summary_never() {
    let totals = totals(3600, 1, 0);
    let summary = summary_of(0, None);
    let words = ReviewCard::MostHighlighted {
        book: piranesi(),
        highlights: 3,
        quote: "The beauty of the house is immeasurable".into(),
        made: Day::new(2026, 3, 1),
    };
    for (index, card, accent) in [
        (0, StoryCard::Review(&totals), true),
        (1, StoryCard::Review(&totals), false),
        (2, StoryCard::Framing(Framing::Rain), true),
        (3, StoryCard::Framing(Framing::Rain), false),
        (8, StoryCard::Review(&summary), false),
        (1, StoryCard::Review(&words), true),
    ] {
        assert_eq!(on_accent(index, &card), accent, "{index}: {card:?}");
    }
}

#[test]
fn my_words_names_the_first_word_and_its_book() {
    let words = |count, first_book: Option<&str>| ReviewCard::WordsSaved {
        count,
        first: "liminal".into(),
        first_book: first_book.map(str::to_owned),
        sample: ["liminal", "perfunctory", "forlorn", "vellichor"]
            .map(str::to_owned)
            .to_vec(),
    };
    assert_eq!(
        card_spoken(2026, &words(57, Some("Piranesi")), 17, 20),
        "My Words. 57 words you saved. Your first was “liminal”, in Piranesi. \
         liminal, perfunctory, forlorn, vellichor. 18 of 20."
    );
    let one = card_text(2026, &words(1, None));
    assert_eq!(one.big.as_deref(), Some("1"));
    assert_eq!(one.headline, "word you saved");
    assert_eq!(one.line.as_deref(), Some("Your first was “liminal”"));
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

#[test]
fn a_failed_count_leaves_the_kept_figures_of_its_library() {
    let home = LibraryId("home".into());
    let kids = LibraryId("kids".into());
    let mut state = counted(&home, october());
    let of_kids = state.load_request(Some(&kids)).unwrap();
    state.apply_stats(september(), of_kids);
    let of_home = state.load_request(Some(&home)).unwrap();
    state.fail_count(&of_home);
    assert_eq!(state.stats, Some(october()));
}

#[test]
fn a_new_count_replaces_the_kept_figures_of_its_query() {
    let id = LibraryId("l".into());
    let mut state = counted(&id, september());
    let again = state.load_request(Some(&id)).unwrap();
    let query = again.query.clone();
    state.apply_stats(october(), again);
    assert_eq!(state.kept(&query), Some(&october()));
    assert_eq!(state.kept.len(), 1);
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
fn a_screen_reader_hears_a_time_in_words() {
    assert_eq!(time_spoken(45 * 60), "45 minutes");
    assert_eq!(time_spoken(2 * 3600), "2 hours");
    assert_eq!(time_spoken(69 * 3600 + 23 * 60), "69 hours 23 minutes");
    assert_eq!(time_spoken(3600 + 60), "1 hour 1 minute");
}

#[test]
fn a_screen_reader_hears_a_rating_in_words() {
    assert_eq!(rating_spoken(20), "5 stars");
    assert_eq!(rating_spoken(18), "4 and a half stars");
    assert_eq!(rating_spoken(4), "1 star");
    assert_eq!(rating_spoken(2), "half a star");
    assert_eq!(rating_spoken(15), "3.75 of 5 stars");
}

#[test]
fn a_screen_reader_hears_the_figures_of_a_top_list() {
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
    let one = totals(0, 1, 1);
    assert_eq!(
        card_text(2022, &one).line.as_deref(),
        Some("That is 1 page.")
    );
    assert_eq!(
        card_spoken(2022, &one, 0, 4),
        "2022 in books. 1 book finished. That is 1 page. 1 of 4."
    );
    let totals = totals(214 * 3600, 1, 1);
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
fn a_card_with_no_figures_says_its_lines_and_its_place() {
    assert_eq!(
        story_card_spoken(2026, &StoryCard::Framing(Framing::Opening), 0, 20),
        "Let’s look back at your year in books. Every page you turned is in here somewhere. \
         1 of 20."
    );
}

#[test]
fn a_screen_reader_hears_what_the_pictures_of_the_cards_show() {
    let genre = |name: &str, hours: u64| TopEntry {
        key: name.into(),
        name: name.into(),
        seconds: hours * 3600,
        books: 2,
        libraries: Vec::new(),
    };
    let longest = ReviewCard::LongestBook {
        book: piranesi(),
        pages: 1024,
    };
    let genres = ReviewCard::TopGenre {
        name: "Fantasy".into(),
        seconds: 40 * 3600,
        books: 14,
        share: 41,
        top: vec![genre("Fantasy", 40), genre("Poetry", 3)],
    };
    let authors = ryn_api::ReviewAuthors {
        count: 2,
        names: vec!["Ann Leckie".into(), "Ted Chiang".into()],
    };
    let shelf = [ryn_api::ShelfMonth {
        month: 9,
        books: vec![piranesi()],
        more: 0,
    }];
    let spoken = |card| story_card_spoken(2026, &card, 4, 20);
    assert_eq!(
        spoken(StoryCard::Review(&longest)),
        "Your longest book. 1,024 pages of Piranesi. \
         Susanna Clarke, Finished 14\u{a0}September. 5 of 20."
    );
    assert_eq!(
        spoken(StoryCard::Review(&genres)),
        "Your top genre. Fantasy. 41% of your time for an average reader, in 14 books. \
         Fantasy 40 h. Poetry 3 h. 5 of 20."
    );
    assert_eq!(
        spoken(StoryCard::Authors(&authors)),
        "Voices this year. 2 authors you read. Ann Leckie and Ted Chiang. 5 of 20."
    );
    let shelf = spoken(StoryCard::Shelf(&shelf));
    assert!(shelf.contains("September"), "{shelf}");
    assert!(shelf.contains(" That was September. "), "{shelf}");
    assert!(shelf.ends_with(" 5 of 20."), "{shelf}");
}

#[test]
fn the_highest_rated_counts_the_other_books_of_its_rating() {
    let line = |rating, others| {
        let card = ReviewCard::HighestRated {
            book: piranesi(),
            rating,
            others,
            covers: Vec::new(),
        };
        card_text(2026, &card).line.unwrap()
    };
    assert_eq!(line(20, 0), "★★★★★");
    assert_eq!(line(20, 1), "★★★★★ · and 1 more book with 5 stars");
    assert_eq!(line(17, 2), "★★★★¼ · and 2 more books with 4¼ stars");
    assert_eq!(line(18, 2), "★★★★½ · and 2 more books with 4½ stars");
}

#[test]
fn a_finished_book_says_its_date_its_length_and_its_rating() {
    let march = Day::new(2025, 3, 14);
    for (pages, rating, spoken) in [
        (None, None, "Walden, finished 14\u{a0}March\u{a0}2025"),
        (Some(0), Some(0), "Walden, finished 14\u{a0}March\u{a0}2025"),
        (
            None,
            Some(20),
            "Walden, finished 14\u{a0}March\u{a0}2025, 5 stars",
        ),
        (
            Some(1),
            None,
            "Walden, finished 14\u{a0}March\u{a0}2025, 1 page",
        ),
        (
            Some(352),
            None,
            "Walden, finished 14\u{a0}March\u{a0}2025, 352 pages",
        ),
        (
            Some(1024),
            Some(18),
            "Walden, finished 14\u{a0}March\u{a0}2025, 1,024 pages, 4 and a half stars",
        ),
    ] {
        assert_eq!(finished_spoken("Walden", march, pages, rating), spoken);
    }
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
fn stats_that_stay_open_over_midnight_are_of_another_day() {
    let midnight = |day: &str| Timestamp::parse_rfc3339(&format!("{day}T00:00:00Z")).unwrap();
    let mut state = StatsState::default();
    assert!(!state.is_of_another_day(midnight("2026-10-23")), "no count");
    state.stats = Some(week());
    assert!(!state.is_of_another_day(midnight("2026-10-22")));
    assert!(state.is_of_another_day(midnight("2026-10-23")));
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
    for (undated, text, only_from_the_reader) in [
        (59, "No reading in Readwyn yet", true),
        (
            60,
            "1 min from the e-reader without a date. The bars show only the time from the \
             Readwyn reader.",
            false,
        ),
    ] {
        let all = ReadingStats {
            undated_seconds: undated,
            total_seconds: undated,
            ..all_time()
        };
        assert_eq!(empty_chart_text(&all), text);
        assert_eq!(reader_label_shows(&all), only_from_the_reader);
        let dated = ReadingStats {
            seconds: 3600,
            ..all
        };
        assert_eq!(undated_note(&dated).is_none(), only_from_the_reader);
    }
}

fn summary_of(seconds: u64, longest_streak: Option<u32>) -> ReviewCard {
    ReviewCard::Summary {
        seconds,
        finished: 38,
        pages: 12_904,
        longest_streak,
        top_author: Some("Kazuo Ishiguro".into()),
        top_genre: Some("Historical fiction".into()),
        covers: Vec::new(),
    }
}

#[test]
fn the_summary_says_each_figure_of_the_year() {
    assert_eq!(
        card_spoken(2026, &summary_of(214 * 3600, Some(23)), 19, 20),
        "2026 in books. Your year, in one card. 214 h for an average reader. 38 books finished. \
         12,904 pages. 23 days longest streak. Kazuo Ishiguro top author. \
         Historical fiction top genre. 20 of 20."
    );
    let streak = |days| {
        summary_figures(&summary_of(0, days))
            .into_iter()
            .find(|(_, label)| *label == "longest streak")
            .map(|(value, _)| value)
    };
    assert_eq!(streak(None), None);
    assert_eq!(streak(Some(1)), None);
    assert_eq!(streak(Some(2)).as_deref(), Some("2 days"));
}

#[test]
fn the_summary_shows_a_time_under_an_hour_in_minutes() {
    let first = |seconds| summary_figures(&summary_of(seconds, None)).remove(0).0;
    assert_eq!(first(3600), "1 h");
    assert_eq!(first(1800), "30 min");
    assert_eq!(first(60), "1 min");
    assert_eq!(first(59), "38", "the time does not show");
    let bare = ReviewCard::Summary {
        seconds: 0,
        finished: 1,
        pages: 0,
        longest_streak: None,
        top_author: None,
        top_genre: None,
        covers: Vec::new(),
    };
    assert_eq!(summary_figures(&bare).len(), 1, "only the books finished");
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
    let text = card_text(2026, &totals(30, 2, 0));
    assert_eq!(text.big.as_deref(), Some("2"));
    assert_eq!(text.headline, "books finished");
    let text = card_text(2026, &totals(45 * 60, 2, 0));
    assert_eq!(text.big.as_deref(), Some("45"));
    assert_eq!(text.headline, "minutes of reading");
}
