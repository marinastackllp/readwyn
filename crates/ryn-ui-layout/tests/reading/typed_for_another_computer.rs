use crate::book_page_end_of_app::end;
use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{
    Shared, highlight, library, open_view, press, redraw, row, settle, type_text, update,
};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::server::Target;
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::shared::{Change, publish};
use ryn_view::book::ReviewLine;
use ryn_view::state::BookTab;

const BOOK: BookId = BookId(1);
const OTHER_BOOK: BookId = BookId(2);
const TYPED: &str = "Typed for the Study.";
const OF_THE_LAPTOP: &str = "Written on the laptop.";

/// Each has a copy of one library: the same ID, and the same IDs of the books.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Which {
    Study,
    Laptop,
    LaptopAtItsNewAddress,
}
use Which::{Laptop, LaptopAtItsNewAddress, Study};

impl Which {
    fn computer(self) -> usize {
        usize::from(self != Study)
    }
}

#[derive(Clone)]
struct Both {
    shown: Arc<Mutex<Which>>,
    is_away: Arc<Mutex<[bool; 2]>>,
    /// Of `BOOK`: on the Study, and on the laptop.
    reviews: Arc<Mutex<[Option<String>; 2]>>,
    notes: Arc<Mutex<[Option<String>; 2]>>,
    disk: Shared<WaitingNote>,
}

impl Both {
    fn new() -> Both {
        Both {
            shown: Arc::new(Mutex::new(Study)),
            is_away: Arc::default(),
            reviews: Arc::new(Mutex::new([None, Some(OF_THE_LAPTOP.into())])),
            notes: Arc::default(),
            disk: Shared::default(),
        }
    }

    fn connection_to(which: Which) -> Connection {
        let this = Connection::this_mac("Study");
        let address = match which {
            Study => return this,
            Laptop => "192.168.1.20:7313",
            LaptopAtItsNewAddress => "192.168.1.77:7313",
        };
        Connection {
            target: Target::AnotherMac {
                address: address.into(),
            },
            level: Some(Level::Admin),
            computer: Some(Computer::with_server("laptop")),
            ..this
        }
    }

    fn review_on(&self, which: Which) -> Option<String> {
        self.reviews.lock().unwrap()[which.computer()].clone()
    }

    fn note_on(&self, which: Which) -> Option<String> {
        self.notes.lock().unwrap()[which.computer()].clone()
    }

    fn goes_away(&self, which: Which, is_away: bool) {
        self.is_away.lock().unwrap()[which.computer()] = is_away;
    }

    fn shown_takes(&self) -> ApiResult<usize> {
        let shown = self.shown.lock().unwrap().computer();
        if self.is_away.lock().unwrap()[shown] {
            return Err(ApiError::new(ErrorKind::Io, "The disk is not connected."));
        }
        Ok(shown)
    }

    fn only_one_has_the_text_on_the_disk(&self, which: Which) {
        let disk = self.disk.lock().unwrap();
        let disk: Vec<_> = disk
            .iter()
            .map(|note| (&note.computer, note.text.as_deref()))
            .collect();
        let computer = Computer::from(&Self::connection_to(which));
        assert_eq!(disk, [(&computer, Some(TYPED))]);
    }

    fn connect(&self, which: Which, vcx: &mut VisualTestContext) {
        *self.shown.lock().unwrap() = which;
        vcx.update(|_, cx| publish(Change::Connection(Self::connection_to(which)), cx));
        settle(vcx);
    }

    /// Only the regular check of the library window finds the new connection.
    fn is_connected(&self, which: Which, vcx: &mut VisualTestContext) {
        *self.shown.lock().unwrap() = which;
        run_for(3, vcx);
    }

    fn open<'a>(
        &self,
        cx: &'a mut TestAppContext,
    ) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
        let backend: Arc<dyn Backend> = Arc::new(self.clone());
        cx.update(|cx| {
            ryn_ui::install(cx);
            ryn_ui::theme::apply(Appearance::default(), cx);
        });
        open_view(cx, size(px(1280.), px(800.)), false, move |window, cx| {
            LibraryWindow::new(backend, window, cx)
        })
    }
}

fn books() -> Vec<BookRow> {
    vec![
        row(1, "Middlemarch", &["George Eliot"]),
        row(2, "Walden", &["Henry David Thoreau"]),
    ]
}

