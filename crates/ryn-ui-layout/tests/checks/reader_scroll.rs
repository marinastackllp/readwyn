use crate::common;

use std::time::Duration;

use common::*;
use gpui::{
    Entity, Modifiers, MouseButton, ScrollDelta, ScrollWheelEvent, TestAppContext, TouchPhase,
    VisualTestContext, point, px, size,
};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::{EndOfBook, LineDown, LineUp, ReaderPanel, ReaderView, StartOfBook};
use ryn_view::reader::geometry::{FOOTER_HEIGHT, TOOLBAR_HEIGHT};

const VIEW: f32 = HEIGHT - TOOLBAR_HEIGHT - FOOTER_HEIGHT;

fn fake() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.reader_settings = scroll_settings();
    fake
}

fn book_of(chapter: &RenderChapter, count: usize) -> ReaderBook {
    let mut book = reader_book("Middlemarch", chapter, 0);
    book.chapters = (0..count).map(|i| format!("c{i}.xhtml")).collect();
    book.chapter_lengths = vec![chapter.length; count];
    book.toc = (0..count as u32)
        .map(|i| TocEntry {
            title: format!("Chapter {}", i + 1),
            depth: 0,
            chapter: i,
            offset: 0,
        })
        .collect();
    book
}

fn open_book(
    cx: &mut TestAppContext,
    fake: Fake,
    chapters: usize,
    paragraphs: usize,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, paragraphs, vec![]);
    let book = book_of(&chapter, chapters);
    open_reader(cx, fake, book, chapter, WIDTH, HEIGHT)
}

fn click_on(vcx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(vcx, name).center();
    vcx.simulate_click(at, Modifiers::none());
}

fn place(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> (u32, usize, f32) {
    read_reader(view, vcx, |r| {
        (
            r.model.place.spread.chapter,
            r.model.place.spread.page,
            r.scroll_offset(),
        )
    })
}

fn offset(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> (u32, u32) {
    read_reader(view, vcx, |r| {
        (r.model.place.spread.chapter, r.current_offset().unwrap())
    })
}

fn first_top(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> f32 {
    read_reader(view, vcx, |r| r.column_pages()[0].2)
}

#[test]
fn the_column_is_one_sheet_in_the_middle_of_the_window() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 40);
    let geometry = read_reader(&view, vcx, |r| r.geometry().unwrap());
    assert!(geometry.scroll);
    assert_eq!(geometry.pages, 1, "the two-page spread is off");
    assert!(!geometry.turn_buttons);
    let sheet = bounds(vcx, "reader-spread");
    assert_eq!(f(sheet.left()), 260.);
    assert_eq!(f(sheet.size.width), 760.);
    assert_eq!(f(sheet.top()), TOOLBAR_HEIGHT);
    assert_eq!(f(sheet.bottom()), HEIGHT - FOOTER_HEIGHT);
    assert_eq!(geometry.text_width(), 560.);
    assert_eq!(geometry.margin_x, 100.);
    let bar = bounds(vcx, "reader-scroll-bar");
    assert_eq!(f(bar.right()), WIDTH - 5.);
    assert_eq!(f(bar.size.width), 6.);
    assert_eq!(f(bar.size.height), 46.);
    assert_eq!(f(bar.top()), TOOLBAR_HEIGHT + 6.);
}

#[test]
fn a_trackpad_moves_the_column_by_its_pixels_and_turns_no_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 40);
    let top = first_top(&view, vcx);
    swipe(vcx, -120.);
    assert_eq!(first_top(&view, vcx), top - 120.);
    swipe(vcx, -0.5);
    assert_eq!(place(&view, vcx), (0, 0, 120.5));
    swipe(vcx, 20.5);
    assert_eq!(first_top(&view, vcx), top - 100.);
    assert!(read_reader(&view, vcx, |r| !r.is_turning()));
    swipe(vcx, 500.);
    assert_eq!(place(&view, vcx), (0, 0, 0.));
    assert_eq!(first_top(&view, vcx), top);
}

#[test]
fn a_mouse_wheel_moves_the_column_by_lines() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 40);
    vcx.simulate_event(ScrollWheelEvent {
        position: point(px(WIDTH / 2.), px(HEIGHT / 2.)),
        delta: ScrollDelta::Lines(point(0., -2.)),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
    });
    settle(vcx);
    let line = read_reader(&view, vcx, |r| r.font_size() * r.line_spacing());
    assert_eq!(place(&view, vcx), (0, 0, 2. * line));
}

#[test]
fn the_column_goes_on_across_chapters_and_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 6, 5);
    let mut chapters = vec![0];
    for _ in 0..60 {
        swipe(vcx, -300.);
        let chapter = place(&view, vcx).0;
        if chapters.last() != Some(&chapter) {
            chapters.push(chapter);
        }
        if chapter == 3 {
            break;
        }
    }
    assert_eq!(chapters, vec![0, 1, 2, 3], "each chapter follows the last");
    rest(vcx);
    let mut chapters = vec![3];
    for _ in 0..60 {
        swipe(vcx, 300.);
        rest(vcx);
        let chapter = place(&view, vcx).0;
        if chapters.last() != Some(&chapter) {
            chapters.push(chapter);
        }
        if chapter == 1 {
            break;
        }
    }
    assert_eq!(chapters, vec![3, 2, 1]);
}

#[test]
fn the_view_shows_the_end_of_one_chapter_and_the_start_of_the_next() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 12);
    rest(vcx);
    let end = read_reader(&view, vcx, |r| {
        r.layout(0)
            .unwrap()
            .pages
            .iter()
            .map(|p| p.height)
            .sum::<f32>()
    });
    swipe(vcx, -(end - 300.));
    let pages = read_reader(&view, vcx, |r| r.column_pages());
    let (last, next) = (pages[pages.len() - 2], pages[pages.len() - 1]);
    assert_eq!((last.0, next.0), (0, 1), "{pages:?}");
    let bottom = read_reader(&view, vcx, |r| {
        last.2 + r.layout(0).unwrap().pages[last.1].height
    });
    assert_eq!(next.2 - bottom, 40.);
}

