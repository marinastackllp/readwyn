//! The keyboard and the screen reader (`docs/ui/accessibility.md`), headless: the Tab order
//! of a screen and of a sheet, and the role, the name, and the state of the shared
//! widgets in the tree for screen readers.

use crate::common;

// The search of the rotor of VoiceOver, from the patch of `accesskit_macos`. It uses no
// AppKit, so it runs here over the tree of a page (`vendor/accesskit_macos/READWYN.md`).
#[path = "../../../../vendor/accesskit_macos/src/search.rs"]
#[allow(dead_code)]
mod search;

use std::collections::HashMap;
use std::sync::Arc;

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

/// The stops that Tab reaches from the focus now, until a stop comes back: their role
/// and their name. At most `most` presses.
fn tab_walk(vcx: &mut VisualTestContext, key: &str, most: usize) -> Vec<(Role, String)> {
    let mut stops: Vec<(Role, String)> = Vec::new();
    for _ in 0..most {
        press(vcx, key);
        let Some(stop) = focused(vcx) else {
            continue;
        };
        if stops.first() == Some(&stop) {
            break;
        }
        stops.push(stop);
    }
    stops
}

fn open_library(
    cx: &mut TestAppContext,
) -> (
    gpui::Entity<ryn_ui::window::LibraryWindow>,
    &mut VisualTestContext,
) {
    open_library_at(cx, LargerText::Off, 1280., 800.)
}

/// The library window with Larger text at `larger`, `width` x `height` px on the screen:
/// the layout is smaller by the zoom.
fn open_library_at(
    cx: &mut TestAppContext,
    larger: LargerText,
    width: f32,
    height: f32,
) -> (
    gpui::Entity<ryn_ui::window::LibraryWindow>,
    &mut VisualTestContext,
) {
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = larger;
    let (view, vcx) = open(cx, two_books(), appearance, width, height);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

#[test]
fn tab_reaches_every_control_of_the_library_and_each_has_a_name() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library(&mut cx);
    let stops = tab_walk(vcx, "tab", 80);
    assert!(stops.len() >= 8, "{stops:?}");
    for (role, name) in &stops {
        assert!(!name.is_empty(), "a {role:?} without a name in {stops:?}");
    }
    let names: Vec<&str> = stops.iter().map(|(_, n)| n.as_str()).collect();
    // The books of the grid are one stop: the book under the cursor.
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("Middlemarch, by George Eliot")),
        "no book in {names:?}"
    );
    for wanted in ["Library", "Notebook", "Settings"] {
        assert!(
            names.iter().any(|n| n.starts_with(wanted)),
            "no stop {wanted} in {names:?}"
        );
    }
    // Shift-Tab walks the same stops the other way.
    let mut back = tab_walk(vcx, "shift-tab", 80);
    back.reverse();
    let mut sorted_back = back.clone();
    sorted_back.sort_by(|a, b| a.1.cmp(&b.1));
    let mut sorted = stops.clone();
    sorted.sort_by(|a, b| a.1.cmp(&b.1));
    assert_eq!(sorted, sorted_back);
}

/// "Enter the 3D library" is a Tab stop of the library, and a screen reader hears a button
/// (`docs/ui/accessibility.md`, "The keyboard").
#[test]
fn tab_reaches_enter_the_library_as_a_button() {
    let mut cx = TestAppContext::single();
    let mut books = two_books();
    books.facets.total = 2;
    let (_view, vcx) = open(&mut cx, books, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let stops = tab_walk(vcx, "tab", 80);
    assert!(
        stops
            .iter()
            .any(|(role, name)| *role == Role::Button && name == "Enter the 3D library"),
        "no button Enter the 3D library in {stops:?}"
    );
}

/// The 3D view is a Tab stop of its own, and its node holds no control: Full Keyboard
/// Access goes into a node that holds controls and never stops on the node itself
/// (`docs/ui/accessibility.md`, "Full Keyboard Access").
#[test]
fn the_3d_view_is_a_tab_stop_whose_node_holds_no_control() {
    let mut cx = TestAppContext::single();
    let mut books = two_books();
    books.facets.total = 22;
    books.books_3d = (1..=22)
        .map(|i| Library3dBook {
            language: None,
            spine_ratio: None,
            id: BookId(i),
            title: format!("Book {i}"),
            authors: vec!["Ann Lee".into()],
            surname: "Lee".into(),
            series: None,
            year: None,
            pages: Some(200),
            genre: Genre::Fantasy,
            genre_chosen: false,
            has_cover: false,
            cover_color: None,
            readable: true,
            status: None,
            percent_read: None,
        })
        .collect();
    let (view, vcx) = open(&mut cx, books, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, w, cx| v.enter_library_3d(w, cx));
    settle(vcx);
    let screen = ryn_view::library3d::state::screen_name();
    assert_eq!(focused(vcx), Some((Role::Group, screen.to_owned())));
    let stops = tab_walk(vcx, "tab", 20);
    assert!(
        stops
            .iter()
            .any(|(role, name)| *role == Role::Group && name == screen),
        "the 3D view is not a Tab stop: {stops:?}"
    );
    let nodes = tree(vcx);
    let (id, _) = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Group && n.label() == Some(screen))
        .expect("the node of the 3D view");
    let inside: Vec<String> = subtree(&nodes, *id)
        .iter()
        .skip(1)
        .filter_map(|c| nodes.get(c))
        .filter(|n| matches!(n.role(), Role::Button | Role::Link | Role::TextInput))
        .map(|n| name(&nodes, n))
        .collect();
    assert!(inside.is_empty(), "controls in the 3D view: {inside:?}");
}

#[test]
fn a_book_of_the_grid_says_its_title_author_and_status() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library(&mut cx);
    let nodes = tree(vcx);
    let tiles: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .map(|n| name(&nodes, n))
        .filter(|n| n.starts_with("Middlemarch"))
        .collect();
    assert!(
        tiles
            .iter()
            .any(|n| n.starts_with("Middlemarch, by George Eliot")),
        "{tiles:?}"
    );
}

#[test]
fn a_sheet_keeps_tab_inside_and_escape_gives_the_focus_back() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library(&mut cx);
    press(vcx, "tab");
    let before = focused(vcx);
    assert!(before.is_some());
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    let nodes = tree(vcx);
    let dialog = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Dialog)
        .map(|(id, _)| *id)
        .expect("the sheet is a dialog");
    let inside = subtree(&nodes, dialog);
    let focus = vcx.update(|window, _| window.a11y_focus());
    assert!(
        focus.is_some_and(|f| inside.contains(&f)),
        "the sheet takes the focus"
    );
    for _ in 0..12 {
        press(vcx, "tab");
        let focus = vcx.update(|window, _| window.a11y_focus());
        let nodes = tree(vcx);
        let inside = subtree(&nodes, dialog);
        assert!(
            focus.is_some_and(|f| inside.contains(&f)),
            "Tab left the sheet"
        );
    }
    press(vcx, "escape");
    let nodes = tree(vcx);
    assert!(
        nodes.values().all(|n| n.role() != Role::Dialog),
        "the sheet closed"
    );
    assert_eq!(focused(vcx), before, "the focus is back");
}

#[test]
fn the_switches_of_settings_accessibility_say_their_name_and_state() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(two_books());
    let (_view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(backend, Tab::Accessibility, window, cx)
    });
    vcx.simulate_resize(size(px(780.), px(720.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    let switches: Vec<(String, Option<Toggled>)> = nodes
        .values()
        .filter(|n| n.role() == Role::Switch)
        .map(|n| (name(&nodes, n), n.toggled()))
        .collect();
    for wanted in [
        "Easy-to-read books",
        "Stronger contrast",
        "Shapes, not only colours",
        "Less motion",
    ] {
        let found = switches.iter().find(|(n, _)| n == wanted);
        assert!(
            found.is_some_and(|(_, t)| t.is_some()),
            "no switch {wanted} with a state in {switches:?}"
        );
    }
    let tabs: Vec<(String, bool)> = nodes
        .values()
        .filter(|n| n.role() == Role::Tab)
        .map(|n| (name(&nodes, n), n.is_selected().unwrap_or(false)))
        .collect();
    assert!(
        tabs.iter().any(|(n, on)| n == "Accessibility" && *on),
        "{tabs:?}"
    );
    // Every stop of the tab has a name.
    for (role, name) in tab_walk(vcx, "tab", 60) {
        assert!(!name.is_empty(), "a {role:?} without a name");
    }
}

/// Each stop of a walk has a name.
fn assert_named(screen: &str, stops: &[(Role, String)]) {
    assert!(!stops.is_empty(), "{screen}: no stop");
    for (role, name) in stops {
        assert!(
            !name.is_empty(),
            "{screen}: a {role:?} without a name in {stops:?}"
        );
    }
}

/// At each size of Larger text (`docs/ui/accessibility.md`, "Larger text"), in a window of
/// 1280 × 800: at 200 % its layout is 640 × 400.
#[test]
fn tab_reaches_every_screen_and_each_stop_has_a_name() {
    for larger in LargerText::ALL {
        tab_reaches_every_screen_at(larger);
    }
}

fn tab_reaches_every_screen_at(larger: LargerText) {
    use ryn_view::state::Screen;
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library_at(&mut cx, larger, 1280., 800.);
    let stops = tab_walk(vcx, "tab", 80);
    assert_named(&format!("Library at {larger:?}"), &stops);
    let names: Vec<&str> = stops.iter().map(|(_, n)| n.as_str()).collect();
    for wanted in ["Library", "Notebook", "Settings", "Add books"] {
        assert!(
            names.iter().any(|n| n.starts_with(wanted)),
            "{larger:?}: no stop {wanted} in {names:?}"
        );
    }
    for screen in [
        Screen::Notebook,
        Screen::Stats,
        Screen::Health,
        Screen::Sync,
    ] {
        update(&view, vcx, |v, _, cx| v.go(screen, cx));
        settle(vcx);
        let stops = tab_walk(vcx, "tab", 80);
        assert_named(&format!("{screen:?}"), &stops);
    }
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    let stops = tab_walk(vcx, "tab", 80);
    assert_named("Book", &stops);
    let names: Vec<&str> = stops.iter().map(|(_, n)| n.as_str()).collect();
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("Read") || n.starts_with("Continue reading")),
        "{names:?}"
    );
}

#[test]
fn the_edit_sheet_takes_the_focus_and_keeps_tab_inside() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    vcx.dispatch_action(ryn_ui::window::EditDetails);
    settle(vcx);
    let nodes = tree(vcx);
    let dialog = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Dialog)
        .map(|(id, _)| *id)
        .expect("the edit sheet is a dialog");
    let stops = tab_walk(vcx, "tab", 120);
    assert_named("Edit details", &stops);
    let focus = vcx.update(|window, _| window.a11y_focus());
    let inside = subtree(&tree(vcx), dialog);
    assert!(
        focus.is_some_and(|f| inside.contains(&f)),
        "Tab left the sheet"
    );
}

#[test]
fn the_focus_stays_on_next_from_slide_to_slide() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::first_run(), cx)
    });
    settle(vcx);
    assert_eq!(
        focused(vcx).map(|(_, n)| n),
        Some("Off".to_owned()),
        "the chosen size of Larger text has the focus"
    );
    press(vcx, "enter");
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
    for _ in 0..5 {
        press(vcx, "right");
        let now = focused(vcx).map(|(_, n)| n);
        assert!(
            now.as_deref() == Some("Next") || now.as_deref() == Some("Start reading"),
            "{now:?}"
        );
    }
    press(vcx, "left");
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
    press(vcx, "enter");
    press(vcx, "enter");
    let nodes = tree(vcx);
    assert!(
        nodes.values().all(|n| n.role() != Role::Dialog),
        "the first run ended"
    );
    assert!(update(&view, vcx, |_, _, cx| ryn_ui::a11y::choices(cx).introduced));
}

/// Larger text is one tab stop, the chosen size: Tab leaves the radio group, and the arrow
/// keys move in it (`docs/ui/accessibility.md`, "The robots").
#[test]
fn larger_text_of_the_first_run_is_one_tab_stop() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::first_run(), cx)
    });
    settle(vcx);
    assert_eq!(focused(vcx).map(|(_, n)| n), Some("Off".to_owned()));
    press(vcx, "tab");
    assert_eq!(
        focused(vcx).map(|(_, n)| n),
        Some("Easy-to-read books".to_owned()),
        "Tab leaves Larger text"
    );
    press(vcx, "shift-tab");
    assert_eq!(focused(vcx).map(|(_, n)| n), Some("Off".to_owned()));
}

/// A slide of the introduction says its sentence once: the status holds the sentence and
/// the place, and its text is not a second node with the same words.
#[test]
fn a_slide_of_the_introduction_says_its_sentence_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::first_run(), cx)
    });
    settle(vcx);
    press(vcx, "enter");
    let sentence = "Type in “Search” to find a book";
    let nodes = tree(vcx);
    let saying: Vec<Role> = nodes
        .values()
        .filter(|n| {
            n.label()
                .or(n.value())
                .is_some_and(|w| w.contains(sentence))
        })
        .map(|n| n.role())
        .collect();
    assert_eq!(saying, [Role::Status], "{saying:?}");
}

