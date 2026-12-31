use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::{PageTurn, ReaderBook, ReaderSettings, ReadingView, RenderChapter};
use ryn_fixtures::books::{BookSpec, cover_jpeg, epub};
use ryn_ui::LibraryWindow;

pub(crate) const PLATE: &str = "<div><img src=\"../images/plate.jpg\" alt=\"\"/></div>";
pub(crate) const EMPTY_LINE: &str = "<p>&#160;</p>";
/// It fills the width of the page, so in a low window it is taller than the view.
const TALL_PLATE: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" \
    xmlns:xlink=\"http://www.w3.org/1999/xlink\" viewBox=\"0 0 600 800\">\
    <image width=\"600\" height=\"800\" xlink:href=\"../images/plate.jpg\"/></svg>";

const LOW: (f32, f32) = (520., 420.);

pub(crate) type Window<'a> = (Entity<LibraryWindow>, &'a mut VisualTestContext);

/// The places come from a real book file, not from the test.
fn book_that_ends_with(prose: usize, body: &str) -> (ReaderBook, RenderChapter) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("plates.epub");
    let mut spec = BookSpec::new("Plates", "Wren Aldous");
    spec.chapters = vec![vec![PROSE.to_owned(); prose]];
    spec.images = vec![(
        "plate.jpg".to_owned(),
        cover_jpeg([200, 30, 30], [30, 30, 200]),
    )];
    spec.blocks = vec![(0, prose, body.to_owned())];
    std::fs::write(&path, epub(&spec)).unwrap();
    let doc = ryn_reader::ReaderDoc::open(&path, &dir.path().join("images")).unwrap();
    let chapter = doc.chapter(0).unwrap();
    let mut book = reader_book("Plates", &chapter, 1);
    book.chapter_lengths = doc.chapter_lengths();
    (book, chapter)
}

fn open<'a>(
    cx: &'a mut TestAppContext,
    body: &str,
    view: ReadingView,
    size: (f32, f32),
) -> Window<'a> {
    let fake = Fake::new(vec![detail(row(1, "Plates", &["Wren Aldous"]))]);
    open_book(cx, fake, (3, body), view, size)
}

/// A chapter of `prose` paragraphs, then `body`.
pub(crate) fn open_book<'a>(
    cx: &'a mut TestAppContext,
    mut fake: Fake,
    (prose, body): (usize, &str),
    view: ReadingView,
    (width, height): (f32, f32),
) -> Window<'a> {
    let (book, chapter) = book_that_ends_with(prose, body);
    fake.reader_settings = ReaderSettings {
        view,
        page_turn: PageTurn::None,
        ..ReaderSettings::default()
    };
    let (view, vcx) = open_reader(cx, fake, book, chapter, width, height);
    settle(vcx);
    (view, vcx)
}

fn percent_and_end((view, vcx): &mut Window) -> (u64, bool) {
    read_reader(view, vcx, |r| (r.percent(), r.at_last_spread()))
}

fn go_on((view, vcx): &mut Window) {
    update_reader(view, vcx, |r, _, cx| {
        if r.model.scrolls() {
            r.scroll_by(60.0, cx);
        } else {
            r.next_page(cx);
        }
    });
    settle(vcx);
}

fn is_finished_only_at_its_end(body: &str, view: ReadingView) {
    let cx = &mut TestAppContext::single();
    let mut window = open(cx, body, view, LOW);
    let mut moves = 0;
    loop {
        let (percent, at_end) = percent_and_end(&mut window);
        assert_eq!(
            percent == 100,
            at_end,
            "{view:?}: {percent} % after {moves}"
        );
        if at_end {
            break;
        }
        go_on(&mut window);
        moves += 1;
        assert!(moves < 100, "{view:?}: no end");
    }
    assert!(moves > 3, "{view:?}: a precondition");
}

#[test]
fn a_book_of_pages_is_finished_only_at_its_last_picture() {
    is_finished_only_at_its_end(&PLATE.repeat(3), ReadingView::Pages);
}

#[test]
fn a_book_that_scrolls_is_finished_only_at_the_bottom_of_a_tall_last_picture() {
    is_finished_only_at_its_end(TALL_PLATE, ReadingView::Scroll);
}

/// The percents after the key, in windows of two sizes.
fn percents_after_the_end_key(body: &str, view: ReadingView) -> [u64; 2] {
    let cx = &mut TestAppContext::single();
    let mut window = open(cx, body, view, LOW);
    [LOW, (700., 600.)].map(|(width, height)| {
        window.1.simulate_resize(size(px(width), px(height)));
        settle(window.1);
        press(window.1, "end");
        settle(window.1);
        let (percent, at_end) = percent_and_end(&mut window);
        assert!(at_end, "{view:?} {width}x{height}: {percent} %");
        press(window.1, "home");
        settle(window.1);
        assert!(!percent_and_end(&mut window).1, "the start");
        percent
    })
}

#[test]
fn the_end_key_shows_the_last_of_the_empty_pages_after_a_picture() {
    let body = format!("{PLATE}{}", EMPTY_LINE.repeat(80));
    percents_after_the_end_key(&body, ReadingView::Pages);
}

#[test]
fn the_end_key_shows_the_bottom_of_a_tall_last_picture_and_does_not_finish_the_book() {
    let percents = percents_after_the_end_key(TALL_PLATE, ReadingView::Scroll);
    assert!(
        percents.iter().all(|percent| *percent < 100),
        "{percents:?}"
    );
}
