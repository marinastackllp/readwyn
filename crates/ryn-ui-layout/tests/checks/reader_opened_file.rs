use crate::common;

use std::path::PathBuf;

use std::time::Duration;

use common::*;
use gpui::{
    AppContext as _, AsyncApp, Context, Entity, TestAppContext, VisualContext as _,
    VisualTestContext, px, size,
};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::source::Notice;

const FILE: FileId = FileId(7);

fn sample() -> (ReaderBook, RenderChapter) {
    let chapter = chapter(PROSE, 40, Vec::new());
    let book = reader_book("Frankenstein", &chapter, 1);
    (book, chapter)
}

pub fn fake(libraries: &[(&str, &str)]) -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (book, chapter) = sample();
    fake.libraries = libraries
        .iter()
        .map(|(id, name)| library(id, name))
        .collect();
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FILE,
        copy: PathBuf::from("/cache/opened-files/1/Frankenstein.epub"),
        content: FileContent::Book(ReaderBook {
            opened_from_device: None,
            book: BookId(0),
            ..book.clone()
        }),
    }))));
    fake.reader = Some((book, chapter));
    // A curl turn ends in the first frame after 300 ms of the wall clock.
    fake.reader_settings.page_turn = PageTurn::None;
    fake
}

fn found(path: &str) -> ryn_api::health::AddMatch {
    ryn_api::health::AddMatch {
        path: PathBuf::from(path),
        title: "Frankenstein".to_owned(),
        authors: vec!["Mary Shelley".to_owned()],
        format: Format::Epub,
        book: row(1, "Frankenstein", &["Mary Shelley"]),
        strength: ryn_api::health::MatchStrength::OtherEdition,
        can_add_to: false,
    }
}

fn open_window(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    open(cx, fake, Appearance::default(), WIDTH, HEIGHT)
}

pub fn double_click(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.open_book_files(vec![PathBuf::from("/Downloads/Frankenstein.epub")], cx)
    });
    settle(vcx);
    update_reader(view, vcx, |_, _, cx| cx.notify());
}

fn click_on(vcx: &mut VisualTestContext, name: &'static str) {
    let center = bounds(vcx, name).center();
    vcx.simulate_click(center, gpui::Modifiers::default());
    settle(vcx);
}

#[test]
fn a_file_shows_the_bar_of_the_board() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_window(&mut cx, fake(&[("home", "Home library")]));
    double_click(&view, vcx);
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.doc.book.title.clone()),
        "Frankenstein"
    );
    assert!(
        read_reader(&view, vcx, |r| r.model.doc.private),
        "nothing is saved"
    );
    assert!(vcx.debug_bounds("reader-not-in-library").is_some());
    assert!(vcx.debug_bounds("reader-file-title").is_some());
    assert!(vcx.debug_bounds("reader-add").is_some());
    assert!(
        vcx.debug_bounds("reader-add-arrow").is_none(),
        "one library"
    );
    assert!(vcx.debug_bounds("reader-private").is_none());
    let button = read_reader(&view, vcx, |r| {
        r.model.doc.file.clone().unwrap().button_text()
    });
    assert_eq!(button.as_deref(), Some("Add to Home library"));
}

#[test]
#[cfg_attr(
    windows,
    ignore = "the caption buttons of Windows leave a narrow window no room for the chip"
)]
fn the_chip_stays_clear_of_the_add_button_in_every_window() {
    let mut cx = TestAppContext::single();
    let libraries = [("home", "Home library"), ("work", "Work")];
    let (view, vcx) = open_window(&mut cx, fake(&libraries));
    double_click(&view, vcx);
    for width in [960., 1000., 1040., 1100., 1200., 1280.] {
        vcx.simulate_resize(size(px(width), px(HEIGHT)));
        settle(vcx);
        let chip = bounds(vcx, "reader-not-in-library");
        let add = bounds(vcx, "reader-add");
        assert!(
            f(chip.right()) + 8. <= f(add.left()),
            "at {width} px: {chip:?} and {add:?}"
        );
    }
}

#[test]
fn with_the_caption_buttons_of_windows_the_chip_stays_clear_of_the_add_button() {
    let mut cx = TestAppContext::single();
    cx.update(ryn_ui::chrome::simulate_windows);
    let backend = fake(&[("home", "My library")]);
    let (view, vcx) = open(&mut cx, backend, Appearance::default(), 1100., HEIGHT);
    double_click(&view, vcx);
    for width in [1100., 1216., 1280., 1600.] {
        vcx.simulate_resize(size(px(width), px(HEIGHT)));
        settle(vcx);
        let add = bounds(vcx, "reader-add");
        if let Some(chip) = vcx.debug_bounds("reader-not-in-library") {
            assert!(
                f(chip.right()) + 8. <= f(add.left()),
                "at {width} px: {chip:?} and {add:?}"
            );
        }
        if width >= 1216. {
            assert!(
                vcx.debug_bounds("reader-not-in-library").is_some(),
                "at {width} px the chip shows"
            );
        }
    }
}