/// The end of the first run gives the focus to the search of the library: the reader
/// hears where they are, and the focus is not on the window alone.
#[test]
fn the_end_of_the_first_run_gives_the_focus_to_the_search() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::first_run(), cx)
    });
    settle(vcx);
    for _ in 0..7 {
        press(vcx, "enter");
    }
    assert!(update(&view, vcx, |_, _, cx| ryn_ui::a11y::choices(cx).introduced));
    let focus = focused(vcx);
    assert!(
        focus
            .as_ref()
            .is_some_and(|(r, _)| matches!(r, Role::TextInput | Role::SearchInput)),
        "{focus:?}"
    );
}

/// The step of the first run or the introduction that shows.
fn intro_step(
    view: &gpui::Entity<ryn_ui::window::LibraryWindow>,
    vcx: &mut VisualTestContext,
) -> Option<ryn_view::intro::IntroStep> {
    update(view, vcx, |v, _, _| v.intro.as_ref().map(|s| s.intro.step))
}

/// Return on the focused "Back" of a slide presses "Back", not "Next": the focus ring and
/// the press are on the same control.
#[test]
fn return_on_back_goes_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::again(), cx)
    });
    settle(vcx);
    press(vcx, "right");
    press(vcx, "right");
    assert_eq!(
        intro_step(&view, vcx),
        Some(ryn_view::intro::IntroStep::Slide(2))
    );
    press(vcx, "shift-tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Back".to_owned())));
    press(vcx, "enter");
    assert_eq!(
        intro_step(&view, vcx),
        Some(ryn_view::intro::IntroStep::Slide(1))
    );
    press(vcx, "tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
    press(vcx, "enter");
    assert_eq!(
        intro_step(&view, vcx),
        Some(ryn_view::intro::IntroStep::Slide(2))
    );
}

/// Whether the first run ended for good: it does not show again.
fn introduced(
    view: &gpui::Entity<ryn_ui::window::LibraryWindow>,
    vcx: &mut VisualTestContext,
) -> bool {
    update(view, vcx, |_, _, cx| ryn_ui::a11y::choices(cx).introduced)
}

/// "Skip" stands on a slide before "Back", 6 px further from it than "Back" is from "Next"
/// (`Introduction.dc.html`). The focus stays on "Next"; Shift-Tab reaches "Back", then
/// "Skip", whose name for a screen reader is "Skip the introduction". Return on "Skip"
/// ends the first run: the library shows, and the first run does not show again.
#[test]
fn skip_stands_before_back_and_ends_the_first_run() {
    use ryn_view::intro::{Intro, IntroStep};
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    assert!(!introduced(&view, vcx));
    press(vcx, "enter");
    press(vcx, "right");
    assert_eq!(intro_step(&view, vcx), Some(IntroStep::Slide(1)));
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
    let skip = bounds(vcx, "intro-skip");
    let back = bounds(vcx, "intro-back");
    let next = bounds(vcx, "intro-next");
    assert_eq!(f(next.left() - back.right()), 10., "{back:?} {next:?}");
    assert_eq!(f(back.left() - skip.right()), 16., "{skip:?} {back:?}");
    assert_eq!(f(skip.top()), f(back.top()), "{skip:?} {back:?}");
    assert_eq!(f(skip.size.height), f(back.size.height));
    press(vcx, "shift-tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Back".to_owned())));
    press(vcx, "shift-tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Skip the introduction".to_owned()))
    );
    press(vcx, "enter");
    assert_eq!(intro_step(&view, vcx), None);
    let nodes = tree(vcx);
    assert!(
        nodes.values().all(|n| n.role() != Role::Dialog),
        "the first run ended"
    );
    assert!(introduced(&view, vcx));
}

/// The last slide of a library with books has "Start reading" and no "Skip". The tree for
/// screen readers proves it: the bounds of a test keep an element that an earlier frame drew.
#[test]
fn the_last_slide_has_no_skip() {
    use ryn_view::intro::{Intro, IntroStep};
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::again(), cx));
    settle(vcx);
    let has_skip = |vcx: &mut VisualTestContext| {
        let nodes = tree(vcx);
        nodes
            .values()
            .any(|n| n.role() == Role::Button && name(&nodes, n) == "Skip the introduction")
    };
    assert!(has_skip(vcx), "the first slide has Skip");
    for _ in 1..ryn_view::intro::SLIDES.len() {
        press(vcx, "right");
    }
    assert_eq!(intro_step(&view, vcx), Some(IntroStep::Slide(5)));
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Start reading".to_owned()))
    );
    assert!(!has_skip(vcx), "the last slide has no Skip");
}

/// Escape on the sheet of the choices does nothing. Escape on a slide of the first run
/// does what "Skip" does: the first run ends and does not show again.
#[test]
fn escape_on_a_slide_ends_the_first_run_and_not_on_the_choices() {
    use ryn_view::intro::{Intro, IntroStep};
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    press(vcx, "escape");
    assert_eq!(intro_step(&view, vcx), Some(IntroStep::Choices));
    press(vcx, "enter");
    press(vcx, "right");
    assert_eq!(intro_step(&view, vcx), Some(IntroStep::Slide(1)));
    press(vcx, "escape");
    assert_eq!(intro_step(&view, vcx), None);
    assert!(introduced(&view, vcx));
}

/// Escape closes the slides that Help showed again, and does not change whether the first
/// run ended.
#[test]
fn escape_closes_the_slides_of_help() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::again(), cx)
    });
    settle(vcx);
    assert!(!introduced(&view, vcx));
    press(vcx, "escape");
    assert_eq!(intro_step(&view, vcx), None);
    assert!(!introduced(&view, vcx));
}

/// The button "Readwyn introduction" of Settings › Appearance (Linux and Windows) shows the
/// slides again in the library window, and they can close.
#[test]
fn the_button_of_settings_shows_the_slides_again() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    vcx.cx.update(ryn_ui::intro::show_in_library_window);
    settle(vcx);
    let intro = update(&view, vcx, |v, _, _| v.intro.as_ref().map(|s| s.intro));
    assert_eq!(intro, Some(ryn_view::intro::Intro::again()));
}

/// At Larger text 200 %, the sentence of each slide stays in sight: only the picture above
/// it gets lower and scrolls (`IntroductionLarger200.dc.html`).
#[test]
fn at_200_percent_the_sentence_of_a_slide_is_in_sight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library_at(&mut cx, LargerText::Percent200, 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::again(), cx)
    });
    settle(vcx);
    for slide in 0..6 {
        let sheet = bounds(vcx, "intro-slides");
        let sentence = bounds(vcx, "intro-sentence");
        assert!(
            sentence.top() >= sheet.top() && sentence.bottom() <= sheet.bottom(),
            "slide {slide}: the sentence {sentence:?} is outside the sheet {sheet:?}"
        );
        press(vcx, "right");
    }
}

/// The picture of a slide marks the control that the sentence names with a soft highlight
/// of the accent, 5 px wide and right against the control, not with the focus ring of 2 px
/// that stands 2 px off it (`.pic-mark` of `Introduction.dc.html`): a reader does not take
/// the picture for a live control.
#[test]
fn the_picture_of_a_slide_marks_a_control_with_a_soft_highlight() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::again(), cx)
    });
    settle(vcx);
    let marked = bounds(vcx, "intro-picture-marked");
    let mark = bounds(vcx, "intro-picture-mark");
    for (side, gap) in [
        ("left", marked.left() - mark.left()),
        ("top", marked.top() - mark.top()),
        ("right", mark.right() - marked.right()),
        ("bottom", mark.bottom() - marked.bottom()),
    ] {
        assert_eq!(f(gap), 5., "{side}: {mark:?} round {marked:?}");
    }
}

#[test]
fn the_menu_of_the_selection_takes_the_keyboard() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(&mut cx, two_books(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    press(vcx, "shift-right");
    press(vcx, "ctrl-enter");
    let first = focused(vcx);
    assert!(
        first
            .as_ref()
            .is_some_and(|(role, _)| *role == Role::MenuItem),
        "the menu takes the focus: {first:?}"
    );
    press(vcx, "down");
    let second = focused(vcx);
    assert_ne!(first, second, "down moves in the menu");
    assert!(
        second
            .as_ref()
            .is_some_and(|(role, _)| *role == Role::MenuItem),
        "{second:?}"
    );
    let open = update_reader(&view, vcx, |r, _, _| r.popovers.word_menu.is_some());
    assert!(open, "the arrow key did not close the menu");
}

/// `BookLarger.dc.html`: with Larger text the rating of the book page goes under the
/// figures, so the figures keep their room.
#[test]
fn with_larger_text_the_rating_goes_under_the_figures_of_the_book() {
    for larger in [false, true] {
        let mut cx = TestAppContext::single();
        let mut appearance = Appearance::default();
        appearance.accessibility.larger_text = if larger {
            LargerText::Percent125
        } else {
            LargerText::Off
        };
        let (view, vcx) = open(&mut cx, two_books(), appearance, 1280., 800.);
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        settle(vcx);
        let stats = bounds(vcx, "book-stats");
        let rating = bounds(vcx, "book-rating");
        let below = f(rating.top()) >= f(stats.bottom());
        assert_eq!(below, larger, "larger {larger}: {stats:?} {rating:?}");
    }
}

/// With Larger text, Bigger Text in Books (⌘=) makes the text of the page bigger, and
/// Smaller Text in Books (⌘−) makes it smaller, from the size on the screen.
#[test]
fn with_larger_text_bigger_text_makes_the_page_text_bigger() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut fake = two_books();
    fake.reader = Some((book, chapter));
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = LargerText::Percent125;
    let (view, vcx) = open(&mut cx, fake, appearance, 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    settle(vcx);
    // The size of the text on the screen: the size of the layout times the zoom.
    let screen = |vcx: &mut VisualTestContext| {
        update_reader(&view, vcx, |r, _, _| r.page_font_size() * r.model.doc.zoom)
    };
    let start = screen(vcx);
    assert!(start > ReaderSettings::DEFAULT_FONT_SIZE, "{start}");
    press(vcx, &shortcut("cmd-="));
    let bigger = screen(vcx);
    assert!(bigger > start, "bigger {bigger} after {start}");
    press(vcx, &shortcut("cmd--"));
    press(vcx, &shortcut("cmd--"));
    let smaller = screen(vcx);
    assert!(smaller < start, "smaller {smaller} after {start}");
}

/// The window opens with the focus on the search of the library, as the first run ends: a
/// screen reader says a control, not the window alone (`docs/ui/accessibility.md`, "The
/// robots").
#[test]
fn the_window_opens_with_the_focus_on_the_search() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library(&mut cx);
    let focus = focused(vcx);
    assert!(
        focus
            .as_ref()
            .is_some_and(|(r, _)| matches!(r, Role::TextInput | Role::SearchInput)),
        "{focus:?}"
    );
}

/// A new screen of the sidebar (Notebook, Stats, Sync, …) says its name: a live status
/// names the screen that shows, also when the focus does not move into the screen
/// (`docs/ui/accessibility.md`, "The robots"). A place of the sidebar gives the focus to the
/// first control of its screen (`LibraryWindow::open_place`, `library_window.rs`,
/// `stats.rs`, `notebook.rs`).
#[test]
fn a_new_screen_says_its_name() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    let screen_name = |vcx: &mut VisualTestContext| {
        tree(vcx)
            .values()
            .filter(|n| n.role() == Role::Status && n.live().is_some())
            .filter_map(|n| n.label().map(str::to_owned))
            .find(|l| ["Notebook", "Stats", "Sync"].contains(&l.as_str()))
    };
    update(&view, vcx, |v, _, cx| {
        v.go(ryn_view::state::Screen::Notebook, cx)
    });
    settle(vcx);
    assert_eq!(screen_name(vcx).as_deref(), Some("Notebook"));
    update(&view, vcx, |v, _, cx| {
        v.go(ryn_view::state::Screen::Stats, cx)
    });
    settle(vcx);
    assert_eq!(screen_name(vcx).as_deref(), Some("Stats"));
}

/// The status tabs of the library (All, Reading, …) are one tab stop: the arrow keys show
/// the tab after or before and take the focus with them, and Tab goes on to the next
/// control (`docs/ui/accessibility.md`, "The robots").
#[test]
fn the_status_tabs_are_one_tab_stop_that_the_arrows_move() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library(&mut cx);
    let mut reached = false;
    for _ in 0..30 {
        press(vcx, "tab");
        if focused(vcx).is_some_and(|(r, n)| r == Role::Tab && n.starts_with("All")) {
            reached = true;
            break;
        }
    }
    assert!(reached, "Tab reaches the status tab All");
    press(vcx, "right");
    let next = focused(vcx);
    assert!(
        next.as_ref()
            .is_some_and(|(r, n)| *r == Role::Tab && !n.starts_with("All")),
        "→ shows the next status tab: {next:?}"
    );
    press(vcx, "left");
    assert!(focused(vcx).is_some_and(|(_, n)| n.starts_with("All")));
    press(vcx, "tab");
    let after = focused(vcx);
    assert!(
        after.as_ref().is_some_and(|(r, n)| !(*r == Role::Tab
            && ["Reading", "To read", "Next up", "Read", "Did not"]
                .iter()
                .any(|s| n.starts_with(s)))),
        "Tab leaves the status tabs: {after:?}"
    );
}

