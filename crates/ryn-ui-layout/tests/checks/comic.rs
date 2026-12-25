use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::comic::layout::Fit;
use ryn_view::reader::bookmarks::{RIBBON_HEIGHT, RIBBON_RIGHT, RIBBON_WIDTH};
use ryn_view::reader::geometry::{COMIC_FOOTER_HEIGHT, TOOLBAR_HEIGHT};

pub fn comic_detail() -> BookDetail {
    let mut row = row(1, "The Lantern Keeper", &["Mira Okafor"]);
    row.formats = vec![Format::Cbz];
    let mut detail = detail(row);
    detail.page_count = Some(10);
    detail
}

pub fn comic(direction: ReadingDirection) -> ComicBook {
    let pages = (1..=10)
        .map(|n| ComicPage {
            name: format!("p{n:02}.jpg"),
            width: if n == 6 { 2000 } else { 1000 },
            height: if n == 3 { 0 } else { 1500 },
            spread: n == 6,
        })
        .map(|mut p| {
            if p.height == 0 {
                p.width = 0;
            }
            p
        })
        .collect();
    ComicBook {
        book: BookId(1),
        title: "The Lantern Keeper #1".into(),
        pages,
        direction,
        position: None,
        series: Some(SeriesRef {
            name: "The Lantern Keeper".into(),
            index: 1.0,
        }),
        bookmarks: Vec::new(),
    }
}