#[test]
fn several_libraries_give_an_arrow_and_the_menu_add_to() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_window(
        &mut cx,
        fake(&[
            ("home", "Home library"),
            ("classics", "Classics"),
            ("work", "Work"),
        ]),
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    double_click(&view, vcx);
    assert_eq!(button_expanded(vcx, "Add to Home library"), Some(false));
    assert!(vcx.debug_bounds("reader-add-arrow").is_some());
    assert!(vcx.debug_bounds("reader-add-menu").is_none());
    click_on(vcx, "reader-add-arrow");
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    assert!(vcx.debug_bounds("reader-add-menu").is_some());
    assert_eq!(button_expanded(vcx, "Add to Home library"), Some(true));
}

#[test]
fn a_reader_without_the_right_to_add_sees_no_button() {
    let mut cx = TestAppContext::single();
    let mut backend = fake(&[("home", "Home library")]);
    backend.connection.level = Some(Level::Reading);
    backend.connection.target = Target::AnotherMac {
        address: "192.168.1.2:7313".to_owned(),
    };
    let (view, vcx) = open_window(&mut cx, backend);
    double_click(&view, vcx);
    assert!(vcx.debug_bounds("reader-add").is_none());
    assert!(vcx.debug_bounds("reader-not-in-library").is_some());
    let footer = read_reader(&view, vcx, |r| r.model.doc.file.clone().unwrap().footer());
    assert_eq!(footer, "Your place is not saved");
}

#[test]
fn a_file_saves_no_place_no_bookmark_and_no_highlight_and_its_close_closes_the_file() {
    let mut cx = TestAppContext::single();
    let backend = fake(&[("home", "Home library")]);
    let positions = backend.positions.clone();
    let highlights = backend.new_highlights.clone();
    let closed = backend.files_closed.clone();
    let closes = backend.closes.clone();
    let (view, vcx) = open_window(&mut cx, backend);
    double_click(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
    settle(vcx);
    vcx.simulate_keystrokes(&shortcut("cmd-d"));
    settle(vcx);
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.doc.book.bookmarks.len()),
        0
    );
    update_reader(&view, vcx, |r, _, cx| {
        r.select(5..20, cx);
        r.pick_color(HighlightColor::Blue, cx);
    });
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    settle(vcx);
    assert!(positions.lock().unwrap().is_empty());
    assert!(highlights.lock().unwrap().is_empty());
    assert_eq!(*closed.lock().unwrap(), [FILE]);
    assert_eq!(*closes.lock().unwrap(), 0, "no book of a library closed");
    view.read_with(vcx, |v, _| assert!(v.reader.is_none()));
}

#[test]
fn the_add_keeps_the_place_and_saves_it_from_now_on() {
    let mut cx = TestAppContext::single();
    let backend = fake(&[("home", "Home library")]);
    backend.details.lock().unwrap()[0].row.percent_read = None;
    *backend.add_answer.lock().unwrap() = Some(Ok(AddReport {
        added: vec![BookId(1)],
        ..AddReport::default()
    }));
    let (added, closed) = (backend.added.clone(), backend.files_closed.clone());
    let positions = backend.positions.clone();
    let (view, vcx) = open_window(&mut cx, backend);
    double_click(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
    settle(vcx);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    assert!(spread.page > 0, "the turn ended: {spread:?}");
    click_on(vcx, "reader-add");
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    let (library, files) = added.lock().unwrap()[0].clone();
    assert_eq!(library.0, "home");
    assert_eq!(
        files,
        [PathBuf::from("/cache/opened-files/1/Frankenstein.epub")]
    );
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.place.spread),
        spread,
        "the same place"
    );
    assert!(!read_reader(&view, vcx, |r| r.model.doc.private));
    assert!(read_reader(&view, vcx, |r| r.model.doc.file.is_none()));
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.doc.book.book),
        BookId(1)
    );
    assert_eq!(positions.lock().unwrap().len(), 1, "the place is saved");
    assert!(
        closed.lock().unwrap().is_empty(),
        "a chapter can still read from the copy"
    );
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    settle(vcx);
    assert_eq!(
        *closed.lock().unwrap(),
        [FILE],
        "the copy goes with the reader"
    );
}

#[test]
fn an_add_to_a_book_read_to_its_end_opens_it_at_its_start_and_keeps_its_progress() {
    let mut cx = TestAppContext::single();
    let backend = fake(&[("home", "Home library")]);
    backend.details.lock().unwrap()[0].row.percent_read = Some(100.);
    *backend.add_answer.lock().unwrap() = Some(Ok(AddReport {
        added_to: vec![("/Downloads/Frankenstein.epub".into(), BookId(1))],
        ..AddReport::default()
    }));
    let positions = backend.positions.clone();
    let (view, vcx) = open_window(&mut cx, backend);
    double_click(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
    settle(vcx);
    assert!(read_reader(&view, vcx, |r| r.model.place.spread).page > 0);
    click_on(vcx, "reader-add");
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    settle(vcx);
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.doc.book.book),
        BookId(1)
    );
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread.page), 0);
    // The core stores no progress for the start of a book.
    assert!(
        positions.lock().unwrap().iter().all(|p| p.offset == 0),
        "the page of the file does not replace the progress"
    );
}

