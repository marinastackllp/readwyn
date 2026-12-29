use std::path::PathBuf;

use ryn_api::{
    ApiError, BookId, ComicBook, ComicPage, FileId, LibraryId, ReaderSettings, ReadingDirection,
    ReadingPosition, Timestamp,
};

use super::*;
use crate::reader::source::Source;

fn library() -> LibraryId {
    LibraryId("home".into())
}

fn place(page: usize) -> ReadingPosition {
    ReadingPosition {
        chapter: format!("p{page}.jpg"),
        offset: page as u32,
    }
}

fn mark(id: &str, page: usize) -> Bookmark {
    Bookmark {
        id: id.into(),
        position: place(page),
        title: None,
        text: String::new(),
        created: Timestamp(0),
    }
}

fn state() -> ComicState {
    let comic = ComicBook {
        book: BookId(7),
        title: "The Lantern Keeper".into(),
        pages: (0..6)
            .map(|i| ComicPage {
                name: format!("p{i}.jpg"),
                width: 600,
                height: 900,
                spread: false,
            })
            .collect(),
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: None,
        bookmarks: Vec::new(),
    };
    let mut state = ComicState::new(Source::Library(library()), comic, ReaderSettings::default());
    state.area = (1280.0, 800.0);
    state.page = 2;
    state
}

#[test]
fn a_new_bookmark_marks_the_first_page_of_the_spread_and_waits_for_its_answer() {
    let mut state = state();
    assert_eq!(
        state.begin_toggle_bookmark(),
        Some(BookmarkToggle::Add(AddBookmark {
            library: library(),
            book: BookId(7),
            position: place(1),
        }))
    );
    assert!(state.marks.busy);
    assert_eq!(state.begin_toggle_bookmark(), None);
    assert_eq!(state.begin_remove_bookmark("m1".into()), None);
    state.apply_add_bookmark(Ok(mark("m1", 1)));
    assert!(!state.marks.busy);
    assert_eq!(state.shown_bookmarks(), ["m1"]);
    assert!(state.page_is_marked(1));
    assert!(!state.page_is_marked(2));
}

#[test]
fn a_marked_spread_loses_its_bookmarks() {
    let mut state = state();
    state
        .comic
        .set_bookmarks(vec![mark("m2", 2), mark("m4", 4)]);
    assert_eq!(
        state.begin_toggle_bookmark(),
        Some(BookmarkToggle::Remove(RemoveBookmarks {
            library: library(),
            book: BookId(7),
            ids: vec!["m2".into()],
        }))
    );
    assert!(state.marks.busy);
    state.apply_remove_bookmarks(RemovedBookmarks {
        ids: vec!["m2".into()],
        gone: Ok(()),
    });
    assert!(!state.marks.busy);
    let left: Vec<_> = state
        .comic
        .bookmarks
        .iter()
        .map(|b| b.id.as_str())
        .collect();
    assert_eq!(left, ["m4"]);
}

#[test]
fn a_removal_that_stops_part_way_keeps_only_what_the_library_still_has() {
    let mut state = state();
    state
        .comic
        .set_bookmarks(vec![mark("m1", 1), mark("m2", 2), mark("m4", 4)]);
    let Some(BookmarkToggle::Remove(request)) = state.begin_toggle_bookmark() else {
        panic!("the spread has two bookmarks");
    };
    assert_eq!(request.ids, ["m1", "m2"]);
    state.apply_remove_bookmarks(RemovedBookmarks {
        ids: vec!["m1".into()],
        gone: Err(ApiError::invalid("The Mac of the library is away.")),
    });
    assert!(!state.marks.busy);
    let bookmarks = state.comic.bookmarks.iter();
    let left: Vec<&str> = bookmarks.map(|b| b.id.as_str()).collect();
    assert_eq!(left, ["m2", "m4"]);
    assert_eq!(
        state.notice,
        Some(crate::reader::source::Notice::failure(
            "The Mac of the library is away."
        ))
    );
}