#[test]
fn the_keys_move_the_column_and_home_and_end_go_to_the_ends_of_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 4, 40);
    rest(vcx);
    assert!(vcx.update(|w, cx| w.is_action_available(&LineDown, cx)));
    assert!(vcx.update(|w, cx| w.is_action_available(&LineUp, cx)));
    let line = read_reader(&view, vcx, |r| r.font_size() * r.line_spacing());
    let arrow = 3. * line;
    let page = VIEW - 2. * line;
    let keys = [
        ("space", "shift-space", page),
        ("pagedown", "pageup", page),
        ("right", "left", page),
        ("down", "up", arrow),
    ];
    for (forward, back, step) in keys {
        vcx.simulate_keystrokes(forward);
        settle(vcx);
        let moved = travelled(&view, vcx);
        assert!((moved - step).abs() < 0.01, "{forward}: {moved}");
        vcx.simulate_keystrokes(back);
        settle(vcx);
        assert_eq!(place(&view, vcx), (0, 0, 0.), "{back}");
    }
    vcx.simulate_keystrokes("end");
    settle(vcx);
    rest(vcx);
    assert!(read_reader(&view, vcx, |r| r.at_last_spread()));
    assert_eq!(place(&view, vcx).0, 3);
    let end = place(&view, vcx);
    vcx.simulate_keystrokes("space");
    settle(vcx);
    assert_eq!(place(&view, vcx), end);
    vcx.simulate_keystrokes("home");
    settle(vcx);
    assert_eq!(place(&view, vcx), (0, 0, 0.));
}

#[test]
fn in_the_view_pages_up_and_down_do_nothing_and_home_and_end_go_to_the_ends() {
    let mut cx = TestAppContext::single();
    let mut pages = fake();
    pages.reader_settings = ReaderSettings::default();
    let (view, vcx) = open_book(&mut cx, pages, 3, 40);
    for key in ["down", "up"] {
        vcx.simulate_keystrokes(key);
        settle(vcx);
        assert_eq!(place(&view, vcx), (0, 0, 0.), "{key}");
    }
    assert!(!vcx.update(|w, cx| w.is_action_available(&LineDown, cx)));
    assert!(!vcx.update(|w, cx| w.is_action_available(&LineUp, cx)));
    assert!(vcx.update(|w, cx| w.is_action_available(&StartOfBook, cx)));
    assert!(vcx.update(|w, cx| w.is_action_available(&EndOfBook, cx)));
    vcx.simulate_keystrokes("end");
    settle(vcx);
    rest(vcx);
    assert_eq!(place(&view, vcx).0, 2, "End shows the last chapter");
    assert!(read_reader(&view, vcx, |r| r.at_last_spread()));
    vcx.simulate_keystrokes("home");
    settle(vcx);
    assert_eq!(place(&view, vcx), (0, 0, 0.), "Home shows the first spread");
}

#[test]
fn a_long_book_keeps_only_the_chapters_near_the_view() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 40, 4);
    let mut most = (0, 0);
    for step in 0..12 {
        swipe(vcx, -500.);
        let (pages, trees) = read_reader(&view, vcx, |r| r.kept_chapters());
        most = (most.0.max(pages), most.1.max(trees));
        if step % 8 == 0 {
            rest(vcx);
        }
    }
    let chapter = place(&view, vcx).0;
    assert!(chapter >= 6, "the column went on to chapter {chapter}");
    assert!(
        most.0 <= 5,
        "the reader kept the pages of {} chapters",
        most.0
    );
    update_reader(&view, vcx, |r, _, cx| r.go_to(30, 0, cx));
    rest(vcx);
    let kept = read_reader(&view, vcx, |r| {
        (
            r.kept_chapters(),
            r.layout(0).is_none(),
            r.model.place.spread.chapter,
        )
    });
    assert!(kept.0.0 <= 5 && kept.1 && kept.2 == 30, "{kept:?}");
}

#[test]
fn a_frame_lays_out_only_the_pages_near_the_view() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 2, 400);
    let (pages, complete) = read_reader(&view, vcx, |r| {
        let layout = r.layout(0).unwrap();
        (layout.pages.len(), layout.complete)
    });
    assert!(!complete);
    assert!(pages <= 6, "{pages} pages in the first frame");
}

#[test]
fn the_place_is_stored_when_the_column_rests_on_a_new_page() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let positions = fake.positions.clone();
    let asked = fake.time_left_asked.clone();
    let (view, vcx) = open_book(&mut cx, fake, 3, 40);
    rest(vcx);
    let (stored, times) = (positions.lock().unwrap().len(), asked.lock().unwrap().len());
    swipe(vcx, -40.);
    rest(vcx);
    assert_eq!(positions.lock().unwrap().len(), stored);
    assert_eq!(asked.lock().unwrap().len(), times);
    for _ in 0..6 {
        swipe(vcx, -500.);
    }
    assert_eq!(positions.lock().unwrap().len(), stored, "it still moves");
    rest(vcx);
    let new = offset(&view, vcx);
    let all = positions.lock().unwrap().clone();
    assert_eq!(all.len(), stored + 1);
    assert_eq!(all.last().unwrap().offset, new.1);
    assert_eq!(asked.lock().unwrap().len(), times + 1);
    swipe(vcx, -40.);
    rest(vcx);
    let exact = offset(&view, vcx);
    assert_ne!(exact, new);
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    assert_eq!(positions.lock().unwrap().last().unwrap().offset, exact.1);
}

#[test]
fn private_reading_stores_nothing_in_the_column() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let positions = fake.positions.clone();
    let (view, vcx) = open_book(&mut cx, fake, 3, 40);
    rest(vcx);
    update_reader(&view, vcx, |r, _, _| r.model.doc.private = true);
    redraw(vcx);
    let stored = positions.lock().unwrap().len();
    for _ in 0..6 {
        swipe(vcx, -500.);
    }
    rest(vcx);
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    assert_eq!(positions.lock().unwrap().len(), stored);
}