/// A toast says its message once: the live status has the message as its name, and no part
/// in it (the text, "Dismiss") is live as well. A part of a live region that has a name is
/// spoken when it shows: otherwise "Dismiss" comes twice before the message
/// (`docs/ui/accessibility.md`, "The robots").
#[test]
fn a_toast_says_its_message_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    let message = "Added 2 books to Home library.";
    update(&view, vcx, |v, _, cx| {
        v.state.notices.message = Some(message.to_owned());
        cx.notify();
    });
    settle(vcx);
    let nodes = tree(vcx);
    // Each node that a screen reader speaks when it shows: a named node that is live, or
    // that is in a live node and does not turn it off.
    fn spoken(nodes: &HashMap<NodeId, Node>, id: NodeId, live: bool, out: &mut Vec<String>) {
        let Some(node) = nodes.get(&id) else {
            return;
        };
        let live = match node.live() {
            Some(gpui::accesskit::Live::Off) => false,
            Some(_) => true,
            None => live,
        };
        if live && let Some(words) = node.label().or(node.value()) {
            out.push(words.to_owned());
        }
        for child in node.children() {
            spoken(nodes, *child, live, out);
        }
    }
    let root = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Window)
        .map(|(id, _)| *id)
        .expect("the window");
    let mut said = Vec::new();
    spoken(&nodes, root, false, &mut said);
    // The window also has the live name of its screen ("Library").
    assert_eq!(said.iter().filter(|s| *s == message).count(), 1, "{said:?}");
    assert!(!said.iter().any(|s| s == "Dismiss"), "{said:?}");
}

/// A text field gives its text to a screen reader as a run of text, with its caret: Orca
/// reads the text of a field through it, also while the reader types or moves the caret
/// (`docs/ui/accessibility.md`, "The robots").
#[test]
fn a_text_field_gives_its_text_and_its_caret() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    vcx.simulate_input("dune");
    settle(vcx);
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focus");
    let field = nodes.get(&focus).expect("the focused field");
    let runs: Vec<&Node> = field
        .children()
        .iter()
        .filter_map(|c| nodes.get(c))
        .filter(|n| n.role() == Role::TextRun)
        .collect();
    assert_eq!(
        runs.iter()
            .map(|r| r.value().unwrap_or_default())
            .collect::<Vec<_>>(),
        ["dune"]
    );
    let caret = field.text_selection().expect("the caret of the field");
    assert_eq!(caret.focus.character_index, 4);
    assert_eq!(caret.anchor.character_index, 4);
}

#[test]
fn the_search_says_the_chosen_result() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    vcx.simulate_input("e");
    settle(vcx);
    // The status waits for a pause in the typing.
    vcx.executor().advance_clock(ryn_ui::window::SEARCH_PAUSE);
    settle(vcx);
    // The words of the live status of the results, as a screen reader hears them.
    let said = |vcx: &mut VisualTestContext| {
        tree(vcx)
            .values()
            .filter(|n| n.role() == Role::Status && n.live().is_some())
            .filter_map(|n| n.label().map(str::to_owned))
            .find(|l| l.contains(" of "))
    };
    let first = said(vcx);
    assert!(
        first.as_deref().is_some_and(|s| s.contains("1 of 2")),
        "{first:?}"
    );
    press(vcx, "down");
    let second = said(vcx);
    assert!(
        second.as_deref().is_some_and(|s| s.contains("2 of 2")),
        "{second:?}"
    );
}

#[test]
fn a_book_opened_from_the_grid_gives_the_focus_to_its_first_action() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library(&mut cx);
    for _ in 0..40 {
        if focused(vcx).is_some_and(|(_, name)| name.starts_with("Middlemarch")) {
            break;
        }
        press(vcx, "tab");
    }
    press(vcx, "enter");
    settle(vcx);
    let action = focused(vcx);
    assert!(
        action
            .as_ref()
            .is_some_and(|(role, name)| *role == Role::Button
                && (name.starts_with("Read") || name.starts_with("Continue reading"))),
        "{action:?}"
    );
}

/// The text of the page joins its lines with a space, so that "su" at the end of a line
/// and "analogía" at the start of the next do not read as one word.
#[test]
fn each_line_of_the_page_ends_with_a_space_or_a_hyphen() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (_view, vcx) = open_reader(&mut cx, two_books(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    let runs: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::TextRun)
        .filter_map(|n| n.value().map(str::to_owned))
        .collect();
    assert!(runs.len() > 1, "{runs:?}");
    for run in &runs {
        assert!(
            run.ends_with(char::is_whitespace) || run.ends_with('-'),
            "{run:?}"
        );
    }
}

/// A page turn keeps the node of the page that has the focus: a new node would make
/// VoiceOver speak the page group again, over the place of the footer.
#[test]
fn a_page_turn_keeps_the_node_of_the_page() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (_view, vcx) = open_reader(&mut cx, two_books(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let before = vcx.update(|window, _| window.a11y_focus());
    press(vcx, "right");
    settle(vcx);
    let after = vcx.update(|window, _| window.a11y_focus());
    let nodes = tree(vcx);
    assert_eq!(
        after.and_then(|id| nodes.get(&id)).map(|n| n.role()),
        Some(Role::Document)
    );
    assert_eq!(before, after);
}

#[test]
fn closing_the_reader_gives_the_focus_back_to_the_action_of_the_book() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(&mut cx, two_books(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    press(vcx, "escape");
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_none()),
        "the reader closed"
    );
    let action = focused(vcx);
    assert!(
        action
            .as_ref()
            .is_some_and(|(role, name)| *role == Role::Button
                && (name.starts_with("Read") || name.starts_with("Continue reading"))),
        "{action:?}"
    );
}

#[test]
fn the_page_gives_its_caret_and_the_selection_of_the_keyboard() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (_view, vcx) = open_reader(&mut cx, two_books(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    // The selected text of the page that has the focus (a spread has two), as a screen
    // reader reads it from the document.
    let selected = |vcx: &mut VisualTestContext| {
        let nodes = tree(vcx);
        let focus = vcx.update(|window, _| window.a11y_focus())?;
        let page = nodes.get(&focus).filter(|n| n.role() == Role::Document)?;
        let s = page.text_selection()?;
        // The runs of the page, in order (on macOS each run is in a label of its line).
        let runs: Vec<NodeId> = subtree(&nodes, focus)
            .into_iter()
            .filter(|id| nodes.get(id).is_some_and(|n| n.role() == Role::TextRun))
            .collect();
        let (a, f) = (
            runs.iter().position(|id| *id == s.anchor.node)?,
            runs.iter().position(|id| *id == s.focus.node)?,
        );
        let mut text = String::new();
        for (i, id) in runs.iter().enumerate().take(f + 1).skip(a) {
            let chars: Vec<char> = nodes.get(id)?.value()?.chars().collect();
            let start = if i == a { s.anchor.character_index } else { 0 };
            let end = if i == f {
                s.focus.character_index
            } else {
                chars.len()
            };
            text.extend(&chars[start..end]);
        }
        Some((a, text))
    };
    assert_eq!(
        selected(vcx),
        Some((0, String::new())),
        "the caret is at the start"
    );
    // Shift with the word keys selects by word (Shift with → selects by character).
    press(vcx, &shortcut("alt-shift-right"));
    press(vcx, &shortcut("alt-shift-right"));
    let two = selected(vcx);
    let words = PROSE
        .split_whitespace()
        .take(2)
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(
        two.map(|(_, text)| text.trim().to_owned()),
        Some(words.clone()),
        "two words are selected"
    );
    // On macOS a live status says the selection, for VoiceOver.
    let said = tree(vcx)
        .values()
        .filter(|n| n.role() == Role::Status && n.live().is_some())
        .filter_map(|n| n.label().map(str::to_owned))
        .find(|l| l.ends_with(", selected"));
    let expected =
        cfg!(target_os = "macos").then(|| format!("{}, selected", words.trim_end_matches(',')));
    assert_eq!(said, expected);
}

#[test]
fn an_item_of_the_menu_of_the_selection_gives_the_focus_back_to_the_page() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (_view, vcx) = open_reader(&mut cx, two_books(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    press(vcx, "shift-right");
    press(vcx, "ctrl-enter");
    for _ in 0..6 {
        if focused(vcx).is_some_and(|(_, name)| name.starts_with("Copy")) {
            break;
        }
        press(vcx, "down");
    }
    assert!(focused(vcx).is_some_and(|(_, name)| name.starts_with("Copy")));
    press(vcx, "enter");
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Document));
}

#[test]
fn a_new_highlight_from_the_keyboard_takes_the_focus_to_its_colours() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(&mut cx, two_books(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    press(vcx, "shift-right");
    press(vcx, "ctrl-enter");
    // The menu of the selection: Look up (with a dictionary), Highlight, ...
    for _ in 0..3 {
        if focused(vcx).is_some_and(|(_, name)| name == "Highlight") {
            break;
        }
        press(vcx, "down");
    }
    assert_eq!(
        focused(vcx).map(|(_, name)| name),
        Some("Highlight".to_owned())
    );
    press(vcx, "enter");
    settle(vcx);
    let made = update_reader(&view, vcx, |r, _, _| r.model.marks.popover.is_some());
    assert!(made, "the highlight popover is open");
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Yellow".to_owned())),
        "the focus is on the colour of the new highlight"
    );
    let nodes = tree(vcx);
    let dialog = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Dialog && n.label() == Some("Highlight"));
    let colours: Vec<String> = dialog
        .map(|(id, _)| subtree(&nodes, *id))
        .unwrap_or_default()
        .iter()
        .filter_map(|id| nodes.get(id))
        .filter(|n| n.role() == Role::RadioButton)
        .map(|n| name(&nodes, n))
        .collect();
    assert_eq!(colours, ["Yellow", "Pink", "Blue", "Green"]);
    // The arrow keys move through the colours and do not turn the page.
    let spread = update_reader(&view, vcx, |r, _, _| r.model.place.spread);
    press(vcx, "right");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Pink".to_owned())),
        "Right picks the next colour"
    );
    press(vcx, "left");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Yellow".to_owned())),
        "Left picks the colour before"
    );
    let after = update_reader(&view, vcx, |r, _, _| r.model.place.spread);
    assert_eq!(after, spread, "the arrow keys in the colours keep the page");
    press(vcx, "escape");
    let open = update_reader(&view, vcx, |r, _, _| r.model.marks.popover.is_some());
    assert!(!open, "Escape closes the popover and not the book");
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Document));
}

/// The controls of the tree that are smaller than 24 × 24 px: their role, name, and size.
fn small_targets(vcx: &mut VisualTestContext) -> Vec<String> {
    let zoom = vcx.update(|window, _| window.zoom());
    let nodes = tree(vcx);
    nodes
        .values()
        .filter(|n| {
            matches!(
                n.role(),
                Role::Button
                    | Role::CheckBox
                    | Role::Switch
                    | Role::RadioButton
                    | Role::Tab
                    | Role::MenuItem
                    | Role::Slider
            )
        })
        .filter_map(|n| {
            let b = n.bounds()?;
            // The nodes are in logical pixels; the root carries the scale factor.
            let (mut w, mut h) = (b.width(), b.height());
            // The caption buttons of Windows keep their size on the screen under Larger
            // text (`Chrome::caption_size`): their size counts on the screen.
            let label = name(&nodes, n);
            if n.role() == Role::Button && ["Minimize", "Maximize", "Close"].contains(&&*label) {
                w *= zoom as f64;
                h *= zoom as f64;
            }
            (w > 0.0 && h > 0.0 && (w < 23.5 || h < 23.5))
                .then(|| format!("{:?} {:?} {w}x{h}", n.role(), name(&nodes, n)))
        })
        .collect()
}

/// The screens of the library window that each check of a size walks: the library (grid,
/// list, the sidebar over the window, a new smart shelf), Notebook and its Words, Stats,
/// Library health, Sync, the page of a series, the page of a book, and the first-run sheet. With `sheets`, also the sheets
/// Import and Edit details: their check boxes and the remove buttons of their names are
/// 16 px at every size, under the click targets of 24 px. `check` gives the
/// faults of the screen that shows.
fn walk_library_screens(
    larger: LargerText,
    width: f32,
    height: f32,
    sheets: bool,
    check: impl Fn(&mut VisualTestContext) -> Vec<String>,
) -> Vec<String> {
    walk_library_screens_in(larger, width, height, sheets, false, check)
}

