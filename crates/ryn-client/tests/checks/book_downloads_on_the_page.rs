//! The page of the source of books over the real client: the page state asks, the calls answer.

use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{
    BookEntry, BookId, BookQueueControl, BookQueueFault, HighlightColor, NewHighlight,
    ReadingPosition,
};
use ryn_fixtures::book_server::{BookServer, ServerFault};
use ryn_view::book_sources::actions::{self, QueueRequest};
use ryn_view::book_sources::{
    EntryAction, EntryState, ListLoad, ListPlace, NoticeAction, NoticeKind, QueueApplied,
};
use ryn_view::state::{Screen, ViewState};

use super::book_downloads_into_libraries::{Book, Computer, Road, SOURCE, books, file_of, path_of};

const LIST: &str = "/book-lists/readwyn-classics.json";

/// A window without its drawing.
struct Window {
    computer: Computer,
    state: ViewState,
    /// The messages at the ends of the downloads.
    ends: Vec<String>,
}

impl Window {
    fn new(source: &BookServer, books: &[Book]) -> Window {
        let computer = Computer::new("Here", source);
        Window::of(computer, source, books)
    }

    fn of(computer: Computer, source: &BookServer, books: &[Book]) -> Window {
        let mut state = ViewState::default();
        let connection = computer.client.connection().unwrap();
        state.server.apply_new_connection(connection);
        state.set_libraries(computer.client.libraries().unwrap());
        let sources = actions::load_sources(computer.client.as_ref()).unwrap();
        state.book_sources.apply_sources(sources);
        Window::publish(source, books);
        Window {
            computer,
            state,
            ends: Vec::new(),
        }
    }

    fn publish(source: &BookServer, books: &[Book]) {
        let entries: Vec<BookEntry> = books.iter().map(|book| book.entry.clone()).collect();
        let list = ryn_book_sources::list::write_list(&entries).unwrap();
        source.put(LIST, list);
    }

    fn open(&mut self) {
        self.state.open_book_source();
        let seq = self.state.book_sources.list_request();
        let kept = actions::load_kept_list(self.computer.client.as_ref(), SOURCE).unwrap();
        self.state.apply_kept_book_list(seq, kept);
        let answer = actions::load_list(self.computer.client.as_ref(), SOURCE);
        let load = self.state.apply_book_list(seq, answer);
        assert!(
            matches!(
                load,
                ListLoad::Shown {
                    load_files: true,
                    ..
                }
            ),
            "{load:?}"
        );
        self.load_files();
    }

    fn load_files(&mut self) {
        let request = self.state.source_files_request().unwrap();
        let files = actions::load_files(self.computer.client.as_ref(), &request).unwrap();
        assert!(self.state.apply_source_files(&request, files));
    }

    fn took(&mut self, applied: QueueApplied) {
        self.ends
            .extend(applied.ends.into_iter().map(|end| end.message));
        if applied.arrived && self.state.screen == Screen::BookSources {
            self.load_files();
        }
        if applied.end_shown {
            self.send(&QueueRequest::Control(BookQueueControl::EndShown));
        }
    }

    fn send(&mut self, request: &QueueRequest) {
        let seq = self.state.book_sources.ask_queue();
        let queue = actions::send_queue(self.computer.client.as_ref(), request).unwrap();
        let applied = self.state.apply_book_queue(seq, queue, false);
        self.took(applied);
    }

    fn act(&mut self, id: &str) {
        let action = self.state.entry_state(id).action().unwrap();
        let request = self.state.entry_request(id, action).unwrap();
        self.send(&request);
    }

    fn press(&mut self, action: NoticeAction) {
        let notice = self.state.source_notice(ryn_api::Timestamp::now()).unwrap();
        assert!(notice.buttons.iter().any(|button| button.action == action));
        let request = self.state.notice_request(action).unwrap();
        self.send(&request);
    }

    fn download_all(&mut self) {
        let books = self.state.shown_to_download().cloned().collect();
        let request = self.state.start_request(books).unwrap();
        self.send(&request);
    }

    fn look(&mut self) {
        let seq = self.state.book_sources.ask_queue();
        let queue = actions::load_queue(self.computer.client.as_ref()).unwrap();
        let applied = self.state.apply_book_queue(seq, queue, false);
        self.took(applied);
    }

