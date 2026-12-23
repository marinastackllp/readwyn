use super::*;
use ryn_api::{ReaderSettings, ReadingPosition};

fn book(chapters: usize) -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(0),
        title: "book.epub".into(),
        chapters: (0..chapters).map(|c| format!("c{c}.xhtml")).collect(),
        chapter_lengths: vec![100; chapters],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    }
}

fn file() -> OutsideFile {
    OutsideFile::new(
        FileId(3),
        PathBuf::from("/c/book.epub"),
        vec![AddTarget {
            library: LibraryId("home".into()),
            name: "Home".into(),
            books: 412,
            current: true,
        }],
    )
}

fn reader_of_file() -> ReaderModel {
    ReaderModel::for_file(file(), book(2), ReaderSettings::default())
}

#[test]
fn a_file_outside_every_library_reads_privately_with_its_bar() {
    let model = reader_of_file();
    assert_eq!(model.doc.source, Source::File(FileId(3)));
    assert!(model.doc.private);
    assert_eq!(model.doc.file, Some(file()));
}

#[test]
fn a_book_of_a_library_reads_privately_only_if_asked() {
    let library = || Source::Library(LibraryId("home".into()));
    let settings = ReaderSettings::default;
    assert!(!ReaderModel::new(library(), book(2), settings()).doc.private);
    assert!(
        !ReaderModel::open(library(), book(2), settings(), false)
            .doc
            .private
    );
    let private = ReaderModel::open(library(), book(2), settings(), true);
    assert!(private.doc.private);
    assert_eq!(private.doc.source, library());
    assert!(private.doc.file.is_none());
}

#[test]
fn a_line_of_the_menu_counts_the_books_of_its_library() {
    let mut target = file().targets[0].clone();
    assert_eq!(target.ungrouped_books_text(), "412 books");
    target.books = 1;
    assert_eq!(target.ungrouped_books_text(), "1 book");
    target.books = 0;
    assert_eq!(target.ungrouped_books_text(), "0 books");
    target.books = 1284;
    assert_eq!(target.ungrouped_books_text(), "1284 books");
}

#[test]
fn an_add_starts_once_and_closes_the_menu() {
    let mut model = reader_of_file();
    if let Some(file) = &mut model.doc.file {
        file.menu = true;
    }
    assert!(model.doc.start_add());
    let file = model.doc.file.as_ref().map(|f| (f.adding, f.menu));
    assert_eq!(file, Some((true, false)));
    // While the add runs, another add does not start.
    assert!(!model.doc.start_add());
    model.doc.set_adding(false);
    assert_eq!(model.doc.file.as_ref().map(|f| f.adding), Some(false));
    // A book of a library has no file to add.
    model.doc.file = None;
    assert!(!model.doc.start_add());
}

#[test]
fn an_attached_file_becomes_a_book_of_the_library_at_the_same_place() {
    let mut model = reader_of_file();
    model.place.spread.chapter = 1;
    // A book of the library with a stored place ("Add to that book") opens anew at that
    // place: the place of the file must not overwrite it.
    let read = ReaderBook {
        opened_from_device: None,
        book: BookId(44),
        position: Some(ReadingPosition {
            chapter: "c0.xhtml".into(),
            offset: 9,
        }),
        ..book(2)
    };
    assert!(!model.attach(LibraryId("home".into()), read, false));
    assert_eq!(model.doc.source, Source::File(FileId(3)));
    let added = ReaderBook {
        opened_from_device: None,
        book: BookId(44),
        title: "A book".into(),
        position: None,
        ..book(2)
    };
    assert!(model.attach(LibraryId("home".into()), added, false));
    assert_eq!(model.doc.source, Source::Library(LibraryId("home".into())));
    assert_eq!(model.doc.spent_file, Some(FileId(3)));
    assert!(model.doc.file.is_none());
    assert!(!model.doc.private);
    assert_eq!(model.place.saved, None);
    assert_eq!(model.doc.book.book, BookId(44));
    assert_eq!(model.doc.book.title, "A book");
    assert_eq!(model.doc.book.position, None);
    assert_eq!(model.place.spread.chapter, 1);
}

#[test]
fn a_book_of_another_file_is_not_attached() {
    let mut model = reader_of_file();
    let other = ReaderBook {
        opened_from_device: None,
        book: BookId(44),
        ..book(3)
    };
    assert!(!model.attach(LibraryId("home".into()), other, false));
    let longer = ReaderBook {
        opened_from_device: None,
        chapter_lengths: vec![100, 200],
        ..book(2)
    };
    assert!(!model.attach(LibraryId("home".into()), longer, false));
    assert_eq!(model.doc.source, Source::File(FileId(3)));
    assert!(model.doc.file.is_some());
    assert_eq!(model.doc.spent_file, None);
}