fn open_comic(
    cx: &mut TestAppContext,
    comic: ComicBook,
    width: f32,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Fake) {
    let mut fake = Fake::new(vec![comic_detail()]);
    fake.comic = Some(comic);
    let positions = fake.positions.clone();
    let (view, vcx) = open(cx, fake, Appearance::default(), width, 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    assert!(
        view.read_with(vcx, |v, _| v.comic.is_some()),
        "the page reader opens"
    );
    settle(vcx);
    let mut probe = Fake::new(vec![]);
    probe.positions = positions;
    (view, vcx, probe)
}

fn update_comic<R>(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    f: impl FnOnce(
        &mut ryn_ui::comic::ComicView,
        &mut gpui::Window,
        &mut gpui::Context<ryn_ui::comic::ComicView>,
    ) -> R,
) -> R {
    let comic = view.read_with(vcx, |v, _| v.comic.clone().expect("the comic is open"));
    let r = comic.update_in(vcx, f);
    settle(vcx);
    r
}

fn drawn(vcx: &mut VisualTestContext, page: usize) -> Option<gpui::Bounds<gpui::Pixels>> {
    let name: &'static str = Box::leak(format!("comic-page-{page}").into_boxed_str());
    vcx.debug_bounds(name)
}

#[gpui::test]
fn the_cover_shows_alone_then_two_pages_touch_at_the_spine(cx: &mut TestAppContext) {
    let (view, vcx, _) = open_comic(cx, comic(ReadingDirection::LeftToRight), 1280.);
    let cover = drawn(vcx, 0).expect("the cover shows");
    assert!(drawn(vcx, 1).is_none());
    let area = 800. - TOOLBAR_HEIGHT - COMIC_FOOTER_HEIGHT;
    assert!((f(cover.size.height) - (area - 32.)).abs() < 1.0);
    update_comic(&view, vcx, |c, _, cx| c.next_page(cx));
    let (left, right) = (drawn(vcx, 1).unwrap(), drawn(vcx, 2).unwrap());
    assert!((f(left.origin.x + left.size.width) - f(right.origin.x)).abs() < 0.5);
    assert_eq!(left.origin.y, right.origin.y);
    let placeholder = bounds(vcx, "comic-placeholder");
    assert!(right.contains(&placeholder.center()));
    let message = bounds(vcx, "comic-placeholder-text");
    let name = bounds(vcx, "comic-placeholder-name");
    assert_eq!(f(message.size.height), 20., "{message:?}");
    assert_eq!(
        f(name.top()) - f(message.bottom()),
        4.,
        "{message:?} {name:?}"
    );
    assert_eq!(
        update_comic(&view, vcx, |c, w, _| c.spread(f(w.viewport_size().width))),
        Some(ryn_view::comic::layout::Spread { first: 1, last: 2 })
    );
}

#[gpui::test]
fn each_swipe_of_a_touchpad_without_phases_turns_the_comic(cx: &mut TestAppContext) {
    let (view, vcx, _) = open_comic(cx, comic(ReadingDirection::LeftToRight), 1280.);
    for first in [1, 3] {
        for _ in 0..4 {
            swipe(vcx, -40.);
        }
        let spread = update_comic(&view, vcx, |c, w, _| c.spread(f(w.viewport_size().width)));
        assert_eq!(spread.map(|s| s.first), Some(first));
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
    }
}

#[gpui::test]
fn the_shade_of_the_fold_fades_on_each_side_of_the_spine(cx: &mut TestAppContext) {
    let (view, vcx, _) = open_comic(cx, comic(ReadingDirection::LeftToRight), 1280.);
    update_comic(&view, vcx, |c, _, cx| c.next_page(cx));
    let fold = drawn(vcx, 2).expect("the right page shows").left();
    let left = bounds(vcx, "comic-spine-left");
    let right = bounds(vcx, "comic-spine-right");
    assert!(
        (f(left.right()) - f(fold)).abs() < 0.01,
        "{left:?} {fold:?}"
    );
    assert!(
        (f(right.left()) - f(fold)).abs() < 0.01,
        "{right:?} {fold:?}"
    );
    assert_eq!((f(left.size.width), f(right.size.width)), (16., 16.));
}

#[gpui::test]
fn a_wide_page_shows_alone_and_the_last_page_is_the_end(cx: &mut TestAppContext) {
    let (view, vcx, probe) = open_comic(cx, comic(ReadingDirection::LeftToRight), 1280.);
    for _ in 0..3 {
        update_comic(&view, vcx, |c, _, cx| c.next_page(cx));
    }
    let wide = drawn(vcx, 5).expect("the spread shows");
    assert_eq!(
        update_comic(&view, vcx, |c, w, _| c.spread(f(w.viewport_size().width))),
        Some(ryn_view::comic::layout::Spread { first: 5, last: 5 })
    );
    assert!((f(wide.size.width) - f(wide.size.height) * 4. / 3.).abs() < 1.0);
    assert!(f(wide.size.width) > 800.);
    let stored = probe.positions.lock().unwrap().last().cloned().unwrap();
    assert_eq!((stored.chapter.as_str(), stored.offset), ("p06.jpg", 5));
    for _ in 0..10 {
        update_comic(&view, vcx, |c, _, cx| c.next_page(cx));
    }
    assert_eq!(update_comic(&view, vcx, |c, _, _| c.percent()), 100.0);
}

#[gpui::test]
fn a_manga_shows_the_earlier_page_at_the_right_and_the_left_arrow_goes_on(cx: &mut TestAppContext) {
    let (_view, vcx, _) = open_comic(cx, comic(ReadingDirection::RightToLeft), 1280.);
    assert!(
        vcx.debug_bounds("comic-direction").is_some(),
        "the pill shows"
    );
    vcx.simulate_keystrokes("left");
    settle(vcx);
    let (earlier, later) = (drawn(vcx, 1).unwrap(), drawn(vcx, 2).unwrap());
    assert!(earlier.origin.x > later.origin.x);
    vcx.simulate_keystrokes("right");
    settle(vcx);
    assert!(drawn(vcx, 0).is_some());
    let next = bounds(vcx, "comic-next");
    assert!(f(next.origin.x) < 640.);
}

#[gpui::test]
fn a_narrow_window_and_fit_width_show_one_page(cx: &mut TestAppContext) {
    let (view, vcx, _) = open_comic(cx, comic(ReadingDirection::LeftToRight), 900.);
    update_comic(&view, vcx, |c, _, cx| c.next_page(cx));
    assert!(drawn(vcx, 1).is_some());
    assert_eq!(
        update_comic(&view, vcx, |c, w, _| c.spread(f(w.viewport_size().width))),
        Some(ryn_view::comic::layout::Spread { first: 1, last: 1 })
    );
    let next = bounds(vcx, "comic-next");
    assert_eq!(f(next.origin.x), 900. - 16. - 40.);
    assert_eq!(f(bounds(vcx, "comic-previous").origin.x), 16.);
    let (view, vcx, _) = open_comic(cx, comic(ReadingDirection::LeftToRight), 800.);
    update_comic(&view, vcx, |c, _, cx| c.next_page(cx));
    assert!(drawn(vcx, 1).is_some());
    assert!(
        vcx.debug_bounds("comic-next").is_none(),
        "no turn buttons under the width of the turn buttons"
    );
    let (view, vcx, _) = open_comic(cx, comic(ReadingDirection::LeftToRight), 1280.);
    update_comic(&view, vcx, |c, _, cx| {
        c.next_page(cx);
        c.set_fit(Fit::Width, cx)
    });
    let page = drawn(vcx, 2).expect("the place shows");
    assert_eq!(
        update_comic(&view, vcx, |c, w, _| c.spread(f(w.viewport_size().width))),
        Some(ryn_view::comic::layout::Spread { first: 2, last: 2 })
    );
    assert!((f(page.size.width) - (1280. - 144.)).abs() < 1.0);
    assert!(
        vcx.debug_bounds("comic-scroll-y").is_some(),
        "the page scrolls"
    );
    update_comic(&view, vcx, |c, _, cx| c.set_zoom(1.5, cx));
    assert!(vcx.debug_bounds("comic-zoom").is_some());
    assert_eq!(
        update_comic(&view, vcx, |c, _, cx| {
            c.set_zoom(1.0, cx);
            c.state.zoom
        }),
        1.0
    );
}

#[gpui::test]
fn the_stored_place_is_the_last_page_that_shows_when_one_page_becomes_two(cx: &mut TestAppContext) {
    let mut nine = plain_comic(ReadingDirection::LeftToRight);
    nine.pages.truncate(9);
    nine.position = Some(nine.position_of(7));
    let last = nine.position_of(8);
    let place = |view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, probe: &Fake| {
        (
            read_comic(view, vcx, |c| (c.spread_place(), c.percent())),
            probe.positions.lock().unwrap().last().cloned(),
        )
    };

    let (view, vcx, probe) = open_comic(cx, nine.clone(), 1280.);
    assert!(drawn(vcx, 7).is_some() && drawn(vcx, 8).is_some());
    assert_eq!(
        place(&view, vcx, &probe),
        ((8, 100.0), Some(last.clone())),
        "a wide window at the open"
    );

    let (view, vcx, probe) = open_comic(cx, nine.clone(), 900.);
    assert!(drawn(vcx, 7).is_some() && drawn(vcx, 8).is_none());
    assert_eq!(place(&view, vcx, &probe), ((7, 77.0), None));
    vcx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
    settle(vcx);
    assert!(drawn(vcx, 8).is_some());
    assert_eq!(
        place(&view, vcx, &probe),
        ((8, 100.0), Some(last.clone())),
        "a wider window"
    );

    nine.position = Some(nine.position_of(6));
    let (view, vcx, probe) = open_comic(cx, nine, 1280.);
    update_comic(&view, vcx, |c, _, cx| c.set_fit(Fit::Width, cx));
    update_comic(&view, vcx, |c, _, cx| c.next_page(cx));
    assert_eq!(place(&view, vcx, &probe).0, (7, 77.0));
    update_comic(&view, vcx, |c, _, cx| c.set_fit(Fit::Page, cx));
    assert_eq!(
        place(&view, vcx, &probe),
        ((8, 100.0), Some(last)),
        "the fit of the page"
    );
}

#[gpui::test]
fn a_page_that_failed_extracts_again_when_the_spread_changes(cx: &mut TestAppContext) {
    let mut fake = Fake::new(vec![comic_detail()]);
    fake.comic = Some(comic(ReadingDirection::LeftToRight));
    fake.page_failures.lock().unwrap().insert(1, 1);
    let calls = fake.page_calls.clone();
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    settle(vcx);
    assert!(update_comic(&view, vcx, |c, _, _| c.page_failed(1)));
    update_comic(&view, vcx, |_, _, cx| cx.notify());
    assert_eq!(calls.lock().unwrap().get(&1), Some(&1));
    update_comic(&view, vcx, |c, _, cx| c.next_page(cx));
    assert!(!update_comic(&view, vcx, |c, _, _| c.page_failed(1)));
    assert_eq!(calls.lock().unwrap().get(&1), Some(&2));
}

fn mark(comic: &ComicBook, id: &str, page: usize) -> Bookmark {
    Bookmark {
        id: id.into(),
        position: comic.position_of(page),
        title: None,
        text: String::new(),
        created: Timestamp::now(),
    }
}

fn open_marked<'a>(
    cx: &'a mut TestAppContext,
    pages: &[usize],
    at: usize,
    direction: ReadingDirection,
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
    let mut book = comic(direction);
    book.position = Some(book.position_of(at));
    let marks = pages
        .iter()
        .map(|page| mark(&book, &format!("m{page}"), *page))
        .collect();
    book.set_bookmarks(marks);
    let (view, vcx, _) = open_comic(cx, book, 1280.);
    (view, vcx)
}

