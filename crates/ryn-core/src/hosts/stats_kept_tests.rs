use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, ReadingPosition, StatsQuery, StatsRange, StatsScope, Timestamp};

use crate::Core;
use crate::test_support::{core_with_a_book, wait_until};
use ryn_fixtures::books::BookSpec;
use ryn_store::StepClock;

fn kept_version(core: &Core, library: &LibraryId) -> Option<u64> {
    ryn_stats::doors::libraries(&core.stats_fields)
        .lock()
        .get(library)
        .map(|(v, _)| *v)
}

fn read(core: &Core, clock: &StepClock, library: &LibraryId, book: BookId) {
    let reader = core.open_reader(library, book).unwrap();
    let chapter = reader.chapters[0].clone();
    for turn in 1..=3u32 {
        clock.advance(60);
        core.set_reading_position(
            library,
            book,
            &ReadingPosition {
                chapter: chapter.clone(),
                offset: turn * 40,
            },
        )
        .unwrap();
    }
    core.close_reader(library, book).unwrap();
}

#[test]
fn closing_the_reader_counts_the_kept_facts_again() {
    let clock = StepClock::at(
        Timestamp::parse_rfc3339("2026-10-22T09:00:00Z").unwrap().0,
        1,
    );
    let spec = BookSpec::with_chapter_words("Facts", &[400]);
    let (_dir, core, library, book) = core_with_a_book(clock.clone(), &spec);
    read(&core, &clock, &library, book);
    assert_eq!(kept_version(&core, &library), None);
    core.reading_stats(&StatsQuery {
        scope: StatsScope::Library(library.clone()),
        range: StatsRange::Month,
        day: None,
        zone: Some("UTC".into()),
        years_of: None,
    })
    .unwrap();
    let before = kept_version(&core, &library).unwrap();
    read(&core, &clock, &library, book);
    assert_eq!(
        kept_version(&core, &library),
        Some(before),
        "counted in the close"
    );
    let version = core.with_store(&library, |s| Ok(s.version())).unwrap();
    assert!(version > before, "the reading changed the library");
    wait_until("the facts are counted again", || {
        kept_version(&core, &library) == Some(version)
    });
}