impl PartialBackend for Both {
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(Vec::new())
    }
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home library")])
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        Ok(books())
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets::default())
    }
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Self::connection_to(*self.shown.lock().unwrap()))
    }
    fn computer_of_calls(&self) -> Option<Computer> {
        let shown = *self.shown.lock().unwrap();
        Some(Computer::from(&Self::connection_to(shown)))
    }
    fn book(&self, _: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        let row = books().into_iter().find(|row| row.id == book);
        let mut detail = common::detail(row.expect("a book of the library"));
        if book == BOOK {
            let shown = *self.shown.lock().unwrap();
            detail.review = self.review_on(shown);
            detail.row.highlights = 1;
            detail.annotations = vec![Annotation {
                note: self.note_on(shown),
                ..highlight("mark", "One")
            }];
        }
        Ok(detail)
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn set_review(&self, _: &LibraryId, book: BookId, review: Option<String>) -> ApiResult<()> {
        assert_eq!(book, BOOK, "no review of the other book was typed");
        let shown = self.shown_takes()?;
        self.reviews.lock().unwrap()[shown] = review;
        Ok(())
    }
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        change: &HighlightChange,
    ) -> ApiResult<ChangedNote> {
        let shown = self.shown_takes()?;
        let mut notes = self.notes.lock().unwrap();
        let before = notes[shown].clone();
        notes[shown] = change.note_after(before.clone());
        Ok(change.changed(before))
    }
    fn keep_waiting_notes(&self, notes: &[WaitingNote], old: &[WaitingNote]) -> ApiResult<()> {
        let mut disk = self.disk.lock().unwrap();
        disk.retain(|note| !old.contains(note));
        disk.extend_from_slice(notes);
        Ok(())
    }
}

fn show(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, book: BookId) {
    update(view, vcx, |v, _, cx| v.select_book(book, cx));
    settle(vcx);
}

fn type_review(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, text: &str) {
    update(view, vcx, |v, window, cx| v.focus_review(window, cx));
    press(vcx, "secondary-a");
    type_text(vcx, text);
}

/// Longer than the wait before a save, and than the wait before the next try.
fn wait(vcx: &mut VisualTestContext) {
    run_for(40, vcx);
}

fn run_for(seconds: u32, vcx: &mut VisualTestContext) {
    for _ in 0..seconds {
        vcx.executor().advance_clock(Duration::from_secs(1));
        vcx.run_until_parked();
    }
    redraw(vcx);
}

fn field(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> (String, ReviewLine) {
    update(view, vcx, |v, _, cx| {
        let text = v.review_input().read(cx).text();
        (text, v.state.book.review.line())
    })
}

fn a_review_waits_for_its_computer(leaves_the_book: bool) {
    let both = Both::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = both.open(&mut cx);
    both.goes_away(Study, true);
    show(&view, vcx, BOOK);
    type_review(&view, vcx, TYPED);
    wait(vcx);
    let not_saved = (TYPED.to_owned(), ReviewLine::NotSaved);
    assert_eq!(field(&view, vcx), not_saved);
    if leaves_the_book {
        show(&view, vcx, OTHER_BOOK);
    }

    both.connect(Laptop, vcx);
    wait(vcx);
    let of_the_laptop = both.review_on(Laptop);
    assert_eq!(
        of_the_laptop.as_deref(),
        Some(OF_THE_LAPTOP),
        "{leaves_the_book}"
    );
    show(&view, vcx, BOOK);
    wait(vcx);
    let saved = (OF_THE_LAPTOP.to_owned(), ReviewLine::Saved);
    assert_eq!(field(&view, vcx), saved, "{leaves_the_book}");
    type_review(&view, vcx, "New on the laptop.");
    wait(vcx);
    let of_the_laptop = both.review_on(Laptop);
    assert_eq!(of_the_laptop.as_deref(), Some("New on the laptop."));
    assert_eq!(both.review_on(Study), None);

    both.goes_away(Study, false);
    both.connect(Study, vcx);
    show(&view, vcx, BOOK);
    assert_eq!(field(&view, vcx).0, TYPED, "{leaves_the_book}");
    wait(vcx);
    assert_eq!(field(&view, vcx), (TYPED.to_owned(), ReviewLine::Saved));
    assert_eq!(both.review_on(Study).as_deref(), Some(TYPED));
    let of_the_laptop = both.review_on(Laptop);
    assert_eq!(of_the_laptop.as_deref(), Some("New on the laptop."));
}

#[test]
fn a_review_that_one_computer_did_not_take_waits_for_that_computer() {
    a_review_waits_for_its_computer(false);
}

#[test]
fn a_review_of_a_book_that_the_user_left_waits_for_its_computer() {
    a_review_waits_for_its_computer(true);
}

fn a_review_typed_just_before_a_switch_stays_with_its_computer(switch: Switch) {
    let both = Both::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = both.open(&mut cx);
    show(&view, vcx, BOOK);
    type_review(&view, vcx, TYPED);
    switch(&both, Laptop, vcx);
    wait(vcx);
    assert_eq!(both.review_on(Laptop).as_deref(), Some(OF_THE_LAPTOP));
    switch(&both, Study, vcx);
    wait(vcx);
    assert_eq!(both.review_on(Study).as_deref(), Some(TYPED));
    assert_eq!(both.review_on(Laptop).as_deref(), Some(OF_THE_LAPTOP));
}

#[test]
fn a_review_typed_just_before_the_switch_does_not_go_to_the_other_computer() {
    a_review_typed_just_before_a_switch_stays_with_its_computer(Both::connect);
}

#[test]
fn a_review_typed_just_before_a_check_finds_another_computer_does_not_go_to_it() {
    a_review_typed_just_before_a_switch_stays_with_its_computer(Both::is_connected);
}

#[test]
fn a_quit_on_another_computer_keeps_the_review_on_the_disk_with_its_computer() {
    let both = Both::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = both.open(&mut cx);
    both.goes_away(Study, true);
    show(&view, vcx, BOOK);
    type_review(&view, vcx, TYPED);
    wait(vcx);
    both.connect(Laptop, vcx);
    show(&view, vcx, BOOK);
    end(true, view, vcx);
    assert_eq!(both.review_on(Laptop).as_deref(), Some(OF_THE_LAPTOP));
    both.only_one_has_the_text_on_the_disk(Study);
}

fn show_highlights(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    show(view, vcx, BOOK);
    update(view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
    settle(vcx);
}

fn type_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, text: &str) {
    update(view, vcx, |v, window, cx| v.edit_annotation(0, window, cx));
    press(vcx, "secondary-a");
    type_text(vcx, text);
}

fn save_note(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, window, cx| v.save_annotation(0, window, cx));
    settle(vcx);
}