fn read_comic<R>(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    f: impl FnOnce(&ryn_ui::comic::ComicView) -> R,
) -> R {
    let comic = view.read_with(vcx, |v, _| v.comic.clone().expect("the comic is open"));
    comic.read_with(vcx, |c, _| f(c))
}

fn marked_pages(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<u32> {
    read_comic(view, vcx, |c| {
        c.state
            .comic
            .bookmarks
            .iter()
            .map(|b| b.position.offset)
            .collect()
    })
}

fn list_open(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    read_comic(view, vcx, |c| c.bookmarks_open())
}

fn ribbon(vcx: &mut VisualTestContext, page: usize) -> Option<gpui::Bounds<gpui::Pixels>> {
    let name: &'static str = Box::leak(format!("comic-ribbon-{page}").into_boxed_str());
    vcx.debug_bounds(name)
}

#[gpui::test]
fn the_bookmark_button_ends_the_top_bar_after_the_list_button(cx: &mut TestAppContext) {
    let (_, vcx, _) = open_comic(cx, comic(ReadingDirection::LeftToRight), 1280.);
    let (fit, list, button) = (
        bounds(vcx, "comic-fit-width"),
        bounds(vcx, "comic-bookmarks"),
        bounds(vcx, "comic-bookmark"),
    );
    assert!(f(fit.origin.x + fit.size.width) <= f(list.origin.x));
    assert!(f(list.origin.x + list.size.width) <= f(button.origin.x));
    assert_eq!(f(button.size.width), 32.);
}

#[gpui::test]
fn the_button_marks_the_page_and_removes_the_bookmark(cx: &mut TestAppContext) {
    let (view, vcx, _) = open_comic(cx, comic(ReadingDirection::LeftToRight), 1280.);
    assert!(ribbon(vcx, 0).is_none());
    click_on(vcx, "comic-bookmark");
    assert_eq!(marked_pages(&view, vcx), [0]);
    let (page, mark) = (drawn(vcx, 0).unwrap(), ribbon(vcx, 0).expect("the ribbon"));
    assert_eq!(f(mark.size.width), RIBBON_WIDTH);
    assert_eq!(f(mark.size.height), RIBBON_HEIGHT);
    assert_eq!(mark.origin.y, page.origin.y);
    let right = f(page.origin.x + page.size.width) - f(mark.origin.x + mark.size.width);
    assert!((right - RIBBON_RIGHT).abs() < 1.0, "{right}");
    click_on(vcx, "comic-bookmark");
    assert!(marked_pages(&view, vcx).is_empty());
    assert!(read_comic(&view, vcx, |c| c.shown_bookmarks()).is_empty());
}

#[gpui::test]
fn command_d_marks_the_page_and_removes_the_bookmark(cx: &mut TestAppContext) {
    let (view, vcx, _) = open_comic(cx, comic(ReadingDirection::LeftToRight), 1280.);
    vcx.simulate_keystrokes(&shortcut("cmd-d"));
    settle(vcx);
    assert_eq!(marked_pages(&view, vcx), [0]);
    vcx.simulate_keystrokes(&shortcut("cmd-d"));
    settle(vcx);
    assert!(marked_pages(&view, vcx).is_empty());
}

#[gpui::test]
fn a_spread_marks_its_first_page_in_reading_order(cx: &mut TestAppContext) {
    for direction in [ReadingDirection::LeftToRight, ReadingDirection::RightToLeft] {
        let (view, vcx) = open_marked(cx, &[], 7, direction);
        assert_eq!(
            update_comic(&view, vcx, |c, w, _| c.spread(f(w.viewport_size().width))),
            Some(ryn_view::comic::layout::Spread { first: 6, last: 7 })
        );
        click_on(vcx, "comic-bookmark");
        assert_eq!(marked_pages(&view, vcx), [6]);
        let (page, mark) = (drawn(vcx, 6).unwrap(), ribbon(vcx, 6).expect("the ribbon"));
        assert!(page.contains(&mark.center()));
        let other = drawn(vcx, 7).unwrap();
        let first_is_left = page.origin.x < other.origin.x;
        assert_eq!(first_is_left, direction == ReadingDirection::LeftToRight);
        assert_eq!(read_comic(&view, vcx, |c| c.spread_place()), 7);
    }
}

#[gpui::test]
fn the_button_removes_every_bookmark_of_the_spread(cx: &mut TestAppContext) {
    let (view, vcx) = open_marked(cx, &[1, 7, 8], 7, ReadingDirection::LeftToRight);
    update_comic(&view, vcx, |c, _, cx| c.previous_page(cx));
    update_comic(&view, vcx, |c, _, cx| c.next_page(cx));
    assert_eq!(read_comic(&view, vcx, |c| c.shown_bookmarks()), ["m7"]);
    assert!(ribbon(vcx, 7).is_some());
    click_on(vcx, "comic-bookmark");
    assert_eq!(marked_pages(&view, vcx), [1, 8]);
}

#[gpui::test]
fn the_list_shows_the_rows_in_page_order_and_a_click_goes_there(cx: &mut TestAppContext) {
    let (view, vcx) = open_marked(cx, &[8, 1, 4], 4, ReadingDirection::LeftToRight);
    assert!(!list_open(&view, vcx));
    click_on(vcx, "comic-bookmarks");
    let panel = bounds(vcx, "comic-bookmark-panel");
    assert_eq!(f(panel.size.width), 320.);
    assert_eq!(f(panel.origin.x), 0.);
    let rows: Vec<_> = (0..3)
        .map(|i| {
            let name: &'static str = Box::leak(format!("comic-bookmark-row {i}").into_boxed_str());
            bounds(vcx, name)
        })
        .collect();
    assert!(rows[0].origin.y < rows[1].origin.y && rows[1].origin.y < rows[2].origin.y);
    assert_eq!(rows[0].size.height, rows[1].size.height);
    assert!(drawn(vcx, 4).is_some());
    click_on(vcx, "comic-bookmark-row 2");
    assert!(!list_open(&view, vcx));
    assert!(drawn(vcx, 8).is_some());
    assert_eq!(read_comic(&view, vcx, |c| c.spread_place()), 9);
}

#[gpui::test]
fn each_row_has_its_remove_button_at_all_times(cx: &mut TestAppContext) {
    let (view, vcx) = open_marked(cx, &[1, 4], 4, ReadingDirection::LeftToRight);
    click_on(vcx, "comic-bookmarks");
    for n in 0..2 {
        let row: &'static str = Box::leak(format!("comic-bookmark-row {n}").into_boxed_str());
        let remove: &'static str = Box::leak(format!("comic-bookmark-remove {n}").into_boxed_str());
        let (row, remove) = (bounds(vcx, row), bounds(vcx, remove));
        assert!(
            remove.left() > row.left()
                && remove.right() <= row.right()
                && remove.top() > row.top()
                && remove.bottom() <= row.bottom(),
            "the × {remove:?} is inside its row {row:?}"
        );
    }
    click_on(vcx, "comic-bookmark-remove 0");
    assert_eq!(marked_pages(&view, vcx), [4]);
    assert!(list_open(&view, vcx), "the list stays open");
}

#[gpui::test]
fn a_double_click_on_the_remove_of_a_bookmark_removes_only_that_one(cx: &mut TestAppContext) {
    let (view, vcx) = open_marked(cx, &[1, 4, 7], 4, ReadingDirection::LeftToRight);
    click_on(vcx, "comic-bookmarks");
    let at = bounds(vcx, "comic-bookmark-remove 0").center();
    double_click_at(vcx, at);
    assert_eq!(marked_pages(&view, vcx), [4, 7]);
    assert!(list_open(&view, vcx), "the list stays open");
}

#[gpui::test]
fn the_empty_list_says_how_to_mark_a_page(cx: &mut TestAppContext) {
    let (view, vcx, _) = open_comic(cx, comic(ReadingDirection::LeftToRight), 1280.);
    click_on(vcx, "comic-bookmarks");
    assert!(vcx.debug_bounds("bookmark-none").is_some());
    click_on(vcx, "comic-bookmarks-close");
    assert!(!list_open(&view, vcx));
}

#[gpui::test]
fn esc_closes_the_list_before_the_comic(cx: &mut TestAppContext) {
    let (view, vcx, _) = open_comic(cx, comic(ReadingDirection::LeftToRight), 1280.);
    click_on(vcx, "comic-bookmarks");
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert!(!list_open(&view, vcx));
    assert!(view.read_with(vcx, |v, _| v.comic.is_some()));
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.comic.is_none()));
}

