use super::*;

use ryn_api::calls::*;
use ryn_store::StepClock;
use std::path::PathBuf;
use std::sync::Arc;

use crate::test_support::{add_epub, add_file, core_at, time_read};

struct Env {
    dir: tempfile::TempDir,
    paths: crate::config::Paths,
    clock: Arc<StepClock>,
    library: LibraryId,
    book: BookId,
    chapter: String,
}

impl Env {
    fn new() -> (Env, Core) {
        let dir = tempfile::tempdir().unwrap();
        let paths = crate::config::Paths::for_home(&dir.path().join("home"));
        let clock = StepClock::at(1_800_000_000_000, 0);
        let app = core_at(paths.clone(), clock.clone());
        let library = app.ensure_a_library().unwrap().unwrap().id;
        let spec = ryn_fixtures::books::BookSpec::new("Piranesi", "Susanna Clarke");
        let book = add_epub(&app, dir.path(), &library, &spec);
        let chapter = app.open_reader(&library, book).unwrap().chapters[0].clone();
        app.close_reader(&library, book).unwrap();
        let env = Env {
            dir,
            paths,
            clock,
            library,
            book,
            chapter,
        };
        (env, app)
    }

    fn next(&self) -> Core {
        let next = core_at(self.paths.clone(), self.clock.clone());
        next.hold_libraries();
        next.continue_handed_sessions();
        next
    }

    fn add_comic(&self, core: &Core) -> BookId {
        let comic = ryn_fixtures::books::cbz("Night Tram", "Ines Okafor", 3);
        add_file(
            core,
            self.dir.path(),
            &self.library,
            "Night Tram.cbz",
            &comic,
        )
    }

    fn file(&self) -> PathBuf {
        self.paths.sessions_to_continue_file()
    }

    fn page(&self, core: &Core, offset: u32) {
        self.clock.advance(60);
        let position = ReadingPosition {
            chapter: self.chapter.clone(),
            offset,
        };
        core.set_reading_position(&self.library, self.book, &position)
            .unwrap();
    }

    fn time_read(&self, core: &Core) -> u64 {
        time_read(core, &self.library, self.book)
    }
}

#[test]
fn a_session_goes_on_in_the_next_process_and_only_there() {
    let (env, app) = Env::new();
    app.open_reader(&env.library, env.book).unwrap();
    env.page(&app, 1);
    app.release_libraries();
    assert!(env.file().is_file());
    app.release_libraries();
    let next = env.next();
    assert!(!env.file().exists(), "the next process took the session");
    env.page(&next, 2);
    next.close_reader(&env.library, env.book).unwrap();
    assert_eq!(env.time_read(&next), 120);
    next.release_libraries();
    assert!(!env.file().exists());
    app.hold_libraries();
    app.continue_handed_sessions();
    env.page(&app, 3);
    app.close_reader(&env.library, env.book).unwrap();
    assert_eq!(env.time_read(&app), 120);
}

#[test]
fn a_private_reading_leaves_no_trace_in_the_hand_over() {
    let (env, app) = Env::new();
    let comic = env.add_comic(&app);
    app.open_reader_privately(&env.library, env.book).unwrap();
    app.open_comic_privately(&env.library, comic).unwrap();
    env.clock.advance(60);
    app.release_libraries();
    assert!(!env.file().exists());
}

#[test]
fn a_session_without_a_page_turn_goes_on_from_the_open_of_the_book() {
    let (env, app) = Env::new();
    let comic = env.add_comic(&app);
    app.open_reader(&env.library, env.book).unwrap();
    let pages = app.open_comic(&env.library, comic).unwrap();
    env.clock.advance(60);
    app.release_libraries();
    let next = env.next();
    env.page(&next, 1);
    let second = pages.position_of(1);
    next.set_reading_position(&env.library, comic, &second)
        .unwrap();
    next.close_reader(&env.library, env.book).unwrap();
    next.close_reader(&env.library, comic).unwrap();
    assert_eq!(env.time_read(&next), 120);
    let detail = next.book(&env.library, comic).unwrap();
    assert_eq!(detail.time_spent_seconds, Some(120));
}

#[test]
fn a_hand_over_that_does_not_parse_stays_as_it_is() {
    let (env, app) = Env::new();
    let newer = br#"{"version":2,"sessions":[]}"#;
    std::fs::write(env.file(), newer).unwrap();
    app.open_reader(&env.library, env.book).unwrap();
    env.page(&app, 1);
    app.release_libraries();
    assert_eq!(std::fs::read(env.file()).unwrap(), newer);
    let next = env.next();
    assert_eq!(std::fs::read(env.file()).unwrap(), newer);
    assert_eq!(env.time_read(&next), 60);
    env.page(&next, 2);
}
