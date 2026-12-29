use super::*;

use ryn_fixtures::books::BookSpec;
use ryn_store::StepClock;

const START: i64 = 1_800_000_000_000;
/// Written out, so that a mutant of the constant does not move it.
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
    let cache = ChapterWords::default();
    assert_eq!(cache.of("hash-a", &a), [10, 100, 10]);
    assert_eq!(cache.of("hash-b", &b), [10, 20, 10]);
    assert_eq!(cache.of("hash-b", &b), [10, 20, 10]);
    assert_eq!(cache.of("hash-a", &a), [10, 100, 10]);
}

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

struct Reading {
    host: TestReadingHost,
    clock: Arc<StepClock>,
    library: LibraryId,
}

impl Reading {
    fn new() -> Reading {
        let clock = StepClock::at(START, 0);
        let mut host = TestReadingHost::default();
        host.host.clock = clock.clone();
        let library = host.host.add_library("main");
        Reading {
            host,
            clock,
            library,
        }
    }

    fn key(&self, mac: &str) -> SessionKey {
        let owner = SessionOwner::Mac(mac.to_owned());
        (owner, self.library.clone(), BookId(1))
    }

    fn goes_away(&self, mac: &str, at: i64) {
        self.clock.set(at);
        let mut session = Session::new(Timestamp(at), (2, 40), false);
        session.stored = true;
        let core: &dyn ReadingHost = &self.host;
        let key = self.key(mac);
        core.finish_session(&self.library, BookId(1), &Mutex::new(session), Some(&key))
            .unwrap();
    }

    fn comes_back(&self, mac: &str, at: i64) -> Option<Arc<Mutex<Session>>> {
        let sessions = &self.host.fields.sessions;
        sessions.get_or_resume(&self.key(mac), &|| Timestamp(at))
    }
}

#[test]
fn mut_a_mac_that_comes_back_within_a_day_goes_on_with_its_session() {
    for later in [2 * 60 * 60 * 1000, 23 * 60 * 60 * 1000, DAY_MS - 1] {
        let reading = Reading::new();
        reading.goes_away("mac-a", START);
        let resumed = reading
            .comes_back("mac-a", START + later)
            .unwrap_or_else(|| panic!("no session {later} ms after the drop"));
        let again = reading.comes_back("mac-a", START + later).unwrap();
        assert!(Arc::ptr_eq(&resumed, &again), "one session for the Mac");
        let session = resumed.lock();
        assert_eq!(session.place, (2, 40));
        assert!(session.stored);
        assert_eq!(session.last, Timestamp(START));
    }
}

#[test]
fn mut_a_mac_that_comes_back_after_exactly_a_day_starts_no_session() {
    let reading = Reading::new();
    reading.goes_away("mac-a", START);
    assert!(reading.comes_back("mac-a", START + DAY_MS).is_none());
    assert!(
        reading.comes_back("mac-a", START + 1).is_none(),
        "the old session is gone"
    );
}

#[test]
fn mut_a_session_that_goes_away_drops_the_away_sessions_older_than_a_day() {
    let reading = Reading::new();
    for (mac, at) in [
        ("older", START - DAY_MS - 1_000),
        ("a-day-old", START - DAY_MS),
        ("fresh", START - 1_000),
        ("leaving", START),
    ] {
        reading.goes_away(mac, at);
    }
    // A clock of an earlier time drops no session itself.
    let kept = ["older", "a-day-old", "fresh", "leaving"]
        .map(|mac| reading.comes_back(mac, START - DAY_MS).is_some());
    assert_eq!(kept, [false, false, true, true]);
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
