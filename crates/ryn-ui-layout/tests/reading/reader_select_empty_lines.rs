use crate::common;
use crate::common::speech_of_a_word::with_two_readings;
use crate::reader_last_pictures::{EMPTY_LINE, PLATE, Window, open_book};

use common::*;
use gpui::{Modifiers, MouseButton, Pixels, Point, TestAppContext, point, px};
use ryn_api::ReadingView;
use ryn_ui::reader::HOLD;

const FIRST: &str = "First words here";
const SECOND: &str = "Second words here";

/// A place on the first page: a line, and its first or its last letter.
#[derive(Clone, Copy)]
enum On {
    Start(usize),
    End(usize),
}

use On::{End, Start};

fn open<'a>(cx: &'a mut TestAppContext, body: &str, view: ReadingView) -> Window<'a> {
    open_book(cx, with_two_readings(), (0, body), view, (900., 900.))
}

fn paragraph(text: &str) -> String {
    format!("<p>{text}</p>")
}

fn at((view, vcx): &mut Window, on: On) -> Point<Pixels> {
    read_reader(view, vcx, |r| {
        let (left, top) = r.text_origin(900., 0).unwrap();
        let page = &r.layout(0).unwrap().pages[0];
        let (On::Start(line) | On::End(line)) = on;
        let line = &page.lines[line];
        let last = line.fragments.last().unwrap();
        let x = match on {
            On::Start(_) => line.fragments[0].x + 1.0,
            On::End(_) => last.x + last.width - 1.0,
        };
        point(px(left + x), px(top + line.top + line.height / 2.0))
    })
}

fn selected((view, vcx): &mut Window) -> Option<String> {
    read_reader(view, vcx, |r| {
        let range = r.model.marks.selection.clone()?;
        let text = r.model.acted_text(range.clone(), 0).unwrap_or_default();
        let letters = text.replace("\n\n", " ").chars().count() as u32;
        assert_eq!(range.end - range.start, letters, "{range:?} {text:?}");
        Some(text)
    })
}

fn drag(window: &mut Window, from: On, to: On) -> Option<String> {
    let (from, to) = (at(window, from), at(window, to));
    let (none, left) = (Modifiers::none(), MouseButton::Left);
    window.1.simulate_mouse_down(from, left, none);
    let beside = from + point(px(60.), px(0.));
    window.1.simulate_mouse_move(beside, left, none);
    window.1.simulate_mouse_move(to, left, none);
    window.1.simulate_mouse_up(to, left, none);
    settle(window.1);
    let text = selected(window);
    let bar = read_reader(&window.0, window.1, |r| r.popovers.selection_open);
    assert_eq!(bar, text.is_some(), "the bar of a selection");
    text
}

type Case<'a> = (On, On, Option<&'a str>);

fn drags(body: &str, cases: &[Case]) {
    drags_in(&[ReadingView::Pages, ReadingView::Scroll], body, cases);
}

fn drags_in(views: &[ReadingView], body: &str, cases: &[Case]) {
    for &view in views {
        let mut cx = TestAppContext::single();
        let mut window = open(&mut cx, body, view);
        for (at, &(from, to, text)) in cases.iter().enumerate() {
            assert_eq!(
                drag(&mut window, from, to).as_deref(),
                text,
                "{view:?}, {at}"
            );
            if text.is_some() {
                press(window.1, "escape");
            }
        }
    }
}

#[test]
fn a_drag_to_or_from_an_empty_line_between_two_paragraphs_takes_only_its_own_text() {
    let body = [&paragraph(FIRST), EMPTY_LINE, &paragraph(SECOND)].concat();
    drags(
        &body,
        &[
            (Start(0), End(1), Some(FIRST)),
            (End(1), Start(0), Some(FIRST)),
            (End(2), Start(1), Some(SECOND)),
            (Start(1), End(2), Some(SECOND)),
            (Start(1), End(1), None),
        ],
    );
}

#[test]
fn a_drag_over_a_picture_and_an_empty_line_takes_only_its_own_text() {
    let plate = PLATE.replace("<img", "<img style=\"width: 10%\"");
    let body = [&paragraph(FIRST), &plate, EMPTY_LINE, &paragraph(SECOND)].concat();
    let both = format!("{FIRST}\n\n{SECOND}");
    drags(
        &body,
        &[
            (Start(0), End(1), Some(FIRST)),
            (End(2), Start(1), Some(SECOND)),
            (Start(0), End(2), Some(&both)),
        ],
    );
}