#[test]
fn a_failed_add_says_so_and_the_reader_goes_on() {
    let mut cx = TestAppContext::single();
    let backend = fake(&[("home", "Home library")]);
    *backend.add_answer.lock().unwrap() =
        Some(Err(ApiError::other("The disk of the library is full.")));
    let closed = backend.files_closed.clone();
    let (view, vcx) = open_window(&mut cx, backend);
    double_click(&view, vcx);
    click_on(vcx, "reader-add");
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    let notice = read_reader(&view, vcx, |r| r.model.doc.notices.shown().cloned()).unwrap();
    assert!(notice.error);
    assert!(notice.text.contains("Could not add"), "{}", notice.text);
    assert!(read_reader(&view, vcx, |r| r.model.doc.file.is_some()));
    assert!(!read_reader(&view, vcx, |r| r
        .model
        .doc
        .file
        .clone()
        .unwrap()
        .adding));
    assert!(closed.lock().unwrap().is_empty());
    click_on(vcx, "reader-toast-dismiss");
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    assert!(read_reader(&view, vcx, |r| r
        .model
        .doc
        .notices
        .shown()
        .is_none()));
}

#[test]
fn a_review_that_skips_the_file_leaves_the_reader_as_it_was() {
    let mut cx = TestAppContext::single();
    let backend = fake(&[("home", "Home library")]);
    *backend.add_answer.lock().unwrap() = Some(Ok(AddReport {
        review: vec![found("/cache/opened-files/1/Frankenstein.epub")],
        ..AddReport::default()
    }));
    let (view, vcx) = open_window(&mut cx, backend);
    double_click(&view, vcx);
    click_on(vcx, "reader-add");
    view.read_with(vcx, |v, _| assert!(v.state.health.review.is_some()));
    update(&view, vcx, |v, _, cx| v.skip_all(cx));
    settle(vcx);
    view.read_with(vcx, |v, _| assert!(v.state.health.review.is_none()));
    let file = read_reader(&view, vcx, |r| r.model.doc.file.clone()).unwrap();
    assert!(!file.adding);
    assert!(read_reader(&view, vcx, |r| r.model.doc.private));
}

#[test]
fn a_file_of_another_library_opens_there_and_says_so() {
    let mut cx = TestAppContext::single();
    let backend = fake(&[("home", "Home library"), ("classics", "Classics")]);
    *backend.opening.lock().unwrap() = Some(Ok(FileOpening::InLibrary {
        library: LibraryId("classics".to_owned()),
        book: BookId(1),
    }));
    let (view, vcx) = open_window(&mut cx, backend);
    double_click(&view, vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(
            v.state.library.current.as_ref().map(|l| l.0.as_str()),
            Some("classics")
        );
    });
    assert!(read_reader(&view, vcx, |r| r.model.doc.file.is_none()));
    let notice = read_reader(&view, vcx, |r| r.model.doc.notices.shown().cloned()).unwrap();
    assert_eq!(notice.text, "Opened from your Classics library.");
    assert!(!notice.error);
    click_on(vcx, "reader-toast");
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    assert!(read_reader(&view, vcx, |r| r
        .model
        .doc
        .notices
        .shown()
        .is_none()));
}

fn open_link<'a>(
    cx: &'a mut TestAppContext,
    url: &str,
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
    let mut backend = fake(&[("home", "Home library"), ("classics", "Classics")]);
    *backend.opening.lock().unwrap() = Some(Ok(FileOpening::InLibrary {
        library: LibraryId("home".to_owned()),
        book: BookId(1),
    }));
    backend.server = Some(ServerStatus {
        show: Some(ShowRequest {
            id: 1,
            url: url.to_owned(),
            more: vec![],
            at: Timestamp::now(),
        }),
        ..ServerStatus::default()
    });
    let (view, vcx) = open_window(cx, backend);
    for _ in 0..3 {
        vcx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        vcx.run_until_parked();
    }
    settle(vcx);
    (view, vcx)
}

#[test]
fn a_link_opens_the_book_of_its_library_also_if_the_current_library_has_the_file() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_link(&mut cx, "readwyn://book/classics/1");
    view.read_with(vcx, |v, _| {
        assert!(v.reader.is_some(), "the reader shows");
        let current = v.state.library.current.as_ref();
        assert_eq!(current.map(|l| l.0.as_str()), Some("classics"));
    });
    assert!(read_reader(&view, vcx, |r| r
        .shows_book(&LibraryId("classics".to_owned()), BookId(1))));
}