/// As `walk_library_screens`, with the caption buttons of Windows if `windows`.
fn walk_library_screens_in(
    larger: LargerText,
    width: f32,
    height: f32,
    sheets: bool,
    windows: bool,
    check: impl Fn(&mut VisualTestContext) -> Vec<String>,
) -> Vec<String> {
    use ryn_view::state::Screen;
    let mut cx = TestAppContext::single();
    if windows {
        cx.update(ryn_ui::chrome::simulate_windows);
    }
    let mut fake = two_books();
    fake.series_page = series_page();
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = larger;
    let (view, vcx) = open(&mut cx, fake, appearance, width, height);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let mut faults = Vec::new();
    let mut add = |screen: &str, found: Vec<String>| {
        faults.extend(
            found
                .into_iter()
                .map(|s| format!("{larger:?} {width}x{height} {screen}: {s}")),
        );
    };
    add("Library", check(vcx));
    // The rail opens the whole sidebar over the window (`LibraryLarger200.dc.html`).
    update(&view, vcx, |v, _, cx| {
        v.desk.sidebar_open = true;
        cx.notify();
    });
    settle(vcx);
    add("Sidebar", check(vcx));
    vcx.dispatch_action(ryn_ui::ui::CloseMenu);
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.set_layout(ryn_view::state::Layout::List, cx)
    });
    add("Library list", check(vcx));
    update(&view, vcx, |v, _, cx| {
        v.set_layout(ryn_view::state::Layout::Grid, cx)
    });
    if sheets {
        vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
        settle(vcx);
        add("Import", check(vcx));
        press(vcx, "escape");
    }
    update(&view, vcx, |v, _, cx| v.new_smart_shelf(cx));
    add("Smart shelf", check(vcx));
    press(vcx, "escape");
    for screen in [
        Screen::Notebook,
        Screen::Stats,
        Screen::Health,
        Screen::Sync,
    ] {
        update(&view, vcx, |v, _, cx| v.go(screen, cx));
        settle(vcx);
        add(&format!("{screen:?}"), check(vcx));
    }
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(ryn_view::state::NotebookView::Words, cx);
    });
    add("Notebook words", check(vcx));
    update(&view, vcx, |v, _, cx| {
        v.open_series("Chronicles of Barsetshire", cx)
    });
    add("Series", check(vcx));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    add("Book", check(vcx));
    if sheets {
        vcx.dispatch_action(ryn_ui::window::EditDetails);
        settle(vcx);
        add("Edit details", check(vcx));
        press(vcx, "escape");
    }
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::first_run(), cx)
    });
    settle(vcx);
    add("First run", check(vcx));
    faults
}

/// The reader, the page reader of a comic, and each tab of Settings at `larger`, as
/// [`walk_library_screens`].
fn walk_reader_and_settings(
    larger: LargerText,
    reader: (f32, f32),
    settings: (f32, f32),
    check: impl Fn(&mut VisualTestContext) -> Vec<String>,
) -> Vec<String> {
    let mut faults = Vec::new();
    {
        let mut cx = TestAppContext::single();
        let chapter = chapter(PROSE, 40, vec![]);
        let book = reader_book("Middlemarch", &chapter, 3);
        let mut fake = two_books();
        fake.reader = Some((book, chapter));
        let mut appearance = Appearance::default();
        appearance.accessibility.larger_text = larger;
        let (view, vcx) = open(&mut cx, fake, appearance, reader.0, reader.1);
        vcx.update(|window, _| window.set_a11y_forced(true));
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
        assert!(
            view.read_with(vcx, |v, _| v.reader.is_some()),
            "the reader is open"
        );
        faults.extend(
            check(vcx)
                .into_iter()
                .map(|s| format!("{larger:?} Reader: {s}")),
        );
        for panel in [
            ryn_ui::reader::ReaderPanel::Contents,
            ryn_ui::reader::ReaderPanel::Settings,
        ] {
            update_reader(&view, vcx, |r, _, cx| r.toggle_panel(panel, cx));
            faults.extend(
                check(vcx)
                    .into_iter()
                    .map(|s| format!("{larger:?} Reader {panel:?}: {s}")),
            );
            update_reader(&view, vcx, |r, _, cx| r.toggle_panel(panel, cx));
        }
        update_reader(&view, vcx, |r, w, cx| r.open_find(w, cx));
        faults.extend(
            check(vcx)
                .into_iter()
                .map(|s| format!("{larger:?} Reader find: {s}")),
        );
    }
    {
        // The page reader of a comic.
        let mut cx = TestAppContext::single();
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
        let mut appearance = Appearance::default();
        appearance.accessibility.larger_text = larger;
        let (view, vcx) = open(&mut cx, fake, appearance, reader.0, reader.1);
        vcx.update(|window, _| window.set_a11y_forced(true));
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
        assert!(
            view.read_with(vcx, |v, _| v.comic.is_some()),
            "the page reader is open"
        );
        faults.extend(
            check(vcx)
                .into_iter()
                .map(|s| format!("{larger:?} Comic: {s}")),
        );
    }
    for tab in Tab::ALL {
        let mut cx = TestAppContext::single();
        let vcx = open_settings_at(&mut cx, tab, larger, settings.0, settings.1);
        faults.extend(
            check(vcx)
                .into_iter()
                .map(|s| format!("{larger:?} {tab:?}: {s}")),
        );
    }
    faults
}

