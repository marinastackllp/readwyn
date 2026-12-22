//! Find in the reader: the find bar and its field, the result that it says, the match
//! and the caret of a screen reader, and Stay here after a jump.

use crate::common;

use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

/// A find bar on "discouragement" with one match at `start` of chapter 0 that the page
/// does not show yet.
fn one_match(start: u32) -> ryn_view::reader::find::Find {
    let mut find = ryn_view::reader::find::Find::new();
    find.query = "discouragement".into();
    find.matches = vec![BookMatch {
        chapter: 0,
        start,
        end: start + 14,
    }];
    find.current = Some(0);
    find
}

/// The reader after a search moved the page far from the reading place: the footer has
/// "Back to p. 1" and "Stay here".
fn kept_place(vcx: &mut VisualTestContext, view: &Entity<LibraryWindow>) {
    let length = PROSE.chars().count() as u32 + 1;
    update_reader(view, vcx, |r, _, cx| {
        r.model.find = Some(one_match(30 * length + 5));
        cx.notify();
    });
    update_reader(view, vcx, |r, _, cx| r.step_match(true, cx));
    settle(vcx);
    assert!(read_reader(view, vcx, |r| r.back_place()).is_some());
}

#[test]
fn stay_here_says_that_the_page_becomes_the_reading_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    kept_place(vcx, &view);
    let nodes = tree(vcx);
    let description = labeled(&nodes, Role::Button, "Stay here").and_then(|n| n.description());
    assert!(
        description.is_some_and(|d| d.contains("reading place")),
        "{description:?}"
    );
}

/// Return on "Stay here" removes the button with the focus. The page takes the focus in the
/// frame that removes the button: otherwise the focus falls to the window first, and Orca
/// says "Readwyn frame." before the page.
#[test]
fn stay_here_gives_the_focus_to_the_page_without_the_window_between() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    kept_place(vcx, &view);
    // Escape closes the find bar, and the page has the focus.
    press(vcx, "escape");
    assert!(
        tab_to_node(vcx, (Role::Button, "Stay here"), 8),
        "{:?}",
        focused(vcx)
    );
    vcx.update(|window, _| window.a11y_take_focus_moves());
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(read_reader(&view, vcx, |r| r.back_place()), None);
    let moves = vcx.update(|window, _| window.a11y_take_focus_moves());
    let nodes = tree(vcx);
    let window_node = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Window)
        .map(|(id, _)| *id)
        .expect("the window");
    assert!(
        !moves.contains(&window_node),
        "the focus went to the window on the way: {moves:?}"
    );
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Document));
}

/// The first match says the key to the next one. A match that the page does not show yet
/// says that Return shows it.
#[test]
fn the_first_match_of_a_search_says_its_keys() {
    let mut cx = TestAppContext::single();
    // The fake finds each "unusual" of the 40 paragraphs.
    let length = PROSE.chars().count() as u32 + 1;
    let mut backend = two_books();
    backend.book_matches = PROSE
        .match_indices("unusual")
        .map(|(at, word)| {
            let start = PROSE[..at].chars().count() as u32;
            (start, start + word.chars().count() as u32)
        })
        .flat_map(|(start, end)| {
            (0..40).map(move |i| BookMatch {
                chapter: 0,
                start: i * length + start,
                end: i * length + end,
            })
        })
        .collect();
    backend.book_matches.sort_by_key(|m| m.start);
    let (view, vcx) = open_with_highlights(&mut cx, backend, Vec::new());
    update_reader(&view, vcx, |r, _, cx| {
        r.start_find("unusual", None, true, cx)
    });
    settle(vcx);
    assert!(read_reader(&view, vcx, |r| r.find_done("unusual")));
    let said = live_statuses(vcx);
    assert!(
        said.iter()
            .any(|s| s.starts_with("Match 1 of ") && s.contains("Return shows it on the page")),
        "{said:?}"
    );
}

