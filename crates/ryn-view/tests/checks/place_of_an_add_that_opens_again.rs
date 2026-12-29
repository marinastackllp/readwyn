use ryn_api::test_book_rows::book_row;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};

use ryn_api::*;
use ryn_test_rules::waits::until_the_other_threads_wait;
use ryn_view::open_stores::OpenStores;
use ryn_view::opened::actions::{add_reader_file, attach_reader};
use ryn_view::opened::place::PlaceOfAdd;
use ryn_view::opened::{AttachAnswer, AttachRequest, Attached};
use ryn_view::reader::place::{PositionRequest, save_position};

use crate::waits::signal;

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
            authors: vec!["Jane Austen".into()],
            percent_read,
            ..book_row(BOOK.0, "Emma")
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
    change: Mutex<Option<(usize, Change)>>,
    changed_at: Mutex<Option<Call>>,
    is_deleted: Mutex<bool>,
    has_other_text: Mutex<bool>,
    closes: Mutex<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Change {
    Place(u32),
    Delete,
    OtherText,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Call {
    Detail,
    Read,
    Write,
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
            change: Mutex::default(),
            changed_at: Mutex::default(),
            is_deleted: Mutex::default(),
            has_other_text: Mutex::default(),
            closes: Mutex::default(),
        }
    }

    /// Another computer makes the change before the call with this number.
    fn change_before(&self, call: usize, change: Change) {
        *self.changed_at.lock().unwrap() = None;
        *self.change.lock().unwrap() = Some((call, change));
    }

    fn begin(&self, call: Call) -> ApiResult<()> {
        let mut next = self.change.lock().unwrap();
        match next.take() {
            Some((0, change)) => {
                *self.changed_at.lock().unwrap() = Some(call);
                match change {
                    Change::Place(page) => self.write(&at(page)),
                    Change::Delete => *self.is_deleted.lock().unwrap() = true,
                    Change::OtherText => *self.has_other_text.lock().unwrap() = true,
                }
            }
            later => *next = later.map(|(calls, change)| (calls - 1, change)),
        }
        if *self.is_deleted.lock().unwrap() {
            return Err(ApiError::not_found("no book"));
        }
        Ok(())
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

    fn read(&self) -> ApiResult<FileContent> {
        self.reach(Step::ReadPlace);
        self.begin(Call::Read)?;
        Ok(self.shown())
    }

    fn shown(&self) -> FileContent {
        let position = self.place.lock().unwrap().clone();
        let mut shown = content(
            self.is_comic,
            position.filter(|_| self.percent() < Some(100.)),
        );
        if *self.has_other_text.lock().unwrap() {
            match &mut shown {
                FileContent::Book(book) => book.chapter_lengths = vec![LAST + 1],
                FileContent::Comic(comic) => comic.pages.truncate(LAST as usize),
            }
        }
        shown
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
        self.begin(Call::Detail)?;
        if self.is_away {
            return Err(ApiError::new(ErrorKind::Network, "The computer is away."));
        }
        Ok(detail(self.is_comic, self.percent()))
    }

    fn reader_book(&self, _: &LibraryId, _: BookId) -> ApiResult<ReaderBook> {
        match self.read()? {
            FileContent::Book(book) => Ok(book),
            FileContent::Comic(_) => Err(ApiError::other("a comic")),
        }
    }

    fn comic_book(&self, _: &LibraryId, _: BookId) -> ApiResult<ComicBook> {
        match self.read()? {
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
        self.begin(Call::Write)?;
        self.write(position);
        self.reach(Step::EndWrite);
        Ok(())
    }

    fn close_reader(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        *self.closes.lock().unwrap() += 1;
        Ok(())
    }
}

/// Runs `work` up to the pause, then `act` until it ends or waits for `work`, then both to their
/// ends. The answer is true if `act` waited for nothing.
fn act_during(pause: Pause, work: impl FnOnce() + Send, act: impl FnOnce() + Send) -> bool {
    std::thread::scope(|scope| {
        scope.spawn(work);
        signal(&pause.reached);
        let act = scope.spawn(act);
        until_the_other_threads_wait();
        let waited_for_nothing = act.is_finished();
        pause.go_on.send(()).unwrap();
        waited_for_nothing
    })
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

/// The reader has the added book, and its page is `page`.
fn turn_to(library: &Library, add: &PlaceOfAdd, page: u32) {
    let turned = PositionRequest {
        library: home(),
        book: BOOK,
        position: at(page),
    };
    let turn = add.attached().next();
    assert_eq!(turn.store(|| save_position(library, &turned)), Ok(()));
}

fn run_add(library: &Library, stores: &OpenStores, add: &PlaceOfAdd) {
    let added = add_reader_file(library, &home(), "emma.epub".into(), stores, add);
    assert_eq!(added.unwrap().unwrap().place, Ok(()));
}

fn attach(library: &Library, add: &PlaceOfAdd) -> AttachAnswer {
    try_attach(library, add).unwrap()
}

fn try_attach(library: &Library, add: &PlaceOfAdd) -> Result<AttachAnswer, String> {
    let request = AttachRequest {
        library: home(),
        book: BOOK,
        comic: library.is_comic,
        place: add.clone(),
    };
    attach_reader(library, &request).unwrap()
}

fn shown_in(answer: &AttachAnswer) -> FileContent {
    match &answer.opened {
        Attached::Book(book) => FileContent::Book(book.clone()),
        Attached::Comic(comic) => FileContent::Comic(comic.clone()),
    }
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
    ryn_test_rules::own_process!();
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
    ryn_test_rules::own_process!();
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
    ryn_test_rules::own_process!();
    for step in &STEPS[1..] {
        each_case(|library, first, last, what| {
            let add = started();
            run_add(library, &OpenStores::default(), &add);
            act_during(
                library.pause_at(*step),
                || close_at(library, &add, first),
                || {
                    assert!(is_in_place(&attach(library, &add)), "{what}, {step:?}");
                    turn_to(library, &add, last);
                },
            );
            assert_eq!(library.place(), Some(last), "{what}, {step:?}");
        });
    }
}

#[test]
fn a_store_that_begins_after_the_reader_reads_from_the_library_does_nothing() {
    ryn_test_rules::own_process!();
    each_case(|library, first, last, what| {
        let add = started();
        run_add(library, &OpenStores::default(), &add);
        let late = add.leave(file_at(library, first)).expect("a place");
        assert!(is_in_place(&attach(library, &add)), "{what}");
        add.attached();
        assert_eq!(late.store(library), Ok(()));
        assert_eq!(library.place(), None, "{what}");

        let add = started();
        run_add(library, &OpenStores::default(), &add);
        let late = add.leave(file_at(library, first)).expect("a place");
        assert!(is_in_place(&attach(library, &add)), "{what}");
        act_during(
            library.pause_at(Step::BeginWrite),
            || assert_eq!(late.store(library), Ok(())),
            || turn_to(library, &add, last),
        );
        assert_eq!(
            library.place(),
            Some(last),
            "{what}: just before the reader"
        );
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
            std::thread::scope(|scope| {
                // A failed check drops it, and then the add goes on.
                let pause = library.pause_at(step);
                scope.spawn(|| run_add(&library, &stores, &add));
                signal(&pause.reached);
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
            let has_progress = attach(&library, &add).has_progress;
            assert_eq!(has_progress, is_duplicate, "the page of the file waits");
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
    ryn_test_rules::own_process!();
    for is_comic in [false, true] {
        for stored in [&[4][..], &[LAST, 4], &[]] {
            for (what, stays) in [("another reader", false), ("the add", true)] {
                let (add, library) = (started(), Library::new(is_comic));
                run_add(&library, &OpenStores::default(), &add);
                for page in stored {
                    close_at(&library, &add, *page);
                }
                let what = format!("comic: {is_comic}, {stored:?}, then {what}");
                let waited_for_nothing = act_during(
                    library.pause_at(Step::ReadPlace),
                    || assert_eq!(is_in_place(&attach(&library, &add)), stays, "{what}"),
                    || {
                        if stays {
                            close_at(&library, &add, 2);
                            assert_eq!(library.place(), Some(2), "{what}");
                        } else {
                            library.write(&at(LAST));
                        }
                    },
                );
                assert!(waited_for_nothing, "{what}: a close waits for no open");
            }
        }
    }
}

const HISTORIES: [&[u32]; 5] = [&[], &[4], &[LAST], &[LAST, 4], &[LAST, 0]];

/// Another reader stores a place before each single call of the library in `act`.
fn each_place_between_two_calls<T>(
    act: impl Fn(&Library, &PlaceOfAdd) -> T,
    check: impl Fn(&Library, T, Order),
) {
    for is_comic in [false, true] {
        for history in HISTORIES {
            for other in [6, 0, LAST] {
                for number in 0.. {
                    let (add, library) = (started(), Library::new(is_comic));
                    run_add(&library, &OpenStores::default(), &add);
                    for page in history {
                        close_at(&library, &add, *page);
                    }
                    library.change_before(number, Change::Place(other));
                    let done = act(&library, &add);
                    let Some(call) = *library.changed_at.lock().unwrap() else {
                        assert!(number >= 2, "{is_comic}, {history:?}: {number} calls");
                        break;
                    };
                    let order = Order {
                        is_comic,
                        history,
                        other,
                        call,
                    };
                    check(&library, done, order);
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Order {
    is_comic: bool,
    history: &'static [u32],
    other: u32,
    call: Call,
}

impl Order {
    /// The library answers the same before and after the place of the other reader, or that place
    /// is the start and comes between the read of the place and the read of the progress.
    fn hides_the_other(&self) -> bool {
        let same = match (self.is_comic, self.history.last(), self.other) {
            (_, Some(last), other) if *last == other => true,
            (false, Some(&LAST), 0) => true,
            (false, Some(0), LAST) => self.history.contains(&LAST),
            _ => false,
        };
        same || self.history.is_empty() && self.other == 0 && self.call == Call::Detail
    }
}

#[test]
fn a_place_that_another_reader_stores_before_any_call_of_the_attach_shows() {
    each_place_between_two_calls(attach, |library, answer, order| {
        let hides = order.hides_the_other();
        assert_eq!(is_in_place(&answer), hides, "{order:?}");
        if !hides {
            assert_eq!(shown_in(&answer), library.shown(), "{order:?}");
        }
    });
}

#[test]
fn a_place_that_another_reader_stores_before_any_read_of_a_close_stays() {
    each_place_between_two_calls(
        |library, add| close_at(library, add, 3),
        |library, (), order| {
            let is_replaced = order.call == Call::Write || order.hides_the_other();
            let place = if is_replaced { 3 } else { order.other };
            assert_eq!(library.place(), Some(place), "{order:?}");
        },
    );
}

#[test]
fn a_book_that_another_computer_deletes_during_the_attach_does_not_open() {
    for is_comic in [false, true] {
        for call in 0..3 {
            let (add, library) = (started(), Library::new(is_comic));
            run_add(&library, &OpenStores::default(), &add);
            library.change_before(call, Change::Delete);
            assert_eq!(try_attach(&library, &add), Err("no book".to_owned()));
            let closes = *library.closes.lock().unwrap();
            assert_eq!(closes, u32::from(call > 0), "each open has a close");
        }
    }
}

#[test]
fn a_book_that_gets_another_text_keeps_the_place_that_the_add_stored() {
    for is_comic in [false, true] {
        for call in 0..2 {
            let (add, library) = (started(), Library::new(is_comic));
            run_add(&library, &OpenStores::default(), &add);
            close_at(&library, &add, 4);
            library.change_before(call, Change::OtherText);
            let answer = attach(&library, &add);
            assert!(answer.has_progress, "comic: {is_comic}, call {call}");
            assert_eq!(shown_in(&answer), library.shown());
            close_at(&library, &add, 3);
            assert_eq!(library.place(), Some(4), "comic: {is_comic}, call {call}");
        }
    }
}