#[gpui::test]
fn the_back_button_closes_the_comic_with_the_list_open(cx: &mut TestAppContext) {
    let (view, vcx, _) = open_comic(cx, comic(ReadingDirection::LeftToRight), 1280.);
    click_on(vcx, "comic-bookmarks");
    click_on(vcx, "comic-close");
    assert!(view.read_with(vcx, |v, _| v.comic.is_none()));
}

#[gpui::test]
fn private_reading_shows_the_bookmarks_and_changes_nothing(cx: &mut TestAppContext) {
    let (view, vcx) = open_marked(cx, &[1, 4], 4, ReadingDirection::LeftToRight);
    update_comic(&view, vcx, |c, _, cx| {
        c.state.private = true;
        cx.notify();
    });
    assert!(ribbon(vcx, 4).is_some());
    click_on(vcx, "comic-bookmark");
    vcx.simulate_keystrokes(&shortcut("cmd-d"));
    settle(vcx);
    assert_eq!(marked_pages(&view, vcx), [1, 4]);
    click_on(vcx, "comic-bookmarks");
    let row = bounds(vcx, "comic-bookmark-row 0");
    vcx.simulate_mouse_move(row.center(), None, gpui::Modifiers::none());
    settle(vcx);
    assert!(vcx.debug_bounds("comic-bookmark-remove 0").is_none());
    click_on(vcx, "comic-bookmark-row 0");
    assert!(drawn(vcx, 1).is_some());
}

