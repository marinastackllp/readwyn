use ryn_api::stats::ReviewCard;
use ryn_api::{ReadOutcome, StatsRange, Timestamp};
use ryn_store::Event;

use super::support::host;
use super::*;
use ryn_store::StepClock;

fn finished_book(id: u64, title: &str, pages: Option<u32>, finished: &str) -> Vec<Event> {
    let book = BookId(id);
    vec![
        Event::BookAdded {
            book,
            title: title.into(),
            authors: vec!["Henry David Thoreau".into()],
            added_at: Timestamp(0),
        },
        Event::PageCountSet {
            book,
            pages,
            estimated: false,
        },
        Event::ReadSet {
            book,
            read: 1,
            started: None,
            finished: Some(Timestamp::parse_rfc3339(finished).unwrap()),
            outcome: ReadOutcome::Finished,
            rating: None,
        },
    ]
}

#[test]
fn each_book_finished_carries_its_page_count() {
    let now = Timestamp::parse_rfc3339("2026-10-22T12:00:00Z").unwrap().0;
    let host = host(StepClock::at(now, 1));
    let area = host.stats();
    let library = host.add_library("Home");
    let mut events = finished_book(1, "Walden", Some(352), "2025-11-30T12:00:00Z");
    events.extend(finished_book(
        2,
        "Civil Disobedience",
        None,
        "2025-06-21T12:00:00Z",
    ));
    events.extend(finished_book(
        3,
        "Cape Cod",
        Some(0),
        "2025-02-09T12:00:00Z",
    ));
    area.with_store(&library, |store| ryn_host::store::append(store, events))
        .unwrap();
    let stats = area
        .reading_stats_of(&StatsQuery {
            scope: StatsScope::Library(library.clone()),
            range: StatsRange::Year,
            day: Some(Day::new(2025, 6, 1)),
            zone: Some("UTC".into()),
            years_of: None,
        })
        .unwrap();
    let pages: Vec<(&str, Option<u32>)> = stats
        .finished
        .iter()
        .map(|b| (b.row.title.as_str(), b.pages))
        .collect();
    assert_eq!(
        pages,
        [
            ("Walden", Some(352)),
            ("Civil Disobedience", None),
            ("Cape Cod", None),
        ]
    );
}

#[test]
fn the_fastest_finish_of_a_book_with_0_pages_has_no_page_count() {
    let now = Timestamp::parse_rfc3339("2026-12-22T12:00:00Z").unwrap().0;
    let host = host(StepClock::at(now, 1));
    let area = host.stats();
    let library = host.add_library("Home");
    let day = "2026-03-05T12:00:00Z";
    let mut events = finished_book(1, "Walden", Some(0), day);
    for event in &mut events {
        if let Event::ReadSet { started, .. } = event {
            *started = Some(Timestamp::parse_rfc3339(day).unwrap());
        }
    }
    area.with_store(&library, |store| ryn_host::store::append(store, events))
        .unwrap();
    let query = StatsQuery {
        scope: StatsScope::Library(library.clone()),
        range: StatsRange::Year,
        day: None,
        zone: Some("UTC".into()),
        years_of: None,
    };
    let review = area.year_review_of(&query, 2026).unwrap();
    let fastest = review.cards.iter().find_map(|card| match card {
        ReviewCard::FastestFinish { book, pages, .. } => Some((book.title.as_str(), *pages)),
        _ => None,
    });
    assert_eq!(fastest, Some(("Walden", None)));
}