fn note_field(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    update(view, vcx, |v, _, cx| {
        v.annotation_editor(0).map(|editor| editor.read(cx).text())
    })
}

type Switch = fn(&Both, Which, &mut VisualTestContext);

const USUAL: (Switch, Which, Which) = (Both::connect, Study, Laptop);
const FINDS_LAPTOP: (Switch, Which, Which) = (Both::is_connected, Study, Laptop);
const FINDS_STUDY: (Switch, Which, Which) = (Both::is_connected, Laptop, Study);

/// `saves`: `from` refused the note. Else the field is still open at the switch.
fn type_a_note_and_switch(
    both: &Both,
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    (switch, from, to): (Switch, Which, Which),
    saves: bool,
) {
    both.connect(from, vcx);
    both.goes_away(from, true);
    show_highlights(view, vcx);
    type_note(view, vcx, TYPED);
    if saves {
        save_note(view, vcx);
    }
    switch(both, to, vcx);
    let shown = update(view, vcx, |v, _, _| v.state.server.connection.clone());
    assert_eq!(shown, Both::connection_to(to));
    assert_eq!(note_field(view, vcx), None, "the page of {to:?}");
}

fn take_a_new_note(
    both: &Both,
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    which: Which,
) {
    show_highlights(view, vcx);
    assert_eq!(note_field(view, vcx), None, "the page of {which:?}");
    type_note(view, vcx, "The other note.");
    save_note(view, vcx);
    assert_eq!(both.note_on(which).as_deref(), Some("The other note."));
}

fn a_note_waits_for_its_computer((switch, from, to): (Switch, Which, Which), saves: bool) {
    let both = Both::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = both.open(&mut cx);
    type_a_note_and_switch(&both, &view, vcx, (switch, from, to), saves);
    take_a_new_note(&both, &view, vcx, to);

    both.goes_away(from, false);
    switch(&both, from, vcx);
    show_highlights(&view, vcx);
    assert_eq!(note_field(&view, vcx).as_deref(), Some(TYPED), "{saves}");
    save_note(&view, vcx);
    assert_eq!(both.note_on(from).as_deref(), Some(TYPED), "{saves}");
    assert_eq!(both.note_on(to).as_deref(), Some("The other note."));
}

#[test]
fn a_note_that_one_computer_did_not_take_waits_for_that_computer() {
    a_note_waits_for_its_computer(USUAL, true);
}

#[test]
fn an_open_note_waits_for_its_computer_after_a_switch() {
    a_note_waits_for_its_computer(USUAL, false);
}

#[test]
fn a_note_waits_for_its_computer_if_a_check_finds_another_one() {
    a_note_waits_for_its_computer(FINDS_LAPTOP, true);
}

#[test]
fn an_open_note_waits_for_its_computer_if_a_check_finds_another_one() {
    a_note_waits_for_its_computer(FINDS_LAPTOP, false);
}

#[test]
fn a_note_waits_for_its_computer_if_a_check_finds_this_one() {
    a_note_waits_for_its_computer(FINDS_STUDY, true);
}

