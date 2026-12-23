//! A book file from the desktop in the window: the bar of a file, what it saves, the
//! add, the review, and the toast.
//!
//! A screen reader on the toast of the reader.

use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::source::Notice;

const FILE: FileId = FileId(7);

fn sample() -> (ReaderBook, RenderChapter) {
    let chapter = chapter(PROSE, 40, Vec::new());
    let book = reader_book("Frankenstein", &chapter, 1);
    (book, chapter)
}

fn fake(libraries: &[(&str, &str)]) -> Fake {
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

fn double_click(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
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
    // At this width the title shows beside the chip on every system
    // (`ryn_ui::reader::source::center_room`): the room of the window controls is the room
    // that the chrome of the window draws (`Chrome::end_width`). The test window has server
    // decorations on each system (`Chrome::of`), so no window controls take the room of the
    // title. Windows has its caption buttons at the end, but no room of the system at the
    // start (`window::bar_lead`).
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

/// In a window where the middle of the bar cannot stay centred, it moves left: the chip
/// never goes under the add button.
///
/// With the caption buttons of Windows, a narrow window has no room for the chip: Windows
/// has its own test,
/// `with_the_caption_buttons_of_windows_the_chip_stays_clear_of_the_add_button`.
#[test]
#[cfg_attr(
    windows,
    ignore = "the caption buttons of Windows leave a narrow window no room for the chip"
)]
fn the_chip_stays_clear_of_the_add_button_in_every_window() {
    for width in [960., 1000., 1040., 1100., 1200., 1280.] {
        let mut cx = TestAppContext::single();
        let libraries = [("home", "Home library"), ("work", "Work")];
        let (view, vcx) = open(
            &mut cx,
            fake(&libraries),
            Appearance::default(),
            width,
            HEIGHT,
        );
        double_click(&view, vcx);
        let chip = bounds(vcx, "reader-not-in-library");
        let add = bounds(vcx, "reader-add");
        assert!(
            f(chip.right()) + 8. <= f(add.left()),
            "at {width} px: {chip:?} and {add:?}"
        );
    }
}