/// The settings window on `tab` with Larger text at `larger`, `width` x `height` px on
/// the screen.
fn open_settings_at(
    cx: &mut TestAppContext,
    tab: Tab,
    larger: LargerText,
    width: f32,
    height: f32,
) -> &mut VisualTestContext {
    cx.update(|cx| {
        ryn_ui::install(cx);
        let mut appearance = Appearance::default();
        appearance.accessibility.larger_text = larger;
        ryn_ui::theme::apply(appearance, cx);
    });
    let backend = Arc::new(two_books());
    let (_view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(backend, tab, window, cx));
    vcx.simulate_resize(size(px(width), px(height)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    vcx
}

/// At each size of Larger text, in a window of 1280 × 800.
#[test]
fn each_click_target_is_24_px_or_larger() {
    let mut small = Vec::new();
    for larger in LargerText::ALL {
        small.extend(walk_library_screens(
            larger,
            1280.,
            800.,
            false,
            small_targets,
        ));
    }
    assert!(small.is_empty(), "{small:#?}");
}

#[test]
fn each_click_target_of_the_reader_and_of_settings_is_24_px_or_larger() {
    let mut small = Vec::new();
    for larger in LargerText::ALL {
        let settings = settings_size(larger);
        small.extend(walk_reader_and_settings(
            larger,
            (1280., 800.),
            settings,
            small_targets,
        ));
    }
    assert!(small.is_empty(), "{small:#?}");
}

/// The size of the Settings window on a screen of 1280 × 800: 880 px of layout, grown by
/// the zoom, and at most 95 % of the screen (`crate::a11y::apply_zoom_to`).
fn settings_size(larger: LargerText) -> (f32, f32) {
    let zoom = larger.zoom();
    ((880. * zoom).min(1280. * 0.95), 720.)
}

/// The window sizes of the check of a size: 1280 × 800, and at 125 % also the least size
/// of the library window on a screen of 1440 × 900 (960 × 640 of layout, 1200 × 800 on
/// the screen). At the other sizes the least size has a larger layout than 1280 × 800.
fn window_sizes(larger: LargerText) -> Vec<(f32, f32)> {
    let mut sizes = vec![(1280., 800.)];
    if larger == LargerText::Percent125 {
        sizes.push((1200., 800.));
    }
    sizes
}

/// The controls of the tree that are not inside the window from left to right, or that
/// start above it, and each dialog that is not inside the window: their role, name, and
/// bounds. A control under the bottom edge is in a list that scrolls.
fn outside(vcx: &mut VisualTestContext) -> Vec<String> {
    let nodes = tree(vcx);
    let Some(root) = nodes.values().find(|n| n.role() == Role::Window) else {
        return vec!["no window".into()];
    };
    let Some(view) = root.bounds() else {
        return vec!["a window without bounds".into()];
    };
    let slack = 0.5;
    nodes
        .values()
        .filter_map(|n| {
            let control = matches!(
                n.role(),
                Role::Button
                    | Role::CheckBox
                    | Role::Switch
                    | Role::RadioButton
                    | Role::Tab
                    | Role::Slider
                    | Role::TextInput
                    | Role::Link
            );
            let dialog = n.role() == Role::Dialog;
            if !control && !dialog {
                return None;
            }
            let b = n.bounds()?;
            if b.width() <= 0.0 || b.height() <= 0.0 {
                return None;
            }
            let across = b.x0 < view.x0 - slack || b.x1 > view.x1 + slack;
            let above = b.y0 < view.y0 - slack;
            let below = dialog && b.y1 > view.y1 + slack;
            (across || above || below).then(|| {
                format!(
                    "{:?} {:?} at {:.0},{:.0} to {:.0},{:.0} in {:.0}x{:.0}",
                    n.role(),
                    name(&nodes, n),
                    b.x0,
                    b.y0,
                    b.x1,
                    b.y1,
                    view.width(),
                    view.height()
                )
            })
        })
        .collect()
}

/// Each screen and sheet shows all its controls at each size of Larger text: no control
/// is beyond a side of the window, and each sheet fits in it (`docs/ui/accessibility.md`,
/// "Larger text").
#[test]
fn no_control_is_outside_the_window_at_each_size() {
    let mut out = Vec::new();
    for larger in LargerText::ALL {
        for (width, height) in window_sizes(larger) {
            out.extend(walk_library_screens(larger, width, height, true, outside));
        }
        out.extend(walk_reader_and_settings(
            larger,
            (1280., 800.),
            settings_size(larger),
            outside,
        ));
    }
    assert!(out.is_empty(), "{out:#?}");
}

/// The caption buttons of Windows take 138 px at the end of each toolbar, at their size
/// at every size of Larger text: the toolbar still holds its items and the buttons, and
/// Close stays inside the window.
#[test]
fn with_the_caption_buttons_of_windows_no_control_is_outside_the_window_at_each_size() {
    let mut out = Vec::new();
    for larger in LargerText::ALL {
        for (width, height) in window_sizes(larger) {
            out.extend(walk_library_screens_in(
                larger, width, height, true, true, outside,
            ));
        }
    }
    assert!(out.is_empty(), "{out:#?}");
}

#[test]
fn the_window_controls_of_linux_say_their_names() {
    let mut cx = TestAppContext::single();
    cx.update(ryn_ui::chrome::simulate);
    let (_view, vcx) = open_library(&mut cx);
    let nodes = tree(vcx);
    let names: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .map(|n| name(&nodes, n))
        .collect();
    for wanted in ["Minimize", "Maximize", "Close"] {
        assert!(
            names.iter().any(|n| n == wanted),
            "no {wanted} in {names:?}"
        );
    }
}

/// A chapter of the sample book of the structure of a page (`ryn_fixtures::structure`),
/// as the reader renders it, with the canonical-text offset of the first block whose text
/// starts with `start` (or of the first image, for `"<img>"`).
fn sample_chapter(index: usize, start: &str) -> (RenderChapter, u32) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("structure.epub");
    std::fs::write(&path, ryn_fixtures::structure::epub()).unwrap();
    let doc = ryn_reader::ReaderDoc::open(&path, &dir.path().join("images")).unwrap();
    let mut chapter = doc.chapter(index).unwrap();
    // The fake backend serves one chapter, at index 0.
    chapter.index = 0;
    let text_of = |block: &TextBlock| -> String {
        block
            .inlines
            .iter()
            .filter_map(|i| match i {
                Inline::Text(run) => Some(run.text.as_str()),
                Inline::LineBreak => None,
            })
            .collect()
    };
    let offset = chapter
        .blocks
        .iter()
        .find_map(|block| match block {
            RenderBlock::Image(image) if start == "<img>" => Some(image.offset),
            RenderBlock::Text(text) if text_of(text).starts_with(start) => text.start(),
            RenderBlock::Table { rows, .. } => rows
                .iter()
                .flatten()
                .flatten()
                .find(|t| text_of(t).starts_with(start))
                .and_then(TextBlock::start),
            _ => None,
        })
        .unwrap_or(0);
    // The images of the chapter stay in a folder that the test keeps.
    std::mem::forget(dir);
    (chapter, offset)
}

/// The reader at the spread of `offset` of `chapter` of the sample book, in English, with
/// the tree for screen readers.
fn open_sample(
    cx: &mut TestAppContext,
    chapter: RenderChapter,
    offset: u32,
) -> (
    gpui::Entity<ryn_ui::window::LibraryWindow>,
    &mut VisualTestContext,
) {
    let mut book = reader_book(ryn_fixtures::structure::TITLE, &chapter, 3);
    book.language = Some("en".to_owned());
    book.position = Some(ReadingPosition {
        chapter: chapter.path.clone(),
        offset,
    });
    let (view, vcx) = open_reader(cx, two_books(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// The tree of the reader at the spread of `offset` of `chapter`, in English.
fn sample_tree(chapter: RenderChapter, offset: u32) -> HashMap<NodeId, Node> {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sample(&mut cx, chapter, offset);
    tree(vcx)
}

fn with_role(nodes: &HashMap<NodeId, Node>, role: Role) -> Vec<(NodeId, &Node)> {
    let mut found: Vec<(NodeId, &Node)> = nodes
        .iter()
        .filter(|(_, n)| n.role() == role)
        .map(|(id, n)| (*id, n))
        .collect();
    // In the order of the spread: from the left (the pages, the columns), then from the top.
    found.sort_by(|a, b| {
        let (a, b) = (a.1.bounds(), b.1.bounds());
        let key = |r: Option<gpui::accesskit::Rect>| r.map_or((0.0, 0.0), |r| (r.x0, r.y0));
        let (ax, ay) = key(a);
        let (bx, by) = key(b);
        ax.total_cmp(&bx).then(ay.total_cmp(&by))
    });
    found
}

/// The text of the runs in a node, in the order of the tree.
fn text_in_order(nodes: &HashMap<NodeId, Node>, id: NodeId) -> String {
    let Some(node) = nodes.get(&id) else {
        return String::new();
    };
    let own = match node.role() {
        Role::TextRun => node.value().unwrap_or_default().to_owned(),
        _ => String::new(),
    };
    own + &node
        .children()
        .iter()
        .map(|c| text_in_order(nodes, *c))
        .collect::<String>()
}

/// The text of the runs in a node.
fn run_text(nodes: &HashMap<NodeId, Node>, id: NodeId) -> String {
    subtree(nodes, id)
        .iter()
        .filter_map(|c| nodes.get(c))
        .filter(|n| n.role() == Role::TextRun)
        .filter_map(|n| n.value())
        .collect()
}

#[test]
fn a_page_of_the_sample_book_gives_its_headings_with_their_level() {
    let (chapter, _) = sample_chapter(0, "The Lamp Room");
    let nodes = sample_tree(chapter, 0);
    let headings: Vec<(Option<usize>, String)> = with_role(&nodes, Role::Heading)
        .iter()
        .map(|(id, n)| {
            assert_eq!(
                run_text(&nodes, *id).trim(),
                n.label().unwrap_or_default(),
                "a heading holds the lines of its text"
            );
            (n.level(), n.label().unwrap_or_default().to_owned())
        })
        .collect();
    assert!(
        headings.contains(&(Some(1), "The Lamp Room".to_owned())),
        "{headings:?}"
    );
    assert!(
        headings.contains(&(Some(2), "The Lens".to_owned())),
        "{headings:?}"
    );
    // The page is in the language of the book, and keeps its caret at its first line,
    // although the line is in a heading.
    let documents = with_role(&nodes, Role::Document);
    assert!(!documents.is_empty());
    for (_, document) in &documents {
        assert_eq!(document.language(), Some("en"));
        assert!(document.text_selection().is_some());
    }
    for (_, heading) in with_role(&nodes, Role::Heading) {
        assert!(!heading.supports_action(gpui::accesskit::Action::Click));
    }
}

#[test]
fn an_image_says_its_description_and_a_decoration_is_hidden() {
    let (chapter, offset) = sample_chapter(0, "<img>");
    let nodes = sample_tree(chapter, offset);
    let images: Vec<String> = with_role(&nodes, Role::Image)
        .iter()
        .map(|(_, n)| n.label().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(
        images,
        ["A brass lens with rings of glass prisms around a lamp"]
    );
}

#[test]
fn a_list_gives_its_items_with_their_place() {
    let (chapter, offset) = sample_chapter(0, "A soft linen cloth");
    let nodes = sample_tree(chapter, offset);
    // AccessKit counts the place of an item from 0.
    let lists = with_role(&nodes, Role::List);
    assert_eq!(lists.len(), 2, "the bulleted list and the numbered list");
    let items: Vec<(Option<usize>, Option<usize>, String)> = with_role(&nodes, Role::ListItem)
        .iter()
        .map(|(id, n)| {
            (
                n.position_in_set(),
                n.size_of_set(),
                run_text(&nodes, *id).trim().to_owned(),
            )
        })
        .collect();
    assert!(
        items.contains(&(Some(0), Some(3), "A soft linen cloth".to_owned())),
        "{items:?}"
    );
    assert!(
        items.contains(&(Some(3), Some(4), "Polish the brass last.".to_owned())),
        "{items:?}"
    );
    // Each item is in its list.
    for (list, _) in &lists {
        let inside = subtree(&nodes, *list);
        assert!(
            inside
                .iter()
                .filter_map(|id| nodes.get(id))
                .any(|n| n.role() == Role::ListItem)
        );
    }
}

#[test]
fn a_table_gives_its_rows_and_its_header_cells() {
    let (chapter, offset) = sample_chapter(1, "Day");
    let nodes = sample_tree(chapter, offset);
    let tables = with_role(&nodes, Role::Table);
    assert_eq!(tables.len(), 1);
    let table = tables[0].1;
    assert_eq!(
        (table.row_count(), table.column_count()),
        (Some(4), Some(3))
    );
    assert_eq!(with_role(&nodes, Role::Row).len(), 4);
    let headers: Vec<String> = with_role(&nodes, Role::ColumnHeader)
        .iter()
        .map(|(id, _)| run_text(&nodes, *id).trim().to_owned())
        .collect();
    assert_eq!(headers, ["Day", "High water", "Low water"]);
    let monday = with_role(&nodes, Role::Cell)
        .into_iter()
        .find(|(id, _)| run_text(&nodes, *id).trim() == "Monday")
        .map(|(_, n)| (n.row_index(), n.column_index()));
    assert_eq!(monday, Some((Some(1), Some(0))));
    // A cell has no name: VoiceOver reads a cell of web content by its children, on macOS
    // the label of its line. With its text as its name it said "Day blank".
    for (id, cell) in with_role(&nodes, Role::Cell)
        .into_iter()
        .chain(with_role(&nodes, Role::ColumnHeader))
    {
        assert_eq!(cell.label(), None, "{}", run_text(&nodes, id));
        let children: Vec<Role> = cell
            .children()
            .iter()
            .filter_map(|c| nodes.get(c))
            .map(Node::role)
            .collect();
        let line = if cfg!(target_os = "macos") {
            Role::Label
        } else {
            Role::TextRun
        };
        assert!(children.iter().all(|r| *r == line), "{children:?}");
    }
}

#[test]
fn a_passage_in_french_has_its_language() {
    let (chapter, offset) = sample_chapter(1, "Chère amie");
    let nodes = sample_tree(chapter, offset);
    let passages: Vec<(Option<&str>, String)> = nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::GenericContainer && n.language().is_some())
        .map(|(id, n)| (n.language(), run_text(&nodes, *id)))
        .collect();
    assert_eq!(passages.len(), 1, "{passages:?}");
    assert_eq!(passages[0].0, Some("fr"));
    assert!(passages[0].1.starts_with("Chère amie"), "{passages:?}");
}

#[test]
fn a_formula_gives_its_description_or_the_words_of_its_structure() {
    let (chapter, offset) = sample_chapter(2, "A light at a height");
    let nodes = sample_tree(chapter, offset);
    let text: String = with_role(&nodes, Role::Document)
        .iter()
        .map(|(id, _)| text_in_order(&nodes, *id))
        .collect();
    assert!(
        text.contains("about d equals 3.57 times the square root of h kilo"),
        "{text}"
    );
    let (chapter, offset) = sample_chapter(2, "A simpler rule");
    let nodes = sample_tree(chapter, offset);
    let text: String = with_role(&nodes, Role::Document)
        .iter()
        .map(|(id, _)| text_in_order(&nodes, *id))
        .collect();
    assert!(text.contains("A simpler rule, x plus 1, counts"), "{text}");
}

#[test]
fn a_formula_is_a_math_node_with_the_run_of_its_words_and_its_parts() {
    let (chapter, offset) = sample_chapter(2, "The keeper wrote the sum");
    let nodes = sample_tree(chapter, offset);
    let words = "the fraction a plus b, over 2, end fraction";
    let maths = with_role(&nodes, Role::Math);
    let (id, fraction) = maths
        .iter()
        .find(|(id, _)| run_text(&nodes, *id).trim() == words)
        .unwrap_or_else(|| {
            panic!(
                "{:?}",
                maths
                    .iter()
                    .map(|m| run_text(&nodes, m.0))
                    .collect::<Vec<_>>()
            )
        });
    // The node has no name of its own: the run says the words, once.
    assert_eq!(fraction.label(), None);
    let runs = subtree(&nodes, *id)
        .iter()
        .filter_map(|c| nodes.get(c))
        .filter(|n| n.role() == Role::TextRun)
        .count();
    assert_eq!(runs, 1, "{id:?}");
    // Its parts are groups: the numerator and the denominator. A part of one token has no
    // node. A part has the words as its name and the name of its role as the name of the
    // role. On macOS the page is web content, and VoiceOver said "2 editable denominator"
    // for such a group: there the group has no name and holds one text with the words and
    // the name of the role.
    let slots: Vec<String> = fraction
        .children()
        .iter()
        .filter_map(|c| nodes.get(c))
        .filter(|n| n.role() == Role::Group)
        .map(|n| {
            if cfg!(target_os = "macos") {
                assert_eq!((n.label(), n.role_description()), (None, None));
                n.children()
                    .iter()
                    .filter_map(|c| nodes.get(c))
                    .filter(|c| c.role() == Role::Label)
                    .filter_map(|c| c.value())
                    .collect()
            } else {
                assert!(n.children().is_empty());
                format!(
                    "{} {}",
                    n.label().unwrap_or_default(),
                    n.role_description().unwrap_or_default()
                )
            }
        })
        .collect();
    assert_eq!(slots, ["a plus b numerator", "2 denominator"]);
}

/// The page of the sample book with the link "see The Tide Tables" and the footnote
/// reference "1" (`docs/ui/accessibility.md`, "Links and footnotes").
fn links_page() -> (RenderChapter, u32) {
    sample_chapter(0, "The keeper kept the times")
}

#[test]
fn tab_reaches_each_link_of_a_page_in_reading_order() {
    let (chapter, offset) = links_page();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sample(&mut cx, chapter, offset);
    let stops = tab_walk(vcx, "tab", 80);
    let at = |wanted: (Role, &str)| {
        stops
            .iter()
            .position(|(role, name)| *role == wanted.0 && name == wanted.1)
            .unwrap_or_else(|| panic!("no stop {wanted:?} in {stops:?}"))
    };
    let link = at((Role::Link, "see The Tide Tables"));
    let note = at((Role::Link, "Note 1"));
    assert!(link < note, "{stops:?}");
    // The walk starts on the page, a stop of its own after the controls of the top bar: Tab
    // goes from the page to its links, then to the page number of the footer, which shows
    // once the pages are counted, then round to the top bar, and back to the page.
    assert_eq!(
        stops.first().map(|(role, _)| *role),
        Some(Role::Link),
        "{stops:?}"
    );
    let page = stops
        .iter()
        .position(|(role, _)| *role == Role::Document)
        .unwrap_or_else(|| panic!("Tab comes back to the page: {stops:?}"));
    assert_eq!(page, stops.len() - 1, "{stops:?}");
    let bookmark = at((Role::Button, "Add bookmark"));
    assert!(note < bookmark && bookmark < page, "{stops:?}");
    if let Some(number) = stops.iter().position(|(_, n)| n.starts_with("p. ")) {
        assert!(note < number && number < bookmark, "{stops:?}");
    }
    // Shift-Tab walks back through them.
    assert!(tab_to_node(vcx, (Role::Link, "Note 1"), 80));
    press(vcx, "shift-tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Link, "see The Tide Tables".to_owned()))
    );
}

/// The web link of the sample book (`ryn_fixtures::structure`).
const WEB_LINK: (&str, &str) = ("the times of the tides", "https://example.com/tides");

#[test]
fn a_web_link_is_a_tab_stop_and_a_link_node_with_its_address() {
    let (chapter, offset) = links_page();
    let nodes = sample_tree(chapter.clone(), offset);
    let (_, web) = with_role(&nodes, Role::Link)
        .into_iter()
        .find(|(_, n)| n.label() == Some(WEB_LINK.0))
        .expect("the web link is a link node");
    assert_eq!(web.description(), Some(WEB_LINK.1), "it says its address");
    // The line reads on through the link with its spaces.
    let text: String = with_role(&nodes, Role::Document)
        .iter()
        .map(|(id, _)| text_in_order(&nodes, *id))
        .collect();
    assert!(
        text.contains("The keeper kept the times of the tides in a table of their own"),
        "{text}"
    );
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sample(&mut cx, chapter, offset);
    let stops = tab_walk(vcx, "tab", 80);
    let at = |name: &str| {
        stops
            .iter()
            .position(|(role, n)| *role == Role::Link && n == name)
    };
    assert!(at(WEB_LINK.0).is_some(), "{stops:?}");
    assert!(at(WEB_LINK.0) < at("see The Tide Tables"), "{stops:?}");
}

#[test]
fn return_on_a_web_link_opens_its_address_and_keeps_the_focus() {
    let (chapter, offset) = links_page();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sample(&mut cx, chapter, offset);
    assert!(tab_to_node(vcx, (Role::Link, WEB_LINK.0), 80));
    press(vcx, "enter");
    assert_eq!(vcx.opened_url().as_deref(), Some(WEB_LINK.1));
    assert_eq!(focused(vcx), Some((Role::Link, WEB_LINK.0.to_owned())));
    // The page stays, and the footer shows the address while the link has the focus.
    let (chapter, address) = update_reader(&view, vcx, |r, _, _| {
        (
            r.model.place.spread.chapter,
            r.model.place.link_address.clone(),
        )
    });
    assert_eq!(chapter, 0);
    assert_eq!(address.as_deref(), Some(WEB_LINK.1));
    press(vcx, "tab");
    let address = update_reader(&view, vcx, |r, _, _| r.model.place.link_address.clone());
    assert_eq!(address, None, "the next link is in the book");
}

#[test]
fn return_on_a_link_goes_to_its_target_with_the_focus_on_the_page() {
    let (chapter, offset) = links_page();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sample(&mut cx, chapter, offset);
    assert!(tab_to_node(vcx, (Role::Link, "see The Tide Tables"), 80));
    press(vcx, "enter");
    // The link goes to "High and Low Water" of the second chapter.
    let chapter = update_reader(&view, vcx, |r, _, _| r.model.place.spread.chapter);
    assert_eq!(chapter, 1);
    // The fake backend gives the first chapter for each index, so the tree has no page
    // of the second chapter: the focus of the reader is the focus of its page.
    let on_page = update_reader(&view, vcx, |r, window, cx| {
        gpui::Focusable::focus_handle(r, cx).is_focused(window)
    });
    assert!(on_page, "the focus is on the page");
}

#[test]
fn a_footnote_opens_as_a_dialog_and_escape_gives_the_focus_back_to_its_reference() {
    let (chapter, offset) = links_page();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sample(&mut cx, chapter, offset);
    assert!(tab_to_node(vcx, (Role::Link, "Note 1"), 80));
    press(vcx, "enter");
    let note = "The tide tables came from the harbour office twice a year.";
    assert_eq!(focused(vcx), Some((Role::Paragraph, note.to_owned())));
    let nodes = tree(vcx);
    let dialogs = with_role(&nodes, Role::Dialog);
    assert_eq!(dialogs.len(), 1);
    let (_, node) = dialogs[0];
    assert_eq!(node.label(), Some("Note 1"));
    assert!(node.is_modal());
    // Tab stays in the dialog: its note and "Go to the note", not the links of the page.
    let mut stops = tab_walk(vcx, "tab", 10);
    stops.sort_by(|a, b| a.1.cmp(&b.1));
    assert_eq!(
        stops,
        [
            (Role::Button, "Go to the note".to_owned()),
            (Role::Paragraph, note.to_owned())
        ]
    );
    // The walk ends on the note again.
    assert!(tab_to_node(vcx, (Role::Paragraph, note), 3));
    press(vcx, "escape");
    let open = update_reader(&view, vcx, |r, _, _| r.popovers.footnote.is_some());
    assert!(!open, "Escape closes the note");
    assert_eq!(focused(vcx), Some((Role::Link, "Note 1".to_owned())));
}

#[test]
fn each_link_is_a_link_node_that_holds_its_text_in_the_line() {
    let (chapter, offset) = links_page();
    let nodes = sample_tree(chapter, offset);
    let links: Vec<(String, String)> = with_role(&nodes, Role::Link)
        .iter()
        .map(|(id, n)| {
            (
                n.label().unwrap_or_default().to_owned(),
                run_text(&nodes, *id),
            )
        })
        .collect();
    assert!(
        links.contains(&(
            "see The Tide Tables".to_owned(),
            "see The Tide Tables".to_owned()
        )),
        "{links:?}"
    );
    // A footnote reference says its words, "Note 1", not only its number.
    assert!(
        links.contains(&("Note 1".to_owned(), "Note 1".to_owned())),
        "{links:?}"
    );
    // The link is in the document of the page, and the line reads on through it.
    let text: String = with_role(&nodes, Role::Document)
        .iter()
        .map(|(id, _)| text_in_order(&nodes, *id))
        .collect();
    assert!(
        text.contains("(see The Tide Tables), and checked them"),
        "{text}"
    );
    let (link, _) = with_role(&nodes, Role::Link)
        .into_iter()
        .find(|(_, n)| n.label() == Some("see The Tide Tables"))
        .expect("the link");
    let run = subtree(&nodes, link)
        .into_iter()
        .find(|id| nodes.get(id).is_some_and(|n| n.role() == Role::TextRun))
        .and_then(|id| nodes.get(&id))
        .expect("the run of the link");
    // The runs of the line name each other, except on macOS, where each run is a label of
    // its own (`vendor/gpui/READWYN.md`).
    let named = run.previous_on_line().is_some() || run.next_on_line().is_some();
    assert_eq!(named, !cfg!(target_os = "macos"));
}

/// The labels of the elements that the rotor of VoiceOver finds with `key` in the tree
/// `nodes`, from the root of the window, in the order of the search.
fn rotor(nodes: &HashMap<NodeId, Node>, key: search::SearchKey) -> Vec<String> {
    let mut list: Vec<(NodeId, Node)> = nodes.iter().map(|(id, n)| (*id, n.clone())).collect();
    // The root first, as the window sends it.
    list.sort_by_key(|(id, _)| id.0 != 0);
    let tree = accesskit_consumer::Tree::new(
        accesskit::TreeUpdate {
            nodes: list,
            tree: Some(accesskit::TreeInfo::new(NodeId(0))),
            tree_id: accesskit::TreeId::ROOT,
            focus: NodeId(0),
        },
        true,
    );
    let predicate = search::SearchPredicate {
        keys: vec![key],
        ..search::SearchPredicate::default()
    };
    search::search(&tree.state().root(), &predicate)
        .iter()
        .map(|node| node.label().unwrap_or_default())
        .collect()
}

#[test]
fn the_rotor_lists_the_headings_and_the_links_of_a_page_in_reading_order() {
    let (chapter, _) = sample_chapter(0, "The Lamp Room");
    let nodes = sample_tree(chapter, 0);
    let headings = rotor(&nodes, search::SearchKey::Heading);
    assert_eq!(
        headings.first().map(String::as_str),
        Some("The Lamp Room"),
        "{headings:?}"
    );
    assert!(headings.contains(&"The Lens".to_owned()), "{headings:?}");
    assert_eq!(
        rotor(&nodes, search::SearchKey::HeadingLevel(1)),
        ["The Lamp Room"]
    );
    let (chapter, offset) = links_page();
    let nodes = sample_tree(chapter, offset);
    // The links in reading order, and no control of the top bar.
    assert_eq!(
        rotor(&nodes, search::SearchKey::Link),
        [WEB_LINK.0, "see The Tide Tables", "Note 1"]
    );
}

/// The window draws again when a tab trap gives the focus back, without another input:
/// a screen reader hears the reference at once after Escape, not at the next key.
#[test]
fn the_reference_has_the_focus_of_the_screen_reader_at_once_after_escape() {
    let (chapter, offset) = links_page();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_sample(&mut cx, chapter, offset);
    assert!(tab_to_node(vcx, (Role::Link, "Note 1"), 80));
    vcx.simulate_keystrokes("enter");
    vcx.run_until_parked();
    let note = "The tide tables came from the harbour office twice a year.";
    assert_eq!(focused(vcx), Some((Role::Paragraph, note.to_owned())));
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    assert_eq!(focused(vcx), Some((Role::Link, "Note 1".to_owned())));
}

#[test]
fn the_tab_accessibility_gives_its_groups_as_headings_its_statements_as_lists_and_tab_reaches_the_report()
 {
    let mut cx = TestAppContext::single();
    let mut backend = two_books();
    backend.accessibility = BookAccessibility {
        features: vec!["displayTransformability".into(), "tableOfContents".into()],
        conforms_to: vec!["EPUB Accessibility 1.1 - WCAG 2.1 Level AA".into()],
        certifier_report: Some("https://example.com/report".into()),
        summary: Some("Les images ont une description.".into()),
        summary_language: Some("fr".into()),
        ..BookAccessibility::default()
    };
    let (view, vcx) = open(&mut cx, backend, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(ryn_view::state::BookTab::Accessibility, window, cx)
    });
    settle(vcx);
    let nodes = tree(vcx);
    let headings: Vec<(String, Option<usize>)> = with_role(&nodes, Role::Heading)
        .into_iter()
        .map(|(_, n)| (name(&nodes, n), n.level()))
        .collect();
    assert_eq!(
        headings,
        [
            ("Ways of reading".to_owned(), Some(2)),
            ("Conformance".to_owned(), Some(2)),
            ("Detailed conformance information".to_owned(), Some(3)),
            ("Navigation".to_owned(), Some(2)),
            ("Accessibility summary".to_owned(), Some(2)),
        ]
    );
    let items: Vec<String> = with_role(&nodes, Role::ListItem)
        .into_iter()
        .map(|(_, n)| name(&nodes, n))
        .collect();
    for statement in [
        "Appearance can be modified",
        "No information about nonvisual reading is available",
        "This publication meets accepted accessibility standards",
        "Table of contents",
        "Les images ont une description.",
    ] {
        assert!(
            items.iter().any(|i| i == statement),
            "{statement}: {items:?}"
        );
    }
    let french = nodes
        .values()
        .find(|n| n.language() == Some("fr"))
        .map(|n| name(&nodes, n));
    assert_eq!(french.as_deref(), Some("Les images ont une description."));
    let link = with_role(&nodes, Role::Link)
        .into_iter()
        .find_map(|(_, n)| n.bounds())
        .expect("the link to the report");
    assert!(link.height() >= 23.5, "a click target of 24 px: {link:?}");
    let stops = tab_walk(vcx, "tab", 80);
    assert!(
        stops.contains(&(
            Role::Link,
            "For more information refer to the certifier's report".to_owned()
        )),
        "{stops:?}"
    );
}

/// The settings window on Accessibility, `width` x `height` px, with the tree for screen
/// readers.
fn open_accessibility(
    cx: &mut TestAppContext,
    larger: LargerText,
    width: f32,
    height: f32,
) -> &mut VisualTestContext {
    cx.update(|cx| {
        ryn_ui::install(cx);
        let mut appearance = Appearance::default();
        appearance.accessibility.larger_text = larger;
        ryn_ui::theme::apply(appearance, cx);
    });
    let backend = Arc::new(two_books());
    let (_view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(backend, Tab::Accessibility, window, cx)
    });
    vcx.simulate_resize(size(px(width), px(height)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    vcx
}

/// Settings opens with the focus on the tab that it shows: the reader hears where they are
/// (`docs/ui/accessibility.md`, "The robots").
#[test]
fn settings_opens_with_the_focus_on_its_tab() {
    let mut cx = TestAppContext::single();
    let vcx = open_accessibility(&mut cx, LargerText::Off, 780., 720.);
    assert_eq!(focused(vcx), Some((Role::Tab, "Accessibility".to_owned())));
}

/// The tabs of Settings are one tab stop: the arrow keys show the tab after or before and
/// take the focus with them, and Tab goes into the page.
#[test]
fn the_tabs_of_settings_are_one_tab_stop_that_the_arrows_move() {
    let mut cx = TestAppContext::single();
    let vcx = open_accessibility(&mut cx, LargerText::Off, 780., 720.);
    press(vcx, "right");
    assert_eq!(focused(vcx), Some((Role::Tab, "Libraries".to_owned())));
    press(vcx, "left");
    press(vcx, "left");
    assert_eq!(focused(vcx), Some((Role::Tab, "Reading".to_owned())));
    press(vcx, "tab");
    let now = focused(vcx);
    assert!(
        now.as_ref().is_some_and(|(r, _)| *r != Role::Tab),
        "Tab leaves the tabs: {now:?}"
    );
}

/// Escape closes Settings when nothing in it is open, as a dialog of the desktop does.
#[test]
fn escape_closes_settings() {
    let mut cx = TestAppContext::single();
    let vcx = open_accessibility(&mut cx, LargerText::Off, 780., 720.);
    let before = vcx.update(|_, cx| cx.windows().len());
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    assert_eq!(cx.update(|cx| cx.windows().len()), before - 1);
}

/// Larger text is a radio group of Off and the four sizes (`SettingsAccessibility.dc.html`):
/// each size says its name and whether it is chosen.
#[test]
fn larger_text_is_a_radio_group_of_off_and_four_sizes() {
    let mut cx = TestAppContext::single();
    let vcx = open_accessibility(&mut cx, LargerText::Percent150, 780., 720.);
    let nodes = tree(vcx);
    let group = nodes
        .values()
        .find(|n| n.role() == Role::RadioGroup && n.label() == Some("Larger text"))
        .expect("a radio group Larger text");
    let sizes: Vec<(String, Option<Toggled>)> = group
        .children()
        .iter()
        .filter_map(|c| nodes.get(c))
        .filter(|n| n.role() == Role::RadioButton)
        .map(|n| (name(&nodes, n), n.toggled()))
        .collect();
    let names: Vec<&str> = sizes.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        [
            "Off",
            "125\u{a0}%",
            "150\u{a0}%",
            "175\u{a0}%",
            "200\u{a0}%"
        ]
    );
    let chosen: Vec<&str> = sizes
        .iter()
        .filter(|(_, t)| *t == Some(Toggled::True))
        .map(|(n, _)| n.as_str())
        .collect();
    assert_eq!(chosen, ["150\u{a0}%"]);
}

/// The arrow keys in the radio group choose the size after or before at once, and the
/// focus goes with the chosen size.
#[test]
fn the_arrow_keys_choose_the_size_of_larger_text() {
    let mut cx = TestAppContext::single();
    let vcx = open_accessibility(&mut cx, LargerText::Off, 780., 720.);
    let mut reached = None;
    for _ in 0..30 {
        press(vcx, "tab");
        if focused(vcx) == Some((Role::RadioButton, "Off".to_owned())) {
            reached = Some(());
            break;
        }
    }
    assert!(reached.is_some(), "Tab reaches the chosen size");
    let size = |vcx: &mut VisualTestContext| vcx.update(|_, cx| ryn_ui::a11y::larger_text(cx));
    press(vcx, "right");
    assert_eq!(size(vcx), LargerText::Percent125);
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "125\u{a0}%".to_owned()))
    );
    press(vcx, "right");
    press(vcx, "left");
    assert_eq!(size(vcx), LargerText::Percent125);
    press(vcx, "left");
    press(vcx, "left");
    assert_eq!(size(vcx), LargerText::Off, "Off stays the smallest");
}

