use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::{ApiError, FileId, ReaderBook, ReaderSettings, Timestamp};

use super::super::layout::Page;
use super::super::source::{OutsideFile, Source};
use super::*;

fn page(start: u32) -> Arc<Page> {
    Arc::new(Page {
        start,
        ..Page::default()
    })
}

fn mark(offset: u32) -> Bookmark {
    Bookmark {
        id: offset.to_string(),
        position: ReadingPosition {
            chapter: "c".into(),
            offset,
        },
        title: None,
        text: String::new(),
        created: Timestamp(0),
    }
}

fn library() -> LibraryId {
    LibraryId("a".into())
}

fn model(source: Source) -> ReaderModel {
    ReaderModel::new(
        source,
        ReaderBook {
            opened_from_device: None,
            book: BookId(1),
            title: "Book".into(),
            chapters: vec!["c".into()],
            chapter_lengths: vec![1000],
            toc: vec![],
            position: None,
            language: None,
            bookmarks: vec![],
        },
        ReaderSettings::default(),
    )
}

/// A reader of a book of a library, with one chapter laid out in pages at 5 and 100.
fn laid_out() -> ReaderModel {
    let mut model = model(Source::Library(library()));
    model.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: vec![page(5), page(100)],
            complete: true,
        }),
    );
    model
}

#[test]
fn a_place_belongs_to_the_page_that_holds_its_offset() {
    let layout = ChapterLayout {
        pages: vec![page(5), page(100), page(200)],
        complete: true,
    };
    let (before, first, edge, last) = (mark(0), mark(99), mark(100), mark(900));
    let marks = [(0, &before), (0, &first), (0, &edge), (0, &last)];
    let ids = |number: usize| -> Vec<String> {
        on_page(&marks, &layout, 0, number, 1)
            .map(|b| b.id.clone())
            .collect()
    };
    assert_eq!(ids(0), ["0", "99"]);
    assert_eq!(ids(1), ["100"]);
    assert_eq!(ids(2), ["900"]);
    assert!(ids(3).is_empty());
    assert_eq!(on_page(&marks, &layout, 1, 0, 1).count(), 0);
}

#[test]
fn a_row_reads_its_page_and_says_this_page() {
    assert_eq!(page_text(Some(47), false).as_deref(), Some("p. 47"));
    assert_eq!(
        page_text(Some(196), true).as_deref(),
        Some("p. 196 · this page")
    );
    assert_eq!(page_text(None, true).as_deref(), Some("this page"));
    assert_eq!(page_text(None, false), None);
}

#[test]
fn the_ribbon_keeps_out_of_the_text_of_the_column() {
    assert_eq!(column_ribbon_right(100.0), RIBBON_RIGHT);
    assert_eq!(column_ribbon_right(72.0), 44.0);
    assert_eq!(column_ribbon_right(48.0), 20.0);
    assert_eq!(column_ribbon_right(10.0), 0.0);
}

#[test]
fn a_new_bookmark_marks_the_start_of_the_page_and_waits_for_its_answer() {
    let mut model = laid_out();
    assert_eq!(
        model.begin_toggle_bookmark(),
        Some(BookmarkToggle::Add(AddBookmark {
            library: library(),
            book: BookId(1),
            position: ReadingPosition {
                chapter: "c".into(),
                offset: 5,
            },
        }))
    );
    assert!(model.marks.bookmark_busy);
    // The next change waits for the answer.
    assert_eq!(model.begin_toggle_bookmark(), None);
    assert_eq!(model.begin_remove_bookmark("5".into()), None);
}

#[test]
fn the_view_scroll_marks_the_anchor() {
    let mut model = laid_out();
    model.doc.settings.view = ReadingView::Scroll;
    model.place.anchor = Some(42);
    let Some(BookmarkToggle::Add(request)) = model.begin_toggle_bookmark() else {
        panic!("the place is marked");
    };
    assert_eq!(request.position.offset, 42);
}

#[test]
fn a_place_on_its_way_has_no_bookmark() {
    let mut model = laid_out();
    model.place.target = Some(7);
    assert_eq!(model.begin_toggle_bookmark(), None);
    assert!(!model.marks.bookmark_busy);
}

#[test]
fn private_reading_and_a_file_change_no_bookmark() {
    let mut private = laid_out();
    private.doc.private = true;
    assert_eq!(private.begin_toggle_bookmark(), None);
    assert_eq!(private.begin_remove_bookmark("5".into()), None);
    assert!(!private.marks.bookmark_busy);

    let mut file = laid_out();
    file.doc.source = Source::File(FileId(1));
    assert_eq!(file.begin_toggle_bookmark(), None);
    assert_eq!(file.begin_remove_bookmark("5".into()), None);
    assert!(!file.marks.bookmark_busy);
}

#[test]
fn one_bookmark_of_the_list_goes_with_its_request() {
    let mut model = laid_out();
    assert_eq!(
        model.begin_remove_bookmark("5".into()),
        Some(RemoveBookmarks {
            library: library(),
            book: BookId(1),
            ids: vec!["5".into()],
        })
    );
    assert!(model.marks.bookmark_busy);
}