fn top_of_line(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    chapter: u32,
    offset: u32,
) -> f32 {
    read_reader(view, vcx, |r| {
        let layout = r.layout(chapter).unwrap();
        let shown = r.column_pages().into_iter().filter(|p| p.0 == chapter);
        let lines = shown.flat_map(|(_, page, top)| {
            let lines = layout.pages[page].lines.iter();
            lines.filter_map(move |l| Some((l.fragments.first()?.start, top + l.top)))
        });
        let before = lines.filter(|(start, _)| *start <= offset);
        before.max_by_key(|l| l.0).expect("the line shows").1
    })
}

#[test]
fn the_book_opens_at_its_stored_place_with_its_line_at_the_top_of_the_view() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 60, vec![]);
    let mut book = book_of(&chapter, 3);
    let position = ReadingPosition {
        chapter: "c1.xhtml".into(),
        offset: 5_000,
    };
    book.position = Some(position.clone());
    let mut fake = fake();
    let positions = fake.positions.clone();
    fake.reader = Some((book, chapter));
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), WIDTH, HEIGHT);
    update(&view, vcx, |v, w, cx| {
        v.select_book(BookId(1), cx);
        v.open_reader(w, cx);
    });
    rest(vcx);
    let line_top = top_of_line(&view, vcx, 1, 5_000);
    assert!((line_top - TOOLBAR_HEIGHT).abs() < 0.5, "{line_top}");
    assert!(positions.lock().unwrap().is_empty());
    assert_eq!(offset(&view, vcx), (1, 5_000));
}

#[test]
fn a_change_of_the_view_keeps_the_place_both_ways() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 40);
    rest(vcx);
    swipe(vcx, -2_000.);
    rest(vcx);
    let place = offset(&view, vcx);
    assert!(place.1 > 0);
    update_reader(&view, vcx, |r, _, cx| {
        r.set_settings(ReaderSettings::default(), cx);
    });
    let (pages, start, end) = read_reader(&view, vcx, |r| {
        let layout = r.layout(r.model.place.spread.chapter).unwrap();
        let page = &layout.pages[r.model.place.spread.page];
        let last = &layout.pages[(r.model.place.spread.page + 1).min(layout.pages.len() - 1)];
        (r.pages_per_spread(), page.start, last.end)
    });
    assert_eq!(pages, 2, "the view Pages shows its spread");
    assert!(
        start <= place.1 && place.1 < end,
        "{start}..{end}: {place:?}"
    );
    update_reader(&view, vcx, |r, _, cx| r.set_settings(scroll_settings(), cx));
    assert_eq!(offset(&view, vcx), place);
    assert!(read_reader(&view, vcx, |r| r.geometry().unwrap().scroll));
}

#[test]
fn a_new_font_size_keeps_the_place_and_does_not_drift() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 40);
    rest(vcx);
    swipe(vcx, -2_000.);
    rest(vcx);
    let place = offset(&view, vcx);
    for size in [24., 15., 30., 19.] {
        update_reader(&view, vcx, |r, _, cx| {
            r.set_settings(
                ReaderSettings {
                    font_size: Some(size),
                    ..scroll_settings()
                },
                cx,
            );
        });
        assert_eq!(offset(&view, vcx), place, "at {size} pt");
    }
    let at = read_reader(&view, vcx, |r| r.scroll_offset());
    swipe(vcx, -1.);
    swipe(vcx, 1.);
    assert_eq!(read_reader(&view, vcx, |r| r.scroll_offset()), at);
    let line = offset(&view, vcx);
    assert!(place.1.abs_diff(line.1) < 200, "{place:?} {line:?}");
}

#[test]
fn a_taller_window_changes_no_line_and_a_narrower_one_keeps_the_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 40);
    rest(vcx);
    swipe(vcx, -2_000.);
    rest(vcx);
    let before = place(&view, vcx);
    let text = offset(&view, vcx);
    let pages = read_reader(&view, vcx, |r| r.layout(0).unwrap().pages.len());
    vcx.simulate_resize(size(px(WIDTH), px(1100.)));
    settle(vcx);
    assert_eq!(place(&view, vcx), before);
    assert_eq!(
        read_reader(&view, vcx, |r| r.layout(0).unwrap().pages.len()),
        pages,
        "the height of the window changes no line"
    );
    vcx.simulate_resize(size(px(600.), px(1100.)));
    settle(vcx);
    assert_ne!(
        read_reader(&view, vcx, |r| r.geometry().unwrap().text_width()),
        560.
    );
    assert_eq!(offset(&view, vcx), text);
    vcx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
    settle(vcx);
    assert_eq!(offset(&view, vcx), text);
}

#[test]
fn the_footer_follows_the_column() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 40);
    rest(vcx);
    assert_eq!(read_reader(&view, vcx, |r| r.percent()), 0);
    let line = read_reader(&view, vcx, |r| r.page_line()).unwrap();
    assert!(line.starts_with("p. 1 of "), "{line}");
    let bar = bounds(vcx, "reader-scroll-bar");
    swipe(vcx, -6_000.);
    swipe(vcx, -6_000.);
    rest(vcx);
    let (percent, later) = read_reader(&view, vcx, |r| (r.percent(), r.page_line().unwrap()));
    assert!(percent > 0);
    assert_ne!(later, line);
    assert!(bounds(vcx, "reader-scroll-bar").top() > bar.top());
    vcx.simulate_keystrokes("end");
    settle(vcx);
    rest(vcx);
    assert!(read_reader(&view, vcx, |r| r.at_last_spread()));
    let total = read_reader(&view, vcx, |r| r.page_line()).unwrap();
    let numbers: Vec<&str> = total.split(' ').collect();
    assert_eq!(numbers[1], numbers[3], "{total}");
    assert!(read_reader(&view, vcx, |r| r.percent()) < 100);
    swipe(vcx, 300.);
    swipe(vcx, -6_000.);
    rest(vcx);
    assert!(read_reader(&view, vcx, |r| r.at_last_spread()));
    assert_eq!(read_reader(&view, vcx, |r| r.percent()), 100);
}

