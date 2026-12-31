use super::super::zone::Fixed;
use super::*;

pub fn at(s: &str) -> Timestamp {
    Timestamp::parse_rfc3339(s).unwrap()
}

pub fn book(title: &str, author: &str) -> FactBook {
    FactBook {
        library: LibraryId("home".into()),
        id: BookId(0),
        title: title.into(),
        authors: vec![author.into()],
        series: None,
        genre: None,
        pages: None,
        words: None,
        comic: false,
        time_spent: 0,
    }
}

pub fn session(book: usize, start: &str, minutes: u64) -> FactSession {
    FactSession {
        book,
        started: at(start),
        seconds: minutes * 60,
        sample_words: 0,
        sample_seconds: 0,
        sample_pages: 0,
    }
}

pub fn finish(book: usize, when: &str, rating: Option<u8>) -> FactRead {
    FactRead {
        book,
        started: None,
        finished: at(when),
        rating,
    }
}

pub fn october() -> Facts {
    let mut a = book("Piranesi", "Susanna Clarke");
    a.pages = Some(272);
    a.words = Some(85_000);
    a.genre = Some(Genre::Fantasy);
    let mut b = book("Klara and the Sun", "Kazuo Ishiguro");
    b.pages = Some(303);
    b.genre = Some(Genre::LiteraryFiction);
    b.series = Some("None at all".into());
    let mut c = book("The Remains of the Day", "Kazuo Ishiguro");
    c.genre = Some(Genre::LiteraryFiction);
    c.time_spent = 4 * 3600;
    let mut facts = Facts {
        books: vec![a, b, c],
        ..Facts::default()
    };
    for d in 1..=11 {
        facts
            .sessions
            .push(session(0, &format!("2026-10-{d:02}T21:00:00Z"), 30));
    }
    facts.sessions.push(session(1, "2026-10-15T08:00:00Z", 3));
    for d in 16..=22 {
        facts
            .sessions
            .push(session(1, &format!("2026-10-{d:02}T22:00:00Z"), 20));
    }
    facts.sessions.push(session(2, "2026-09-30T10:00:00Z", 60));
    facts
        .reads
        .push(finish(0, "2026-10-11T22:00:00Z", Some(20)));
    facts
        .reads
        .push(finish(1, "2026-10-22T23:00:00Z", Some(16)));
    facts.reads.push(finish(2, "2026-09-30T12:00:00Z", None));
    facts
}

const TODAY: Day = Day::new(2026, 10, 22);

#[test]
fn a_month_counts_its_days() {
    let f = figures(&Fixed(0), &october(), StatsRange::Month, TODAY, TODAY);
    assert_eq!(
        (f.first, f.last),
        (Day::new(2026, 10, 1), Day::new(2026, 10, 31))
    );
    assert_eq!(f.bars.len(), 31);
    assert_eq!(f.bars[0].seconds, 1800);
    assert_eq!(f.bars[14].seconds, 180);
    assert_eq!(f.seconds, 11 * 1800 + 180 + 7 * 1200);
    assert_eq!(f.elapsed_days, 22);
    assert_eq!(f.previous, Some(Day::new(2026, 9, 30)));
    assert_eq!(f.next, None);
    assert_eq!(f.finished.len(), 2);
    assert_eq!(f.finished[0].book, 1, "the latest first");
    assert_eq!(f.finished_before, Some(1));
    assert_eq!((f.pages, f.paged_books), (575, 2));
    assert_eq!((f.words, f.counted_books), (85_000, 1));
    assert_eq!(f.average_rating, Some(4.5));
    assert_eq!(f.rated_books, 2);
    assert_eq!(f.total_seconds, f.seconds);
    assert_eq!(f.average_seconds, Some(f.seconds / 22));
    assert_eq!(f.busiest_hour, Some(21));
    assert_eq!(f.busiest_weekday, Some(3), "Thursday");
    let f = figures(&Fixed(0), &october(), StatsRange::Year, TODAY, TODAY);
    assert_eq!(
        f.average_seconds,
        Some((11 * 1800 + 180 + 7 * 1200 + 3600) / 10)
    );
    let f = figures(
        &Fixed(0),
        &october(),
        StatsRange::Month,
        Day::new(2026, 8, 1),
        TODAY,
    );
    assert_eq!(
        (f.average_seconds, f.busiest_hour, f.busiest_weekday),
        (None, None, None)
    );
}

