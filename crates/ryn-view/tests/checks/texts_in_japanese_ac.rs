use ryn_api::{Day, ReadingStats, StatsRange, Timestamp};

fn japanese() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ja".to_owned(),
        wanted: "ja".to_owned(),
    });
    assert_eq!(ryn_text::language(), "ja");
}

fn stays_whole(text: &str) -> bool {
    const JOINER: char = '\u{2060}';
    !text.chars().any(ryn_text::line_break::breaks_at_space)
        && ryn_text::line_break::break_points(text)
            .into_iter()
            .all(|at| text[..at].ends_with(JOINER) || text[at..].starts_with(JOINER))
}

fn at(rfc3339: &str) -> Timestamp {
    Timestamp::parse_rfc3339(rfc3339).unwrap()
}

#[test]
fn the_pages_field_reads_back_the_estimate_of_the_language() {
    ryn_test_rules::own_process!();
    japanese();
    let shown = ryn_view::format::page_count_estimated("880");
    assert_eq!(shown, "約880");
    assert_eq!(ryn_api::details::parse_page_count(&shown), Ok(Some(880)));
    assert_eq!(
        ryn_api::details::parse_page_count(" 約 880 "),
        Ok(Some(880))
    );
    assert_eq!(ryn_api::details::parse_page_count("~880"), Ok(Some(880)));
    assert_eq!(ryn_api::details::parse_page_count("880"), Ok(Some(880)));
    assert!(ryn_api::details::parse_page_count("約八百").is_err());
}

#[test]
fn the_count_of_a_sync_card_has_no_space_before_its_bracket() {
    ryn_test_rules::own_process!();
    japanese();
    let (line, bold) = ryn_view::sync::direction_count(8, 3);
    assert_eq!(line, "8件の変更（3冊の本）");
    assert_eq!(&line[bold], "8件の変更");
}

#[test]
fn a_date_in_a_sentence_never_breaks() {
    ryn_test_rules::own_process!();
    japanese();
    let now = at("2026-12-15T12:00:00Z");
    let day = at("2026-12-13T12:00:00Z");
    let last_year = at("2025-10-02T12:00:00Z");
    let date = ryn_view::format::day_and_month(day, now);
    assert_eq!(date, "13\u{a0}12\u{2060}月");
    let of_stats = ryn_view::stats::day_month(Day::new(2026, 12, 12));
    assert_eq!(of_stats, "12\u{a0}12\u{2060}月");
    let dates = [
        date,
        ryn_view::format::day_and_month(last_year, now),
        ryn_view::format::short_date(Some(day), now),
        ryn_view::format::short_date(Some(last_year), now),
        ryn_view::format::day_month_year(day),
        ryn_view::format::month_year(day),
        ryn_view::format::date_of_day(day),
        ryn_api::details::pubdate_shown("2026-10-09"),
        ryn_api::details::pubdate_shown("2026-10"),
    ];
    for date in &dates {
        assert!(stays_whole(date), "{date:?} breaks");
    }

    let mut stats = stats(StatsRange::AllTime);
    let since = ryn_view::stats::range_sub(&stats);
    assert_eq!(since.replace('\u{2060}', ""), "2026年12月から");
    assert!(stays_whole(&since), "{since:?} breaks");
    stats.range = StatsRange::Month;
    let month = ryn_view::stats::range_title(&stats);
    assert_eq!(month.replace('\u{2060}', ""), "2026年12月");
    assert!(stays_whole(&month), "{month:?} breaks");
}

fn stats(range: StatsRange) -> ReadingStats {
    ReadingStats {
        range,
        first: Day::new(2026, 12, 1),
        last: Day::new(2026, 12, 31),
        previous: None,
        next: None,
        today: Day::new(2026, 12, 15),
        elapsed_days: 15,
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
        authors: Default::default(),
        genres: Default::default(),
        series: Default::default(),
        average_rating: None,
        rated_books: 0,
        review_years: Vec::new(),
        finished_libraries: Vec::new(),
    }
}