#[test]
fn a_wheel_over_the_footer_moves_the_column_and_a_press_on_the_track_goes_there() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 4, 40);
    rest(vcx);
    let track = bounds(vcx, "reader-track");
    vcx.simulate_event(ScrollWheelEvent {
        position: track.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-90.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
    });
    settle(vcx);
    assert_eq!(place(&view, vcx), (0, 0, 90.));
    vcx.simulate_mouse_down(track.center(), MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(track.center(), MouseButton::Left, Modifiers::none());
    settle(vcx);
    rest(vcx);
    assert_eq!(place(&view, vcx).0, 2, "the middle of the book");
}

#[test]
fn a_jump_shows_its_line_at_the_top_and_a_chapter_with_its_head() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 4, 40);
    rest(vcx);
    update_reader(&view, vcx, |r, _, cx| r.go_to(2, 3_000, cx));
    rest(vcx);
    let line_top = top_of_line(&view, vcx, 2, 3_000);
    assert!((line_top - TOOLBAR_HEIGHT).abs() < 0.5, "{line_top}");
    update_reader(&view, vcx, |r, _, cx| r.go_to(1, 0, cx));
    rest(vcx);
    assert_eq!(
        place(&view, vcx),
        (1, 0, 0.),
        "a chapter shows with its head"
    );
}

#[test]
fn a_selection_in_the_next_chapter_belongs_to_that_chapter() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let made = fake.new_highlights.clone();
    let (view, vcx) = open_book(&mut cx, fake, 3, 12);
    rest(vcx);
    let end = read_reader(&view, vcx, |r| {
        r.layout(0)
            .unwrap()
            .pages
            .iter()
            .map(|p| p.height)
            .sum::<f32>()
    });
    swipe(vcx, -(end - 200.));
    let (top, left) = read_reader(&view, vcx, |r| {
        let (chapter, _, top) = *r.column_pages().last().unwrap();
        assert_eq!(chapter, 1);
        let geometry = r.geometry().unwrap();
        (top, geometry.left + geometry.margin_x)
    });
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    assert_eq!(spread.chapter, 0, "the top of the view is in chapter 0");
    let (from, to) = (
        point(px(left + 30.), px(top + 10.)),
        point(px(left + 300.), px(top + 10.)),
    );
    vcx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(vcx);
    let selection = read_reader(&view, vcx, |r| r.model.marks.selection.clone());
    let selection = selection.expect("the drag selected");
    assert!(read_reader(&view, vcx, |r| r.popovers.selection_open));
    update_reader(&view, vcx, |r, _, cx| {
        r.pick_color(HighlightColor::Blue, cx)
    });
    let made = made.lock().unwrap().clone();
    assert_eq!(made.len(), 1);
    assert_eq!(
        made[0].chapter, 1,
        "the highlight is in the chapter of the press"
    );
    assert_eq!(made[0].start, selection.start);
    update_reader(&view, vcx, |r, _, cx| r.select(5..20, cx));
    swipe(vcx, -30.);
    assert!(read_reader(&view, vcx, |r| r
        .model
        .marks
        .selection
        .is_none()
        && !r.popovers.selection_open));
}

#[test]
fn copy_and_find_take_a_highlight_whose_chapter_is_not_at_the_top_of_the_view() {
    let mut cx = TestAppContext::single();
    let highlight = PlacedHighlight {
        id: "last".into(),
        start: 5,
        end: 19,
        color: HighlightColor::Yellow,
        note: None,
    };
    let chapter = chapter(PROSE, 1, vec![highlight.clone()]);
    let book = book_of(&chapter, 8);
    let (view, vcx) = open_reader(&mut cx, fake(), book, chapter, WIDTH, HEIGHT);
    update_reader(&view, vcx, |r, _, cx| r.go_to(7, highlight.start, cx));
    rest(vcx);
    // The first frame after the rest reads the chapters around the new place.
    redraw(vcx);
    update_reader(&view, vcx, |r, _, cx| {
        for other in 0..7 {
            r.model.pages.remove_highlight(other, "last");
        }
        r.open_highlight(&highlight, cx);
    });
    let (chapter, open) = read_reader(&view, vcx, |r| {
        (
            r.model.place.spread.chapter,
            r.model.marks.popover.is_some(),
        )
    });
    assert!(chapter < 7, "the last chapter is at the top of the view");
    assert!(open);
    update_reader(&view, vcx, |r, _, cx| r.copy_selection(cx));
    let copied = vcx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("discouragement"));
    update_reader(&view, vcx, |r, _, cx| r.find_selection(cx));
    assert!(read_reader(&view, vcx, |r| r.find_done("discouragement")));
}

#[test]
fn a_right_click_in_another_chapter_takes_its_word_and_not_the_selection() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let made = fake.new_highlights.clone();
    let (view, vcx) = open_book(&mut cx, fake, 3, 1);
    rest(vcx);
    let line = |chapter: u32, last: bool, vcx: &mut VisualTestContext| {
        read_reader(&view, vcx, |r| {
            let (_, page, top) = r
                .column_pages()
                .into_iter()
                .find(|(c, ..)| *c == chapter)
                .expect("the chapter shows");
            let geometry = r.geometry().unwrap();
            let layout = r.layout(chapter).unwrap();
            let lines = &layout.pages[page].lines;
            let line = if last { lines.last() } else { lines.first() }.unwrap();
            let left = geometry.left + geometry.margin_x;
            point(px(left + 10.), px(top + line.top + line.height / 2.))
        })
    };
    let (from, to) = (line(0, false, vcx), line(0, true, vcx));
    vcx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(vcx);
    assert!(selection(&view, vcx).len() > 100);

    let kept = line(0, false, vcx);
    vcx.simulate_mouse_down(kept, MouseButton::Right, Modifiers::none());
    settle(vcx);
    let text = read_reader(&view, vcx, |r| r.acted_text()).expect("the selection");
    assert!(text.len() > 100, "the menu of the selection: {text:?}");

    let other = line(1, false, vcx);
    vcx.simulate_mouse_down(other, MouseButton::Right, Modifiers::none());
    settle(vcx);
    assert_eq!(
        read_reader(&view, vcx, |r| r.acted_text()).as_deref(),
        Some("Some")
    );
    update_reader(&view, vcx, |r, window, cx| {
        r.choose_menu_item(ryn_ui::reader::MenuItem::Highlight, window, cx)
    });
    let made = made.lock().unwrap().clone();
    let places: Vec<_> = made.iter().map(|h| (h.chapter, h.start, h.end)).collect();
    assert_eq!(places, [(1, 0, 4)]);
}

