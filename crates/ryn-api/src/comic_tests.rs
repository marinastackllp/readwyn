use super::*;
use crate::Timestamp;

fn comic(names: &[&str]) -> ComicBook {
    ComicBook {
        book: BookId(1),
        title: "T".into(),
        pages: names
            .iter()
            .map(|n| ComicPage {
                name: (*n).into(),
                width: 10,
                height: 15,
                spread: false,
            })
            .collect(),
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: None,
        bookmarks: Vec::new(),
    }
}

#[test]
fn a_position_names_its_page_by_name_then_by_index() {
    let book = comic(&["a.jpg", "b.jpg", "c.jpg"]);
    let at = |chapter: &str, offset| ReadingPosition {
        chapter: chapter.into(),
        offset,
    };
    assert_eq!(book.page_of(None), 0);
    assert_eq!(book.page_of(Some(&at("c.jpg", 0))), 2);
    assert_eq!(book.page_of(Some(&at("gone.jpg", 1))), 1);
    assert_eq!(book.page_of(Some(&at("gone.jpg", 9))), 2);
    assert_eq!(book.position_of(1), at("b.jpg", 1));
}

fn mark(id: &str, chapter: &str, offset: u32, created: i64) -> Bookmark {
    Bookmark {
        id: id.into(),
        position: ReadingPosition {
            chapter: chapter.into(),
            offset,
        },
        title: None,
        text: String::new(),
        created: Timestamp(created),
    }
}

#[test]
fn a_bookmark_finds_its_page_by_name_then_by_index_else_it_has_no_page() {
    let book = comic(&["a.jpg", "b.jpg", "c.jpg"]);
    assert_eq!(
        book.marked_page(&mark("1", "c.jpg", 0, 0).position),
        Some(2)
    );
    assert_eq!(
        book.marked_page(&mark("2", "gone.jpg", 1, 0).position),
        Some(1)
    );
    assert_eq!(
        book.marked_page(&mark("3", "gone.jpg", 3, 0).position),
        None
    );
}

#[test]
fn the_bookmarks_keep_page_order_and_a_mark_without_a_page_comes_last() {
    let mut book = comic(&["a.jpg", "b.jpg", "c.jpg"]);
    book.set_bookmarks(vec![
        mark("gone", "gone.jpg", 9, 0),
        mark("late", "b.jpg", 1, 20),
        mark("c", "c.jpg", 2, 5),
        mark("early", "b.jpg", 1, 10),
    ]);
    book.add_bookmark(mark("a", "a.jpg", 0, 30));
    let ids: Vec<&str> = book.bookmarks.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["a", "early", "late", "c", "gone"]);
}

#[test]
fn a_spread_shows_the_bookmarks_of_its_pages() {
    let mut book = comic(&["a.jpg", "b.jpg", "c.jpg", "d.jpg"]);
    book.set_bookmarks(vec![
        mark("b", "b.jpg", 1, 0),
        mark("c", "c.jpg", 2, 0),
        mark("d", "d.jpg", 3, 0),
        mark("gone", "gone.jpg", 9, 0),
    ]);
    let spread = Spread { first: 1, last: 2 };
    let ids: Vec<&str> = book.bookmarks_on(spread).map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["b", "c"]);
}

#[test]
fn the_progress_counts_the_pages_before_and_the_last_page_is_all() {
    assert_eq!(comic_percent(0, 24), Some(0.0));
    assert_eq!(comic_percent(6, 24), Some(25.0));
    assert_eq!(comic_percent(23, 24), Some(100.0));
    assert_eq!(comic_percent(0, 0), None);
}

#[test]
fn the_place_is_the_stored_page_unless_the_progress_moved() {
    let book = comic(&["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"]);
    let at = book.position_of(4);
    // The progress of the stored page: the stored page.
    assert_eq!(place_page(&book.pages, Some(&at), Some(40.0)), 4);
    // Back on the cover: 0 % is the cover, not a progress that moved.
    let cover = book.position_of(0);
    assert_eq!(place_page(&book.pages, Some(&cover), Some(0.0)), 0);
    // A sync moved the progress: its page.
    assert_eq!(place_page(&book.pages, Some(&at), Some(75.0)), 7);
    // "Set" 0 % in the Details tab: the cover.
    assert_eq!(place_page(&book.pages, Some(&at), Some(0.0)), 0);
    assert_eq!(place_page(&book.pages, None, Some(100.0)), 9);
    assert_eq!(place_page(&book.pages, None, None), 0);
}

fn sized(n: usize, wide: &[usize]) -> Vec<ComicPage> {
    (0..n)
        .map(|i| ComicPage {
            name: format!("p{i}"),
            width: 10,
            height: 15,
            spread: wide.contains(&i),
        })
        .collect()
}

#[test]
fn the_cover_and_a_spread_show_alone_and_the_other_pages_in_pairs() {
    let pairs = |s: Vec<Spread>| -> Vec<(usize, usize)> {
        s.iter().map(|s| (s.first + 1, s.last + 1)).collect()
    };
    assert_eq!(
        pairs(spreads(&sized(6, &[]), true)),
        [(1, 1), (2, 3), (4, 5), (6, 6)]
    );
    assert_eq!(
        pairs(spreads(&sized(8, &[4]), true)),
        [(1, 1), (2, 3), (4, 4), (5, 5), (6, 7), (8, 8)]
    );
    assert_eq!(
        pairs(spreads(&sized(3, &[]), false)),
        [(1, 1), (2, 2), (3, 3)]
    );
    let s = spreads(&sized(8, &[4]), true);
    assert_eq!(spread_of(&s, 6), 4);
    assert_eq!(spread_of(&s, 99), 5);
}

#[test]
fn the_track_of_a_manga_counts_from_the_right() {
    assert_eq!(page_at_share(0.25, 24, ReadingDirection::LeftToRight), 6);
    assert_eq!(page_at_share(0.75, 24, ReadingDirection::RightToLeft), 6);
    assert_eq!(page_at_share(1.0, 24, ReadingDirection::LeftToRight), 23);
}

#[test]
fn a_book_with_a_comic_archive_is_a_comic() {
    assert_eq!(BookKind::of(&[Format::Cbz]), BookKind::Comic);
    assert_eq!(BookKind::of(&[Format::Epub, Format::Cb7]), BookKind::Comic);
    assert_eq!(BookKind::of(&[Format::Pdf]), BookKind::Ebook);
    assert_eq!(BookKind::Comic.label(), "Comics");
}

#[test]
fn a_page_without_a_size_is_corrupt() {
    let page = ComicPage {
        name: "Issue 1/p07.jpg".into(),
        ..ComicPage::default()
    };
    assert!(page.is_corrupt());
    assert_eq!(page.file_name(), "p07.jpg");
}