#[test]
fn a_drag_on_an_empty_line_before_the_first_text_selects_no_letter() {
    let body = [EMPTY_LINE, EMPTY_LINE, &paragraph(FIRST)].concat();
    drags(
        &body,
        &[
            (Start(0), End(0), None),
            (Start(0), End(1), None),
            (Start(1), End(2), Some(FIRST)),
            (End(2), Start(0), Some(FIRST)),
        ],
    );
}

#[test]
fn a_drag_on_an_empty_line_after_the_last_text_takes_only_its_own_text() {
    let body = [&paragraph(FIRST), EMPTY_LINE, EMPTY_LINE].concat();
    drags(
        &body,
        &[
            (Start(0), End(2), Some(FIRST)),
            (End(2), Start(0), Some(FIRST)),
            (Start(1), End(2), None),
        ],
    );
}

/// The caret is at the start of the line `caret`, then each key selects.
fn keys(body: &str, caret: Option<usize>, steps: &[(&str, Option<&str>)]) {
    let mut cx = TestAppContext::single();
    let mut window = open(&mut cx, body, ReadingView::Pages);
    update_reader(&window.0, window.1, |r, _, _| {
        let line = |at: usize| r.layout(0).unwrap().pages[0].lines[at].fragments[0].start;
        r.model.place.a11y_caret = caret.map(|at| (0, line(at)));
    });
    for (key, text) in steps {
        press(window.1, key);
        assert_eq!(selected(&mut window).as_deref(), *text, "{key}");
    }
}

#[test]
fn a_key_does_not_select_an_empty_line_before_the_first_text() {
    let body = [EMPTY_LINE, &paragraph(FIRST)].concat();
    keys(&body, None, &[("shift-down", Some(FIRST))]);
}

#[test]
fn a_key_on_an_empty_line_selects_the_text_beside_it() {
    let body = [&paragraph(FIRST), EMPTY_LINE, &paragraph(SECOND)].concat();
    keys(
        &body,
        Some(1),
        &[
            ("shift-end", None),
            ("shift-home", None),
            ("shift-down", Some(SECOND)),
        ],
    );
    keys(&body, Some(1), &[("shift-right", Some("S"))]);
    keys(&body, Some(1), &[("shift-up", Some(FIRST))]);
}

#[test]
fn the_menu_of_an_empty_line_shows_only_for_a_selection_around_it() {
    let body = [&paragraph(FIRST), EMPTY_LINE, &paragraph(SECOND)].concat();
    let mut cx = TestAppContext::single();
    let mut window = open(&mut cx, &body, ReadingView::Pages);
    let empty_line = at(&mut window, Start(1));
    let menu = |window: &mut Window| {
        let (none, right) = (Modifiers::none(), MouseButton::Right);
        window.1.simulate_mouse_down(empty_line, right, none);
        window.1.simulate_mouse_up(empty_line, right, none);
        settle(window.1);
        read_reader(&window.0, window.1, |r| r.popovers.word_menu.is_some())
    };
    assert!(!menu(&mut window));
    assert_eq!(selected(&mut window), None);
    let both = format!("{FIRST}\n\n{SECOND}");
    assert_eq!(drag(&mut window, Start(0), End(2)), Some(both.clone()));
    assert!(menu(&mut window));
    assert_eq!(selected(&mut window), Some(both));
}

#[test]
fn a_hold_on_an_empty_line_looks_up_no_word() {
    let body = [EMPTY_LINE, &paragraph(PROSE)].concat();
    for (line, looks_up) in [(0, false), (1, true)] {
        let mut cx = TestAppContext::single();
        let mut window = open(&mut cx, &body, ReadingView::Pages);
        let on = at(&mut window, Start(line));
        let none = Modifiers::none();
        window.1.simulate_mouse_down(on, MouseButton::Left, none);
        settle(window.1);
        window.1.executor().advance_clock(HOLD);
        settle(window.1);
        let lookup = read_reader(&window.0, window.1, |r| r.model.marks.lookup.is_some());
        assert_eq!(lookup, looks_up, "line {line}");
    }
}

const ENDS_WITH_A_SPACE: &str = "<p>First words here&#160;</p>";