fn wait(vcx: &mut VisualTestContext, ms: u64) {
    vcx.executor().advance_clock(Duration::from_millis(ms));
    settle(vcx);
}

fn travelled(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> f32 {
    read_reader(view, vcx, |r| {
        let page = r.model.place.spread.page;
        let pages = r.layout(r.model.place.spread.chapter).unwrap().pages[..page]
            .iter()
            .map(|p| p.height)
            .sum::<f32>();
        let head = if page > 0 { 40. } else { 0. };
        pages + head + r.scroll_offset()
    })
}

fn on_line(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> (f32, f32) {
    read_reader(view, vcx, |r| {
        let geometry = r.geometry().unwrap();
        let left = geometry.left + geometry.margin_x;
        r.column_pages()
            .into_iter()
            .flat_map(|(chapter, page, top)| {
                let page = r.layout(chapter).unwrap().pages[page].clone();
                let lines = page.lines.iter().filter_map(|l| {
                    let word = l
                        .fragments
                        .iter()
                        .max_by(|a, b| a.width.total_cmp(&b.width))?;
                    Some((left + word.x + word.width / 2., top + l.top + l.height / 2.))
                });
                lines.collect::<Vec<_>>()
            })
            .find(|(_, y)| *y >= TOOLBAR_HEIGHT + 150.)
            .unwrap()
    })
}

fn start_drag(vcx: &mut VisualTestContext, (x, y): (f32, f32)) {
    vcx.simulate_mouse_down(point(px(x), px(y)), MouseButton::Left, Modifiers::none());
    drag_to(vcx, x + 40., y);
}

fn drag_to(vcx: &mut VisualTestContext, x: f32, y: f32) {
    vcx.simulate_mouse_move(point(px(x), px(y)), MouseButton::Left, Modifiers::none());
    settle(vcx);
}

fn selection(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> std::ops::Range<u32> {
    read_reader(view, vcx, |r| r.model.marks.selection.clone()).expect("the drag selected")
}

#[test]
fn a_drag_past_the_bottom_edge_moves_the_column_and_the_selection_goes_with_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 20);
    rest(vcx);
    let (x, y) = on_line(&view, vcx);
    start_drag(vcx, (x, y));
    let first = selection(&view, vcx);
    let start = travelled(&view, vcx);
    assert_eq!(start, 0., "a drag inside the view moves nothing");
    drag_to(vcx, x, TOOLBAR_HEIGHT + VIEW + 10.);
    wait(vcx, 160);
    let slow = travelled(&view, vcx);
    assert!(slow > 0., "the column moved while the pointer rested");
    let after = selection(&view, vcx);
    assert_eq!(after.start, first.start, "the press stays the start");
    assert!(after.end > first.end, "the selection went on");
    wait(vcx, 160);
    let again = travelled(&view, vcx);
    assert!(again > slow, "the column keeps going");
    let longer = selection(&view, vcx);
    assert!(longer.end > after.end, "the selection keeps going");
    drag_to(vcx, x, HEIGHT + 200.);
    wait(vcx, 240);
    let fast = travelled(&view, vcx);
    assert!(
        fast - again > 3. * (again - slow),
        "the speed grows with the distance"
    );
    let at = point(px(x), px(HEIGHT + 200.));
    vcx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(vcx);
    let end = travelled(&view, vcx);
    let held = selection(&view, vcx);
    let page = read_reader(&view, vcx, |r| r.model.place.spread.page);
    assert!(page > 0, "the page of the press left the view");
    assert_eq!(
        held.start, first.start,
        "the selection keeps the whole pressed word"
    );
    wait(vcx, 160);
    assert_eq!(travelled(&view, vcx), end, "the release stops the column");
    assert_eq!(selection(&view, vcx), held);
    assert!(read_reader(&view, vcx, |r| r.popovers.selection_open));
    let popover = bounds(vcx, "selection-popover");
    assert!(f(popover.top()) >= TOOLBAR_HEIGHT);
    assert!(f(popover.bottom()) <= TOOLBAR_HEIGHT + VIEW);
}

#[test]
fn a_drag_past_the_top_edge_moves_the_column_up_and_beside_the_sheet_too() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 1, 20);
    rest(vcx);
    swipe(vcx, -1500.);
    let (x, y) = on_line(&view, vcx);
    start_drag(vcx, (x, y));
    let first = selection(&view, vcx);
    let start = travelled(&view, vcx);
    drag_to(vcx, 20., TOOLBAR_HEIGHT - 10.);
    wait(vcx, 240);
    assert!(travelled(&view, vcx) < start, "the column moved up");
    let after = selection(&view, vcx);
    assert!(after.start < first.start, "the selection went up");
    let release = point(px(20.), px(TOOLBAR_HEIGHT - 10.));
    vcx.simulate_mouse_up(release, MouseButton::Left, Modifiers::none());
    settle(vcx);
    let end = travelled(&view, vcx);
    wait(vcx, 160);
    assert_eq!(travelled(&view, vcx), end);
}

#[test]
fn a_drag_past_the_edge_turns_no_page_in_the_view_pages() {
    let mut cx = TestAppContext::single();
    let mut pages = fake();
    pages.reader_settings = ReaderSettings::default();
    let (view, vcx) = open_book(&mut cx, pages, 3, 20);
    rest(vcx);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    let geometry = read_reader(&view, vcx, |r| r.geometry().unwrap());
    let (x, y) = (geometry.left + geometry.margin_x + 60., 300.);
    vcx.simulate_mouse_down(point(px(x), px(y)), MouseButton::Left, Modifiers::none());
    drag_to(vcx, x + 40., y);
    drag_to(vcx, x, HEIGHT - 10.);
    assert!(!selection(&view, vcx).is_empty());
    wait(vcx, 320);
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread), spread);
    assert_eq!(read_reader(&view, vcx, |r| r.scroll_offset()), 0.);
}