/// The words of the text field that has the focus, from its runs of text.
fn field_text(vcx: &mut VisualTestContext) -> Option<String> {
    let nodes = tree(vcx);
    let focus = vcx.update(|window, _| window.a11y_focus())?;
    let field = nodes.get(&focus)?;
    (field.role() == Role::TextInput).then(|| {
        field
            .children()
            .iter()
            .filter_map(|c| nodes.get(c))
            .filter(|n| n.role() == Role::TextRun)
            .map(|n| n.value().unwrap_or_default().to_owned())
            .collect()
    })
}

#[test]
fn find_puts_the_focus_in_its_field_at_once() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch(&mut cx);
    press(vcx, &shortcut("cmd-f"));
    assert_eq!(
        focused(vcx),
        Some((Role::TextInput, "Search in the book".to_owned()))
    );
}

/// A search, Return, and ⌘G each say the result: the match, or no match, the count, and the
/// text.
#[test]
fn the_find_bar_says_its_result() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    let mut find = ryn_view::reader::find::Find::new();
    find.query = "lamp".into();
    find.matches = vec![
        BookMatch {
            chapter: 0,
            start: 5,
            end: 9,
        };
        3
    ];
    find.current = Some(1);
    find.contexts.insert(
        1,
        MatchContext {
            before: "the keeper lit the ".into(),
            text: "lamp".into(),
            after: " at dusk".into(),
            chapter_title: None,
            percent: 10.0,
        },
    );
    update_reader(&view, vcx, |r, _, cx| {
        r.model.find = Some(find);
        cx.notify();
    });
    let said = live_statuses(vcx);
    assert!(
        said.iter()
            .any(|s| s == "Match 2 of 3: the keeper lit the lamp at dusk"),
        "{said:?}"
    );
    // A query without a match says so.
    update_reader(&view, vcx, |r, _, cx| {
        if let Some(find) = &mut r.model.find {
            find.matches.clear();
            find.contexts.clear();
            find.current = None;
        }
        cx.notify();
    });
    let said = live_statuses(vcx);
    assert!(said.iter().any(|s| s == "No matches"), "{said:?}");
}

/// ⌘F on an open find bar selects the old words, so that new typing replaces them and does
/// not go after them ("extra hourextra hour").
#[test]
fn find_again_selects_the_old_words_so_that_typing_replaces_them() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch(&mut cx);
    press(vcx, &shortcut("cmd-f"));
    vcx.simulate_input("lamp");
    settle(vcx);
    assert_eq!(field_text(vcx).as_deref(), Some("lamp"));
    press(vcx, "tab");
    press(vcx, &shortcut("cmd-f"));
    vcx.simulate_input("dusk");
    settle(vcx);
    assert_eq!(field_text(vcx).as_deref(), Some("dusk"));
}

/// A match of Find puts the caret and the selection on the match. Otherwise Orca does not
/// read the match, and Shift with → selects the first word of the page.
#[test]
fn a_match_puts_the_caret_of_the_screen_reader_on_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    // "discouragement," of the eleventh paragraph.
    let length = PROSE.chars().count() as u32 + 1;
    let target = 10 * length + 5;
    let mut find = ryn_view::reader::find::Find::new();
    find.query = "discouragement".into();
    find.matches = vec![BookMatch {
        chapter: 0,
        start: target,
        end: target + 14,
    }];
    update_reader(&view, vcx, |r, _, cx| {
        r.model.find = Some(find);
        r.show_match(0, cx);
    });
    settle(vcx);
    let caret = read_reader(&view, vcx, |r| r.model.place.a11y_caret);
    assert_eq!(caret, Some((0, target)));
    // Shift with → selects the match.
    update_reader(&view, vcx, |r, _, cx| r.close_find(cx));
    press(vcx, "shift-right");
    let selection = read_reader(&view, vcx, |r| r.model.marks.selection.clone());
    assert_eq!(selection.map(|s| s.start), Some(target));
}