#[gpui::test]
fn a_bookmark_without_a_page_goes_nowhere_and_can_go(cx: &mut TestAppContext) {
    let mut book = comic(ReadingDirection::LeftToRight);
    book.position = Some(book.position_of(4));
    let gone = Bookmark {
        position: ReadingPosition {
            chapter: "gone.jpg".into(),
            offset: 99,
        },
        ..mark(&book, "gone", 0)
    };
    book.set_bookmarks(vec![gone]);
    let (view, vcx, _) = open_comic(cx, book, 1280.);
    click_on(vcx, "comic-bookmarks");
    click_on(vcx, "comic-bookmark-row 0");
    assert!(list_open(&view, vcx));
    assert!(drawn(vcx, 4).is_some());
    let row = bounds(vcx, "comic-bookmark-row 0");
    vcx.simulate_mouse_move(row.center(), None, gpui::Modifiers::none());
    settle(vcx);
    click_on(vcx, "comic-bookmark-remove 0");
    assert!(marked_pages(&view, vcx).is_empty());
}

#[test]
fn with_the_caption_buttons_of_windows_the_chip_of_a_comic_file_stays_clear_of_the_add_button() {
    for width in [960., 1100., 1216., 1280., 1600., 1920.] {
        let mut cx = TestAppContext::single();
        cx.update(ryn_ui::chrome::simulate_windows);
        let vcx = open_comic_file(&mut cx, width);
        let add = bounds(vcx, "reader-add");
        if let Some(chip) = vcx.debug_bounds("reader-not-in-library") {
            assert!(
                f(chip.right()) + 8. <= f(add.left()),
                "at {width} px: {chip:?} and {add:?}"
            );
        }
        if width >= 1920. {
            assert!(
                vcx.debug_bounds("reader-not-in-library").is_some(),
                "at {width} px the chip shows"
            );
        }
    }
}

fn open_comic_file(cx: &mut TestAppContext, width: f32) -> &mut VisualTestContext {
    let mut fake = Fake::new(vec![comic_detail()]);
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(7),
        copy: "/cache/opened-files/1/The Lantern Keeper.cbz".into(),
        content: FileContent::Comic(ComicBook {
            book: BookId(0),
            ..comic(ReadingDirection::LeftToRight)
        }),
    }))));
    fake.libraries = vec![library("home", "Home library")];
    fake.comic = Some(comic(ReadingDirection::LeftToRight));
    let (view, vcx) = open(cx, fake, Appearance::default(), width, 800.);
    update(&view, vcx, |v, _, cx| {
        v.open_book_files(vec!["/Downloads/The Lantern Keeper.cbz".into()], cx)
    });
    settle(vcx);
    update_comic(&view, vcx, |_, _, cx| cx.notify());
    settle(vcx);
    vcx
}

#[gpui::test]
#[cfg_attr(
    windows,
    ignore = "Windows always has its caption buttons at the end of the bar"
)]
fn the_chip_of_a_comic_file_stays_clear_of_the_add_button(cx: &mut TestAppContext) {
    let mut fake = Fake::new(vec![comic_detail()]);
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(7),
        copy: "/cache/opened-files/1/The Lantern Keeper.cbz".into(),
        content: FileContent::Comic(ComicBook {
            book: BookId(0),
            ..comic(ReadingDirection::LeftToRight)
        }),
    }))));
    fake.libraries = vec![library("home", "Home library")];
    fake.comic = Some(comic(ReadingDirection::LeftToRight));
    let (view, vcx) = open(cx, fake, Appearance::default(), 960., 800.);
    update(&view, vcx, |v, _, cx| {
        v.open_book_files(vec!["/Downloads/The Lantern Keeper.cbz".into()], cx)
    });
    settle(vcx);
    update_comic(&view, vcx, |_, _, cx| cx.notify());
    settle(vcx);
    let title = bounds(vcx, "reader-file-title");
    let add = bounds(vcx, "reader-add");
    assert!(
        f(title.right()) + 8. <= f(add.left()),
        "{title:?} and {add:?}"
    );
    if let Some(chip) = vcx.debug_bounds("reader-not-in-library") {
        assert!(
            f(chip.right()) + 8. <= f(add.left()),
            "{chip:?} and {add:?}"
        );
    }
}