#[test]
fn a_drag_stops_at_the_end_of_the_chapter_of_its_press() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let made = fake.new_highlights.clone();
    let (view, vcx) = open_book(&mut cx, fake, 3, 7);
    rest(vcx);
    let (x, y) = on_line(&view, vcx);
    start_drag(vcx, (x, y));
    let past = HEIGHT + 200.;
    drag_to(vcx, x, past);
    wait(vcx, 800);
    let end = read_reader(&view, vcx, |r| r.model.chapter_end(0)).expect("the end");
    assert_eq!(selection(&view, vcx).end, end, "the end of the chapter");
    let (chapter, last) = read_reader(&view, vcx, |r| {
        let pages = r.column_pages();
        (r.model.place.spread.chapter, *pages.last().unwrap())
    });
    assert_eq!(chapter, 0);
    assert_eq!(last.0, 0, "the next chapter does not show");
    let stopped = place(&view, vcx);
    wait(vcx, 160);
    assert_eq!(place(&view, vcx), stopped, "the column stays there");
    let bottom = read_reader(&view, vcx, |r| {
        let (chapter, page, top) = *r.column_pages().last().unwrap();
        top + r.layout(chapter).unwrap().pages[page].height
    });
    assert!((bottom - (TOOLBAR_HEIGHT + VIEW)).abs() < 0.5);
    vcx.simulate_mouse_up(point(px(x), px(past)), MouseButton::Left, Modifiers::none());
    settle(vcx);
    assert!(read_reader(&view, vcx, |r| r.popovers.selection_open));
    update_reader(&view, vcx, |r, _, cx| {
        r.pick_color(HighlightColor::Blue, cx)
    });
    let made = made.lock().unwrap().clone();
    assert_eq!((made[0].chapter, made[0].end), (0, end));
}

#[test]
fn a_drag_up_stops_at_the_start_of_the_chapter_of_its_press() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 7);
    rest(vcx);
    let end = read_reader(&view, vcx, |r| {
        r.layout(0)
            .unwrap()
            .pages
            .iter()
            .map(|p| p.height)
            .sum::<f32>()
    });
    swipe(vcx, -(end + 200.));
    rest(vcx);
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread.chapter), 1);
    let (x, y) = on_line(&view, vcx);
    start_drag(vcx, (x, y));
    drag_to(vcx, x, -200.);
    wait(vcx, 800);
    assert_eq!(selection(&view, vcx).start, 0, "the start of the chapter");
    assert_eq!(place(&view, vcx), (1, 0, 0.), "chapter 0 does not show");
}

#[test]
fn a_press_near_the_end_of_a_chapter_that_shows_moves_no_column() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 2);
    rest(vcx);
    let (x, y) = on_line(&view, vcx);
    start_drag(vcx, (x, y));
    drag_to(vcx, x, TOOLBAR_HEIGHT + VIEW + 30.);
    wait(vcx, 320);
    assert_eq!(place(&view, vcx), (0, 0, 0.));
    let end = read_reader(&view, vcx, |r| r.model.chapter_end(0)).expect("the end");
    assert_eq!(selection(&view, vcx).end, end);
}

#[test]
fn highlights_of_the_view_are_those_of_every_page_that_shows() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(
        PROSE,
        40,
        vec![PlacedHighlight {
            id: "first".into(),
            start: 10,
            end: 30,
            color: HighlightColor::Yellow,
            note: Some("A note.".into()),
        }],
    );
    let book = book_of(&chapter, 3);
    let (view, vcx) = open_reader(&mut cx, fake(), book, chapter, WIDTH, HEIGHT);
    rest(vcx);
    let shown = read_reader(&view, vcx, |r| r.visible_highlights());
    assert_eq!(shown, vec!["first"]);
    let notes = read_reader(&view, vcx, |r| r.visible_note_marks());
    assert_eq!(notes, vec!["first"]);
    let mark = bounds(vcx, "note-mark 0 0");
    vcx.simulate_click(
        point(mark.right() - px(3.), mark.top() + px(3.)),
        Modifiers::none(),
    );
    settle(vcx);
    assert!(read_reader(&view, vcx, |r| r.model.marks.popover.is_some()));
    vcx.simulate_event(ScrollWheelEvent {
        position: point(px(20.), px(HEIGHT / 2.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
    });
    settle(vcx);
    assert!(read_reader(&view, vcx, |r| r.model.marks.popover.is_none()));
    swipe(vcx, -2_000.);
    assert!(read_reader(&view, vcx, |r| r
        .visible_highlights()
        .is_empty()));
}

#[test]
fn the_text_panel_has_the_view_and_turns_the_page_turn_off() {
    let mut cx = TestAppContext::single();
    let mut pages = fake();
    pages.reader_settings = ReaderSettings::default();
    let (view, vcx) = open_book(&mut cx, pages, 3, 40);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ReaderPanel::Settings, cx);
        r.open_customize(Some(ryn_ui::reader::text::TextRow::Layout), cx);
    });
    click_on(vcx, "reader-turn");
    settle(vcx);
    assert!(
        read_reader(&view, vcx, |r| r.panels.turn_menu),
        "the menu opens in Pages"
    );
    click_on(vcx, "reader-row Spacing");
    update_reader(&view, vcx, |r, _, cx| {
        r.open_customize(Some(ryn_ui::reader::text::TextRow::Layout), cx);
    });
    click_on(vcx, "reader-choice View 1");
    settle(vcx);
    let (scrolls, panel) = read_reader(&view, vcx, |r| (r.scrolls(), r.panels.panel));
    assert!(scrolls);
    assert_eq!(panel, Some(ReaderPanel::Settings), "the panel stays");
    click_on(vcx, "reader-turn");
    settle(vcx);
    assert!(
        read_reader(&view, vcx, |r| !r.panels.turn_menu),
        "the control is off"
    );
    click_on(vcx, "reader-reset");
    settle(vcx);
    assert!(read_reader(&view, vcx, ReaderView::scrolls));
}