#[test]
fn a_search_says_that_it_keeps_the_place_and_stay_here_says_that_it_moved() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    let length = PROSE.chars().count() as u32 + 1;
    let target = 20 * length + 5;
    let mut find = ryn_view::reader::find::Find::new();
    find.query = "discouragement".into();
    find.matches = vec![BookMatch {
        chapter: 0,
        start: target,
        end: target + 14,
    }];
    update_reader(&view, vcx, |r, _, cx| {
        r.model.find = Some(find);
        r.show_match(0, cx);
    });
    settle(vcx);
    let said = live_statuses(vcx);
    assert!(
        said.iter()
            .any(|s| s.starts_with("Your reading place stays at ")),
        "{said:?}"
    );
    update_reader(&view, vcx, |r, _, cx| r.stay_here(cx));
    assert!(
        live_statuses(vcx)
            .iter()
            .any(|s| s == "Your reading place is now here"),
        "{:?}",
        live_statuses(vcx)
    );
}

/// The first Return in the find bar says the match, not only that the reading place stays.
/// The name of "Back to …" has no glyph of its key.
#[test]
fn the_first_return_of_a_search_says_its_match_and_back_says_no_key() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    let length = PROSE.chars().count() as u32 + 1;
    let target = 20 * length + 5;
    let mut find = ryn_view::reader::find::Find::new();
    find.query = "discouragement".into();
    find.matches = vec![BookMatch {
        chapter: 0,
        start: target,
        end: target + 14,
    }];
    find.current = Some(0);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.find = Some(find);
        cx.notify();
    });
    update_reader(&view, vcx, |r, _, cx| r.step_match(true, cx));
    settle(vcx);
    let said = live_statuses(vcx);
    assert!(
        said.iter()
            .any(|s| s.starts_with("Match 1 of 1. Your reading place stays at ")),
        "{said:?}"
    );
    let nodes = tree(vcx);
    let back = nodes.values().find(|n| {
        n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Back to p. "))
    });
    assert_eq!(
        back.and_then(|n| n.description()),
        Some("Goes back to where you were reading before the search")
    );
}

/// A match on the spread that shows does not move the page: the match is said alone,
/// without "Your reading place stays at p. 1. The footer has Back to p. 1 and Stay here.",
/// and no place is kept.
#[test]
fn a_match_on_the_spread_that_shows_keeps_no_place_and_says_only_the_match() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.find = Some(one_match(5));
        cx.notify();
    });
    update_reader(&view, vcx, |r, _, cx| r.step_match(true, cx));
    settle(vcx);
    let said = live_statuses(vcx);
    assert!(said.iter().any(|s| s == "Match 1 of 1"), "{said:?}");
    assert!(
        !said.iter().any(|s| s.contains("Your reading place stays")),
        "{said:?}"
    );
    assert_eq!(read_reader(&view, vcx, |r| r.back_place()), None);
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread), spread);
}

#[test]
fn a_kept_place_says_the_keys_that_reach_back_and_stay_here() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let length = PROSE.chars().count() as u32 + 1;
    update_reader(&view, vcx, |r, _, cx| {
        r.model.find = Some(one_match(30 * length + 5));
        cx.notify();
    });
    update_reader(&view, vcx, |r, _, cx| r.step_match(true, cx));
    settle(vcx);
    let said = live_statuses(vcx);
    assert!(
        said.iter().any(
            |s| s.starts_with("Match 1 of 1. Your reading place stays at ")
                && s.contains("Escape, then Tab")
                && s.contains("Stay here")
        ),
        "{said:?}"
    );
    assert!(read_reader(&view, vcx, |r| r.back_place()).is_some());
}

