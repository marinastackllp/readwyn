//! The forms of Japanese that the code makes, the faults AC1, AC2, and AC4 of the second
//! review of the other languages (`docs/ui/text.md`, "The check of the screens in each
//! language"): the Pages field of Edit details reads back the estimate in the words of the
//! language, the count of a sync card takes no space before its bracket, and a date in a
//! sentence never breaks. The language of a process is set once, before its first text, so
//! these tests have a binary of their own.

use ryn_api::{Day, ReadingStats, StatsRange, Timestamp};

fn japanese() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ja".to_owned(),
        wanted: "ja".to_owned(),
    });
    assert_eq!(ryn_text::language(), "ja");
}

/// True if a line of GPUI never breaks inside `text`: no space where a line breaks, and a
/// word joiner beside each place of a break between two characters.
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

/// AC1: the Pages field shows the estimate as the rest of the app does ("約880"), and the
/// field reads it back, as it reads "~880".
#[test]
fn the_pages_field_reads_back_the_estimate_of_the_language() {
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

/// AC2: the count of a direction card is one text. The Japanese words put no space before
/// the full-width bracket ("8件の変更（3冊の本）"); the changes are the bold part.
#[test]
fn the_count_of_a_sync_card_has_no_space_before_its_bracket() {
    japanese();
    let (line, bold) = ryn_view::sync::direction_count(8, 3);
    assert_eq!(line, "8件の変更（3冊の本）");
    assert_eq!(&line[bold], "8件の変更");
}

/// AC4: each date that goes into a message stays whole: the date of the alert "Send
/// progress" ("13 12月", `book-send-progress-text`), the dates of the lists and the facts,
/// the last-read date of a sync review, and the dates of the words of the language that the
/// stats make ("2026年12月から").
#[test]
fn a_date_in_a_sentence_never_breaks() {
    japanese();
    let now = at("2026-12-15T12:00:00Z");
    let day = at("2026-12-13T12:00:00Z");
    let last_year = at("2025-10-02T12:00:00Z");
    let date = ryn_view::format::day_and_month(day, now);
    assert_eq!(date, "13\u{a0}12\u{2060}月");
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
    }
}