#[test]
fn an_open_note_waits_for_its_computer_if_a_check_finds_this_one() {
    a_note_waits_for_its_computer(FINDS_STUDY, false);
}

fn a_quit_keeps_the_note_with_its_computer(
    (switch, from, to): (Switch, Which, Which),
    saves: bool,
    has_new_note: bool,
) {
    let both = Both::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = both.open(&mut cx);
    type_a_note_and_switch(&both, &view, vcx, (switch, from, to), saves);
    if has_new_note {
        take_a_new_note(&both, &view, vcx, to);
    }
    end(true, view, vcx);
    let of_the_other = has_new_note.then(|| "The other note.".to_owned());
    assert_eq!(both.note_on(to), of_the_other);
    both.only_one_has_the_text_on_the_disk(from);
}

#[test]
fn a_quit_on_another_computer_keeps_the_note_on_the_disk_with_its_computer() {
    a_quit_keeps_the_note_with_its_computer(USUAL, true, true);
}

#[test]
fn a_quit_on_another_computer_keeps_an_open_note_beside_a_new_one() {
    a_quit_keeps_the_note_with_its_computer(USUAL, false, true);
}

#[test]
fn a_quit_on_another_computer_keeps_an_open_note() {
    a_quit_keeps_the_note_with_its_computer(USUAL, false, false);
}

#[test]
fn a_quit_keeps_the_note_with_its_computer_if_a_check_found_another_one() {
    a_quit_keeps_the_note_with_its_computer(FINDS_LAPTOP, true, true);
}

#[test]
fn a_quit_keeps_an_open_note_beside_a_new_one_if_a_check_found_another_one() {
    a_quit_keeps_the_note_with_its_computer(FINDS_LAPTOP, false, true);
}

#[test]
fn a_quit_keeps_an_open_note_with_its_computer_if_a_check_found_another_one() {
    a_quit_keeps_the_note_with_its_computer(FINDS_LAPTOP, false, false);
}

#[test]
fn a_quit_keeps_the_note_with_its_computer_if_a_check_found_this_one() {
    a_quit_keeps_the_note_with_its_computer(FINDS_STUDY, true, true);
}

#[test]
fn a_quit_keeps_an_open_note_beside_a_new_one_if_a_check_found_this_one() {
    a_quit_keeps_the_note_with_its_computer(FINDS_STUDY, false, true);
}

#[test]
fn a_quit_keeps_an_open_note_with_its_computer_if_a_check_found_this_one() {
    a_quit_keeps_the_note_with_its_computer(FINDS_STUDY, false, false);
}

#[test]
fn an_open_note_field_keeps_its_computer_if_the_page_shows_another_one() {
    for (from, to) in [(Study, Laptop), (Laptop, Study)] {
        for saves in [true, false] {
            let both = Both::new();
            let mut cx = TestAppContext::single();
            let (view, vcx) = both.open(&mut cx);
            both.connect(from, vcx);
            show_highlights(&view, vcx);
            type_note(&view, vcx, TYPED);
            update(&view, vcx, |v, _, _| {
                v.state.apply_new_connection(Both::connection_to(to))
            });
            both.connect(to, vcx);
            assert_eq!(note_field(&view, vcx).as_deref(), Some(TYPED));
            if saves {
                save_note(&view, vcx);
            }
            end(true, view, vcx);
            assert_eq!(both.note_on(to), None, "{saves}");
            both.only_one_has_the_text_on_the_disk(from);
        }
    }
}

#[test]
fn the_texts_for_a_computer_go_to_it_also_at_another_address() {
    let both = Both::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = both.open(&mut cx);
    both.connect(Laptop, vcx);
    both.goes_away(Laptop, true);
    show(&view, vcx, BOOK);
    type_review(&view, vcx, TYPED);
    wait(vcx);
    show_highlights(&view, vcx);
    type_note(&view, vcx, TYPED);
    save_note(&view, vcx);

    both.goes_away(Laptop, false);
    both.connect(LaptopAtItsNewAddress, vcx);
    show_highlights(&view, vcx);
    assert_eq!(note_field(&view, vcx).as_deref(), Some(TYPED));
    type_note(&view, vcx, "The newer note.");
    save_note(&view, vcx);
    wait(vcx);
    assert_eq!(both.review_on(Laptop).as_deref(), Some(TYPED));
    assert_eq!(both.note_on(Laptop).as_deref(), Some("The newer note."));
    type_review(&view, vcx, "The newer review.");
    wait(vcx);
    assert_eq!(
        field(&view, vcx),
        ("The newer review.".to_owned(), ReviewLine::Saved)
    );
    assert_eq!(both.review_on(Laptop).as_deref(), Some("The newer review."));
    assert_eq!((both.review_on(Study), both.note_on(Study)), (None, None));
}