/// After Escape closed the find bar, ⌘F opens a bar whose field holds the old query. The
/// new bar searches that query again, so that Return and the step buttons act on it.
#[test]
fn a_find_bar_that_opens_again_searches_the_query_of_its_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.start_find("unusual", None, false, cx)
    });
    settle(vcx);
    assert!(read_reader(&view, vcx, |r| r.find_done("unusual")));
    update_reader(&view, vcx, |r, _, cx| r.close_find(cx));
    assert!(read_reader(&view, vcx, |r| r.model.find.is_none()));
    update_reader(&view, vcx, |r, window, cx| r.open_find(window, cx));
    settle(vcx);
    assert!(
        read_reader(&view, vcx, |r| r.find_done("unusual")),
        "the new bar has the search of its field: {:?}",
        read_reader(&view, vcx, |r| r
            .model
            .find
            .as_ref()
            .map(|f| f.query.clone()))
    );
}

/// Lets the pause after the typing pass: the live status of the find bar then says the
/// result.
fn pause(vcx: &mut VisualTestContext) {
    vcx.executor().advance_clock(Duration::from_millis(700));
    settle(vcx);
}

/// A second query without a match says "No matches" again, and so does ⌘G after it: each of
/// them is a new node of the live status, which Orca says.
#[test]
fn a_second_query_without_a_match_and_the_next_key_say_no_matches_again() {
    let mut cx = TestAppContext::single();
    // The fake finds no match for any query.
    let (_view, vcx) = open_laid_out(&mut cx);
    press(vcx, &shortcut("cmd-f"));
    vcx.simulate_input("harbour office");
    pause(vcx);
    let first = status_id(vcx, "No matches").expect("the first query says No matches");
    press(vcx, &shortcut("cmd-f"));
    vcx.simulate_input("harbour");
    pause(vcx);
    let second = status_id(vcx, "No matches").expect("the second query says No matches");
    assert_ne!(first, second, "the second result is a new node");
    press(vcx, &shortcut("cmd-g"));
    let third = status_id(vcx, "No matches").expect("⌘G says No matches");
    assert_ne!(second, third, "⌘G says the result again");
    press(vcx, "enter");
    let fourth = status_id(vcx, "No matches").expect("Return says No matches");
    assert_ne!(third, fourth, "Return says the result again");
}

/// The value of the field of the find bar, as a screen reader reads it.
fn find_field_value(vcx: &mut VisualTestContext) -> Option<String> {
    let nodes = tree(vcx);
    nodes
        .values()
        .find(|n| n.role() == Role::TextInput && name(&nodes, n) == "Search in the book")
        .map(|n| n.value().unwrap_or_default().to_owned())
}

/// Ctrl+F (⌘F on macOS) opens the find bar, and the keys that follow it in the same frame,
/// before the find bar draws, reach its field: a fast typist loses no letter, and a space
/// does not turn the page. GPUI draws a changed window before it dispatches a key
/// (`Window::dispatch_key_event`), so the next key finds the field in the frame.
#[test]
fn the_keys_right_after_the_shortcut_of_find_reach_its_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    let page = read_reader(&view, vcx, |r| r.model.place.spread.page);
    let keys: Vec<String> = std::iter::once(shortcut("cmd-f"))
        .chain(["s", "h", "e", "l", "l", "space", "t", "h", "e"].map(str::to_owned))
        .collect();
    vcx.update(|window, cx| {
        for key in &keys {
            window.dispatch_keystroke(gpui::Keystroke::parse(key).expect("a key"), cx);
        }
    });
    settle(vcx);
    assert_eq!(find_field_value(vcx).as_deref(), Some("shell the"));
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.place.spread.page),
        page,
        "a key of the text turned the page"
    );
}

/// "Stay here" stands 12 px after "Back to p. …", the gap of the footer line
/// (`ReaderFind.dc.html`, `.rfoot .ln`).
#[test]
fn stay_here_stands_12_px_after_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    kept_place(vcx, &view);
    let back = bounds(vcx, "reader-back");
    let stay = bounds(vcx, "reader-stay");
    assert_eq!(f(stay.left()) - f(back.right()), 12., "{back:?} {stay:?}");
}