/// Tab reaches only the chosen size of Larger text, so the focus is never on a size that
/// is not chosen. Space on the chosen size keeps the focus, and the arrow keys go on
/// from it (`docs/ui/accessibility.md`, "Larger text").
#[test]
fn tab_reaches_only_the_chosen_size_and_space_keeps_the_focus() {
    let mut cx = TestAppContext::single();
    let vcx = open_accessibility(&mut cx, LargerText::Percent125, 780., 720.);
    let chosen = |label: &str| Some((Role::RadioButton, label.to_owned()));
    let radios: Vec<String> = tab_walk(vcx, "tab", 60)
        .into_iter()
        .filter(|(role, _)| *role == Role::RadioButton)
        .map(|(_, name)| name)
        .collect();
    assert_eq!(radios, ["125\u{a0}%"], "Tab reaches only the chosen size");
    for _ in 0..60 {
        if focused(vcx) == chosen("125\u{a0}%") {
            break;
        }
        press(vcx, "tab");
    }
    press(vcx, "space");
    assert_eq!(focused(vcx), chosen("125\u{a0}%"), "Space keeps the focus");
    press(vcx, "right");
    assert_eq!(focused(vcx), chosen("150\u{a0}%"));
    assert_eq!(
        vcx.update(|_, cx| ryn_ui::a11y::larger_text(cx)),
        LargerText::Percent150
    );
}