#[gpui::test]
fn a_comic_file_saves_no_bookmark_until_the_add(cx: &mut TestAppContext) {
    let mut fake = Fake::new(vec![comic_detail()]);
    let file = FileId(7);
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: file,
        copy: "/cache/opened-files/1/The Lantern Keeper.cbz".into(),
        content: FileContent::Comic(ComicBook {
            book: BookId(0),
            ..comic(ReadingDirection::LeftToRight)
        }),
    }))));
    fake.libraries = vec![library("home", "Home library")];
    fake.comic = Some(comic(ReadingDirection::LeftToRight));
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.open_book_files(vec!["/Downloads/The Lantern Keeper.cbz".into()], cx)
    });
    settle(vcx);
    update_comic(&view, vcx, |_, _, cx| cx.notify());
    click_on(vcx, "comic-bookmark");
    vcx.simulate_keystrokes(&shortcut("cmd-d"));
    settle(vcx);
    assert!(marked_pages(&view, vcx).is_empty());
    click_on(vcx, "comic-bookmarks");
    assert!(vcx.debug_bounds("bookmark-none").is_some());
    click_on(vcx, "comic-bookmarks-close");

    let mut found = comic(ReadingDirection::LeftToRight);
    let kept = mark(&found, "kept", 0);
    found.set_bookmarks(vec![kept]);
    update_comic(&view, vcx, |c, _, cx| {
        assert!(c.attach(LibraryId("home".into()), found, false, cx));
    });
    assert_eq!(marked_pages(&view, vcx), [0]);
    assert!(ribbon(vcx, 0).is_some());
    update_comic(&view, vcx, |c, _, cx| c.next_page(cx));
    click_on(vcx, "comic-bookmark");
    assert_eq!(marked_pages(&view, vcx), [0, 1]);
}

#[gpui::test]
fn an_add_to_a_comic_read_to_its_end_opens_it_at_its_start_and_keeps_its_progress(
    cx: &mut TestAppContext,
) {
    let mut detail = comic_detail();
    detail.row.percent_read = Some(100.);
    let book = detail.row.id;
    let mut fake = Fake::new(vec![detail]);
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(7),
        copy: "/cache/opened-files/1/The Lantern Keeper.cb7".into(),
        content: FileContent::Comic(ComicBook {
            book: BookId(0),
            ..comic(ReadingDirection::LeftToRight)
        }),
    }))));
    fake.libraries = vec![library("home", "Home library")];
    fake.comic = Some(ComicBook {
        book,
        ..comic(ReadingDirection::LeftToRight)
    });
    *fake.add_answer.lock().unwrap() = Some(Ok(AddReport {
        added_to: vec![("/Downloads/The Lantern Keeper.cb7".into(), book)],
        ..AddReport::default()
    }));
    let positions = fake.positions.clone();
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.open_book_files(vec!["/Downloads/The Lantern Keeper.cb7".into()], cx)
    });
    settle(vcx);
    update_comic(&view, vcx, |c, _, cx| c.next_page(cx));
    settle(vcx);
    let page = |view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, cx| {
            let comic = v.comic.as_ref().unwrap().read(cx);
            (comic.state.comic.book, comic.state.page)
        })
    };
    let turned = page(&view, vcx);
    assert!(turned.0 == BookId(0) && turned.1 > 0, "{turned:?}");
    click_on(vcx, "reader-add");
    update_comic(&view, vcx, |_, _, cx| cx.notify());
    settle(vcx);
    assert_eq!(page(&view, vcx), (book, 0));
    assert!(
        positions.lock().unwrap().is_empty(),
        "the page of the file does not replace the progress"
    );
}

#[gpui::test]
fn an_add_of_the_open_file_comes_after_the_removal_of_its_book(cx: &mut TestAppContext) {
    let fake = Fake::new(vec![comic_detail()]);
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(7),
        copy: "/cache/opened-files/1/The Lantern Keeper.cb7".into(),
        content: FileContent::Comic(ComicBook {
            book: BookId(0),
            ..comic(ReadingDirection::LeftToRight)
        }),
    }))));
    *fake.add_answer.lock().unwrap() = Some(Ok(AddReport::default()));
    let order = fake.call_order.clone();
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.hold_book_removal(BookId(1), cx));
    update(&view, vcx, |v, _, cx| {
        v.open_book_files(vec!["/Downloads/The Lantern Keeper.cb7".into()], cx)
    });
    settle(vcx);
    click_on(vcx, "reader-add");
    settle(vcx);
    let calls = order.lock().unwrap().clone();
    let changes = |call: &&str| matches!(*call, "add_books" | "remove_book");
    assert_eq!(
        calls.into_iter().filter(changes).collect::<Vec<_>>(),
        ["remove_book", "add_books"]
    );
}

fn plain_comic(direction: ReadingDirection) -> ComicBook {
    let pages = (1..=10)
        .map(|n| ComicPage {
            name: format!("p{n:02}.jpg"),
            width: 1000,
            height: 1500,
            spread: false,
        })
        .collect();
    ComicBook {
        book: BookId(1),
        title: "The Lantern Keeper #1".into(),
        pages,
        direction,
        position: None,
        series: Some(SeriesRef {
            name: "The Lantern Keeper".into(),
            index: 1.0,
        }),
        bookmarks: Vec::new(),
    }
}

fn open_comic_reader(
    cx: &mut TestAppContext,
    comic: ComicBook,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut fake = Fake::new(vec![comic_detail()]);
    fake.comic = Some(comic);
    let (view, vcx) = open_with(cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.comic.is_some()),
        "the comic opens"
    );
    (view, vcx)
}

#[test]
fn the_focus_of_the_comic_says_the_title_and_the_place() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_comic_reader(&mut cx, plain_comic(ReadingDirection::LeftToRight));
    let node = focused_node(vcx).expect("the focus");
    assert_eq!(node.role(), Role::Group);
    assert_eq!(node.label(), Some("The Lantern Keeper #1"));
    assert!(
        node.description()
            .is_some_and(|d| d.starts_with("Page 1 of 10") && d.contains("picture")),
        "{node:?}"
    );
}