#[test]
fn streaks_need_five_minutes_a_day() {
    let f = figures(&Fixed(0), &october(), StatsRange::Month, TODAY, TODAY);
    assert_eq!(f.current_streak, 7);
    assert_eq!(
        f.longest_streak,
        Some(Streak {
            days: 11,
            first: Day::new(2026, 10, 1),
            last: Day::new(2026, 10, 11)
        })
    );
    let f = figures(
        &Fixed(0),
        &october(),
        StatsRange::Month,
        TODAY,
        Day::new(2026, 10, 23),
    );
    assert_eq!(f.current_streak, 7);
    let f = figures(
        &Fixed(0),
        &october(),
        StatsRange::Month,
        TODAY,
        Day::new(2026, 10, 24),
    );
    assert_eq!(f.current_streak, 0);
    let f = figures(
        &Fixed(0),
        &october(),
        StatsRange::Week,
        Day::new(2026, 10, 7),
        TODAY,
    );
    assert_eq!(f.longest_streak.map(|s| s.days), Some(7), "5 to 11 October");
    let f = figures(
        &Fixed(0),
        &october(),
        StatsRange::Week,
        Day::new(2026, 10, 1),
        TODAY,
    );
    assert_eq!(
        f.longest_streak.map(|s| s.days),
        Some(5),
        "30 September to 4 October"
    );
    let mut facts = october();
    facts.sessions.push(session(1, "2026-10-15T09:00:00Z", 2));
    let f = figures(&Fixed(0), &facts, StatsRange::Month, TODAY, TODAY);
    assert_eq!(f.current_streak, 8, "15 October has 5 minutes now");
}

#[test]
fn a_week_runs_from_monday_to_sunday() {
    let f = figures(&Fixed(0), &october(), StatsRange::Week, TODAY, TODAY);
    assert_eq!(
        (f.first, f.last),
        (Day::new(2026, 10, 19), Day::new(2026, 10, 25))
    );
    assert_eq!(f.bars.len(), 7);
    assert_eq!(f.seconds, 4 * 1200);
    assert_eq!(f.elapsed_days, 4);
    assert_eq!(f.by_weekday[0], 1200);
    assert_eq!(f.by_weekday[4], 0);
    assert_eq!(f.by_hour[22], 4 * 1200);
}

