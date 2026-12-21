//! A late reply of a load of the book screen of the library before a switch does not fill
//! the book screen of the library after it: book IDs belong to one library. The files of
//! book 5 of "novels" on the Kobo, and the audiobook of book 5 of "novels", do not show on
//! book 5 of "work".

use ryn_api::{
    AudiobookState, BookAccessibility, BookId, DeviceFile, DeviceFileFormat, LibraryId, Timestamp,
};
use ryn_view::book::AudiobookApplied;
use ryn_view::state::{Screen, ViewState};

const BOOK: BookId = BookId(5);

fn piranesi_on_the_kobo() -> DeviceFile {
    DeviceFile {
        key: "kobo:1".into(),
        device_name: "Kobo Libra 2".into(),
        mount: "/Volumes/KOBOeReader".into(),
        path: "Readwyn/Susanna Clarke - Piranesi.kepub.epub".into(),
        format: DeviceFileFormat::Kepub,
        size: 812_000,
        sent: Some(Timestamp(1_790_000_000)),
    }
}

#[test]
fn a_late_list_of_device_files_of_the_library_before_does_not_show_on_the_book_screen() {
    let novels = LibraryId("novels".into());
    let work = LibraryId("work".into());
    let mut state = ViewState::default();
    state.library.current = Some(novels.clone());

    // The book screen of book 5 of "novels" ("Piranesi", on the Kobo). Its detail loaded,
    // and the window loads the files of the book on the devices
    // (`LibraryWindow::detail_loaded` → `load_device_files`). The reply has not come.
    state.open_book(BOOK);
    let late = state.device_files_request(BOOK).expect("a library shows");
    assert_eq!(late.target.library, novels, "precondition");

    // The user presses ⌘2 (`ViewState::choose_library`) and opens book 5 of "work", which
    // is on no device. Its detail loads, and its own files on the devices load: none.
    let _ = state.choose_library(work.clone());
    state.open_book(BOOK);
    assert_eq!(state.screen, Screen::Book, "precondition");
    let own = state.device_files_request(BOOK).expect("a library shows");
    assert_eq!(own.target.library, work, "precondition");
    // The adapter (`LibraryWindow::load_device_files`) applies a reply with its request.
    state.apply_device_files(&own, Vec::new());

    // Now the files of book 5 of "novels" come.
    state.apply_device_files(&late, vec![piranesi_on_the_kobo()]);

    assert!(
        state.book.device_files_of(BOOK).is_empty(),
        "the Details tab of book 5 of \"work\" shows the file of book 5 of \"novels\" on the \
         Kobo ({:?}), with \"Remove from device\": the late load of the device files of the \
         library before a switch filled the book screen of the library after it",
        state.book.device_files_of(BOOK)
    );
}

#[test]
fn a_late_audiobook_state_of_the_library_before_does_not_show_on_the_book_screen() {
    let novels = LibraryId("novels".into());
    let work = LibraryId("work".into());
    let mut state = ViewState::default();
    state.library.current = Some(novels);

    // The book screen of book 5 of "novels", which has an audiobook. The window loads the
    // state of its audiobook (`LibraryWindow::load_audiobook`, for `ViewState::book_target`
    // of "novels"); the reply has not come.
    state.open_book(BOOK);
    let asked = state.book_target().expect("a book shows");

    // ⌘2, and book 5 of "work", which has no audiobook, opens. Its own state comes first.
    let _ = state.choose_library(work.clone());
    state.open_book(BOOK);
    let own = state.book_target().expect("a book shows");
    assert_eq!(own.library, work, "precondition");
    let none = AudiobookState::None {
        voice: None,
        voices: Vec::new(),
        automatic: false,
        kept: None,
    };
    let _ = state.apply_audiobook(&own, none.clone());

    // Now the state of the audiobook of book 5 of "novels" comes.
    let _ = state.apply_audiobook(
        &asked,
        AudiobookState::Ready {
            bytes: 290_000_000,
            voice: "Heart".into(),
        },
    );

    assert_eq!(
        state.book.audiobook_of(BOOK),
        Some(&none),
        "book 5 of \"work\" says \"Audiobook ready · 290 MB\" and its \"Create audiobook\" is \
         off: the late state of the audiobook of book 5 of the library before a switch filled \
         the book screen of the library after it"
    );
}