#[test]
fn a_link_to_a_library_that_the_window_does_not_have_says_so() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_link(&mut cx, "readwyn://book/elsewhere/1");
    view.read_with(vcx, |v, _| {
        assert!(v.reader.is_none());
        let current = v.state.library.current.as_ref();
        assert_eq!(current.map(|l| l.0.as_str()), Some("home"));
        assert!(v.state.notices.message.is_some(), "the window says why");
        assert!(v.state.notices.is_error);
    });
}

#[test]
fn a_file_of_the_current_library_opens_without_a_message() {
    let mut cx = TestAppContext::single();
    let backend = fake(&[("home", "Home library"), ("classics", "Classics")]);
    *backend.opening.lock().unwrap() = Some(Ok(FileOpening::InLibrary {
        library: LibraryId("home".to_owned()),
        book: BookId(1),
    }));
    let (view, vcx) = open_window(&mut cx, backend);
    double_click(&view, vcx);
    assert!(read_reader(&view, vcx, |r| r
        .model
        .doc
        .notices
        .shown()
        .is_none()));
    assert!(read_reader(&view, vcx, |r| r.model.doc.file.is_none()));
}

#[test]
fn a_second_open_of_the_book_that_shows_opens_no_second_reader() {
    let mut cx = TestAppContext::single();
    let backend = fake(&[("home", "Home library")]);
    *backend.opening.lock().unwrap() = Some(Ok(FileOpening::InLibrary {
        library: LibraryId("home".to_owned()),
        book: BookId(1),
    }));
    let opens = backend.opens.clone();
    let (view, vcx) = open_window(&mut cx, backend);
    double_click(&view, vcx);
    double_click(&view, vcx);
    assert_eq!(*opens.lock().unwrap(), 1);
}

#[test]
fn a_file_that_does_not_read_leaves_the_reader_that_shows() {
    let mut cx = TestAppContext::single();
    let backend = fake(&[("home", "Home library")]);
    let opening = backend.opening.clone();
    let closed = backend.files_closed.clone();
    let (view, vcx) = open_window(&mut cx, backend);
    double_click(&view, vcx);
    *opening.lock().unwrap() = Some(Err(ApiError::invalid("Readwyn can’t open “x”.")));
    double_click(&view, vcx);
    let notice = read_reader(&view, vcx, |r| r.model.doc.notices.shown().cloned()).unwrap();
    assert_eq!(notice.text, "Readwyn can’t open “x”.");
    assert!(notice.error);
    assert!(
        closed.lock().unwrap().is_empty(),
        "the first file stays open"
    );
}

#[test]
fn a_file_over_an_open_review_waits() {
    let mut cx = TestAppContext::single();
    let backend = fake(&[("home", "Home library")]);
    let (view, vcx) = open_window(&mut cx, backend);
    update(&view, vcx, |v, _, cx| {
        v.open_add_review(
            &AddReport {
                review: vec![found("/x.epub")],
                ..AddReport::default()
            },
            cx,
        )
    });
    update(&view, vcx, |v, _, cx| {
        v.open_book_files(vec![PathBuf::from("/Downloads/a.epub")], cx)
    });
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert!(v.reader.is_none());
        assert!(v.state.notices.is_error);
        assert!(
            v.state
                .notices
                .message
                .as_deref()
                .unwrap()
                .contains("review")
        );
    });
}

#[test]
fn several_files_open_the_first_and_say_so() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_window(&mut cx, fake(&[("home", "Home library")]));
    update(&view, vcx, |v, _, cx| {
        v.open_book_files(
            vec![
                PathBuf::from("/a.epub"),
                PathBuf::from("/b.epub"),
                PathBuf::from("/c.epub"),
            ],
            cx,
        )
    });
    settle(vcx);
    let notice = read_reader(&view, vcx, |r| r.model.doc.notices.shown().cloned()).unwrap();
    assert!(notice.text.contains("other 2 files"), "{}", notice.text);
}

#[test]
fn a_new_file_closes_the_file_that_shows() {
    let mut cx = TestAppContext::single();
    let backend = fake(&[("home", "Home library")]);
    let (opening, closed) = (backend.opening.clone(), backend.files_closed.clone());
    let (view, vcx) = open_window(&mut cx, backend);
    double_click(&view, vcx);
    let next = match opening.lock().unwrap().clone().unwrap().unwrap() {
        FileOpening::Outside(file) => FileOpening::Outside(Box::new(OpenFile {
            id: FileId(8),
            ..*file
        })),
        other => other,
    };
    *opening.lock().unwrap() = Some(Ok(next));
    double_click(&view, vcx);
    assert_eq!(*closed.lock().unwrap(), [FILE]);
    assert!(read_reader(&view, vcx, |r| r.shows_file(FileId(8))));
}