#[test]
fn a_day_starts_at_midnight_in_the_zone() {
    let berlin = Fixed(2 * 3600);
    let f = figures(
        &berlin,
        &october(),
        StatsRange::Week,
        TODAY,
        Day::new(2026, 10, 23),
    );
    assert_eq!(
        f.bars[0].seconds, 1200,
        "Monday 19 has the session of the 18th, after midnight"
    );
    assert_eq!(f.bars[4].seconds, 1200, "Friday 23");
    assert_eq!(f.by_hour[0], 5 * 1200);
    let mut facts = october();
    facts.sessions = vec![session(0, "2026-10-21T21:50:00Z", 20)];
    let f = figures(&berlin, &facts, StatsRange::Week, TODAY, TODAY);
    assert_eq!(f.bars[2].seconds, 600, "23:50 to midnight on Wednesday");
    assert_eq!(f.bars[3].seconds, 600, "midnight to 00:10 on Thursday");
    assert_eq!((f.by_hour[23], f.by_hour[0]), (600, 600));
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_record_across_a_change_of_the_clock_splits_at_the_change() {
    use super::super::zone::Named;
    let berlin = Named::new("Europe/Berlin").unwrap();
    let day = Day::new(2026, 3, 29);
    let mut facts = october();
    facts.sessions = vec![session(0, "2026-03-29T00:30:00Z", 60)];
    let f = figures(&berlin, &facts, StatsRange::Week, day, day);
    assert_eq!(
        (f.by_hour[1], f.by_hour[2], f.by_hour[3]),
        (1800, 0, 1800),
        "01:30 to 02:00, then 03:00 to 03:30"
    );
    assert_eq!(f.bars[6].seconds, 3600, "Sunday 29 March");
    let santiago = Named::new("America/Santiago").unwrap();
    assert_eq!(
        santiago.next_change(at("2026-03-01T00:00:00Z").0 / 1000),
        Some(at("2026-04-05T03:00:00Z").0 / 1000)
    );
    facts.sessions = vec![session(0, "2026-04-05T02:30:00Z", 60)];
    let day = Day::new(2026, 4, 4);
    let f = figures(&santiago, &facts, StatsRange::Week, day, day);
    assert_eq!(f.by_hour[23], 3600, "23:30 to 24:00, then 23:00 to 23:30");
    assert_eq!(f.by_hour[0], 0);
    assert_eq!(
        (f.bars[5].seconds, f.bars[6].seconds),
        (3600, 0),
        "all on Saturday"
    );
    assert_eq!(
        santiago.next_change(at("2026-08-01T00:00:00Z").0 / 1000),
        Some(at("2026-09-06T04:00:00Z").0 / 1000)
    );
    facts.sessions = vec![session(0, "2026-09-06T03:30:00Z", 60)];
    let day = Day::new(2026, 9, 5);
    let f = figures(&santiago, &facts, StatsRange::Week, day, day);
    assert_eq!(
        (f.by_hour[23], f.by_hour[0], f.by_hour[1]),
        (1800, 0, 1800),
        "23:30 to 24:00 on Saturday, then 01:00 to 01:30 on Sunday"
    );
    assert_eq!((f.bars[5].seconds, f.bars[6].seconds), (1800, 1800));
}

#[test]
fn the_edge_of_a_year() {
    let mut facts = october();
    facts.sessions = vec![session(0, "2025-12-31T23:55:00Z", 10)];
    facts.reads = vec![
        finish(0, "2026-01-01T00:00:00Z", None),
        finish(1, "2025-12-31T23:30:00Z", None),
    ];
    let jan = Day::new(2026, 1, 15);
    let f = figures(&Fixed(0), &facts, StatsRange::Year, jan, jan);
    assert_eq!(f.seconds, 300);
    assert_eq!(f.bars[0].seconds, 300);
    assert_eq!(f.finished.len(), 1);
    let f = figures(&Fixed(-5 * 3600), &facts, StatsRange::Year, jan, jan);
    assert_eq!(f.finished.len(), 1);
    assert_eq!(f.seconds, 0, "18:55 on 31 December in New York");
    let f = figures(
        &Fixed(-5 * 3600),
        &facts,
        StatsRange::Year,
        Day::new(2025, 6, 1),
        jan,
    );
    assert_eq!(f.finished.len(), 1);
    assert_eq!(f.seconds, 600);
    assert_eq!(f.next, Some(Day::new(2026, 1, 1)));
}

#[test]
fn all_time_adds_the_time_without_a_date() {
    let f = figures(&Fixed(0), &october(), StatsRange::AllTime, TODAY, TODAY);
    assert_eq!(f.first, Day::new(2026, 9, 30));
    assert_eq!(f.last, TODAY);
    assert_eq!((f.previous, f.next), (None, None));
    assert_eq!(f.bars.len(), 2, "September and October");
    assert_eq!(f.bars[0].seconds, 3600);
    assert_eq!(
        f.undated_seconds,
        3 * 3600,
        "4 hours on the Kobo, 1 with a date"
    );
    assert_eq!(f.finished.len(), 3);
    assert_eq!(f.finished_before, None);
    assert_eq!(
        f.total_seconds,
        f.seconds + 3 * 3600,
        "with the time without a date"
    );
    assert_eq!(
        f.average_seconds,
        Some(f.total_seconds / 2),
        "the time of the headline, by the months of September and October"
    );
    let ishiguro = &f.authors.by_time[0];
    assert_eq!(ishiguro.name, "Kazuo Ishiguro");
    assert_eq!(ishiguro.seconds, 4 * 3600 + 180 + 7 * 1200);
    assert_eq!(ishiguro.books, 2);
}

#[test]
fn the_other_ranges_give_the_time_without_a_date_and_do_not_add_it() {
    for range in [StatsRange::Week, StatsRange::Month, StatsRange::Year] {
        let f = figures(&Fixed(0), &october(), range, TODAY, TODAY);
        assert_eq!(
            f.undated_seconds,
            3 * 3600,
            "{range:?}: 4 hours on the Kobo, 1 with a date"
        );
        assert_eq!(
            f.total_seconds, f.seconds,
            "{range:?}: only All time adds it"
        );
    }
}

#[test]
fn the_all_time_average_counts_the_headline_over_the_months_up_to_today() {
    let mut dune = book("Dune", "Frank Herbert");
    dune.time_spent = 12 * 3600 + 180;
    let mut facts = Facts {
        books: vec![dune],
        ..Facts::default()
    };
    facts.sessions.push(session(0, "2026-10-22T09:00:00Z", 3));
    facts.reads.push(finish(0, "2022-11-20T20:00:00Z", None));
    let f = figures(&Fixed(0), &facts, StatsRange::AllTime, TODAY, TODAY);
    assert_eq!(f.first, Day::new(2022, 11, 20));
    assert_eq!(f.total_seconds, 12 * 3600 + 180);
    assert_eq!(f.average_seconds, Some((12 * 3600 + 180) / 48));
    assert_eq!(
        f.bars.len(),
        1,
        "the bars start at the first time with a date"
    );

    let mut only = book("Only Kobo", "Someone");
    only.time_spent = 3600;
    let facts = Facts {
        books: vec![only],
        ..Facts::default()
    };
    let f = figures(&Fixed(0), &facts, StatsRange::AllTime, TODAY, TODAY);
    assert_eq!(f.average_seconds, Some(3600));
}

#[test]
fn top_lists_rank_by_time_and_by_books() {
    let f = figures(&Fixed(0), &october(), StatsRange::Month, TODAY, TODAY);
    let names = |l: &[TopEntry]| l.iter().map(|e| e.name.clone()).collect::<Vec<_>>();
    assert_eq!(
        names(&f.authors.by_time),
        ["Susanna Clarke", "Kazuo Ishiguro"]
    );
    assert_eq!(
        names(&f.authors.by_books),
        ["Susanna Clarke", "Kazuo Ishiguro"]
    );
    assert_eq!(names(&f.genres.by_time), ["Fantasy", "Literary fiction"]);
    assert_eq!(f.genres.by_time[1].key, "literary-fiction");
    assert_eq!(f.series.by_time[0].books, 1);
    let f = figures(
        &Fixed(0),
        &october(),
        StatsRange::Month,
        Day::new(2026, 9, 5),
        TODAY,
    );
    assert_eq!(names(&f.authors.by_books), ["Kazuo Ishiguro"]);
    assert_eq!(f.previous, None, "no reading data before September");
    assert_eq!(f.next, Some(Day::new(2026, 10, 1)));
}

#[test]
fn the_speed_counts_the_samples_of_the_range() {
    let mut facts = october();
    assert_eq!(
        figures(&Fixed(0), &facts, StatsRange::Month, TODAY, TODAY).words_per_minute,
        None
    );
    facts.sessions[0].sample_words = 3500;
    facts.sessions[0].sample_seconds = 600;
    let f = figures(&Fixed(0), &facts, StatsRange::Month, TODAY, TODAY);
    assert_eq!(f.words_per_minute, Some(300));
    let mut september = session(2, "2026-09-30T20:00:00Z", 10);
    september.sample_words = 100;
    september.sample_seconds = 600;
    facts.sessions.push(september);
    let f = figures(&Fixed(0), &facts, StatsRange::Month, TODAY, TODAY);
    assert_eq!(f.words_per_minute, Some(300), "without September");
}

#[test]
fn a_comic_adds_time_and_does_not_change_the_speed() {
    let mut facts = october();
    facts.sessions[0].sample_words = 3500;
    facts.sessions[0].sample_seconds = 600;
    let before = figures(&Fixed(0), &facts, StatsRange::Month, TODAY, TODAY);
    let mut comic = session(1, "2026-10-12T21:00:00Z", 20);
    comic.sample_pages = 60;
    comic.sample_seconds = 1200;
    facts.sessions.push(comic);
    let f = figures(&Fixed(0), &facts, StatsRange::Month, TODAY, TODAY);
    assert_eq!(f.words_per_minute, before.words_per_minute);
    assert_eq!(f.seconds, before.seconds + 1200);
}

#[test]
fn a_range_after_today_has_no_elapsed_day() {
    let next_week = Day::new(2026, 10, 28);
    let mut facts = october();
    // The clock of another device was ahead.
    facts.sessions.push(session(0, "2026-10-27T10:00:00Z", 30));
    let f = figures(&Fixed(0), &facts, StatsRange::Week, next_week, TODAY);
    assert_eq!((f.elapsed_days, f.seconds), (0, 1800));
    assert_eq!(f.average_seconds, Some(1800));
}

#[test]
fn review_years_are_past_years_with_data() {
    let mut facts = october();
    facts.reads.push(finish(0, "2019-05-30T00:00:00Z", None));
    let f = figures(&Fixed(0), &facts, StatsRange::Month, TODAY, TODAY);
    assert_eq!(f.review_years, [2019]);
    let december = Day::new(2026, 12, 1);
    let f = figures(&Fixed(0), &facts, StatsRange::Month, december, december);
    assert_eq!(f.review_years, [2026, 2019]);
}
