use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use ryn_api::*;
use ryn_view::open_stores::OpenStores;
use ryn_view::opened::actions::{add_reader_file, attach_reader};
use ryn_view::opened::place::PlaceOfAdd;
use ryn_view::opened::{AttachAnswer, AttachRequest, Attached};
use ryn_view::reader::place::{PositionRequest, save_position};

const BOOK: BookId = BookId(4);
const LAST: u32 = 9;

fn home() -> LibraryId {
    LibraryId("home".into())
}

fn at(offset: u32) -> ReadingPosition {
    ReadingPosition {
        chapter: "one".into(),
        offset,
    }
}

fn content(is_comic: bool, position: Option<ReadingPosition>) -> FileContent {
    if is_comic {
        return FileContent::Comic(ComicBook {
            book: BOOK,
            title: "Panels".into(),
            pages: (0..=LAST)
                .map(|page| ComicPage {
                    name: format!("{page}.png"),
                    width: 100,
                    height: 150,
                    spread: false,
                })
                .collect(),
            direction: ReadingDirection::LeftToRight,
            position,
            series: None,
            bookmarks: Vec::new(),
        });
    }
    FileContent::Book(ReaderBook {
        book: BOOK,
        title: "Emma".into(),
        chapters: vec!["one".into()],
        chapter_lengths: vec![LAST],
        toc: Vec::new(),
        position,
        language: None,
        bookmarks: Vec::new(),
        opened_from_device: None,
    })
}