/// View › Larger Text › Larger and Smaller step through the sizes (⌥⌘= and ⌥⌘−).
#[test]
fn the_view_menu_steps_through_the_sizes() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library(&mut cx);
    let size = |vcx: &mut VisualTestContext| vcx.update(|_, cx| ryn_ui::a11y::larger_text(cx));
    for wanted in [
        LargerText::Percent125,
        LargerText::Percent150,
        LargerText::Percent175,
        LargerText::Percent200,
        LargerText::Percent200,
    ] {
        vcx.dispatch_action(ryn_ui::menus::LargerTextUp);
        settle(vcx);
        assert_eq!(size(vcx), wanted);
    }
    vcx.dispatch_action(ryn_ui::menus::LargerTextDown);
    settle(vcx);
    assert_eq!(size(vcx), LargerText::Percent175);
    vcx.dispatch_action(ryn_ui::menus::LargerTextOff);
    settle(vcx);
    assert_eq!(size(vcx), LargerText::Off);
}

/// Under 700 px of layout the form of Settings has one column: the rows start at the left
/// of the form, under the name of their group (`SettingsLarger175.dc.html`).
#[test]
fn settings_has_one_column_at_175_and_200() {
    for (larger, one) in [
        (LargerText::Off, false),
        (LargerText::Percent150, false),
        (LargerText::Percent175, true),
        (LargerText::Percent200, true),
    ] {
        let mut cx = TestAppContext::single();
        let (width, height) = settings_size(larger);
        let vcx = open_settings_at(&mut cx, Tab::Accessibility, larger, width, height);
        let nodes = tree(vcx);
        let group = nodes
            .values()
            .find(|n| n.role() == Role::RadioGroup)
            .and_then(|n| n.bounds())
            .expect("the sizes of Larger text");
        assert_eq!(group.x0 < 60.0, one, "{larger:?}: {group:?}");
    }
}

/// The tabs of Settings stand closer (`.ptabs.tight`) only where the nine tabs of the
/// normal look would not keep one row: from 150 % (`SettingsLarger150.dc.html`), not with
/// Larger text off (`Settings.dc.html`). At 175 % and 200 % the close tabs wrap to two rows
/// (`SettingsLarger175.dc.html`, `SettingsLarger200.dc.html`); at 150 % they keep one row.
#[test]
fn the_tabs_of_settings_stand_closer_from_150() {
    for (larger, tight, rows) in [
        (LargerText::Off, false, 1),
        (LargerText::Percent125, false, 1),
        (LargerText::Percent150, true, 1),
        (LargerText::Percent175, true, 2),
        (LargerText::Percent200, true, 2),
    ] {
        let mut cx = TestAppContext::single();
        let (width, height) = settings_size(larger);
        let vcx = open_settings_at(&mut cx, Tab::Accessibility, larger, width, height);
        let nodes = tree(vcx);
        let mut tabs: Vec<_> = nodes
            .values()
            .filter(|n| n.role() == Role::Tab)
            .filter_map(|n| n.bounds())
            .collect();
        tabs.sort_by(|a, b| a.y0.total_cmp(&b.y0).then(a.x0.total_cmp(&b.x0)));
        assert_eq!(tabs.len(), 9, "{larger:?}");
        // The text of the tests is wider than Geist (`FAKE_TEXT_EXCESS`): the tabs can take
        // more rows here than in the app, never fewer. The captures check the rows.
        let mut tops: Vec<f64> = tabs.iter().map(|t| t.y0).collect();
        tops.dedup_by(|a, b| (*a - *b).abs() < 1.0);
        assert!(tops.len() >= rows, "{larger:?}: rows at {tops:?}");
        let gap = tabs[1].x0 - tabs[0].x1;
        assert_eq!(gap < 1.0, tight, "{larger:?}: a gap of {gap}");
    }
}

/// The page of a series of four places, one of them missing (`SeriesPage.dc.html`).
fn series_page() -> SeriesPage {
    let book = |id, title: &str, number: f64, finished| SeriesPlace::Book {
        number,
        row: row(id, title, &["Anthony Trollope"]),
        finished,
    };
    SeriesPage {
        name: "Chronicles of Barsetshire".into(),
        authors: vec!["Anthony Trollope".into()],
        books: 3,
        size: Some(4),
        read: Some(1),
        next: Some(SeriesNext {
            step: SeriesStep::Start,
            book: BookId(2),
            title: "Barchester Towers".into(),
        }),
        places: vec![
            book(1, "The Warden", 1., true),
            book(2, "Barchester Towers", 2., false),
            SeriesPlace::Missing { from: 3, to: 3 },
            book(4, "Framley Parsonage", 4., false),
        ],
    }
}

/// The reader of a chapter of `paragraphs` paragraphs of `PROSE`, with the tree for screen
/// readers, and pages that turn without an animation.
fn open_long(
    cx: &mut TestAppContext,
    paragraphs: usize,
) -> (
    gpui::Entity<ryn_ui::window::LibraryWindow>,
    &mut VisualTestContext,
) {
    let chapter = chapter(PROSE, paragraphs, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out_chapter(&view, vcx);
    (view, vcx)
}

/// Lets the counting of the pages lay out the whole chapter, as it does between frames.
fn lay_out_chapter(
    view: &gpui::Entity<ryn_ui::window::LibraryWindow>,
    vcx: &mut VisualTestContext,
) {
    for _ in 0..20_000 {
        if read_reader(view, vcx, |r| r.layout(0).is_some_and(|l| l.complete)) {
            settle(vcx);
            return;
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        vcx.run_until_parked();
    }
    panic!("the chapter is not laid out");
}

/// A run of the document of the reader: its id, its text, and the left and the top of its
/// box in the window.
#[derive(Debug, Clone)]
struct PlacedRun {
    id: NodeId,
    text: String,
    x: f64,
}

/// The runs of the document that has the focus, in the order of the tree, with their place
/// in the window: the translations of the nodes above them move their boxes.
fn document_runs(vcx: &mut VisualTestContext) -> Vec<PlacedRun> {
    let nodes = tree(vcx);
    let Some(document) = vcx
        .update(|window, _| window.a11y_focus())
        .filter(|id| nodes.get(id).is_some_and(|n| n.role() == Role::Document))
    else {
        return Vec::new();
    };
    placed_runs_under(&nodes, document)
        .into_iter()
        .map(|(id, text, b)| PlacedRun { id, text, x: b.x0 })
        .collect()
}

/// The spread that shows, and the page count of the chapter.
fn spread_and_pages(
    view: &gpui::Entity<ryn_ui::window::LibraryWindow>,
    vcx: &mut VisualTestContext,
) -> (usize, usize) {
    read_reader(view, vcx, |r| {
        (
            r.model.place.spread.page,
            r.layout(0).map_or(0, |l| l.pages.len()),
        )
    })
}

#[test]
fn the_document_of_the_page_holds_the_text_of_the_whole_chapter() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_long(&mut cx, 40);
    let (_, pages) = spread_and_pages(&view, vcx);
    assert!(pages > 4, "a long chapter: {pages} pages");
    let runs = document_runs(vcx);
    let text: String = runs.iter().map(|r| r.text.as_str()).collect();
    // The document reads the chapter from its first word to its last, in order.
    assert!(text.starts_with("Some discouragement"), "{text:.80}");
    assert!(text.trim_end().ends_with("heart beat."), "{text:.80}");
    assert_eq!(text.matches("squirrel").count(), 40);
    // The lines of the spread are in the window, and the lines of the other pages outside
    // it.
    let inside = runs.iter().filter(|r| r.x >= 0.0 && r.x < 1280.0).count();
    let outside = runs.iter().filter(|r| r.x >= 1280.0).count();
    assert!(
        inside > 10 && outside > inside,
        "{inside} in, {outside} out"
    );
    // Only the canvas of the first page gives text: no line of the spread is given twice.
    let all_runs = tree(vcx)
        .values()
        .filter(|n| n.role() == Role::TextRun)
        .count();
    assert_eq!(all_runs, runs.len());
}

#[test]
fn the_document_holds_the_whole_chapter_after_a_jump_back_into_it() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 3);
    // Three chapters: the fake backend gives the same chapter for each index.
    book.chapters = vec![chapter.path.clone(); 3];
    book.chapter_lengths = vec![chapter.length; 3];
    let mut backend = two_books();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(&mut cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    // The counting of the pages gives each chapter its page count, between frames.
    let counted =
        |vcx: &mut VisualTestContext| read_reader(&view, vcx, |r| r.model.pages.counts.len() == 3);
    for _ in 0..20_000 {
        if counted(vcx) {
            break;
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        vcx.run_until_parked();
    }
    assert!(counted(vcx), "each chapter has its page count");
    // A jump to the last chapter forgets the pages of the first. A jump back lays out the
    // pages of the spread at once; the page counts are known, so no counting runs.
    update_reader(&view, vcx, |r, _, cx| r.go_to(2, 0, cx));
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, 0, cx));
    for _ in 0..2_000 {
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        vcx.run_until_parked();
    }
    settle(vcx);
    let text: String = document_runs(vcx).iter().map(|r| r.text.as_str()).collect();
    // The screen reader gets the chapter to its end, so that its search for the next
    // heading and its read-all reach the last page.
    assert!(text.starts_with("Some discouragement"), "{text:.80}");
    assert!(text.trim_end().ends_with("heart beat."), "{text:.80}");
    assert_eq!(text.matches("squirrel").count(), 40);
}

#[test]
fn a_line_of_the_next_page_that_the_screen_reader_reaches_turns_to_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_long(&mut cx, 40);
    let place_line = |vcx: &mut VisualTestContext| {
        tree(vcx)
            .values()
            .filter(|n| n.role() == Role::Status && n.live().is_some())
            .filter_map(|n| n.label().map(str::to_owned))
            // "Page 3 of 30, …", or for a spread of two pages "Pages 3 to 4 of 30, …".
            .find(|l| l.starts_with("Page"))
    };
    let before = place_line(vcx);
    assert!(before.is_some(), "the footer says the place");
    let caret = |vcx: &mut VisualTestContext| {
        let nodes = tree(vcx);
        let focus = vcx.update(|window, _| window.a11y_focus())?;
        nodes.get(&focus)?.text_selection().copied()
    };
    let caret_before = caret(vcx);
    assert!(caret_before.is_some(), "the page has a caret");
    let runs = document_runs(vcx);
    // The first line outside the window: the first line of the next spread.
    let next = runs
        .iter()
        .find(|r| r.x >= 1280.0)
        .cloned()
        .unwrap_or_else(|| panic!("no line after the spread"));
    vcx.update(|window, cx| {
        window.a11y_perform(
            gpui::accesskit::ActionRequest {
                action: gpui::accesskit::Action::ScrollIntoView,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: next.id,
                data: None,
            },
            cx,
        )
    });
    settle(vcx);
    let (spread, _) = spread_and_pages(&view, vcx);
    assert_eq!(spread, 2, "the next spread shows");
    // The line keeps its node, and now it is in the window.
    let moved = document_runs(vcx)
        .into_iter()
        .find(|r| r.id == next.id)
        .unwrap_or_else(|| panic!("the line {next:?} has its node"));
    assert_eq!(moved.text, next.text);
    assert!(moved.x >= 0.0 && moved.x < 1280.0, "{moved:?}");
    // The live place of the footer stays: an announcement would end the reading of
    // VoiceOver.
    assert_eq!(place_line(vcx), before);
    // The caret stays where it was: VoiceOver ends its reading when the caret moves.
    assert_eq!(caret(vcx), caret_before);
    // A turn of the reader with Page Down puts the caret at the start of the new spread (on
    // Linux, → keeps the caret: reader_page.rs).
    press(vcx, "pagedown");
    let turned = caret(vcx);
    assert!(turned.is_some() && turned != caret_before, "{turned:?}");
    assert_eq!(turned.map(|c| c.focus.character_index), Some(0));
    // The live place then says the new page.
    let after = place_line(vcx);
    assert!(
        after.is_some() && after != before,
        "{before:?} then {after:?}"
    );
}