/// `first` is `FIRST` with white space after it. That space can have the offset of the gap to the next
/// text.
fn a_word_stays_in_its_paragraph(view: ReadingView, first: &str) {
    let second = paragraph(SECOND);
    drags_in(
        &[view],
        &[first, EMPTY_LINE, &second].concat(),
        &[
            (End(2), Start(1), Some(SECOND)),
            (Start(1), End(2), Some(SECOND)),
            (Start(1), End(1), None),
            (Start(0), End(1), Some(FIRST)),
        ],
    );
    drags_in(
        &[view],
        &[first, &second].concat(),
        &[
            (Start(1), End(1), Some(SECOND)),
            (End(1), Start(1), Some(SECOND)),
            (Start(0), End(0), Some(FIRST)),
        ],
    );
}

#[test]
fn a_word_does_not_go_over_a_no_break_space_at_the_end_of_its_paragraph() {
    a_word_stays_in_its_paragraph(ReadingView::Pages, ENDS_WITH_A_SPACE);
}

#[test]
fn a_word_does_not_go_over_the_end_of_its_paragraph_in_the_view_scroll() {
    a_word_stays_in_its_paragraph(ReadingView::Scroll, ENDS_WITH_A_SPACE);
}

#[test]
fn a_word_does_not_go_over_an_ideographic_space_at_the_end_of_its_paragraph() {
    a_word_stays_in_its_paragraph(ReadingView::Pages, "<p>First words here\u{3000}</p>");
}

#[test]
fn a_word_does_not_go_over_the_end_of_a_preformatted_text() {
    a_word_stays_in_its_paragraph(ReadingView::Pages, "<pre>First words here\n</pre>");
}

#[test]
fn a_word_does_not_go_over_a_line_break_at_the_end_of_its_paragraph() {
    a_word_stays_in_its_paragraph(ReadingView::Pages, "<p>First words here&#160;<br/></p>");
}

#[test]
fn a_word_does_not_go_over_a_link_at_the_end_of_its_paragraph() {
    let link = "<p>First words <a href=\"#x\">here&#160;</a></p>";
    a_word_stays_in_its_paragraph(ReadingView::Pages, link);
}

#[test]
fn a_word_of_the_keys_does_not_go_over_the_end_of_its_paragraph() {
    let body = [ENDS_WITH_A_SPACE, &paragraph(SECOND)].concat();
    let next_word = shortcut("alt-shift-right");
    keys(&body, Some(1), &[(&next_word, Some("Second"))]);
}

#[test]
fn a_word_does_not_go_over_a_line_break() {
    let body = format!("<p>{FIRST}&#160;<br/>{SECOND}</p>");
    drags(&body, &[(Start(1), End(1), Some(SECOND))]);
}

#[test]
fn the_word_of_the_menu_does_not_go_over_the_end_of_its_paragraph() {
    let indented = paragraph("&#160;&#160;Then words");
    let body = [ENDS_WITH_A_SPACE, &paragraph(SECOND), &indented].concat();
    let mut cx = TestAppContext::single();
    let window = open(&mut cx, &body, ReadingView::Pages);
    let mut word = |at: u32| read_reader(&window.0, window.1, |r| r.model.bare_word(0, at..at + 1));
    assert_eq!([word(13), word(16), word(17)], [12..16, 12..16, 17..23]);
    assert_eq!([word(33), word(34)], [30..34, 35..39], "the indent");
}

#[test]
fn a_press_on_the_indent_of_a_verse_line_takes_the_word_after_it() {
    let body = "<pre>One two\n  three four\n</pre>";
    let mut cx = TestAppContext::single();
    let window = open(&mut cx, body, ReadingView::Pages);
    update_reader(&window.0, window.1, |r, _, _| {
        let indent = r.layout(0).unwrap().pages[0].lines[1].fragments[0].start;
        assert_eq!(indent, 7);
        assert_eq!(r.model.bare_word(0, 7..8), 8..13);
        r.model.select_drag(0, Some(7), 7, 7);
        assert_eq!(r.model.marks.selection, Some(7..13));
    });
}

#[test]
fn a_drag_from_the_space_of_two_paragraphs_takes_the_words_on_its_way() {
    let body = [ENDS_WITH_A_SPACE, &paragraph(&format!("&#160;{SECOND}"))].concat();
    let mut cx = TestAppContext::single();
    let window = open(&mut cx, &body, ReadingView::Pages);
    update_reader(&window.0, window.1, |r, _, _| {
        for (to, words) in [(16, None), (33, Some(16..34)), (7, Some(6..16))] {
            r.model.select_drag(0, Some(16), 16, to);
            assert_eq!(r.model.marks.selection, words, "to {to}");
        }
    });
}