/// With the caption buttons of Windows at the end of the bar, in the window of a test VM
/// (1216 px) and wider: the chip stays clear of the add button, and no button goes under
/// the caption buttons.
#[test]
fn with_the_caption_buttons_of_windows_the_chip_stays_clear_of_the_add_button() {
    for width in [1100., 1216., 1280., 1600.] {
        let mut cx = TestAppContext::single();
        cx.update(ryn_ui::chrome::simulate_windows);
        let (view, vcx) = open(
            &mut cx,
            fake(&[("home", "My library")]),
            Appearance::default(),
            width,
            HEIGHT,
        );
        double_click(&view, vcx);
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
    double_click(&view, vcx);
    assert!(vcx.debug_bounds("reader-add-arrow").is_some());
    assert!(vcx.debug_bounds("reader-add-menu").is_none());
    click_on(vcx, "reader-add-arrow");
    update_reader(&view, vcx, |_, _, cx| cx.notify());
    assert!(vcx.debug_bounds("reader-add-menu").is_some());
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
    let mut backend = fake(&[("home", "Home library")]);
    // The turn ends at once. A curl turn ends in the first frame after 300 ms of the wall
    // clock: the place before the add was then the spread that the turn left, and a slow
    // run ended the turn during the add.
    backend.reader_settings.page_turn = PageTurn::None;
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

/// A window with the libraries "home" (it shows) and "classics" after `readwyn-cli book open`
/// gave `url` to the app. The file of the book is in both libraries.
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
    settle(vcx);
    let saved = positions.lock().unwrap().len();
    double_click(&view, vcx);
    assert!(read_reader(&view, vcx, |r| r.shows_file(FILE)));
    assert_eq!(*closes.lock().unwrap(), 1);
    assert!(positions.lock().unwrap().len() >= saved);
    assert!(!positions.lock().unwrap().is_empty(), "the place is saved");
}

/// The toast of the reader is a live status with its message, so that Orca says "Added to
/// My library." after "Add to My library". Its parts are not said again.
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

/// What the toast of the reader offers after a delete of the highlight "tea" of Middlemarch.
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

/// The two toasts whose Undo must outlive the reader: the Undo failed, or an error covers it.
fn kept_undos() -> [(&'static str, Vec<Notice>); 2] {
    let failed = Notice::undo_failed(OFFLINE, deleted().undo.expect("the Undo"));
    let covered = vec![deleted(), Notice::failure("No voice.")];
    [(OFFLINE, vec![failed]), ("Highlight deleted.", covered)]
}

/// Closes the reader that shows, a long time after it took the place of the reader before it.
/// Returns the words of the toast of the window.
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

/// After [`close_later`], the window offers the Undo of the reader before with `words`, and the
/// Undo works.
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

/// "Add to that book" opens the book in a new reader if the book has a place of its own. The
/// Undo that the old reader kept goes to the window.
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

/// What a file from the desktop is: outside every library, a book of a library, or a comic.
const FILES: [&str; 3] = ["outside", "in a library", "a comic"];

/// The reader of a book shows `notices`, and then `file` (one of [`FILES`]) opens over it.
fn open_over_a_book<'a>(
    cx: &'a mut TestAppContext,
    file: &str,
    notices: Vec<Notice>,
) -> (
    Entity<LibraryWindow>,
    &'a mut VisualTestContext,
    std::sync::Arc<std::sync::Mutex<Vec<BookDetail>>>,
) {
    let backend = fake(&[("home", "Home library"), ("classics", "Classics")]);
    let outside = backend.opening.lock().unwrap().take();
    *backend.opening.lock().unwrap() = match (file, outside) {
        ("in a library", _) => Some(Ok(FileOpening::InLibrary {
            library: LibraryId("classics".into()),
            book: BookId(1),
        })),
        ("a comic", Some(Ok(FileOpening::Outside(open)))) => {
            Some(Ok(FileOpening::Outside(Box::new(OpenFile {
                content: FileContent::Comic(one_page_comic()),
                ..*open
            }))))
        }
        (_, outside) => outside,
    };
    let details = backend.details.clone();
    let (view, vcx) = open_window(cx, backend);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    update_reader(&view, vcx, |r, _, cx| {
        for notice in notices {
            r.show_notice(notice, cx);
        }
    });
    let book = view.read_with(vcx, |v, _| v.reader.clone());
    update(&view, vcx, |v, _, cx| {
        v.open_book_files(vec![PathBuf::from("/Downloads/Frankenstein.epub")], cx)
    });
    view.read_with(vcx, |v, _| {
        assert_ne!(v.reader, book, "{file}: the book closed");
        assert_eq!(v.comic.is_some(), file == "a comic");
        assert_eq!(v.reader.is_some(), file != "a comic");
    });
    (view, vcx, details)
}

/// A file from the desktop opens over a book: the Undo that its reader kept goes to the window.
#[test]
fn a_file_over_a_book_keeps_the_undo_of_the_book() {
    for file in FILES {
        for (words, notices) in kept_undos() {
            let mut cx = TestAppContext::single();
            let (view, vcx, details) = open_over_a_book(&mut cx, file, notices);
            the_window_offers_the_undo(&view, vcx, &details, words);
        }
    }
}

/// No failure touched the Undo of the book: it ends after the time of its toast, also under
/// the reader of the file.
#[test]
fn a_file_over_a_book_does_not_hold_an_undo_without_a_failure() {
    for file in FILES {
        let mut cx = TestAppContext::single();
        let (view, vcx, _) = open_over_a_book(&mut cx, file, vec![deleted()]);
        assert_eq!(close_later(&view, vcx), None, "{file}");
        assert!(view.read_with(vcx, |v, _| v.state.book.pending_undos.is_empty()));
    }
}