#[test]
fn a_reader_shows_its_book_or_its_file() {
    let home = LibraryId("home".into());
    let model = ReaderModel::new(
        Source::Library(home.clone()),
        book(2),
        ReaderSettings::default(),
    );
    assert!(model.shows_book(&home, BookId(0)));
    assert!(!model.shows_book(&home, BookId(1)));
    assert!(!model.shows_book(&LibraryId("other".into()), BookId(0)));
    assert!(!model.shows_file(FileId(3)));
    let file = reader_of_file();
    assert!(file.shows_file(FileId(3)));
    assert!(!file.shows_file(FileId(4)));
    assert!(!file.shows_book(&home, BookId(0)));
}

/// A book that opens at the progress of a sync of a Kindle (later than the place of the
/// reader, or without a place) says so in the toast. A book at its own place says nothing.
#[test]
fn a_book_that_opens_at_the_place_of_a_device_says_so() {
    let synced = ReaderBook {
        opened_from_device: Some(ryn_api::DeviceKind::Kindle),
        ..book(3)
    };
    let library = || Source::Library(LibraryId("home".into()));
    let model = ReaderModel::new(library(), synced, ReaderSettings::default());
    assert_eq!(
        model.doc.notices.shown(),
        Some(&Notice::info("Opened at your place from Kindle."))
    );
    assert_eq!(
        device_place_notice(Some(ryn_api::DeviceKind::Kobo)).map(|n| n.text),
        Some("Opened at your place from Kobo.".to_owned())
    );
    let own = ReaderModel::new(library(), book(3), ReaderSettings::default());
    assert_eq!(own.doc.notices.shown(), None);
}

/// The toast of a delete of highlight `id`, with its Undo.
fn deleted(id: &str) -> Notice {
    let undo = UndoDelete {
        target: crate::book::BookTarget {
            library: LibraryId("home".into()),
            book: BookId(1),
        },
        annotation: ryn_api::Annotation {
            id: id.into(),
            source: "mac".into(),
            kind: ryn_api::AnnotationKind::Highlight,
            color: ryn_api::HighlightColor::Pink,
            text: "tea".into(),
            note: None,
            chapter_title: None,
            chapter_index: Some(0),
            chapter_progress: 0.4,
            created: None,
            modified: None,
            context: None,
            anchor: None,
            location: None,
            page: None,
        },
    };
    Notice::highlight_deleted(Some(undo), 0)
}

/// `notice` after the toast of an error covered it.
fn covered(notice: Notice) -> Notice {
    Notice {
        after_error: true,
        ..notice
    }
}

fn failed(id: &str) -> Notice {
    Notice::undo_failed("Offline.", deleted(id).undo.expect("the Undo"))
}

#[test]
fn an_undo_under_an_error_waits_for_the_end_of_the_error() {
    let mut notices = Notices::default();
    notices.show(deleted("newer"));
    notices.show(failed("older"));
    assert_eq!(notices.shown(), Some(&failed("older")));
    assert_eq!(notices.take_undo(), failed("older").undo);
    assert_eq!(notices.shown(), None, "the next one waits for the reply");
    assert!(notices.show_waiting());
    assert_eq!(notices.shown(), Some(&covered(deleted("newer"))));
    assert!(!notices.show_waiting(), "one shows already");
    notices.end();
    assert_eq!(notices, Notices::default(), "the user gave up the Undo");
}

#[test]
fn a_later_toast_ends_an_undo_unless_the_undo_failed_before() {
    let mut notices = Notices::default();
    notices.show(deleted("a"));
    notices.show(Notice::info("Added."));
    assert_eq!(notices.take_undo(), None, "this toast has no Undo");
    assert_eq!(notices.shown(), Some(&Notice::info("Added.")));
    notices.end();
    assert_eq!(notices.shown(), None);

    notices.show(failed("a"));
    notices.show(deleted("b"));
    notices.end();
    assert_eq!(notices.shown(), Some(&failed("a")));
}

#[test]
fn the_close_takes_each_undo_oldest_first() {
    let mut notices = Notices::default();
    notices.show(failed("a"));
    notices.show(failed("b"));
    notices.show(deleted("c"));
    assert_eq!(
        notices.take_undos(),
        [covered(failed("a")), failed("b"), deleted("c")]
    );
    assert_eq!(notices, Notices::default());

    notices.show(deleted("a"));
    notices.show(Notice::failure("No voice."));
    assert_eq!(notices.take_undos(), [covered(deleted("a"))]);
}
