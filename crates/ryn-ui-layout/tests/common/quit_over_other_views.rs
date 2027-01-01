use super::quit_while_importing::{importing, open_with_jobs};
use super::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_ui::LibraryWindow;

pub type Opened<'a> = (Entity<LibraryWindow>, &'a mut VisualTestContext);

pub fn open_importing(cx: &mut TestAppContext, fake: Fake) -> Opened<'_> {
    let (view, vcx, jobs) = open_with_jobs(cx, fake);
    importing(&view, vcx, &jobs);
    (view, vcx)
}

pub fn open_first_book(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(view, vcx, |v, window, cx| v.open_reader(window, cx));
}

pub fn shelf_with_a_book_to_read() -> Fake {
    let chapter = chapter(PROSE, 4, vec![]);
    let mut fake = victorian_shelf();
    fake.reader = Some((reader_book("Middlemarch", &chapter, 3), chapter));
    fake
}

pub fn in_a_book(cx: &mut TestAppContext) -> Opened<'_> {
    let (view, vcx) = open_importing(cx, shelf_with_a_book_to_read());
    open_first_book(&view, vcx);
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()), "the book");
    (view, vcx)
}

pub fn shelf_with_a_comic() -> Fake {
    let mut book = row(1, "The Lantern Keeper", &["Mira Okafor"]);
    book.formats = vec![Format::Cbz];
    let mut fake = Fake::new(vec![detail(book)]);
    fake.comic = Some(ComicBook {
        book: BookId(1),
        title: "The Lantern Keeper".into(),
        pages: (1..=4)
            .map(|n| ComicPage {
                name: format!("p{n}.jpg"),
                width: 1000,
                height: 1500,
                spread: false,
            })
            .collect(),
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: None,
        bookmarks: Vec::new(),
    });
    fake
}

pub fn in_a_comic(cx: &mut TestAppContext) -> Opened<'_> {
    let (view, vcx) = open_importing(cx, shelf_with_a_comic());
    open_first_book(&view, vcx);
    assert!(view.read_with(vcx, |v, _| v.comic.is_some()), "the comic");
    (view, vcx)
}

pub fn in_the_3d_library(cx: &mut TestAppContext) -> Opened<'_> {
    let (view, vcx) = open_importing(cx, fake_3d());
    update(&view, vcx, |v, window, cx| v.enter_library_3d(window, cx));
    assert!(view.read_with(vcx, |v, _| v.library3d.is_some()), "3D");
    (view, vcx)
}

pub fn in_the_story(cx: &mut TestAppContext) -> Opened<'_> {
    let mut fake = victorian_shelf();
    fake.review = Some(herbert_review());
    let (view, vcx) = open_importing(cx, fake);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    assert!(story_shows(&view, vcx), "the story");
    (view, vcx)
}

pub fn story_shows(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    view.read_with(vcx, |v, _| v.state.stats.story.is_some())
}