#[test]
fn the_contents_panel_moves_the_sheet_and_changes_no_line_at_the_size_of_the_board() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 40);
    rest(vcx);
    swipe(vcx, -500.);
    rest(vcx);
    let before = (
        place(&view, vcx),
        read_reader(&view, vcx, |r| r.geometry().unwrap().text_width()),
    );
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    let sheet = bounds(vcx, "reader-spread");
    let panel = bounds(vcx, "reader-panel");
    assert!(sheet.left() >= panel.right());
    let geometry = read_reader(&view, vcx, |r| r.geometry().unwrap());
    assert_eq!(geometry.text_width(), before.1);
    assert_eq!(place(&view, vcx), before.0);
}

#[test]
fn the_print_of_the_column_is_a_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, fake(), 3, 40);
    rest(vcx);
    swipe(vcx, -2_000.);
    rest(vcx);
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    let (spread, printed) = reader.read_with(vcx, |r, cx| {
        let (printed, _) = r.print([130., 200.], cx).expect("the print");
        (r.model.place.spread, printed)
    });
    assert_eq!(printed.spread, spread);
    assert!(printed.left, "the page before it is on the left");
}

fn open_at_the_last_pages(
    cx: &mut TestAppContext,
    paragraphs: usize,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_book(cx, fake(), 2, paragraphs);
    update_reader(&view, vcx, |r, _, cx| r.go_to(1, 0, cx));
    rest(vcx);
    let complete = read_reader(&view, vcx, |r| r.layout(1).unwrap().complete);
    assert!(complete, "the last chapter has its pages");
    (view, vcx)
}

fn line_starts(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    chapter: u32,
) -> Vec<u32> {
    read_reader(view, vcx, |r| {
        let layout = r.layout(chapter).unwrap();
        let lines = layout.pages.iter().flat_map(|page| &page.lines);
        lines.map(|line| line.fragments[0].start).collect()
    })
}

fn line_shows(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    chapter: u32,
    offset: u32,
) -> bool {
    read_reader(view, vcx, |r| shows_line(r, chapter, offset))
}

fn shows_line(r: &ReaderView, chapter: u32, offset: u32) -> bool {
    let height = r.geometry().expect("the size of the view").view_height;
    r.column_pages().into_iter().any(|(shown, page, top)| {
        let page = &r.layout(shown).unwrap().pages[page];
        shown == chapter
            && page.lines.iter().any(|line| {
                let middle = top + line.top + line.height / 2. - TOOLBAR_HEIGHT;
                line.fragments[0].start == offset && (0. ..height).contains(&middle)
            })
    })
}

fn reach(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, chapter: u32, line: u32) {
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    reader.update(vcx, |r, cx| r.reach(chapter, line, false, cx));
    vcx.run_until_parked();
}

#[test]
fn a_screen_reader_that_goes_to_the_far_end_of_the_book_does_not_read_it_to_its_end() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_at_the_last_pages(&mut cx, 40);
    let last = *line_starts(&view, vcx, 1).last().unwrap();
    reach(&view, vcx, 1, last);
    rest(vcx);
    assert!(read_reader(&view, vcx, |r| r.at_last_spread()));
    assert!(read_reader(&view, vcx, |r| r.model.percent()) < 100);
}

#[test]
fn each_line_that_a_screen_reader_reads_shows_and_the_last_one_ends_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_at_the_last_pages(&mut cx, 5);
    let lines = line_starts(&view, vcx, 1);
    for line in &lines {
        reach(&view, vcx, 1, *line);
        assert!(line_shows(&view, vcx, 1, *line), "down: the line at {line}");
    }
    assert_eq!(read_reader(&view, vcx, |r| r.model.percent()), 100);
    let end = read_reader(&view, vcx, |r| r.model.chapter_end(1)).unwrap();
    update_reader(&view, vcx, |r, _, cx| r.reach(1, end, true, cx));
    assert_eq!(read_reader(&view, vcx, |r| r.model.percent()), 100);
    for line in lines.iter().rev() {
        reach(&view, vcx, 1, *line);
        assert!(line_shows(&view, vcx, 1, *line), "up: the line at {line}");
    }
    assert_eq!(place(&view, vcx), (1, 0, 0.));
}

#[test]
fn the_column_follows_the_voice_line_by_line_to_the_end_of_the_book() {
    let (_, end) = reads_to_the_end(chapter(PROSE, 3, vec![]), LOW, true, usize::MAX);
    assert_eq!(end, 100);
}

#[test]
fn a_small_scroll_beside_the_voice_does_not_leave_it() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let listening = fake.listening.clone();
    let (view, vcx) = open_book(&mut cx, fake, 1, 12);
    rest(vcx);
    let lines = line_starts(&view, vcx, 0);
    *listening.lock().unwrap() = Some(ListenState {
        status: ListenStatus::Playing,
        start: lines[0],
        end: lines[1],
        ..ListenState::default()
    });
    update_reader(&view, vcx, |r, _, cx| r.play_pause(cx));
    wait(vcx, 600);
    let head = read_reader(&view, vcx, |r| r.column_pages()[0].2 - TOOLBAR_HEIGHT);
    swipe(vcx, -(head + 4.));
    wait(vcx, 600);
    assert!(vcx.debug_bounds("listen-back-to-voice").is_none());
    swipe(vcx, -200.);
    wait(vcx, 600);
    assert!(vcx.debug_bounds("listen-back-to-voice").is_some());
}

fn picture(height: u32, alt: &str, offset: u32) -> RenderBlock {
    RenderBlock::Image(ImageBlock {
        path: "plate.png".into(),
        width: Some(400),
        height: Some(height),
        alt: Some(alt.into()),
        offset,
        ..ImageBlock::default()
    })
}