#[test]
fn the_page_of_the_comic_is_a_tab_stop_and_escape_comes_back_to_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_comic_reader(&mut cx, plain_comic(ReadingDirection::LeftToRight));
    let page = |vcx: &mut VisualTestContext| {
        focused(vcx).is_some_and(|(r, n)| r == Role::Group && n == "The Lantern Keeper #1")
    };
    assert!(page(vcx), "the page has the focus at the open");
    press(vcx, "shift-tab");
    assert!(!page(vcx), "Shift-Tab goes to the top bar");
    press(vcx, "tab");
    assert!(page(vcx), "Tab comes back to the page: {:?}", focused(vcx));
    press(vcx, "shift-tab");
    press(vcx, "escape");
    assert!(
        view.read_with(vcx, |v, _| v.comic.is_some()),
        "Escape on a control of the bar does not close the comic"
    );
    assert!(page(vcx), "the page takes the focus: {:?}", focused(vcx));
    press(vcx, "escape");
    assert!(
        view.read_with(vcx, |v, _| v.comic.is_none()),
        "Escape on the page closes the comic"
    );
}

#[test]
fn space_on_a_control_of_the_comic_presses_it_and_keeps_the_page() {
    let mut cx = TestAppContext::single();
    let mut book = plain_comic(ReadingDirection::LeftToRight);
    book.position = Some(book.position_of(4));
    let marks = vec![mark(&book, "m4", 4)];
    book.set_bookmarks(marks);
    let (view, vcx) = open_comic_reader(&mut cx, book);
    let place = read_comic(&view, vcx, |c| c.spread_place());

    assert!(tab_to_node(vcx, (Role::Button, "Bookmarks"), 40));
    press(vcx, "space");
    assert!(list_open(&view, vcx), "Space opens the list");
    assert_eq!(read_comic(&view, vcx, |c| c.spread_place()), place);

    assert!(tab_to_node(vcx, (Role::Button, "Remove bookmark"), 40));
    press(vcx, "space");
    assert_eq!(marked_pages(&view, vcx), Vec::<u32>::new());
    assert_eq!(read_comic(&view, vcx, |c| c.spread_place()), place);

    press(vcx, "escape");
    press(vcx, "escape");
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Group));
    press(vcx, "space");
    assert!(
        read_comic(&view, vcx, |c| c.spread_place()) > place,
        "Space on the page turns it"
    );
    press(vcx, "shift-space");
    assert_eq!(read_comic(&view, vcx, |c| c.spread_place()), place);
}

#[test]
fn the_menus_turn_and_zoom_the_page_of_a_comic_and_close_it() {
    use ryn_ui::menus::{DefaultSize, ZoomIn, ZoomOut};
    use ryn_ui::reader::{CloseReader, NextPage, PreviousPage};
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_comic_reader(&mut cx, plain_comic(ReadingDirection::RightToLeft));
    let choose = |vcx: &mut VisualTestContext, action: &dyn gpui::Action| {
        assert!(
            vcx.update(|window, cx| window.is_action_available(action, cx)),
            "{} is on in a comic",
            action.name()
        );
        vcx.update(|window, cx| window.dispatch_action(action.boxed_clone(), cx));
        settle(vcx);
    };
    choose(vcx, &NextPage);
    assert_eq!(read_comic(&view, vcx, |c| c.spread_place()), 2);
    choose(vcx, &PreviousPage);
    assert_eq!(read_comic(&view, vcx, |c| c.spread_place()), 0);
    let zoom = |vcx: &mut VisualTestContext| read_comic(&view, vcx, |c| c.state.zoom);
    let fit = zoom(vcx);
    choose(vcx, &ZoomIn);
    let one_step = zoom(vcx);
    assert!(one_step > fit, "{one_step} is not larger than {fit}");
    choose(vcx, &ZoomIn);
    choose(vcx, &ZoomOut);
    assert_eq!(zoom(vcx), one_step);
    choose(vcx, &DefaultSize);
    assert_eq!(zoom(vcx), fit);
    choose(vcx, &CloseReader);
    assert!(view.read_with(vcx, |v, _| v.comic.is_none()));
}

#[test]
fn the_track_of_a_comic_says_its_progress_in_both_directions() {
    use gpui::accesskit::Action;
    for direction in [ReadingDirection::LeftToRight, ReadingDirection::RightToLeft] {
        let mut cx = TestAppContext::single();
        let mut book = plain_comic(direction);
        book.position = Some(book.position_of(2));
        let (view, vcx) = open_comic_reader(&mut cx, book);
        let track = |vcx: &mut VisualTestContext| {
            tree(vcx)
                .into_iter()
                .find(|(_, n)| n.role() == Role::Slider && n.label() == Some("Place in the comic"))
                .map(|(id, n)| (id, n.numeric_value()))
                .expect("the progress track")
        };
        let step = |vcx: &mut VisualTestContext, action: Action| {
            let (id, _) = track(vcx);
            vcx.update(|window, cx| {
                window.a11y_perform(
                    gpui::accesskit::ActionRequest {
                        action,
                        target_tree: gpui::accesskit::TreeId::ROOT,
                        target_node: id,
                        data: None,
                    },
                    cx,
                )
            });
            settle(vcx);
        };
        assert_eq!(track(vcx).1, Some(20.0), "{direction:?}");
        step(vcx, Action::Increment);
        assert_eq!(track(vcx).1, Some(40.0), "{direction:?}");
        assert_eq!(read_comic(&view, vcx, |c| c.percent()), 40.0);
        step(vcx, Action::Decrement);
        assert_eq!(track(vcx).1, Some(20.0), "{direction:?}");
    }
}