#[test]
fn a_new_bookmark_ends_the_wait_and_goes_to_the_list() {
    let mut model = laid_out();
    model.marks.bookmark_busy = true;
    model.apply_add_bookmark(Ok(mark(100)));
    assert!(!model.marks.bookmark_busy);
    assert_eq!(model.doc.book.bookmarks.len(), 1);
    assert_eq!(model.doc.notices.shown(), None);
}

#[test]
fn a_failed_bookmark_ends_the_wait_and_shows_the_error() {
    let mut model = laid_out();
    model.marks.bookmark_busy = true;
    model.apply_add_bookmark(Err(ApiError::other("full")));
    assert!(!model.marks.bookmark_busy);
    assert!(model.doc.book.bookmarks.is_empty());
    assert_eq!(
        model.doc.notices.shown(),
        Some(&crate::reader::source::Notice::failure("full"))
    );
}

#[test]
fn removed_bookmarks_leave_the_list() {
    let mut model = laid_out();
    model.doc.book.bookmarks = vec![mark(5), mark(100)];
    model.marks.bookmark_busy = true;
    model.apply_remove_bookmarks(RemovedBookmarks {
        ids: vec!["5".into()],
        gone: Ok(()),
    });
    assert!(!model.marks.bookmark_busy);
    let left: Vec<&str> = model
        .doc
        .book
        .bookmarks
        .iter()
        .map(|b| b.id.as_str())
        .collect();
    assert_eq!(left, ["100"]);
}

#[test]
fn a_failed_removal_keeps_the_list_and_shows_the_error() {
    let mut model = laid_out();
    model.doc.book.bookmarks = vec![mark(5)];
    model.marks.bookmark_busy = true;
    model.apply_remove_bookmarks(RemovedBookmarks {
        ids: vec!["5".into()],
        gone: Err(ApiError::other("gone wrong")),
    });
    assert!(!model.marks.bookmark_busy);
    assert_eq!(model.doc.book.bookmarks.len(), 1);
    assert_eq!(
        model.doc.notices.shown(),
        Some(&crate::reader::source::Notice::failure("gone wrong"))
    );
}

#[test]
fn a_bookmark_of_a_chapter_that_the_book_lacks_goes_nowhere() {
    let mut model = laid_out();
    let mut away = mark(9);
    away.id = "away".into();
    away.position.chapter = "gone".into();
    model.doc.book.bookmarks = vec![mark(100), away];
    assert_eq!(model.bookmark_place("100"), Some((0, 100)));
    assert_eq!(model.bookmark_place("away"), None);
    assert_eq!(model.bookmark_place("missing"), None);
}

#[test]
fn the_marks_of_the_pages_ignore_a_chapter_that_the_book_lacks() {
    let mut model = laid_out();
    let mut away = mark(9);
    away.position.chapter = "gone".into();
    model.doc.book.bookmarks = vec![mark(100), away];
    assert_eq!(model.placed_marks().len(), 1);
    assert!(!model.page_is_marked(0, 0));
    assert!(model.page_is_marked(0, 1));
    assert!(!model.page_is_marked(1, 0));
}

#[test]
fn a_row_names_its_title_or_the_book_its_page_and_this_page() {
    let mut model = laid_out();
    assert!(model.bookmark_rows().is_empty());
    let mut titled = mark(100);
    titled.title = Some("Chapter I".into());
    titled.text = "It was".into();
    let mut away = mark(9);
    away.id = "away".into();
    away.position.chapter = "gone".into();
    model.doc.book.bookmarks = vec![mark(5), titled, away];
    let mut shown = crate::reader::geometry::geometry(1280.0, 694.0, &model.doc.settings, false);
    shown.scroll = false;
    shown.pages = 1;
    model.pages.geometry = Some(shown);
    model.place.spread.page = 1;
    let counts = model.page_counts();
    let page_of = |offset: u32| model.page_of(&counts, 0, offset);
    let rows = model.bookmark_rows();
    let summary: Vec<(&str, &str, Option<String>, bool)> = rows
        .iter()
        .map(|r| (r.id.as_str(), r.title.as_str(), r.page.clone(), r.here))
        .collect();
    assert_eq!(
        summary,
        vec![
            ("5", "Book", page_text(page_of(5), false), false),
            ("100", "Chapter I", page_text(page_of(100), true), true),
            ("away", "Book", None, false),
        ]
    );
    assert_eq!(rows[1].text, "It was");
    assert_eq!(rows[1].created, Timestamp(0));
}

#[test]
fn an_empty_list_says_how_to_mark_a_page_or_that_private_reading_keeps_none() {
    let mut reader = model(Source::Library(library()));
    assert_eq!(
        reader.empty_bookmarks_line("⌘D"),
        "Press ⌘D to mark this page."
    );
    reader.doc.private = true;
    assert_eq!(
        reader.empty_bookmarks_line("⌘D"),
        "Private reading saves no bookmark."
    );
}

