//! Reading stats and year in review through the Backend API (`docs/reading/stats.md`):
//! the time read in the reader by day, the books finished, the scope of all libraries,
//! and the season of the card of year in review.

#[path = "../support/mod.rs"]
mod support;

use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{
    BookId, Day, LibraryId, ReadingPosition, ReadingStatus, ReviewCard, StatsQuery, StatsRange,
    StatsScope, Timestamp,
};
use ryn_store::StepClock;
use support::Env;

const PIRANESI: BookId = BookId(7);

fn at(s: &str) -> i64 {
    Timestamp::parse_rfc3339(s).unwrap().0
}

fn env(now: &str) -> (Env, Arc<StepClock>, LibraryId) {
    let clock = StepClock::at(at(now), 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported();
    (env, clock, lib)
}

fn read(env: &Env, clock: &StepClock, lib: &LibraryId, minutes: u32) {
    let reader = env.core.open_reader(lib, PIRANESI).unwrap();
    let chapter = reader.chapters[0].clone();
    for turn in 1..=minutes {
        clock.advance(60);
        env.core
            .set_reading_position(
                lib,
                PIRANESI,
                &ReadingPosition {
                    chapter: chapter.clone(),
                    offset: turn * 40,
                },
            )
            .unwrap();
    }
    env.core.close_reader(lib, PIRANESI).unwrap();
}

fn query(scope: StatsScope, range: StatsRange) -> StatsQuery {
    StatsQuery {
        scope,
        range,
        day: None,
        zone: Some("UTC".into()),
        years_of: None,
    }
}

#[test]
fn the_reader_time_and_the_finish_count_in_the_range() {
    let (env, clock, lib) = env("2026-10-22T09:00:00Z");
    read(&env, &clock, &lib, 3);
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    let stats = env
        .core
        .reading_stats(&query(StatsScope::Library(lib.clone()), StatsRange::Month))
        .unwrap();
    assert_eq!(stats.today, Day::new(2026, 10, 22));
    assert_eq!(
        (stats.first, stats.last),
        (Day::new(2026, 10, 1), Day::new(2026, 10, 31))
    );
    assert_eq!(stats.seconds, 180);
    assert_eq!(stats.bars[21].seconds, 180);
    assert_eq!(stats.by_hour[9], 180);
    assert_eq!(stats.finished_count, 1);
    assert_eq!(stats.finished[0].row.id, PIRANESI);
    assert_eq!(stats.finished[0].finished, Day::new(2026, 10, 22));
    assert_eq!(stats.current_streak, 0, "3 minutes is less than 5");

    let mut earlier = query(StatsScope::Library(lib.clone()), StatsRange::Week);
    earlier.day = Some(Day::new(2026, 10, 5));
    let week = env.core.reading_stats(&earlier).unwrap();
    assert_eq!(week.seconds, 0);
    assert_eq!(week.next, Some(Day::new(2026, 10, 12)));

    let other = env.core.create_library("Other").unwrap();
    let all = env
        .core
        .reading_stats(&query(StatsScope::All, StatsRange::AllTime))
        .unwrap();
    let one = env
        .core
        .reading_stats(&query(
            StatsScope::Library(lib.clone()),
            StatsRange::AllTime,
        ))
        .unwrap();
    assert_eq!(all.seconds, one.seconds);
    assert_eq!(all.finished_count, one.finished_count);
    let empty = env
        .core
        .reading_stats(&query(StatsScope::Library(other.id), StatsRange::Month))
        .unwrap();
    assert_eq!((empty.seconds, empty.finished_count), (0, 0));
}

#[test]
fn the_card_shows_from_the_first_of_december_to_the_seventh_of_january() {
    let (env, clock, lib) = env("2026-11-30T12:00:00Z");
    read(&env, &clock, &lib, 6);
    assert_eq!(
        env.core.year_review_card(&lib).unwrap(),
        None,
        "30 November"
    );
    clock.set(at("2026-12-01T12:00:00Z"));
    let card = env
        .core
        .year_review_card(&lib)
        .unwrap()
        .expect("1 December");
    assert_eq!(card.year, 2026);
    // Time read without a book finished: a review, with no time of an average reader.
    assert_eq!((card.seconds, card.finished), (0, 0));
    clock.set(at("2027-01-07T12:00:00Z"));
    assert_eq!(
        env.core.year_review_card(&lib).unwrap().map(|c| c.year),
        Some(2026)
    );
    clock.set(at("2027-01-08T12:00:00Z"));
    assert_eq!(env.core.year_review_card(&lib).unwrap(), None, "8 January");

    clock.set(at("2026-12-10T12:00:00Z"));
    assert!(
        !env.core
            .year_review_card(&lib)
            .unwrap()
            .expect("open")
            .closed
    );
    env.core.close_year_review_card(&lib, 2026).unwrap();
    // The closed card still names the year of the season: the row of the sidebar stays.
    let closed = env.core.year_review_card(&lib).unwrap().expect("closed");
    assert_eq!((closed.year, closed.closed), (2026, true));
    clock.set(at("2027-12-01T12:00:00Z"));
    read(&env, &clock, &lib, 6);
    assert_eq!(
        env.core
            .year_review_card(&lib)
            .unwrap()
            .map(|c| (c.year, c.closed)),
        Some((2027, false))
    );
}

#[test]
fn the_row_of_the_season_shows_the_covers_of_the_3_books_finished_last_the_latest_first() {
    let (env, clock, lib) = env("2026-12-01T12:00:00Z");
    for id in [2, 3, 4, 7, 9] {
        clock.advance(86_400);
        env.core
            .set_status(&lib, BookId(id), Some(ReadingStatus::Read))
            .unwrap();
    }
    let card = env.core.year_review_card(&lib).unwrap().expect("December");
    assert_eq!(card.finished, 5);
    let ids: Vec<BookId> = card.covers.iter().map(|b| b.book).collect();
    assert_eq!(ids, vec![BookId(9), BookId(7), BookId(4)]);
    // The covers are the pictures of the books, as on the summary card of the story.
    let story = env
        .core
        .year_review(
            &query(StatsScope::Library(lib.clone()), StatsRange::Year),
            2026,
        )
        .unwrap();
    let summary = story.cards.iter().find_map(|card| match card {
        ReviewCard::Summary { covers, .. } => Some(covers[..3].to_vec()),
        _ => None,
    });
    assert_eq!(summary, Some(card.covers));
}

/// The card of year in review is of one library: a book of the same calibre library in two
/// libraries, finished in each, counts once in the card of each library, and a card closed
/// in one library stays open in the other (`docs/reading/stats.md`, "The years").
#[test]
fn the_card_of_each_library_counts_only_its_own_books() {
    let (env, clock, home) = env("2026-12-01T12:00:00Z");
    let copy = env.core.import_calibre(None).unwrap().library.id;
    assert_ne!(copy, home);
    for lib in [&home, &copy] {
        clock.advance(86_400);
        env.core
            .set_status(lib, PIRANESI, Some(ReadingStatus::Read))
            .unwrap();
    }
    let all = env
        .core
        .reading_stats(&query(StatsScope::All, StatsRange::Year))
        .unwrap();
    assert_eq!(all.finished_count, 2, "all libraries count both copies");
    for lib in [&home, &copy] {
        let card = env.core.year_review_card(lib).unwrap().expect("December");
        assert_eq!(card.finished, 1, "{lib}");
        assert_eq!(card.covers.len(), 1);
    }
    env.core.close_year_review_card(&home, 2026).unwrap();
    assert!(env.core.year_review_card(&home).unwrap().unwrap().closed);
    assert!(!env.core.year_review_card(&copy).unwrap().unwrap().closed);
}

/// In the scope All, Stats lists the years of the library of `years_of`: the years open the
/// story of that library.
#[test]
fn all_libraries_list_the_years_of_one_library() {
    let (env, clock, home) = env("2025-06-01T12:00:00Z");
    let other = env.core.import_calibre(None).unwrap().library.id;
    env.core
        .set_status(&other, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    clock.set(at("2026-12-05T12:00:00Z"));
    env.core
        .set_status(&home, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    // The calibre library of the test gives both libraries the same reads of earlier
    // years: only 2025 (of `other`) and 2026 (of `home`) differ.
    let mut all = query(StatsScope::All, StatsRange::Year);
    let years = |all: &StatsQuery| env.core.reading_stats(all).unwrap().review_years;
    let both = years(&all);
    assert!(both.contains(&2026) && both.contains(&2025), "{both:?}");
    all.years_of = Some(home.clone());
    let theirs = years(&all);
    assert!(
        theirs.contains(&2026) && !theirs.contains(&2025),
        "{theirs:?}"
    );
    all.years_of = Some(other.clone());
    let theirs = years(&all);
    assert!(
        !theirs.contains(&2026) && theirs.contains(&2025),
        "{theirs:?}"
    );
}

#[test]
fn a_year_review_has_the_figures_of_the_year() {
    let (env, clock, lib) = env("2026-03-02T20:00:00Z");
    read(&env, &clock, &lib, 8);
    clock.set(at("2026-03-03T20:00:00Z"));
    read(&env, &clock, &lib, 8);
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    clock.set(at("2026-12-05T10:00:00Z"));
    let scope = query(StatsScope::Library(lib.clone()), StatsRange::Year);
    let review = env.core.year_review(&scope, 2026).unwrap();
    assert_eq!(review.year, 2026);
    let ReviewCard::Totals {
        seconds,
        finished,
        pages,
        ..
    } = &review.cards[0]
    else {
        panic!("the first card has the totals")
    };
    // The books and the pages are the figures of the stats. The time is the time that an
    // average reader takes for the book finished, not the 16 minutes read
    // (`docs/reading/stats.md`, "The time of the story").
    let mut march = scope.clone();
    march.day = Some(Day::new(2026, 3, 1));
    let year = env.core.reading_stats(&march).unwrap();
    assert_eq!((*finished, *pages), (year.finished_count, year.pages));
    assert_eq!(year.seconds, 16 * 60);
    let book = env.core.book(&lib, PIRANESI).unwrap();
    let average =
        ryn_core::reading_time::average_reader_seconds(book.word_count, book.page_count, false);
    // The imported book has no word count and no page count yet, so it adds no time:
    // the totals do not fall back to the time read.
    assert_eq!(*seconds, average);
    assert_ne!(*seconds, year.seconds);
    assert!(review.cards.iter().any(|c| matches!(
        c,
        ReviewCard::LongestStreak { streak } if streak.days == 2
    )));
    assert!(matches!(
        review.cards.last(),
        Some(ReviewCard::Summary { .. })
    ));
    // A year without reading gives a review with no cards (`docs/reading/stats.md`).
    let empty = env.core.year_review(&scope, 2001).unwrap();
    assert!(empty.cards.is_empty());
}

#[test]
fn the_library_filters_by_a_primary_genre() {
    let (env, _clock, lib) = env("2026-10-22T09:00:00Z");
    let books = env.core.library_3d_books(&lib).unwrap();
    let genre = books.iter().find(|b| b.id == PIRANESI).unwrap().genre;
    let mut query = ryn_api::BookQuery::default();
    query.filter.genre = Some(genre.id().to_owned());
    let rows = env.core.list_books(&lib, &query).unwrap();
    let expected: Vec<BookId> = books
        .iter()
        .filter(|b| b.genre == genre)
        .map(|b| b.id)
        .collect();
    let mut got: Vec<BookId> = rows.iter().map(|r| r.id).collect();
    got.sort();
    let mut expected = expected;
    expected.sort();
    assert_eq!(got, expected);
    assert!(got.contains(&PIRANESI));
    let facets = env.core.facets_for(&lib, &query.filter).unwrap();
    assert_eq!(facets.total as usize, expected.len());
}

/// Another Mac can ask for the year in review of any year, with any zone name: a year
/// without reading, also at the edges of `i32`, gives a review of the clamped year without
/// cards, not an error.
#[test]
fn a_year_without_reading_gives_a_review_without_cards() {
    let (env, _clock, _lib) = env("2026-10-22T09:00:00Z");
    for year in [i32::MIN, 0, 1500, 10_000, i32::MAX] {
        let review = env
            .core
            .year_review(&query(StatsScope::All, StatsRange::Year), year)
            .unwrap();
        assert!(review.cards.is_empty(), "{year}");
        assert!((1..=9999).contains(&review.year), "{year}: {}", review.year);
    }
    let mut climbing = query(StatsScope::All, StatsRange::Year);
    climbing.zone = Some("../../../../../../../../dev/stdin".into());
    let review = env.core.year_review(&climbing, 1500).unwrap();
    assert_eq!(review.year, 1500);
    assert!(review.cards.is_empty());
}