#[test]
fn a_failed_change_keeps_the_bookmarks_and_shows_the_error() {
    let mut state = state();
    state.comic.set_bookmarks(vec![mark("m4", 4)]);
    assert!(state.begin_remove_bookmark("m4".into()).is_some());
    state.apply_remove_bookmarks(RemovedBookmarks {
        ids: vec![],
        gone: Err(ApiError::invalid("The Mac of the library is away.")),
    });
    assert!(!state.marks.busy);
    assert_eq!(state.comic.bookmarks.len(), 1);
    assert_eq!(
        state.notice,
        Some(crate::reader::source::Notice::failure(
            "The Mac of the library is away."
        ))
    );
    assert!(state.begin_toggle_bookmark().is_some());
    state.apply_add_bookmark(Err(ApiError::invalid("No room.")));
    assert!(!state.marks.busy);
    assert_eq!(state.comic.bookmarks.len(), 1);
    assert_eq!(
        state.notice,
        Some(crate::reader::source::Notice::failure("No room."))
    );
}

#[test]
fn private_reading_and_a_file_change_no_bookmark() {
    let mut state = state();
    state.private = true;
    assert_eq!(state.begin_toggle_bookmark(), None);
    assert_eq!(state.begin_remove_bookmark("m1".into()), None);
    assert!(!state.marks.busy);
    state.private = false;
    state.source = Source::File(FileId(4));
    assert_eq!(state.begin_toggle_bookmark(), None);
    assert_eq!(state.begin_remove_bookmark("m1".into()), None);
    assert!(!state.marks.busy);
}

#[test]
fn a_bookmark_goes_to_the_place_of_its_spread() {
    let mut state = state();
    let mut gone = mark("gone", 0);
    gone.position = ReadingPosition {
        chapter: "missing.jpg".into(),
        offset: 40,
    };
    state.comic.set_bookmarks(vec![mark("m3", 3), gone]);
    assert_eq!(state.bookmark_target("m3"), Some(4));
    assert_eq!(state.bookmark_target("gone"), None);
    assert_eq!(state.bookmark_target("other"), None);
}

#[test]
fn the_list_is_ready_when_the_page_of_each_bookmark_extracted() {
    let mut state = state();
    state
        .comic
        .set_bookmarks(vec![mark("m3", 3), mark("m5", 5)]);
    assert!(!state.bookmark_pages_ready());
    state.files.insert(3, Ok(PathBuf::from("/p3.jpg")));
    state.files.insert(5, Err("broken".into()));
    assert!(state.bookmark_pages_ready());
}

#[test]
fn a_row_of_the_list_names_its_page_else_its_title_else_the_comic() {
    let state = state();
    assert_eq!(state.bookmark_title(&mark("m1", 3)), "Page 4");

    let mut lost = mark("m2", 0);
    lost.position = ReadingPosition {
        chapter: "gone.jpg".into(),
        offset: 99,
    };
    assert_eq!(state.bookmark_title(&lost), "The Lantern Keeper");
    lost.title = Some("Chapter 2".into());
    assert_eq!(state.bookmark_title(&lost), "Chapter 2");
}

#[test]
fn the_empty_list_tells_how_to_set_a_bookmark() {
    let mut state = state();
    assert_eq!(
        state.empty_bookmarks_line("⌘D"),
        "Press ⌘D to mark this page."
    );
    state.private = true;
    assert_eq!(
        state.empty_bookmarks_line("⌘D"),
        "Private reading saves no bookmark."
    );
    state.file = Some(OutsideFile::new(
        FileId(4),
        PathBuf::from("/cache/copy.cbz"),
        Vec::new(),
    ));
    assert_eq!(
        state.empty_bookmarks_line("⌘D"),
        "Add the book to a library to keep a bookmark."
    );
}

#[test]
fn the_button_is_filled_on_a_marked_spread_and_off_in_private_reading() {
    let mut state = state();
    assert_eq!(
        state.bookmark_button("⌘D"),
        BookmarkButton {
            marked: false,
            tip: "Add bookmark · ⌘D".into(),
            off: false,
        }
    );
    state.comic.set_bookmarks(vec![mark("m2", 2)]);
    assert_eq!(
        state.bookmark_button("⌘D"),
        BookmarkButton {
            marked: true,
            tip: "Remove bookmark · ⌘D".into(),
            off: false,
        }
    );
    state.private = true;
    assert_eq!(
        state.bookmark_button("⌘D"),
        BookmarkButton {
            marked: true,
            tip: "No bookmarks in private reading".into(),
            off: true,
        }
    );
    state.file = Some(OutsideFile::new(
        FileId(4),
        PathBuf::from("/cache/copy.cbz"),
        Vec::new(),
    ));
    assert_eq!(
        state.bookmark_button("⌘D").tip,
        "Add the book to a library to keep a bookmark"
    );
}