#[test]
fn the_caret_of_the_screen_reader_on_a_far_page_shows_that_page_and_stays_there() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_long(&mut cx, 40);
    let (_, pages) = spread_and_pages(&view, vcx);
    let runs = document_runs(vcx);
    // A line of the third spread after this one.
    let far = runs
        .iter()
        .find(|r| r.x >= 3.0 * 1280.0)
        .cloned()
        .unwrap_or_else(|| panic!("no far line in {pages} pages"));
    let document = vcx
        .update(|window, _| window.a11y_focus())
        .unwrap_or_else(|| panic!("the page has the focus"));
    let at = gpui::accesskit::TextPosition {
        node: far.id,
        character_index: 3,
    };
    vcx.update(|window, cx| {
        window.a11y_perform(
            gpui::accesskit::ActionRequest {
                action: gpui::accesskit::Action::SetTextSelection,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: document,
                data: Some(gpui::accesskit::ActionData::SetTextSelection(
                    gpui::accesskit::TextSelection {
                        anchor: at,
                        focus: at,
                    },
                )),
            },
            cx,
        )
    });
    settle(vcx);
    let (spread, _) = spread_and_pages(&view, vcx);
    assert!(spread >= 4, "the spread of the caret shows: {spread}");
    let shown = document_runs(vcx)
        .into_iter()
        .find(|r| r.id == far.id)
        .unwrap_or_else(|| panic!("the line keeps its node"));
    assert!(shown.x >= 0.0 && shown.x < 1280.0, "{shown:?}");
    // The caret of the document stays where the screen reader put it.
    let nodes = tree(vcx);
    let caret = nodes
        .get(&document)
        .and_then(|d| d.text_selection())
        .copied();
    assert_eq!(
        caret.map(|c| (c.focus.node, c.focus.character_index)),
        Some((far.id, 3))
    );
}

/// The rotor of VoiceOver moves its cursor to a heading of another page, and asks to
/// scroll the heading into view (`AXScrollToVisible`): the reader shows its page.
#[test]
fn a_heading_of_a_far_page_that_the_rotor_chooses_shows_its_page() {
    let (chapter, _) = sample_chapter(0, "The Lamp Room");
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sample(&mut cx, chapter, 0);
    lay_out_chapter(&view, vcx);
    let nodes = tree(vcx);
    let (heading, _) = with_role(&nodes, Role::Heading)
        .into_iter()
        .find(|(_, n)| n.label() == Some("Cleaning the Glass"))
        .unwrap_or_else(|| panic!("the chapter has the heading"));
    // The run of the heading is on a page outside the window.
    let first_run = |vcx: &mut VisualTestContext| {
        let nodes = tree(vcx);
        let ids = subtree(&nodes, heading);
        document_runs(vcx)
            .into_iter()
            .find(|r| ids.contains(&r.id))
            .unwrap_or_else(|| panic!("the heading holds a run"))
    };
    let far = first_run(vcx);
    assert!(far.x >= 1280.0, "{far:?}");
    // The heading itself takes the action; the document does not.
    assert!(
        nodes
            .get(&heading)
            .is_some_and(|n| n.supports_action(gpui::accesskit::Action::ScrollIntoView))
    );
    for (_, document) in with_role(&nodes, Role::Document) {
        assert!(!document.supports_action(gpui::accesskit::Action::ScrollIntoView));
    }
    vcx.update(|window, cx| {
        window.a11y_perform(
            gpui::accesskit::ActionRequest {
                action: gpui::accesskit::Action::ScrollIntoView,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: heading,
                data: None,
            },
            cx,
        )
    });
    settle(vcx);
    let shown = first_run(vcx);
    assert!(shown.x >= 0.0 && shown.x < 1280.0, "{shown:?}");
}

/// "find next image" of VoiceOver moves its cursor to an image of another page, and asks to
/// scroll it into view: the reader shows its page.
#[test]
fn an_image_of_a_far_page_that_the_screen_reader_reaches_shows_its_page() {
    let (chapter, offset) = sample_chapter(0, "The Night Watch");
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sample(&mut cx, chapter, offset);
    lay_out_chapter(&view, vcx);
    let image = |vcx: &mut VisualTestContext| {
        let nodes = tree(vcx);
        let (id, node) = with_role(&nodes, Role::Image)
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("the chapter has an image"));
        let actions = node.supports_action(gpui::accesskit::Action::ScrollIntoView);
        (id, placed(&nodes, id).map(|(x, _)| x), actions)
    };
    let (id, far, actions) = image(vcx);
    assert!(far.is_some_and(|x| x < 0.0), "{far:?}");
    assert!(actions, "the image takes the action");
    vcx.update(|window, cx| {
        window.a11y_perform(
            gpui::accesskit::ActionRequest {
                action: gpui::accesskit::Action::ScrollIntoView,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: id,
                data: None,
            },
            cx,
        )
    });
    settle(vcx);
    let (_, shown, _) = image(vcx);
    assert!(
        shown.is_some_and(|x| (0.0..1280.0).contains(&x)),
        "{far:?} then {shown:?}, spread {:?}",
        spread_and_pages(&view, vcx)
    );
}

/// The rotor chooses a link of another page: the reader shows the page, and the link keeps
/// its node, so that the cursor of VoiceOver stays on it.
#[test]
fn a_link_of_a_far_page_that_the_rotor_chooses_shows_its_page_and_keeps_its_node() {
    let (chapter, offset) = sample_chapter(0, "Cleaning the Glass");
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_sample(&mut cx, chapter, offset);
    lay_out_chapter(&view, vcx);
    let link = |vcx: &mut VisualTestContext| {
        let nodes = tree(vcx);
        let (id, _) = with_role(&nodes, Role::Link)
            .into_iter()
            .find(|(_, n)| n.label() == Some("see The Tide Tables"))
            .unwrap_or_else(|| panic!("the chapter has the link"));
        let ids = subtree(&nodes, id);
        let run = document_runs(vcx)
            .into_iter()
            .find(|r| ids.contains(&r.id))
            .unwrap_or_else(|| panic!("the link holds a run"));
        (id, run)
    };
    let (before, far) = link(vcx);
    assert!(
        far.x < 0.0,
        "the link is on a page before the spread: {far:?}"
    );
    vcx.update(|window, cx| {
        window.a11y_perform(
            gpui::accesskit::ActionRequest {
                action: gpui::accesskit::Action::ScrollIntoView,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: before,
                data: None,
            },
            cx,
        )
    });
    settle(vcx);
    let (after, shown) = link(vcx);
    assert!(shown.x >= 0.0 && shown.x < 1280.0, "{shown:?}");
    assert_eq!(after, before, "the link keeps its node");
    // The link is a tab stop now, and the focus of the keyboard reaches it.
    let nodes = tree(vcx);
    assert!(
        nodes
            .get(&after)
            .is_some_and(|n| n.supports_action(gpui::accesskit::Action::Focus))
    );
}

#[test]
fn the_reader_keeps_the_page_that_the_screen_reader_reached() {
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.reader_settings.page_turn = PageTurn::None;
    let positions = backend.positions.clone();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_reader(&mut cx, backend, book.clone(), chapter.clone(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out_chapter(&view, vcx);
    let far = document_runs(vcx)
        .into_iter()
        .find(|r| r.x >= 2.0 * 1280.0)
        .unwrap_or_else(|| panic!("no far line"));
    vcx.update(|window, cx| {
        window.a11y_perform(
            gpui::accesskit::ActionRequest {
                action: gpui::accesskit::Action::ScrollIntoView,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: far.id,
                data: None,
            },
            cx,
        )
    });
    settle(vcx);
    let (spread, _) = spread_and_pages(&view, vcx);
    assert!(spread >= 2, "the spread of the line shows: {spread}");
    let shown = document_runs(vcx).into_iter().find(|r| r.id == far.id);
    assert!(shown.is_some_and(|r| r.x >= 0.0 && r.x < 1280.0));
    let start = read_reader(&view, vcx, |r| {
        r.layout(0)
            .map(|l| l.pages[spread].start)
            .unwrap_or_default()
    });
    update_reader(&view, vcx, |r, _, cx| r.close(cx));
    // The reading position is the start of that spread: the book opens there again.
    let stored = positions.lock().unwrap().last().cloned();
    assert_eq!(stored.as_ref().map(|p| p.offset), Some(start));
    let mut again = book;
    again.position = stored;
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_reader(&mut cx, two_books(), again, chapter, 1280., 800.);
    assert_eq!(spread_and_pages(&view, vcx).0, spread);
}

/// The time of a frame of the reader, with the tree for screen readers, over `frames`
/// frames.
fn frame_time(vcx: &mut VisualTestContext, frames: u32) -> std::time::Duration {
    let start = std::time::Instant::now();
    for _ in 0..frames {
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
    }
    start.elapsed() / frames
}

/// A long chapter does not make a frame slower with a screen reader on: a frame gives the
/// spread anew and keeps the nodes of the other pages (`Window::a11y_cached`), also after a
/// page turn. Only the part of each page, one node, is new in each frame.
#[test]
fn a_chapter_of_100_pages_costs_a_frame_as_much_as_a_short_one() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_long(&mut cx, 40);
    let short = frame_time(vcx, 20);
    let (given_short, _) = vcx.update(|window, _| window.a11y_frame_counts());
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_long(&mut cx, 210);
    let (_, pages) = spread_and_pages(&view, vcx);
    assert!(pages >= 100, "{pages} pages");
    let long = frame_time(vcx, 20);
    let (given, kept) = vcx.update(|window, _| window.a11y_frame_counts());
    assert!(
        given <= given_short + pages,
        "{given} given, {given_short} for 10 pages"
    );
    assert!(kept > 10 * given, "{given} given, {kept} kept");
    press(vcx, "right");
    press(vcx, "right");
    let (turned, _) = vcx.update(|window, _| window.a11y_frame_counts());
    assert!(turned <= given_short + pages, "{turned} given after a turn");
    eprintln!("a frame with the tree: {pages} pages {long:?}, 10 pages {short:?}");
}

/// In each frame of a turn that the screen reader asks for, and in the frame where the turn
/// ends, the focus of the tree stays on the page: a focus on the window for one frame
/// makes VoiceOver leave its reading and go to the page.
#[test]
fn the_page_keeps_the_focus_of_the_tree_through_an_animated_turn() {
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.reader_settings.page_turn = PageTurn::Slide;
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_reader(&mut cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out_chapter(&view, vcx);
    let page = vcx.update(|window, _| window.a11y_focus());
    let next = document_runs(vcx)
        .into_iter()
        .find(|r| r.x >= 1280.0)
        .unwrap_or_else(|| panic!("no line after the spread"));
    vcx.update(|window, cx| {
        window.a11y_perform(
            gpui::accesskit::ActionRequest {
                action: gpui::accesskit::Action::ScrollIntoView,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: next.id,
                data: None,
            },
            cx,
        )
    });
    for _ in 0..100 {
        // One frame at a time: the frame where the turn ends counts too.
        vcx.update(|window, cx| {
            window.refresh();
            let _ = window.draw(cx);
        });
        assert_eq!(vcx.update(|window, _| window.a11y_focus()), page);
        vcx.run_until_parked();
        if read_reader(&view, vcx, |r| r.turn_target().is_none()) {
            break;
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(16));
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
    assert!(
        read_reader(&view, vcx, |r| r.turn_target().is_none()),
        "the turn ends"
    );
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    assert_eq!(vcx.update(|window, _| window.a11y_focus()), page);
    assert_eq!(spread_and_pages(&view, vcx).0, 2);
}

/// Voice Control and Switch Control use a control through its node: the turn buttons
/// beside the sheet are buttons with a click, and the progress track is a slider whose
/// steps turn the page (`docs/ui/accessibility.md`, "Voice Control").
#[test]
fn the_turn_buttons_and_the_track_of_the_reader_have_their_actions() {
    use gpui::accesskit::Action;
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_long(&mut cx, 40);
    let nodes = tree(vcx);
    let next = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label() == Some("Next page"))
        .expect("the button Next page");
    assert!(next.supports_action(Action::Click));
    let track = nodes
        .values()
        .find(|n| n.role() == Role::Slider)
        .expect("the progress track");
    assert!(track.label().is_some_and(|l| !l.is_empty()));
    assert!(track.supports_action(Action::Increment));
    assert!(track.supports_action(Action::Decrement));
}

/// The sidebar over the window at 200 % is lower than its content: the card sits right
/// under the places, as `.dev{margin-top:auto}` does on `LibraryLarger200.dc.html`, and
/// the column ends 12 px under Settings.
#[test]
fn the_sidebar_over_the_window_puts_the_card_under_the_places_when_it_scrolls() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library_at(&mut cx, LargerText::Percent200, 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.desk.sidebar_open = true;
        cx.notify();
    });
    settle(vcx);
    let over = bounds(vcx, "sidebar-over");
    let side = bounds(vcx, "sidebar");
    assert!(
        side.size.height > over.size.height,
        "{side:?} fits in {over:?}"
    );
    assert_eq!(f(bounds(vcx, "sidebar-spacer").size.height), 0.);
}