#[test]
fn the_comic_says_its_keys_at_the_open_and_on_f1() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_comic_reader(&mut cx, plain_comic(ReadingDirection::LeftToRight));
    let keys = |said: &[String]| {
        said.iter()
            .filter(|s| s.contains("Page Down") && s.contains("F1"))
            .count()
    };
    let opened = said(vcx);
    assert_eq!(keys(&opened), 1, "{opened:?}");
    assert!(
        opened
            .iter()
            .any(|s| s.starts_with("Right arrow, Page Down")),
        "{opened:?}"
    );
    press(vcx, "f1");
    let again = said(vcx);
    assert_eq!(keys(&again), 1, "a new node: {again:?}");

    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_comic_reader(&mut cx, plain_comic(ReadingDirection::RightToLeft));
    let manga = said(vcx);
    assert!(
        manga
            .iter()
            .any(|s| s.contains("right to left") && s.contains("Left arrow, Page Down")),
        "{manga:?}"
    );
}

fn open_four_page_comic(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut row = row(1, "The Lantern Keeper", &["Mira Okafor"]);
    row.formats = vec![Format::Cbz];
    let mut detail = detail(row);
    detail.page_count = Some(4);
    let mut fake = Fake::new(vec![detail]);
    fake.comic = Some(ComicBook {
        book: BookId(1),
        title: "The Lantern Keeper #1".into(),
        pages: (1..=4)
            .map(|n| ComicPage {
                name: format!("p{n:02}.jpg"),
                width: if n == 3 { 3000 } else { 1000 },
                height: 1500,
                spread: n == 3,
            })
            .collect(),
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: None,
        bookmarks: Vec::new(),
    });
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    assert!(
        view.read_with(vcx, |v, _| v.comic.is_some()),
        "the page reader is open"
    );
    (view, vcx)
}

#[test]
fn a_comic_names_its_focus_and_its_double_page_spread() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_four_page_comic(&mut cx);
    assert_eq!(
        focused(vcx),
        Some((Role::Group, "The Lantern Keeper #1".to_owned()))
    );
    let mut spread = None;
    for _ in 0..4 {
        if let Some(said) = spoken_place(vcx).filter(|s| s.ends_with("a double-page spread")) {
            spread = Some(said);
            break;
        }
        press(vcx, "pagedown");
    }
    assert!(
        spread
            .as_deref()
            .is_some_and(|s| s.starts_with("Page 3 of 4")),
        "{spread:?}"
    );
    let nodes = tree(vcx);
    assert!(labeled(&nodes, Role::Image, "Page 3, a double-page spread").is_some());
}

fn left_to_right_comic() -> ComicBook {
    let pages = (1..=10)
        .map(|n| ComicPage {
            name: format!("p{n:02}.jpg"),
            width: 1000,
            height: 1500,
            spread: false,
        })
        .collect();
    ComicBook {
        book: BookId(1),
        title: "The Lantern Keeper #1".into(),
        pages,
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: Some(SeriesRef {
            name: "The Lantern Keeper".into(),
            index: 1.0,
        }),
        bookmarks: Vec::new(),
    }
}

fn open_plain_comic(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut fake = Fake::new(vec![comic_detail()]);
    fake.comic = Some(left_to_right_comic());
    let (view, vcx) = open_with(cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.comic.is_some()),
        "the comic opens"
    );
    (view, vcx)
}

#[test]
fn a_turn_of_the_comic_says_the_place_once() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_plain_comic(&mut cx);
    press(vcx, "right");
    let node = focused_node(vcx).expect("the focus");
    assert!(
        node.description().is_some_and(|d| d.starts_with("Page")),
        "the page says the place: {node:?}"
    );
    let places: Vec<String> = said(vcx)
        .into_iter()
        .filter(|s| s.starts_with("Page"))
        .collect();
    if FOCUS_SAYS_ITS_DESCRIPTION {
        assert!(places.is_empty(), "the footer says it too: {places:?}");
    } else {
        assert_eq!(places.len(), 1, "{places:?}");
    }
}

#[test]
fn a_turn_past_an_end_of_the_comic_says_so() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_plain_comic(&mut cx);
    let end = ryn_text::text!("comic-end-of-book");
    let start = ryn_text::text!("comic-start-of-book");
    press(vcx, "pageup");
    assert!(said(vcx).iter().any(|s| s == start), "{:?}", said(vcx));
    for _ in 0..10 {
        press(vcx, "pagedown");
    }
    assert!(said(vcx).iter().any(|s| s == end), "{:?}", said(vcx));
    let said_end = |vcx: &mut VisualTestContext| {
        tree(vcx)
            .into_iter()
            .find(|(_, n)| n.label() == Some(end))
            .map(|(id, _)| id)
    };
    let before = said_end(vcx);
    press(vcx, "pagedown");
    let after = said_end(vcx);
    assert!(before.is_some() && after.is_some() && before != after);
}

#[test]
fn full_screen_hides_the_bars_and_the_pages_take_the_window() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_comic(&mut cx, comic(ReadingDirection::LeftToRight), 1280.);
    let before = bounds(vcx, "comic-spread");
    click_on(vcx, "comic-full-screen");
    settle(vcx);
    assert!(vcx.update(|window, _| window.is_fullscreen()));
    let close = bounds(vcx, "comic-close");
    assert!(
        close.bottom() <= gpui::px(0.),
        "the top bar hides: {close:?}"
    );
    let after = bounds(vcx, "comic-spread");
    assert!(
        after.size.height > before.size.height,
        "the pages grow: {before:?} to {after:?}"
    );
    vcx.simulate_mouse_move(
        gpui::point(gpui::px(640.), gpui::px(1.)),
        None,
        gpui::Modifiers::none(),
    );
    settle(vcx);
    assert!(
        bounds(vcx, "comic-close").top() >= gpui::px(0.),
        "the top edge shows it"
    );
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert!(!vcx.update(|window, _| window.is_fullscreen()));
    assert!(
        view.read_with(vcx, |v, _| v.comic.is_some()),
        "the comic stays open"
    );
    assert_eq!(
        bounds(vcx, "comic-spread"),
        before,
        "the bars take their room again"
    );
}