#[test]
fn a_file_closes_the_book_that_shows_and_saves_its_place() {
    let mut cx = TestAppContext::single();
    let backend = fake(&[("home", "Home library")]);
    let (positions, closes) = (backend.positions.clone(), backend.closes.clone());
    let (book, chapter) = sample();
    let (view, vcx) = open_reader(&mut cx, backend, book, chapter, WIDTH, HEIGHT);
    update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
    let place = read_reader(&view, vcx, |r| r.current_offset().unwrap());
    assert!(place > 0);
    double_click(&view, vcx);
    assert!(read_reader(&view, vcx, |r| r.shows_file(FILE)));
    assert_eq!(*closes.lock().unwrap(), 1);
    let saved = positions.lock().unwrap().last().cloned();
    assert_eq!(saved.map(|p| p.offset), Some(place), "the place is saved");
}

#[test]
fn the_toast_of_the_reader_speaks_its_message_once() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 4, vec![]);
    let book = reader_book("Middlemarch", &chapter, 1);
    let (view, vcx) = open_reader(&mut cx, two_books_counted(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update_reader(&view, vcx, |reader, _, cx| {
        reader.show_notice(
            ryn_ui::reader::source::Notice::info("Added to My library."),
            cx,
        )
    });
    let heard = said(vcx);
    assert_eq!(
        heard
            .iter()
            .filter(|w| w.as_str() == "Added to My library.")
            .count(),
        1,
        "{heard:?}"
    );
    assert!(!heard.iter().any(|w| w == "Dismiss"), "{heard:?}");
}

const OFFLINE: &str = "The other computer is offline.";

fn deleted() -> Notice {
    let undo = ryn_view::book::UndoDelete {
        target: ryn_view::book::BookTarget {
            library: LibraryId("home".into()),
            book: BookId(1),
        },
        annotation: anchored("tea", 5, 19, HighlightColor::Pink),
    };
    Notice::highlight_deleted(Some(undo), 0)
}

fn kept_undos() -> [(&'static str, Vec<Notice>); 2] {
    let failed = Notice::undo_failed(OFFLINE, deleted().undo.expect("the Undo"));
    let covered = vec![deleted(), Notice::failure("No voice.")];
    [(OFFLINE, vec![failed]), ("Highlight deleted.", covered)]
}

fn close_later(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(20));
    settle(vcx);
    if let Some(comic) = view.read_with(vcx, |v, _| v.comic.clone()) {
        comic.update(vcx, |comic, cx| comic.close(cx));
        settle(vcx);
    } else {
        update_reader(view, vcx, |r, _, cx| r.close_book(cx));
    }
    view.read_with(vcx, |v, _| v.state.notices.message.clone())
}

fn the_window_offers_the_undo(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    details: &std::sync::Mutex<Vec<BookDetail>>,
    words: &str,
) {
    assert_eq!(close_later(view, vcx).as_deref(), Some(words));
    click_on(vcx, "undo-delete");
    let stored = details.lock().unwrap()[0].annotations.clone();
    assert_eq!(stored, [anchored("tea", 5, 19, HighlightColor::Pink)]);
    assert!(view.read_with(vcx, |v, _| v.state.book.pending_undos.is_empty()));
}

#[test]
fn an_add_that_opens_a_new_reader_keeps_the_undo_of_the_old_one() {
    for (words, notices) in kept_undos() {
        let mut cx = TestAppContext::single();
        let mut backend = fake(&[("home", "Home library")]);
        let (book, chapter) = backend.reader.as_mut().expect("the book");
        book.position = Some(ReadingPosition {
            chapter: chapter.path.clone(),
            offset: 0,
        });
        *backend.add_answer.lock().unwrap() = Some(Ok(AddReport {
            added: vec![BookId(1)],
            ..AddReport::default()
        }));
        let details = backend.details.clone();
        let (view, vcx) = open_window(&mut cx, backend);
        double_click(&view, vcx);
        let reader = |vcx: &mut VisualTestContext| {
            view.read_with(vcx, |v, _| v.reader.as_ref().map(|r| r.entity_id()))
        };
        let before = reader(vcx);
        update_reader(&view, vcx, |r, _, cx| {
            for notice in notices {
                r.show_notice(notice, cx);
            }
        });
        click_on(vcx, "reader-add");
        assert_ne!(reader(vcx), before, "{words}: a new reader shows the book");
        the_window_offers_the_undo(&view, vcx, &details, words);
    }
}

struct OverABook<'a> {
    view: Entity<LibraryWindow>,
    vcx: &'a mut VisualTestContext,
    opening: std::sync::Arc<std::sync::Mutex<Option<ApiResult<FileOpening>>>>,
    outside: OpenFile,
    details: common::Shared<BookDetail>,
}