fn detail(is_comic: bool, percent_read: Option<f32>) -> BookDetail {
    let facts = ComicFacts {
        pages: LAST + 1,
        page: 1,
        direction: ReadingDirection::LeftToRight,
    };
    BookDetail {
        row: BookRow {
            id: BOOK,
            title: "Emma".into(),
            authors: vec!["Jane Austen".into()],
            series: None,
            status: None,
            shelves: vec![],
            rating: None,
            percent_read,
            last_read: None,
            date_added: Timestamp(0),
            languages: vec![],
            formats: vec![Format::Epub],
            readable: true,
            cover_path: None,
            thumb_path: None,
            highlights: 0,
            notes: 0,
            reviewed: false,
            series_group: None,
        },
        description: None,
        publisher: None,
        pubdate: None,
        identifiers: BTreeMap::new(),
        genres: vec![],
        tags: vec![],
        page_count: None,
        page_count_estimated: false,
        word_count: None,
        time_spent_seconds: None,
        rest_of_book_estimate_seconds: None,
        review: None,
        reads: vec![],
        annotations: vec![],
        bookmarks: vec![],
        files: vec![],
        extra: BTreeMap::new(),
        voice: Default::default(),
        review_spoilers: false,
        service_reviews: vec![],
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: Default::default(),
        time_left_seconds: None,
        section: Default::default(),
        comic: is_comic.then_some(facts),
        spine: None,
        file_spine: false,
        narrated: false,
        guest_sees: None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Step {
    Add,
    ReadBook,
    ReadPlace,
    BeginWrite,
    EndWrite,
}

const STEPS: [Step; 5] = [
    Step::Add,
    Step::ReadBook,
    Step::ReadPlace,
    Step::BeginWrite,
    Step::EndWrite,
];

/// A call of the library that waits at one step, while the user acts.
struct Pause {
    reached: Receiver<()>,
    go_on: Sender<()>,
}

struct Paused {
    at: Step,
    reaches: Sender<()>,
    goes_on: Receiver<()>,
}

struct Library {
    is_comic: bool,
    is_duplicate: bool,
    is_away: bool,
    place: Mutex<Option<ReadingPosition>>,
    percent: Mutex<Option<f32>>,
    paused: Mutex<Option<Paused>>,
}

impl Library {
    fn new(is_comic: bool) -> Self {
        Library {
            is_comic,
            is_duplicate: false,
            is_away: false,
            place: Mutex::default(),
            percent: Mutex::default(),
            paused: Mutex::default(),
        }
    }

    fn pause_at(&self, step: Step) -> Pause {
        let (reaches, reached) = channel();
        let (go_on, goes_on) = channel();
        *self.paused.lock().unwrap() = Some(Paused {
            at: step,
            reaches,
            goes_on,
        });
        Pause { reached, go_on }
    }

    fn reach(&self, step: Step) {
        let paused = self.paused.lock().unwrap().take_if(|one| one.at == step);
        if let Some(paused) = paused {
            paused.reaches.send(()).unwrap();
            paused.goes_on.recv().unwrap();
        }
    }

    fn place(&self) -> Option<u32> {
        let place = self.place.lock().unwrap();
        place.as_ref().map(|place| place.offset)
    }

    fn write(&self, position: &ReadingPosition) {
        // The start of a book gives no percent: the library keeps the percent before it.
        if self.is_comic || position.offset > 0 {
            let percent = position.offset as f32 * 100. / LAST as f32;
            *self.percent.lock().unwrap() = Some(percent);
        }
        *self.place.lock().unwrap() = Some(position.clone());
    }

    fn percent(&self) -> Option<f32> {
        *self.percent.lock().unwrap()
    }

    fn read(&self) -> FileContent {
        self.reach(Step::ReadPlace);
        let position = self.place.lock().unwrap().clone();
        content(
            self.is_comic,
            position.filter(|_| self.percent() < Some(100.)),
        )
    }
}

impl PartialBackend for Library {
    fn add_books(&self, _: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport> {
        self.reach(Step::Add);
        let mut report = AddReport::default();
        if self.is_duplicate {
            report.duplicates.push((files[0].clone(), BOOK));
        } else {
            report.added.push(BOOK);
        }
        Ok(report)
    }

    fn book(&self, _: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        self.reach(Step::ReadBook);
        if self.is_away {
            return Err(ApiError::new(ErrorKind::Network, "The computer is away."));
        }
        Ok(detail(self.is_comic, self.percent()))
    }

    fn reader_book(&self, _: &LibraryId, _: BookId) -> ApiResult<ReaderBook> {
        match self.read() {
            FileContent::Book(book) => Ok(book),
            FileContent::Comic(_) => Err(ApiError::other("a comic")),
        }
    }

    fn comic_book(&self, _: &LibraryId, _: BookId) -> ApiResult<ComicBook> {
        match self.read() {
            FileContent::Comic(comic) => Ok(comic),
            FileContent::Book(_) => Err(ApiError::other("a book")),
        }
    }

    fn open_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.reader_book(library, book)
    }

    fn open_comic(&self, library: &LibraryId, book: BookId) -> ApiResult<ComicBook> {
        self.comic_book(library, book)
    }

    fn set_reading_position(
        &self,
        _: &LibraryId,
        _: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        self.reach(Step::BeginWrite);
        self.write(position);
        self.reach(Step::EndWrite);
        Ok(())
    }
}

/// Runs `work` up to the pause, then `act` until it ends or waits for `work`, then both to their
/// ends.
fn act_during(pause: Pause, work: impl FnOnce() + Send, act: impl FnOnce() + Send) {
    std::thread::scope(|scope| {
        scope.spawn(work);
        pause.reached.recv().expect("the work reaches the step");
        let (ended, ends) = channel();
        scope.spawn(move || {
            act();
            let _ = ended.send(());
        });
        let _ = ends.recv_timeout(Duration::from_millis(20));
        pause.go_on.send(()).unwrap();
    });
}

fn started() -> PlaceOfAdd {
    let place = PlaceOfAdd::default();
    place.begin(true);
    place
}

fn file_at(library: &Library, page: u32) -> FileContent {
    content(library.is_comic, Some(at(page)))
}

fn close_at(library: &Library, add: &PlaceOfAdd, page: u32) {
    if let Some(place) = add.leave(file_at(library, page)) {
        place.store(library).expect("the library stores the place");
    }
}

fn run_add(library: &Library, stores: &OpenStores, add: &PlaceOfAdd) {
    let added = add_reader_file(library, &home(), "emma.epub".into(), stores, add);
    assert_eq!(added.unwrap().unwrap().place, Ok(()));
}

fn attach(library: &Library, add: &PlaceOfAdd) -> AttachAnswer {
    let request = AttachRequest {
        library: home(),
        book: BOOK,
        comic: library.is_comic,
        place: add.clone(),
    };
    attach_reader(library, &request).unwrap().unwrap()
}

fn is_in_place(answer: &AttachAnswer) -> bool {
    let position = match &answer.opened {
        Attached::Book(book) => &book.position,
        Attached::Comic(comic) => &comic.position,
    };
    !answer.has_progress && position.is_none()
}

/// The first place and the last place, also at the start and at the end, where a book has no place.
const PLACES: [(u32, u32); 5] = [(2, 4), (4, 2), (4, 0), (3, LAST), (LAST, 3)];

fn each_case(check: impl Fn(&Library, u32, u32, &str)) {
    for is_comic in [false, true] {
        for (first, last) in PLACES {
            let what = format!("comic: {is_comic}, {first} to {last}");
            check(&Library::new(is_comic), first, last, &what);
        }
    }
}

#[test]
fn the_last_place_wins_if_the_file_opens_and_closes_again_at_any_step_of_the_add() {
    for step in STEPS {
        each_case(|library, first, last, what| {
            let add = started();
            assert_eq!(add.leave(file_at(library, first)), None);
            act_during(
                library.pause_at(step),
                || run_add(library, &OpenStores::default(), &add),
                || {
                    assert_eq!(add.left(), Some(file_at(library, first)));
                    close_at(library, &add, last);
                },
            );
            assert_eq!(library.place(), Some(last), "{what}, {step:?}");
        });
    }
}

#[test]
fn the_last_place_wins_if_the_file_closes_again_at_any_step_of_the_store_of_a_close() {
    for step in &STEPS[1..] {
        each_case(|library, first, last, what| {
            let add = started();
            run_add(library, &OpenStores::default(), &add);
            assert_eq!(library.place(), None, "the reader is open");
            act_during(
                library.pause_at(*step),
                || close_at(library, &add, first),
                || close_at(library, &add, last),
            );
            assert_eq!(library.place(), Some(last), "{what}, {step:?}");
        });
    }
}

#[test]
fn the_last_place_wins_if_the_store_of_the_first_close_begins_last() {
    each_case(|library, first, last, what| {
        let add = started();
        run_add(library, &OpenStores::default(), &add);
        let late = add.leave(file_at(library, first)).expect("a place");
        close_at(library, &add, last);
        assert_eq!(late.store(library), Ok(()));
        assert_eq!(library.place(), Some(last), "{what}");
        assert_eq!(add.leave(file_at(library, last)), None, "{what}: stored");
        close_at(library, &add, first);
        assert_eq!(library.place(), Some(first), "{what}: back");
    });
}

#[test]
fn a_reader_that_opens_again_stays_in_place_and_its_page_wins_at_any_step_of_the_store() {
    for step in &STEPS[1..] {
        each_case(|library, first, last, what| {
            let add = started();
            run_add(library, &OpenStores::default(), &add);
            act_during(
                library.pause_at(*step),
                || close_at(library, &add, first),
                || {
                    assert!(is_in_place(&attach(library, &add)), "{what}, {step:?}");
                    let turned = PositionRequest {
                        library: home(),
                        book: BOOK,
                        position: at(last),
                    };
                    let turn = add.attached().next();
                    assert_eq!(turn.store(|| save_position(library, &turned)), Ok(()));
                },
            );
            assert_eq!(library.place(), Some(last), "{what}, {step:?}");
        });
    }
}

#[test]
fn a_store_that_begins_after_the_reader_reads_from_the_library_does_nothing() {
    each_case(|library, first, _, what| {
        let add = started();
        run_add(library, &OpenStores::default(), &add);
        let late = add.leave(file_at(library, first)).expect("a place");
        assert!(is_in_place(&attach(library, &add)), "{what}");
        add.attached();
        assert_eq!(late.store(library), Ok(()));
        assert_eq!(library.place(), None, "{what}");
    });
}

#[test]
fn a_place_that_another_reader_stored_after_the_first_close_stays() {
    each_case(|library, first, last, what| {
        let add = started();
        run_add(library, &OpenStores::default(), &add);
        close_at(library, &add, first);
        library.write(&at(6));
        assert!(!is_in_place(&attach(library, &add)), "{what}");
        close_at(library, &add, last);
        assert_eq!(library.place(), Some(6), "{what}");
    });
}

#[test]
fn the_end_of_the_app_waits_for_the_store_of_the_place_but_not_for_the_add() {
    for (step, waits) in [
        (Step::Add, false),
        (Step::ReadBook, true),
        (Step::BeginWrite, true),
        (Step::EndWrite, true),
    ] {
        for is_comic in [false, true] {
            let (add, library) = (started(), Library::new(is_comic));
            let stores = OpenStores::default();
            add.leave(file_at(&library, 4));
            let pause = library.pause_at(step);
            std::thread::scope(|scope| {
                scope.spawn(|| run_add(&library, &stores, &add));
                pause.reached.recv().unwrap();
                assert_eq!(stores.is_empty(), !waits, "{step:?}");
                let quit = scope.spawn(|| {
                    assert!(stores.wait_until_each_ended());
                    library.place()
                });
                if !waits {
                    assert_eq!(quit.join().unwrap(), None, "the add still runs");
                    pause.go_on.send(()).unwrap();
                    return;
                }
                pause.go_on.send(()).unwrap();
                assert_eq!(quit.join().unwrap(), Some(4), "{step:?}");
            });
        }
    }
}

#[test]
fn a_lost_connection_after_the_add_blocks_only_the_place_of_a_book_that_can_have_its_own() {
    for is_comic in [false, true] {
        for is_duplicate in [false, true] {
            let library = Library {
                is_duplicate,
                is_away: true,
                ..Library::new(is_comic)
            };
            let add = started();
            add.leave(file_at(&library, 4));
            let stores = OpenStores::default();
            let added = add_reader_file(&library, &home(), "emma.epub".into(), &stores, &add);
            let place = added.unwrap().unwrap().place;
            assert_eq!(place.is_err(), is_duplicate);
            assert_eq!(library.place(), (!is_duplicate).then_some(4));
            if is_duplicate {
                let again = add.leave(file_at(&library, 4));
                assert!(again.is_some(), "a place that failed goes again");
            }
        }
    }
}

#[test]
fn a_place_after_the_end_and_the_start_of_the_file_is_the_last_place() {
    for is_comic in [false, true] {
        let (add, library) = (started(), Library::new(is_comic));
        run_add(&library, &OpenStores::default(), &add);
        for page in [LAST, 0, 4, LAST, 0] {
            close_at(&library, &add, page);
            assert_eq!(library.place(), Some(page), "comic: {is_comic}");
            assert!(is_in_place(&attach(&library, &add)), "comic: {is_comic}");
        }
    }
}

/// Orders of places that the add stored. The library answers the same for a book after its end and
/// its start as after a finish by another reader, so no order ends in that way.
const STORED: [&[u32]; 7] = [
    &[LAST, 4],
    &[LAST, 0, 4],
    &[4, LAST, 2],
    &[4],
    &[4, 0],
    &[LAST, 4, 0],
    &[LAST, 4, LAST, 2],
];

fn each_finish_of_another_reader(check: impl Fn(&Library, &PlaceOfAdd, &str)) {
    for is_comic in [false, true] {
        let comic_only: &[&[u32]] = if is_comic { &[&[LAST, 0]] } else { &[] };
        for stored in STORED.iter().chain(comic_only) {
            let (add, library) = (started(), Library::new(is_comic));
            run_add(&library, &OpenStores::default(), &add);
            for page in *stored {
                close_at(&library, &add, *page);
                assert_eq!(library.place(), Some(*page));
            }
            library.write(&at(LAST));
            check(&library, &add, &format!("comic: {is_comic}, {stored:?}"));
        }
    }
}

#[test]
fn a_book_that_another_reader_finished_stays_read_after_a_close() {
    each_finish_of_another_reader(|library, add, what| {
        close_at(library, add, 3);
        assert_eq!(library.place(), Some(LAST), "{what}");
        assert_eq!(library.percent(), Some(100.), "{what}");
    });
}

#[test]
fn a_book_that_another_reader_finished_does_not_take_the_place_of_the_open_file() {
    each_finish_of_another_reader(|library, add, what| {
        assert!(!is_in_place(&attach(library, add)), "{what}");
    });
}

#[test]
fn a_change_of_the_library_while_the_book_opens_decides_which_place_wins() {
    for is_comic in [false, true] {
        for stored in [&[4][..], &[LAST, 4], &[]] {
            for (what, stays) in [("another reader", false), ("the add", true)] {
                let (add, library) = (started(), Library::new(is_comic));
                run_add(&library, &OpenStores::default(), &add);
                for page in stored {
                    close_at(&library, &add, *page);
                }
                let what = format!("comic: {is_comic}, {stored:?}, then {what}");
                act_during(
                    library.pause_at(Step::ReadPlace),
                    || assert_eq!(is_in_place(&attach(&library, &add)), stays, "{what}"),
                    || {
                        if stays {
                            close_at(&library, &add, 2);
                            assert_eq!(library.place(), Some(2), "a close waits for no open");
                        } else {
                            library.write(&at(LAST));
                        }
                    },
                );
            }
        }
    }
}
