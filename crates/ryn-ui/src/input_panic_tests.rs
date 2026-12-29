use gpui::{Entity, TestAppContext, VisualTestContext};

use super::*;

type Cx<'a> = &'a mut VisualTestContext;
type Act = fn(&mut TextInput, &mut Window, &mut Context<TextInput>);

fn note(cx: &mut TestAppContext) -> (Entity<TextInput>, Cx<'_>) {
    cx.update(|cx| {
        crate::install(cx);
        crate::theme::apply(ryn_api::Appearance::default(), cx);
    });
    cx.add_window_view(|_, cx| TextInput::multiline("", cx))
}

type TextMarkedSelected<'a> = (&'a str, Option<Range<usize>>, Range<usize>);

#[track_caller]
fn after(
    case: &str,
    field: &Entity<TextInput>,
    cx: Cx,
    text: &str,
    acts: &[Act],
    state: TextMarkedSelected,
) {
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            window.focus(&field.focus_handle);
            field.set_text(text, cx);
            field.move_to(text.len(), cx);
            for act in acts {
                act(field, window, cx);
            }
        })
    });
    cx.run_until_parked();
    field.read_with(cx, |field, _| {
        let (marked, selected) = (field.marked_range.clone(), field.selected_range.clone());
        assert_eq!((field.text().as_str(), marked, selected), state, "{case}");
    });
}

fn compose(field: &mut TextInput, text: &str, window: &mut Window, cx: &mut Context<TextInput>) {
    let caret = text.encode_utf16().count();
    field.replace_and_mark_text_in_range(None, text, Some(caret..caret), window, cx);
}

const COMPOSE_K: Act = |field, window, cx| compose(field, "k", window, cx);
const EMPTY: Act = |field, window, cx| compose(field, "", window, cx);
const COMPOSE_KANA: Act = |field, window, cx| compose(field, "か", window, cx);
const ACCEPT: Act = |field, window, cx| field.unmark_text(window, cx);
const TYPE_X: Act = |field, window, cx| field.replace_text_in_range(None, "x", window, cx);
const HOME: Act = |field, window, cx| field.home(&Home, window, cx);
const END: Act = |field, window, cx| field.end(&End, window, cx);
const BACKSPACE: Act = |field, window, cx| field.backspace(&Backspace, window, cx);
const COPY: Act = |field, window, cx| field.run_menu(MenuCommand::Copy, window, cx);
const CUT: Act = |field, window, cx| field.run_menu(MenuCommand::Cut, window, cx);

#[test]
fn the_selection_of_marked_text_is_relative_to_the_marked_text() {
    assert_eq!(
        mark_text("é", 2..2, "k", Some(&(1..1))),
        ("ék".to_owned(), Some(2..3), 3..3)
    );
    assert_eq!(
        mark_text("k", 0..1, "か", Some(&(1..1))),
        ("か".to_owned(), Some(0..3), 3..3)
    );
    assert_eq!(
        mark_text("éék", 4..5, "か", Some(&(1..1))),
        ("ééか".to_owned(), Some(4..7), 7..7)
    );
    assert_eq!(
        mark_text("k", 0..1, "", Some(&(0..0))),
        (String::new(), None, 0..0)
    );
    assert_eq!(
        mark_text("ab", 1..1, "かな", Some(&(0..2))),
        ("aかなb".to_owned(), Some(1..7), 1..7)
    );
    assert_eq!(
        mark_text("", 0..0, "k", Some(&(5..9))),
        ("k".to_owned(), Some(0..1), 1..1)
    );
    assert_eq!(
        mark_text("a", 1..1, "k", None),
        ("ak".to_owned(), Some(1..2), 2..2)
    );
}

#[test]
fn an_edit_range_stays_inside_the_content_on_char_boundaries() {
    assert_eq!(edit_range("é", None, None, &(4..4)), 2..2);
    assert_eq!(edit_range("éé", None, Some(&(1..9)), &(0..0)), 0..4);
    assert_eq!(edit_range("ab", Some(&(1..5)), None, &(0..0)), 1..2);
    assert_eq!(edit_range("aé", Some(&(1..2)), None, &(0..0)), 1..3);
}

#[test]
fn a_note_with_an_emptied_composition_takes_each_key() {
    let mut cx = TestAppContext::single();
    let (field, cx) = note(&mut cx);
    let empty = ("", None, 0..0);
    for (key, act, state) in [
        ("home", HOME, empty.clone()),
        ("end", END, empty.clone()),
        ("copy", COPY, empty.clone()),
        ("cut", CUT, empty.clone()),
        ("backspace", BACKSPACE, empty),
        ("a letter", COMPOSE_K, ("k", Some(0..1), 1..1)),
    ] {
        after(key, &field, cx, "", &[COMPOSE_K, EMPTY, act], state);
    }
}

#[test]
fn a_text_after_accented_letters_goes_at_the_caret() {
    let mut cx = TestAppContext::single();
    let (field, cx) = note(&mut cx);
    let cases: [(&str, &str, &[Act], TextMarkedSelected); 6] = [
        (
            "a letter",
            "éé",
            &[COMPOSE_K, ACCEPT, TYPE_X],
            ("éékx", None, 6..6),
        ),
        (
            "a new composition",
            "é",
            &[COMPOSE_K, ACCEPT, COMPOSE_K],
            ("ékk", Some(3..4), 4..4),
        ),
        (
            "copy and cut without a selection",
            "éé",
            &[COMPOSE_K, COMPOSE_KANA, COPY, CUT],
            ("ééか", Some(4..7), 7..7),
        ),
        (
            "home",
            "éé",
            &[COMPOSE_K, COMPOSE_KANA, HOME],
            ("ééか", Some(4..7), 0..0),
        ),
        (
            "end",
            "éé",
            &[COMPOSE_K, COMPOSE_KANA, HOME, END],
            ("ééか", Some(4..7), 7..7),
        ),
        (
            "a letter after a kana",
            "éé",
            &[COMPOSE_K, COMPOSE_KANA, ACCEPT, TYPE_X],
            ("ééかx", None, 8..8),
        ),
    ];
    for (case, text, acts, state) in cases {
        after(case, &field, cx, text, acts, state);
    }
}