#[test]
fn the_empty_list_of_a_file_or_the_view_scroll_says_so() {
    let mut scroll = model(Source::Library(library()));
    scroll.doc.settings.view = ReadingView::Scroll;
    assert_eq!(
        scroll.empty_bookmarks_line("⌘D"),
        "Press ⌘D to mark this place."
    );
    let mut file = model(Source::Library(library()));
    file.doc.private = true;
    file.doc.file = Some(outside_file());
    assert_eq!(
        file.empty_bookmarks_line("⌘D"),
        "Add the book to a library to keep a bookmark."
    );
}

fn outside_file() -> OutsideFile {
    OutsideFile::new(FileId(1), PathBuf::from("/cache/copy.epub"), Vec::new())
}

#[test]
fn the_button_says_what_it_does() {
    assert_eq!(button_tip(false, false, "⌘D"), "Add bookmark · ⌘D");
    assert_eq!(button_tip(true, false, "⌘D"), "Remove bookmark · ⌘D");
    assert_eq!(
        button_tip(true, true, "⌘D"),
        "No bookmarks in private reading"
    );
    assert_eq!(
        BookmarkButton::new(true, true, true, "⌘D"),
        BookmarkButton {
            marked: true,
            tip: "Add the book to a library to keep a bookmark".into(),
            off: true,
        }
    );
}

#[test]
fn the_button_is_filled_on_a_marked_page_and_off_in_private_reading() {
    let mut model = laid_out();
    assert_eq!(
        model.bookmark_button("⌘D"),
        BookmarkButton {
            marked: false,
            tip: "Add bookmark · ⌘D".into(),
            off: false,
        }
    );
    model.doc.book.bookmarks = vec![mark(100)];
    let mut shown = crate::reader::geometry::geometry(1280.0, 694.0, &model.doc.settings, false);
    shown.pages = 1;
    model.pages.geometry = Some(shown);
    model.place.spread.page = 1;
    assert_eq!(
        model.bookmark_button("⌘D"),
        BookmarkButton {
            marked: true,
            tip: "Remove bookmark · ⌘D".into(),
            off: false,
        }
    );
    model.doc.private = true;
    assert_eq!(
        model.bookmark_button("⌘D"),
        BookmarkButton {
            marked: true,
            tip: "No bookmarks in private reading".into(),
            off: true,
        }
    );
    model.doc.file = Some(outside_file());
    assert_eq!(
        model.bookmark_button("⌘D").tip,
        "Add the book to a library to keep a bookmark"
    );
}

/// "Add bookmark" says that a bookmark is set, and on which page, not only the new name of
/// the button.
#[test]
fn a_new_bookmark_is_said_with_its_page() {
    let mut model = laid_out();
    let before = model.said.serial;
    model.apply_add_bookmark(Ok(mark(100)));
    let said = model.said.words.clone().unwrap_or_default();
    assert!(said.starts_with("Bookmark added"), "{said}");
    assert_ne!(model.said.serial, before);
    assert_eq!(
        spoken_bookmark_added(Some(12), None),
        "Bookmark added on page 12"
    );
    assert_eq!(
        spoken_bookmark_added(Some(12), Some(12)),
        "Bookmark added on page 12"
    );
    assert_eq!(spoken_bookmark_added(None, None), "Bookmark added");
    // A failed bookmark says nothing new.
    let serial = model.said.serial;
    model.apply_add_bookmark(Err(ApiError::other("full")));
    assert_eq!(model.said.serial, serial);
}

/// On the spread of pages 12 and 13, the confirmation names both pages, so that the reader
/// can tell that the bookmark marks page 13 too.
#[test]
fn a_new_bookmark_on_a_spread_names_its_two_pages() {
    assert_eq!(
        spoken_bookmark_added(Some(12), Some(13)),
        "Bookmark added at the start of page 12, on the spread of pages 12 to 13"
    );
}

/// The keys that reach Remove come after the passage, and a screen reader reads them as a
/// sentence of their own. The passage ends as a sentence before the keys, without a second
/// full stop.
#[test]
fn the_passage_of_a_row_ends_its_sentence_before_the_keys_of_remove() {
    let hint = "Tab or Shift+F10 goes to Remove.";
    assert_eq!(
        row_description(Some("Some discouragement"), Some(hint)).as_deref(),
        Some("Some discouragement. Tab or Shift+F10 goes to Remove.")
    );
    assert_eq!(
        row_description(Some("It was late.”"), Some(hint)).as_deref(),
        Some("It was late.” Tab or Shift+F10 goes to Remove.")
    );
    assert_eq!(
        row_description(Some("A long passage…"), Some(hint)).as_deref(),
        Some("A long passage… Tab or Shift+F10 goes to Remove.")
    );
    assert_eq!(
        row_description(Some("Some discouragement"), None).as_deref(),
        Some("Some discouragement")
    );
    assert_eq!(row_description(None, Some(hint)).as_deref(), Some(hint));
    assert_eq!(row_description(None, None), None);
}