#[test]
fn a_late_audiobook_state_of_the_library_before_keeps_the_shown_book_asking() {
    let novels = LibraryId("novels".into());
    let work = LibraryId("work".into());
    let mut state = ViewState::default();
    state.library.current = Some(novels);
    state.open_book(BOOK);
    let asked = state.book_target().expect("a book shows");

    // ⌘2, and book 5 of "work" opens. Its audiobook is being created: the screen asks for
    // its state again each second.
    let _ = state.choose_library(work);
    state.open_book(BOOK);
    let own = state.book_target().expect("a book shows");
    let creating = AudiobookState::Creating {
        percent: 12,
        seconds_left: None,
    };
    assert_eq!(
        state.apply_audiobook(&own, creating.clone()),
        AudiobookApplied::Creating
    );

    // The finished audiobook of book 5 of "novels" comes late. It does not stop the
    // questions about the audiobook of book 5 of "work".
    let late = state.apply_audiobook(
        &asked,
        AudiobookState::Ready {
            bytes: 290_000_000,
            voice: "Heart".into(),
        },
    );
    assert_eq!(late, AudiobookApplied::Ignored);
    assert_eq!(state.book.audiobook_of(BOOK), Some(&creating));
}

#[test]
fn a_book_screen_shows_no_device_file_or_audiobook_of_the_library_before_while_it_loads() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("novels".into()));
    state.open_book(BOOK);
    let files = state.device_files_request(BOOK).expect("a library shows");
    state.apply_device_files(&files, vec![piranesi_on_the_kobo()]);
    let asked = state.book_target().expect("a book shows");
    let ready = AudiobookState::Ready {
        bytes: 290_000_000,
        voice: "Heart".into(),
    };
    assert_eq!(
        state.apply_audiobook(&asked, ready),
        AudiobookApplied::Stored
    );

    // ⌘2, and book 5 of "work" opens. Its own loads have not answered.
    let _ = state.choose_library(LibraryId("work".into()));
    state.open_book(BOOK);

    assert!(state.book.device_files_of(BOOK).is_empty());
    assert_eq!(state.book.audiobook_of(BOOK), None);
}

#[test]
fn a_late_accessibility_of_the_library_before_does_not_replace_the_shown_one() {
    let novels = LibraryId("novels".into());
    let work = LibraryId("work".into());
    let mut state = ViewState::default();
    state.library.current = Some(novels);
    state.open_book(BOOK);
    let late = state.accessibility_request().expect("not loaded");

    let _ = state.choose_library(work);
    state.open_book(BOOK);
    let own = state.accessibility_request().expect("not loaded");
    let claims = BookAccessibility {
        features: vec!["MathML".into()],
        ..Default::default()
    };
    state.apply_accessibility(own, claims.clone());

    state.apply_accessibility(late, BookAccessibility::default());

    assert_eq!(state.accessibility(), Some(&claims));
    assert_eq!(state.accessibility_request(), None, "it is there");
}

#[test]
fn a_late_list_of_available_offline_books_of_the_library_before_changes_nothing() {
    let novels = LibraryId("novels".into());
    let work = LibraryId("work".into());
    let mut state = ViewState::default();
    state.library.current = Some(novels);
    state.open_book(BOOK);
    // "Available offline" of book 5 of "novels"; the reply has not come.
    let asked = state.book_target().expect("a book shows");

    let _ = state.choose_library(work.clone());
    state.library.offline = [BookId(2)].into_iter().collect();

    // The books of "novels" that are kept offline come late.
    state.apply_available_offline(&asked, vec![BOOK, BookId(7)]);

    assert_eq!(
        state.library.offline.iter().copied().collect::<Vec<_>>(),
        vec![BookId(2)],
        "the books of \"novels\" that are available offline are marked in \"work\""
    );
    // The reply of "work" itself is taken.
    let own = ryn_view::book::BookTarget {
        library: work,
        book: BOOK,
    };
    state.apply_available_offline(&own, vec![BookId(2), BOOK]);
    assert!(state.library.offline.contains(&BOOK));
}