impl OverABook<'_> {
    fn new(cx: &mut TestAppContext) -> OverABook<'_> {
        let backend = fake(&[("home", "Home library"), ("classics", "Classics")]);
        let (opening, details) = (backend.opening.clone(), backend.details.clone());
        let Some(Ok(FileOpening::Outside(outside))) = opening.lock().unwrap().take() else {
            panic!("the file is outside the libraries");
        };
        let (view, vcx) = open_window(cx, backend);
        OverABook {
            view,
            vcx,
            opening,
            outside: *outside,
            details,
        }
    }

    fn open(&mut self, file: &str, notices: Vec<Notice>) {
        let (view, vcx) = (&self.view, &mut *self.vcx);
        let mut outside = self.outside.clone();
        *self.opening.lock().unwrap() = Some(Ok(match file {
            "in a library" => FileOpening::InLibrary {
                library: LibraryId("classics".into()),
                book: BookId(1),
            },
            "a comic" => {
                outside.content = FileContent::Comic(one_page_comic());
                FileOpening::Outside(Box::new(outside))
            }
            _ => FileOpening::Outside(Box::new(outside)),
        }));
        update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        update(view, vcx, |v, w, cx| v.open_reader(w, cx));
        update_reader(view, vcx, |r, _, cx| {
            for notice in notices {
                r.show_notice(notice, cx);
            }
        });
        let book = view.read_with(vcx, |v, _| v.reader.clone());
        update(view, vcx, |v, _, cx| {
            v.open_book_files(vec![PathBuf::from("/Downloads/Frankenstein.epub")], cx)
        });
        view.read_with(vcx, |v, _| {
            assert_ne!(v.reader, book, "{file}: the book closed");
            assert_eq!(v.comic.is_some(), file == "a comic");
            assert_eq!(v.reader.is_some(), file != "a comic");
        });
    }
}

#[test]
fn a_file_over_a_book_keeps_the_undo_of_the_book() {
    let mut cx = TestAppContext::single();
    let mut over = OverABook::new(&mut cx);
    let [failed, covered] = kept_undos();
    for (file, (words, notices)) in [
        ("outside", failed),
        ("a comic", covered.clone()),
        ("in a library", covered),
    ] {
        over.details.lock().unwrap()[0].annotations.clear();
        over.open(file, notices);
        the_window_offers_the_undo(&over.view, over.vcx, &over.details, words);
    }
}

#[test]
fn a_file_over_a_book_does_not_hold_an_undo_without_a_failure() {
    let mut cx = TestAppContext::single();
    let mut over = OverABook::new(&mut cx);
    for file in ["outside", "a comic", "in a library"] {
        over.open(file, vec![deleted()]);
        assert_eq!(close_later(&over.view, over.vcx), None, "{file}");
        let held = |v: &LibraryWindow| !v.state.book.pending_undos.is_empty();
        assert!(!over.view.read_with(over.vcx, |v, _| held(v)), "{file}");
    }
}

pub const FRANKENSTEIN: &str = "/Downloads/Frankenstein.epub";
pub const DRACULA: &str = "/Downloads/Dracula.epub";
const DRACULA_FILE: FileId = FileId(8);

pub fn with_dracula() -> Fake {
    let fake = fake(&[("home", "Home library")]);
    let Some(Ok(FileOpening::Outside(first))) = fake.opening.lock().unwrap().take() else {
        panic!("the file is outside the libraries");
    };
    let mut second = first.clone();
    second.id = DRACULA_FILE;
    second.copy = PathBuf::from("/cache/opened-files/2/Dracula.epub");
    let files = [(FRANKENSTEIN, first), (DRACULA, second)];
    *fake.files.lock().unwrap() = files
        .into_iter()
        .map(|(path, file)| (path.into(), FileOpening::Outside(file)))
        .collect();
    fake.details.lock().unwrap()[0].row.percent_read = None;
    fake
}

pub fn answer_add(fake: &Fake, report: AddReport) {
    *fake.add_answer.lock().unwrap() = Some(Ok(report));
}

pub fn added() -> AddReport {
    AddReport {
        added: vec![BookId(1)],
        ..AddReport::default()
    }
}

pub type Act = Box<dyn FnOnce(&mut LibraryWindow, &mut Context<LibraryWindow>)>;

pub fn act_during(
    call: &OnCall,
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    act: impl FnOnce(&mut LibraryWindow, &mut Context<LibraryWindow>) + 'static,
) {
    act_in_steps_during(call, view, vcx, vec![Box::new(act)]);
}

pub fn act_in_steps_during(
    call: &OnCall,
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    steps: Vec<Act>,
) {
    const SOON: Duration = Duration::from_millis(10);
    let executor = vcx.executor();
    let (view, timers, count) = (view.downgrade(), executor.clone(), steps.len());
    let mut starts = executor.timer(SOON);
    let window = vcx.window_handle();
    vcx.spawn(async move |mut cx| {
        let draw = |cx: &mut AsyncApp| {
            let _ = cx.update_window(window, |_, window, cx| window.draw(cx).clear());
        };
        for step in steps {
            starts.await;
            starts = timers.timer(SOON);
            draw(&mut cx);
            let _ = view.update(&mut cx, step);
            draw(&mut cx);
        }
    })
    .detach();
    *call.lock().unwrap() = Some(Box::new(move || {
        for _ in 0..count {
            executor.advance_clock(SOON);
            executor.run_until_parked();
        }
    }));
}