    fn look_until(&mut self, what: &str, until: impl Fn(&Window) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(60);
        while !until(self) {
            assert!(
                Instant::now() < deadline,
                "never {what}: {:?}",
                self.notice()
            );
            std::thread::sleep(Duration::from_millis(10));
            self.look();
        }
    }

    fn notice(&self) -> Option<(NoticeKind, String)> {
        let notice = self.state.source_notice(ryn_api::Timestamp::now())?;
        Some((notice.kind, notice.title))
    }

    fn states(&self, books: &[Book]) -> Vec<EntryState> {
        let state = |book: &Book| self.state.entry_state(&book.entry.id);
        books.iter().map(state).collect()
    }

    /// "Read" of each book opens the book with its title.
    fn reads(&self, books: &[Book]) {
        let library = self.state.library.current.clone().unwrap();
        let rows = self
            .computer
            .client
            .list_books(&library, &Default::default())
            .unwrap();
        let title = |id: BookId| rows.iter().find(|row| row.id == id).unwrap().title.clone();
        for (book, state) in books.iter().zip(self.states(books)) {
            let Some(EntryAction::Read(id)) = state.action() else {
                panic!("{}: {state:?}", book.entry.title);
            };
            assert_eq!(title(id), book.entry.title);
        }
    }
}

#[test]
fn the_page_downloads_the_books_and_then_reads_them() {
    let source = BookServer::new();
    let mut books = books(&source, 3);
    let cover = ryn_fixtures::books::cover_jpeg_sized([9, 40, 80], [200, 9, 10], 48, 72);
    books[0].entry.cover = file_of(&cover);
    source.put(
        &format!("/books/{}", books[0].entry.cover.sha256.as_str()),
        cover,
    );
    let mut window = Window::new(&source, &books);
    assert_eq!(source.asked(), [], "before the page opens");
    window.open();
    assert_eq!(window.state.book_sources.place(), ListPlace::Books);
    assert_eq!(window.states(&books), [EntryState::Rest; 3]);
    let client = window.computer.client.as_ref();
    let first = actions::load_cover(client, SOURCE, &books[0].entry.cover).unwrap();
    assert_eq!(
        first.map(|cover| (cover.width, cover.height)),
        Some((48, 72))
    );

    window.act("sample-2");
    window.look_until("one end", |window| window.ends.len() == 1);
    window.reads(&books[1..2]);
    window.download_all();
    window.look_until("two ends", |window| window.ends.len() == 2);
    window.reads(&books);
    assert_eq!(
        window.ends,
        [
            "Added 1 book to My library.",
            "Added 2 books to My library."
        ]
    );
    assert_eq!(window.notice(), None);
    let asked = source.asked().len();
    window.look();
    assert_eq!(source.asked().len(), asked);
}

#[test]
fn an_app_start_without_the_page_asks_the_source_for_nothing() {
    let source = BookServer::new();
    let mut window = Window::new(&source, &books(&source, 1));
    for _ in 0..20 {
        window.look();
    }
    assert!(window.state.can_open_book_source());
    assert_eq!(source.asked(), []);
}

#[test]
fn a_corrected_book_leaves_the_copy_of_the_library_as_it_is() {
    let source = BookServer::new();
    let mut books = books(&source, 1);
    let mut window = Window::new(&source, &books);
    window.open();
    window.download_all();
    window.look_until("the end", |window| window.ends.len() == 1);
    let library = window.state.library.current.clone().unwrap();
    let EntryState::Owned(book) = window.states(&books)[0] else {
        panic!("{:?}", window.states(&books));
    };
    let client = window.computer.client.clone();
    let reader = client.open_reader(&library, book).unwrap();
    let place = ReadingPosition {
        chapter: reader.chapters.last().unwrap().clone(),
        offset: 4,
    };
    client.set_reading_position(&library, book, &place).unwrap();
    let highlight = NewHighlight {
        chapter: reader.chapters.len() as u32 - 1,
        start: 0,
        end: 9,
        color: HighlightColor::Yellow,
        note: Some("Mine.".to_owned()),
    };
    client.create_highlight(&library, book, &highlight).unwrap();
    client.close_reader(&library, book).unwrap();
    let copy = || {
        let detail = client.book(&library, book).unwrap();
        let file = std::fs::read(client.book_file(&library, book).unwrap()).unwrap();
        let place = client.open_position(&library, book).unwrap();
        (detail.row.title, detail.annotations, place, file)
    };
    let before = copy();
    assert_eq!((before.1.len(), before.2.as_ref()), (1, Some(&place)));

    let mut spec = ryn_fixtures::BookSpec::new("Sample Book 1, corrected", "Ann Author");
    spec.chapters = vec![vec!["Another first paragraph.".to_owned()]];
    let corrected = ryn_fixtures::books::epub(&spec);
    books[0].entry.title = spec.title.clone();
    books[0].entry.epub = file_of(&corrected);
    source.put(&path_of(&books[0]), corrected);
    Window::publish(&source, &books);
    window.open();
    assert_eq!(window.states(&books), [EntryState::Rest]);
    assert_eq!(copy(), before, "after the new list");
    window.download_all();
    window.look_until("the end", |window| window.ends.len() == 2);
    window.reads(&books);
    assert_eq!(copy(), before, "after the download of the corrected book");
}

