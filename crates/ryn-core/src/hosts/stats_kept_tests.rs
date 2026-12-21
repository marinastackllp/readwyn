use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, ReadingPosition, StatsQuery, StatsRange, StatsScope, Timestamp};

use super::support::core;
use crate::Core;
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
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let clock = StepClock::at(
        Timestamp::parse_rfc3339("2026-10-22T09:00:00Z").unwrap().0,
        1,
    );
    let core = core(&home, clock.clone());
    ryn_fixtures::calibre::write_standard_library(&home.join("Calibre Library"));
    let library = core.import_calibre(None).unwrap().library.id;
    let book = BookId(7);
    // Before a visit of Stats, the reader counts nothing.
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
    // The close does not wait for the count: the window lists the library after a close,
    // and the count held the store while the list waited.
    assert_eq!(
        kept_version(&core, &library),
        Some(before),
        "counted in the close"
    );
    let version = core.with_store(&library, |s| Ok(s.version())).unwrap();
    assert!(version > before, "the reading changed the library");
    let waited = std::time::Instant::now();
    while kept_version(&core, &library) != Some(version)
        && waited.elapsed() < std::time::Duration::from_secs(10)
    {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(
        kept_version(&core, &library),
        Some(version),
        "counted again"
    );
}