pub fn back(view: &mut LibraryWindow, cx: &mut Context<LibraryWindow>) {
    if let Some(comic) = view.comic.clone() {
        comic.update(cx, |comic, cx| comic.close(cx));
    } else {
        let reader = view.reader.clone().expect("the reader is open");
        reader.update(cx, |reader, cx| reader.close_book(cx));
    }
}

pub fn open_path(view: &mut LibraryWindow, path: &str, cx: &mut Context<LibraryWindow>) {
    view.open_book_files(vec![PathBuf::from(path)], cx);
}

pub fn message(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> String {
    let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    message.unwrap_or_default()
}

#[test]
fn a_reader_that_closes_during_the_add_keeps_the_copy_until_the_add_ends() {
    for comic in [false, true] {
        let mut cx = TestAppContext::single();
        let mut fake = with_dracula();
        fake.comic = Some(one_page_comic());
        if comic
            && let Some(FileOpening::Outside(file)) = fake
                .files
                .lock()
                .unwrap()
                .get_mut(&PathBuf::from(FRANKENSTEIN))
        {
            file.content = FileContent::Comic(one_page_comic());
        }
        answer_add(&fake, added());
        let (adds, closed) = (fake.on_add_books.clone(), fake.files_closed.clone());
        let lists = fake.call_order.clone();
        let (view, vcx) = open_window(&mut cx, fake);
        update(&view, vcx, |v, _, cx| open_path(v, FRANKENSTEIN, cx));
        act_during(&adds, &view, vcx, back);
        let closed_in_add = common::Shared::<FileId>::default();
        let waits = adds.lock().unwrap().take().expect("the act");
        let (now, seen) = (closed.clone(), closed_in_add.clone());
        let listed = lists.clone();
        *adds.lock().unwrap() = Some(Box::new(move || {
            waits();
            *seen.lock().unwrap() = now.lock().unwrap().clone();
            listed.lock().unwrap().clear();
        }));
        click_on(vcx, "reader-add");
        view.read_with(vcx, |v, _| assert!(v.reader.is_none() && v.comic.is_none()));
        assert_eq!(*closed_in_add.lock().unwrap(), [], "the add reads the copy");
        assert_eq!(*closed.lock().unwrap(), [FILE], "the copy goes after it");
        assert!(lists.lock().unwrap().contains(&"list_books"));
        assert_eq!(message(&view, vcx), "Added to Home library.");
    }
}

#[test]
fn a_reader_that_closes_while_the_added_book_opens_stays_closed() {
    let mut cx = TestAppContext::single();
    let fake = with_dracula();
    answer_add(&fake, added());
    let (opens, closed) = (fake.on_open_reader.clone(), fake.files_closed.clone());
    let books = fake.closed_books.clone();
    let (view, vcx) = open_window(&mut cx, fake);
    update(&view, vcx, |v, _, cx| open_path(v, FRANKENSTEIN, cx));
    act_during(&opens, &view, vcx, back);
    click_on(vcx, "reader-add");
    view.read_with(vcx, |v, _| assert!(v.reader.is_none()));
    assert_eq!(*closed.lock().unwrap(), [FILE]);
    assert_eq!(*books.lock().unwrap(), [BookId(1)]);
    assert_eq!(message(&view, vcx), "Added to Home library.");
}

#[test]
fn an_add_that_needs_a_review_after_its_reader_closed_says_so() {
    let mut cx = TestAppContext::single();
    let fake = with_dracula();
    let review = vec![found("/cache/opened-files/1/Frankenstein.epub")];
    answer_add(
        &fake,
        AddReport {
            review,
            ..AddReport::default()
        },
    );
    let (adds, closed) = (fake.on_add_books.clone(), fake.files_closed.clone());
    let (view, vcx) = open_window(&mut cx, fake);
    update(&view, vcx, |v, _, cx| open_path(v, FRANKENSTEIN, cx));
    act_during(&adds, &view, vcx, back);
    click_on(vcx, "reader-add");
    view.read_with(vcx, |v, _| assert!(v.state.health.review.is_none()));
    assert_eq!(*closed.lock().unwrap(), [FILE]);
    let said = message(&view, vcx);
    assert!(said.starts_with("Could not add “Frankenstein”."), "{said}");
}

#[test]
fn a_file_that_closes_with_its_review_closes_its_copy() {
    let mut cx = TestAppContext::single();
    let fake = with_dracula();
    let review = vec![found("/cache/opened-files/1/Frankenstein.epub")];
    answer_add(
        &fake,
        AddReport {
            review,
            ..AddReport::default()
        },
    );
    let closed = fake.files_closed.clone();
    let (view, vcx) = open_window(&mut cx, fake);
    update(&view, vcx, |v, _, cx| open_path(v, FRANKENSTEIN, cx));
    click_on(vcx, "reader-add");
    view.read_with(vcx, |v, _| assert!(v.state.health.review.is_some()));
    update(&view, vcx, |v, _, cx| back(v, cx));
    view.read_with(vcx, |v, _| assert!(v.state.health.review.is_none()));
    assert_eq!(*closed.lock().unwrap(), [FILE]);
}

#[test]
fn a_file_that_opens_again_during_its_add_becomes_the_book_of_the_library() {
    let mut cx = TestAppContext::single();
    let fake = with_dracula();
    answer_add(&fake, added());
    let (adds, closed) = (fake.on_add_books.clone(), fake.files_closed.clone());
    let (view, vcx) = open_window(&mut cx, fake);
    update(&view, vcx, |v, _, cx| open_path(v, FRANKENSTEIN, cx));
    act_during(&adds, &view, vcx, |v, cx| {
        back(v, cx);
        let view = cx.entity();
        cx.defer(move |cx| view.update(cx, |v, cx| open_path(v, FRANKENSTEIN, cx)));
    });
    click_on(vcx, "reader-add");
    assert!(read_reader(&view, vcx, |r| r
        .shows_book(&LibraryId("home".into()), BookId(1))));
    assert_eq!(
        *closed.lock().unwrap(),
        [],
        "the reader still reads the copy"
    );
}

#[test]
fn an_add_leaves_the_next_file_that_shows_alone() {
    let review = AddReport {
        review: vec![found("/cache/opened-files/1/Frankenstein.epub")],
        ..AddReport::default()
    };
    let failed = AddReport {
        failed: vec![(
            FRANKENSTEIN.into(),
            ryn_api::ApiError::other("The disk is full."),
        )],
        ..AddReport::default()
    };
    for (report, says) in [
        (added(), None),
        (review, Some("Could not add “Frankenstein”.")),
        (
            failed,
            Some("Could not add “Frankenstein”. The disk is full."),
        ),
    ] {
        for opens_the_book in [false, true] {
            if opens_the_book && says.is_some() {
                continue;
            }
            let mut cx = TestAppContext::single();
            let fake = with_dracula();
            answer_add(&fake, report.clone());
            let call = if opens_the_book {
                fake.on_open_reader.clone()
            } else {
                fake.on_add_books.clone()
            };
            let closed = fake.files_closed.clone();
            let (view, vcx) = open_window(&mut cx, fake);
            update(&view, vcx, |v, _, cx| open_path(v, FRANKENSTEIN, cx));
            act_during(&call, &view, vcx, |v, cx| open_path(v, DRACULA, cx));
            click_on(vcx, "reader-add");
            let case =
                format!("the answer {says:?}, the file comes as the book opens: {opens_the_book}");
            let shows = read_reader(&view, vcx, |r| r.shows_file(DRACULA_FILE));
            assert!(shows, "{case}");
            let review = view.read_with(vcx, |v, _| v.state.health.review.is_some());
            assert!(!review, "{case}: a review");
            assert_eq!(*closed.lock().unwrap(), [FILE], "{case}: the first copy");
            let notice = read_reader(&view, vcx, |r| r.model.doc.notices.shown().cloned());
            let text = notice.map(|notice| notice.text);
            match says {
                Some(says) => assert!(
                    text.as_ref().is_some_and(|t| t.starts_with(says)),
                    "{case}: {text:?}"
                ),
                None => assert_eq!(text, None, "{case}"),
            }
        }
    }
}

#[test]
fn a_book_that_is_added_but_does_not_open_says_that_it_is_in_the_library() {
    let mut cx = TestAppContext::single();
    let fake = with_dracula();
    if let Some(FileOpening::Outside(file)) = fake
        .files
        .lock()
        .unwrap()
        .get_mut(&PathBuf::from(FRANKENSTEIN))
    {
        file.content = FileContent::Comic(one_page_comic());
    }
    answer_add(&fake, added());
    let lists = fake.call_order.clone();
    let (view, vcx) = open_window(&mut cx, fake);
    update(&view, vcx, |v, _, cx| open_path(v, FRANKENSTEIN, cx));
    lists.lock().unwrap().clear();
    click_on(vcx, "reader-add");
    let comic = view.read_with(vcx, |v, _| v.comic.clone().expect("the comic stays"));
    let (notice, adding) = comic.read_with(vcx, |c, _| {
        let file = c.state.file.as_ref().expect("the file");
        (c.state.notice.clone().expect("a message"), file.adding)
    });
    assert!(notice.error);
    assert!(!adding);
    assert_eq!(
        notice.text,
        "Added to Home library, but the book did not open. no comic"
    );
    assert!(lists.lock().unwrap().contains(&"list_books"));
}