/// The paragraphs from `at` on become the two cells of one row, `in_cell` paragraphs in each.
fn with_table(text: &RenderChapter, at: usize, in_cell: usize) -> RenderChapter {
    let mut chapter = text.clone();
    let paragraphs: Vec<TextBlock> = chapter
        .blocks
        .splice(at..at + 2 * in_cell, [])
        .filter_map(|block| match block {
            RenderBlock::Text(text) => Some(text),
            _ => None,
        })
        .collect();
    let row = paragraphs
        .chunks(in_cell)
        .map(<[TextBlock]>::to_vec)
        .collect();
    let table = RenderBlock::Table {
        rows: vec![row],
        headers: Vec::new(),
        style: TableStyle::default(),
    };
    chapter.blocks.insert(at, table);
    chapter
}

#[test]
fn a_line_beside_a_picture_or_in_a_table_that_a_screen_reader_reads_shows() {
    let length = PROSE.chars().count() as u32 + 1;
    let text = chapter(PROSE, 8, vec![]);
    let with = |at: usize, block: RenderBlock| {
        let mut chapter = text.clone();
        chapter.blocks.insert(at, block);
        chapter
    };
    let table = with_table(&text, 1, 2);
    for (name, chapter) in [
        ("a picture", with(3, picture(300, "A map", 3 * length))),
        ("a table", table),
    ] {
        let mut cx = TestAppContext::single();
        let book = book_of(&chapter, 1);
        let (view, vcx) = open_reader(&mut cx, fake(), book, chapter, WIDTH, HEIGHT);
        rest(vcx);
        let lines = line_starts(&view, vcx, 0);
        update_reader(&view, vcx, |r, _, cx| {
            for step in 0..10 {
                for line in &lines[..24] {
                    r.scroll_by(-10_000., cx);
                    r.scroll_by(step as f32 * 60., cx);
                    r.reach(0, *line, false, cx);
                    assert!(
                        shows_line(r, 0, *line),
                        "{name}: the line at {line} from {step}"
                    );
                }
            }
        });
    }
}

/// In a low window, few lines are taller than the view.
const LOW: f32 = 420.;

fn reads_to_the_end(chapter: RenderChapter, height: f32, voice: bool, last: usize) -> (u64, u64) {
    let book = book_of(&chapter, 1);
    let mut cx = TestAppContext::single();
    let fake = fake();
    let listening = fake.listening.clone();
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, WIDTH, height);
    rest(vcx);
    let mut lines = line_starts(&view, vcx, 0);
    lines.sort_unstable();
    lines.drain(..lines.len().saturating_sub(last));
    let reads = |start: u32| {
        *listening.lock().unwrap() = Some(ListenState {
            status: ListenStatus::Playing,
            start,
            end: start + 4,
            ..ListenState::default()
        });
    };
    if voice {
        reads(lines[0]);
        update_reader(&view, vcx, |r, _, cx| r.play_pause(cx));
        rest(vcx);
    }
    let mut percents = (0, 0);
    for line in lines {
        if voice {
            reads(line);
            vcx.executor().advance_clock(Duration::from_millis(100));
        } else {
            reach(&view, vcx, 0, line);
        }
        assert!(
            line_shows(&view, vcx, 0, line),
            "voice: {voice}, the line at {line}"
        );
        percents = (percents.1, read_reader(&view, vcx, |r| r.model.percent()));
    }
    percents
}

fn a_picture_under_the_view_ends_the_book_with_its_last_line(voice: bool, alt: &str) {
    let length = PROSE.chars().count() as u32 + 1;
    let mut chapter = chapter(PROSE, 12, vec![]);
    chapter.blocks.push(picture(300, alt, 12 * length));
    // A screen reader that comes from far away does not read the book to its end.
    let last = if voice { 6 } else { 20 };
    let (before, end) = reads_to_the_end(chapter, HEIGHT, voice, last);
    assert!(before < 100, "the picture is under the view: {before} %");
    assert_eq!(end, 100);
}

#[test]
fn a_last_picture_without_a_text_does_not_keep_a_screen_reader_from_the_end_of_the_book() {
    a_picture_under_the_view_ends_the_book_with_its_last_line(false, "");
}

#[test]
fn a_last_picture_without_a_text_does_not_keep_the_voice_from_the_end_of_the_book() {
    a_picture_under_the_view_ends_the_book_with_its_last_line(true, "");
}

#[test]
fn a_last_picture_with_a_text_does_not_keep_the_voice_from_the_end_of_the_book() {
    a_picture_under_the_view_ends_the_book_with_its_last_line(true, "A map");
}

fn a_tall_table_row_shows_line_by_line(voice: bool) {
    let chapter = with_table(&chapter(PROSE, 4, vec![]), 1, 1);
    let (_, end) = reads_to_the_end(chapter, LOW, voice, usize::MAX);
    assert_eq!(end, 100);
}

#[test]
fn a_table_row_that_is_taller_than_the_view_shows_line_by_line_to_a_screen_reader() {
    a_tall_table_row_shows_line_by_line(false);
}

#[test]
fn a_table_row_that_is_taller_than_the_view_shows_line_by_line_to_the_voice() {
    a_tall_table_row_shows_line_by_line(true);
}

#[test]
fn a_new_word_of_the_last_line_leaves_the_column_where_the_user_put_it() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let listening = fake.listening.clone();
    let (view, vcx) = open_book(&mut cx, fake, 1, 12);
    rest(vcx);
    let lines = line_starts(&view, vcx, 0);
    let (first, last) = (lines[lines.len() - 3], lines[lines.len() - 1]);
    let reads = |start: u32| {
        *listening.lock().unwrap() = Some(ListenState {
            status: ListenStatus::Playing,
            start: first,
            end: last + 8,
            word: Some(start..start + 2),
            ..ListenState::default()
        });
    };
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, first, cx));
    rest(vcx);
    swipe(vcx, 60.);
    reads(first);
    update_reader(&view, vcx, |r, _, cx| r.play_pause(cx));
    wait(vcx, 600);
    reads(last);
    wait(vcx, 112);
    assert!(read_reader(&view, vcx, |r| r.at_last_spread()));
    swipe(vcx, 50.);
    let there = place(&view, vcx);
    assert!(line_shows(&view, vcx, 0, last));
    reads(last + 3);
    wait(vcx, 112);
    assert_eq!(place(&view, vcx), there);
}