#[test]
fn stop_and_continue_of_the_page() {
    let source = BookServer::new();
    let books = books(&source, 2);
    source.fail(&path_of(&books[0]), ServerFault::Hold(200));
    let mut window = Window::new(&source, &books);
    window.open();
    window.download_all();
    let part = |state: EntryState| matches!(state, EntryState::Present { share } if share > 0. && share < 1.);
    window.look_until("a part", |window| part(window.states(&books)[0]));
    assert_eq!(window.states(&books)[1], EntryState::Waiting);
    assert_eq!(window.notice().unwrap().0, NoticeKind::Running);

    window.press(NoticeAction::Stop);
    window.look_until("stopped", |window| {
        window.notice().unwrap().0 == NoticeKind::Stopped
    });
    // The user leaves the page, and the sidebar has the queue.
    window.state.go(Screen::Library);
    let card = window.state.queue_card().unwrap();
    let actions: Vec<_> = card.buttons.iter().map(|button| button.action).collect();
    assert_eq!(actions, [NoticeAction::Show, NoticeAction::Continue]);
    source.mend();
    let request = window.state.notice_request(NoticeAction::Continue).unwrap();
    window.send(&request);
    window.look_until("the end", |window| !window.ends.is_empty());
    assert_eq!(window.ends, ["Added 2 books to My library."]);
    window.open();
    window.reads(&books);
}

#[test]
fn a_book_that_failed_has_its_mark_until_a_new_try() {
    let source = BookServer::new();
    let books = books(&source, 2);
    source.fail(&path_of(&books[0]), ServerFault::Status(404));
    let mut window = Window::new(&source, &books);
    window.open();
    window.download_all();
    window.look_until("a fault", |window| {
        window
            .notice()
            .is_some_and(|(kind, _)| kind == NoticeKind::Failed)
    });
    assert_eq!(
        window.states(&books)[0],
        EntryState::Failed(BookQueueFault::NotOnServer)
    );
    window.reads(&books[1..]);
    assert_eq!(window.notice().unwrap().1, "1 of 2 books did not download");

    source.mend();
    window.press(NoticeAction::TryAgainFailed);
    window.look_until("no notice", |window| window.notice().is_none());
    window.reads(&books);
}

#[test]
fn the_download_goes_on_by_itself_when_the_other_computer_is_back() {
    let source = BookServer::new();
    let books = books(&source, 2);
    source.fail(&path_of(&books[0]), ServerFault::Hold(10));
    let there = Computer::new("There", &source);
    let here = Computer::new("Here", &source);
    let road = Road::to(there.address());
    here.pair_with(&there, &road.address);
    let mut window = Window::of(here, &source, &books);
    window.open();
    window.download_all();
    let part = |state: EntryState| matches!(state, EntryState::Present { share } if share > 0.);
    window.look_until("a part", |window| part(window.states(&books)[0]));
    road.close();
    source.mend();
    window.look_until("out of reach", |window| {
        window.notice().unwrap().0 == NoticeKind::Unreachable
    });
    assert!(part(window.states(&books)[0]), "the book keeps its bytes");
    assert_eq!(window.states(&books)[1], EntryState::Waiting);

    road.open();
    window.look_until("the end", |window| {
        // The window reads its library every few seconds.
        let _ = window.computer.client.libraries();
        !window.ends.is_empty()
    });
    assert_eq!(window.ends, ["Added 2 books to My library."]);
    window.reads(&books);
}
