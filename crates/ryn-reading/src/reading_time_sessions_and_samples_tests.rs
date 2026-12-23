use super::*;

use ryn_fixtures::books::BookSpec;
use ryn_store::StepClock;

const START: i64 = 1_800_000_000_000;
/// One day in milliseconds, written out so that a mutant of the constant does not move it.
const DAY_MS: i64 = 86_400_000;

#[test]
fn mut_the_chapter_words_of_another_book_are_counted_again() {
    let dir = tempfile::tempdir().unwrap();
    let images = dir.path().join("images");
    std::fs::create_dir_all(&images).unwrap();
    let open = |title: &str, chapters: &[usize]| {
        let path = dir.path().join(format!("{title}.epub"));
        std::fs::write(
            &path,
            ryn_fixtures::books::epub(&BookSpec::with_chapter_words(title, chapters)),
        )
        .unwrap();
        ReaderDoc::open(&path, &images).unwrap()
    };
    let a = open("Long", &[10, 100, 10]);
    let b = open("Brief", &[10, 20, 10]);
    let fresh_a = ChapterWords::default().of("hash-a", &a);
    let fresh_b = ChapterWords::default().of("hash-b", &b);
    assert_ne!(fresh_a, fresh_b);
    let cache = ChapterWords::default();
    assert_eq!(cache.of("hash-a", &a), fresh_a);
    assert_eq!(cache.of("hash-b", &b), fresh_b);
    assert_eq!(cache.of("hash-b", &b), fresh_b);
    assert_eq!(cache.of("hash-a", &a), fresh_a);
}

fn away_key() -> SessionKey {
    (
        SessionOwner::Mac("mac-a".into()),
        LibraryId("library".into()),
        BookId(1),
    )
}

/// Sessions with one session of a Mac that went away at `at`.
fn away_at(at: i64) -> Sessions {
    let sessions = Sessions::default();
    sessions.away.lock().insert(
        away_key(),
        Away {
            place: (2, 40),
            stored: true,
            private: false,
            comic: false,
            at: Timestamp(at),
        },
    );
    sessions
}

#[test]
fn mut_a_mac_that_comes_back_within_a_day_goes_on_with_its_session() {
    for later in [2 * 60 * 60 * 1000, 23 * 60 * 60 * 1000, DAY_MS - 1] {
        let sessions = away_at(START);
        let resumed = sessions
            .get_or_resume(&away_key(), &|| Timestamp(START + later))
            .unwrap_or_else(|| panic!("no session {later} ms after the drop"));
        let session = resumed.lock();
        assert_eq!(session.place, (2, 40));
        assert!(session.stored);
        assert_eq!(session.last, Timestamp(START));
        drop(session);
        assert!(sessions.live.lock().contains_key(&away_key()));
    }
}

#[test]
fn mut_a_mac_that_comes_back_after_exactly_a_day_starts_no_session() {
    let sessions = away_at(START);
    assert!(
        sessions
            .get_or_resume(&away_key(), &|| Timestamp(START + DAY_MS))
            .is_none()
    );
    assert!(sessions.away.lock().is_empty());
    assert!(sessions.live.lock().is_empty());
}

#[test]
fn mut_take_record_writes_nothing_for_less_than_half_a_second() {
    let mut session = Session::new(Timestamp(START), (0, 0), false);
    session.stored = true;
    session.millis = 499;
    assert!(take_record(BookId(1), &mut session, Timestamp(START + 499)).is_none());
}

#[test]
fn mut_take_record_rounds_the_sample_time_to_the_nearest_second() {
    let mut session = Session::new(Timestamp(START), (0, 0), false);
    session.stored = true;
    session.millis = 3000;
    session.sample_words = 40;
    session.sample_millis = 1500;
    let Some(Event::ReadingTimeRecorded {
        seconds,
        sample_words,
        sample_seconds,
        ..
    }) = take_record(BookId(1), &mut session, Timestamp(START + 3000))
    else {
        panic!("no record of the reading time");
    };
    assert_eq!(seconds, 3);
    assert_eq!(sample_words, 40);
    assert_eq!(sample_seconds, 2);
}

/// A [`ReadingHost`] for a test: a `TestHost`, and the state of the open books of its own.
#[derive(Default)]
struct TestReadingHost {
    host: ryn_host::TestHost,
    fields: crate::ReadingFields,
}

ryn_host::forward_host!(TestReadingHost, host);

impl ReadingHost for TestReadingHost {
    fn reading_fields(&self) -> &crate::ReadingFields {
        &self.fields
    }
    fn recount_kept_facts(&self, _library: &LibraryId) {}
}

/// A host whose clock stands still at `now`, with one library.
fn still_host(now: i64) -> (TestReadingHost, LibraryId) {
    let mut host = TestReadingHost::default();
    host.host.clock = StepClock::at(now, 0);
    let library = host.host.add_library("main");
    (host, library)
}

#[test]
fn mut_a_session_that_goes_away_drops_the_away_sessions_older_than_a_day() {
    let (host, library) = still_host(START);
    let core: &dyn ReadingHost = &host;
    let book = BookId(1);
    // The clock stands still: the session ends at exactly `now`.
    let now = START;
    let key =
        |name: &str| -> SessionKey { (SessionOwner::Mac(name.to_owned()), library.clone(), book) };
    let away = |at: i64| Away {
        place: (0, 0),
        stored: false,
        private: false,
        comic: false,
        at: Timestamp(at),
    };
    {
        let mut sessions = core.reading_fields().sessions.away.lock();
        sessions.insert(key("fresh"), away(now - 1_000));
        sessions.insert(key("a-day-old"), away(now - AWAY_LIFETIME_MS));
        sessions.insert(key("older"), away(now - AWAY_LIFETIME_MS - 1_000));
    }
    // A session without a stored position writes nothing to the library.
    let session = Mutex::new(Session::new(Timestamp(now), (0, 0), false));
    core.finish_session(&library, book, &session, Some(&key("leaving")))
        .unwrap();
    let mut left: Vec<String> = core
        .reading_fields()
        .sessions
        .away
        .lock()
        .keys()
        .map(|(who, _, _)| match who {
            SessionOwner::Mac(id) => id.clone(),
            SessionOwner::ThisMac => "this Mac".to_owned(),
        })
        .collect();
    left.sort();
    assert_eq!(left, ["fresh", "leaving"]);
}
