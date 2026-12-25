use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Live, Node, NodeId, Role};
use gpui::{Entity, Focusable, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::intro::Intro;

fn dialog_open(vcx: &mut VisualTestContext) -> bool {
    tree(vcx).values().any(|n| n.role() == Role::Dialog)
}

fn introduced(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    update(view, vcx, |_, _, cx| ryn_ui::a11y::choices(cx).introduced)
}

#[test]
fn escape_closes_the_slides_of_the_first_run() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    press(vcx, "enter");
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
    press(vcx, "escape");
    assert!(!dialog_open(vcx), "the slides closed");
    assert!(introduced(&view, vcx), "the first run does not show again");
    assert_eq!(focused(vcx), Some((Role::Button, "Add books".to_owned())));
}

#[test]
fn the_introduction_of_help_keeps_the_first_run_that_shows() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    let shown = |vcx: &mut VisualTestContext| {
        update(&view, vcx, |v, _, _| v.intro.as_ref().map(|s| s.intro))
    };
    let help = |vcx: &mut VisualTestContext| {
        update(&view, vcx, |v, _, cx| ryn_ui::intro::show_again(v, cx));
        settle(vcx);
    };
    update(&view, vcx, |v, _, cx| v.start_first_run(cx));
    settle(vcx);
    help(vcx);
    assert_eq!(shown(vcx), Some(Intro::first_run()), "the choices stay");
    press(vcx, "enter");
    press(vcx, "right");
    help(vcx);
    while shown(vcx).is_some() {
        press(vcx, "right");
    }
    assert!(introduced(&view, vcx));
    update(&view, vcx, |v, _, cx| v.start_first_run(cx));
    assert_eq!(shown(vcx), None, "the first run shows again");
}

#[test]
fn escape_keeps_the_choices_of_the_first_run() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    press(vcx, "escape");
    assert!(dialog_open(vcx), "the choices stay");
    assert!(!introduced(&view, vcx));
}

#[test]
fn skip_introduction_on_the_choices_ends_the_first_run_and_keeps_the_choices() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Off".to_owned())),
        "the chosen size of Larger text has the focus"
    );
    assert!(
        buttons(vcx).iter().any(|b| b == "Skip introduction"),
        "{:?}",
        buttons(vcx)
    );
    let skip = bounds(vcx, "intro-choices-skip");
    let next = bounds(vcx, "intro-next");
    assert_eq!(f(next.left() - skip.right()), 10., "{skip:?} {next:?}");
    assert_eq!(f(skip.top()), f(next.top()), "{skip:?} {next:?}");
    assert_eq!(f(skip.size.height), f(next.size.height));
    press(vcx, "right");
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "125\u{a0}%".to_owned()))
    );
    assert_eq!(
        vcx.update(|_, cx| ryn_ui::a11y::larger_text(cx)),
        LargerText::Percent125
    );
    let mut stops = Vec::new();
    for _ in 0..12 {
        press(vcx, "tab");
        let stop = focused(vcx).expect("a focus");
        let at_next = stop == (Role::Button, "Next".to_owned());
        stops.push(stop);
        if at_next {
            break;
        }
    }
    let (choices, foot) = stops.split_at(stops.len().saturating_sub(2));
    assert_eq!(
        foot,
        [
            (Role::Button, "Skip introduction".to_owned()),
            (Role::Button, "Next".to_owned()),
        ],
        "{stops:?}"
    );
    assert!(
        !choices.is_empty() && choices.iter().all(|(role, _)| *role == Role::Switch),
        "the choices come first: {stops:?}"
    );
    press(vcx, "shift-tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Skip introduction".to_owned()))
    );
    press(vcx, "enter");
    assert!(!dialog_open(vcx), "no slide showed");
    assert!(
        update(&view, vcx, |v, _, _| v.intro.is_none()),
        "the introduction ended"
    );
    assert!(introduced(&view, vcx), "the first run does not show again");
    assert_eq!(
        vcx.update(|_, cx| ryn_ui::a11y::larger_text(cx)),
        LargerText::Percent125,
        "the choice stays"
    );
    assert_eq!(focused(vcx), Some((Role::Button, "Add books".to_owned())));
}

#[test]
fn skip_is_left_of_back_and_return_on_it_closes_the_slides() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    press(vcx, "enter");
    press(vcx, "right");
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
    assert!(
        buttons(vcx).iter().any(|b| b == "Skip the introduction"),
        "{:?}",
        buttons(vcx)
    );
    press(vcx, "shift-tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Back".to_owned())));
    press(vcx, "shift-tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Skip the introduction".to_owned()))
    );
    press(vcx, "enter");
    assert!(!dialog_open(vcx), "Skip closed the slides");
    assert!(introduced(&view, vcx));
    let focus = focused(vcx);
    assert!(
        focus
            .as_ref()
            .is_some_and(|(r, _)| matches!(r, Role::TextInput | Role::SearchInput)),
        "the search of the library has the focus: {focus:?}"
    );
}

#[test]
fn return_on_back_goes_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::again(), cx));
    settle(vcx);
    press(vcx, "right");
    press(vcx, "shift-tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Back".to_owned())));
    press(vcx, "enter");
    let step = update(&view, vcx, |v, _, _| v.intro.as_ref().map(|s| s.intro.step));
    assert_eq!(step, Some(ryn_view::intro::IntroStep::Slide(0)));
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
}

#[test]
fn the_last_slide_of_an_empty_library_goes_to_my_library() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    for _ in 0..6 {
        press(vcx, "enter");
    }
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Go to my library".to_owned()))
    );
    let names = buttons(vcx);
    assert!(
        !names.iter().any(|b| b == "Skip the introduction"),
        "{names:?}"
    );
    assert!(!names.iter().any(|b| b == "Start reading"), "{names:?}");
    press(vcx, "enter");
    assert!(!dialog_open(vcx));
    assert!(introduced(&view, vcx));
    assert_eq!(focused(vcx), Some((Role::Button, "Add books".to_owned())));
}

#[test]
fn the_last_slide_of_a_library_with_books_says_start_reading() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::again(), cx));
    settle(vcx);
    for _ in 0..5 {
        press(vcx, "right");
    }
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Start reading".to_owned()))
    );
    assert!(!buttons(vcx).iter().any(|b| b == "Skip the introduction"));
    press(vcx, "escape");
    assert!(!dialog_open(vcx));
}

#[test]
fn the_line_of_add_books_names_the_comic_formats() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    assert_eq!(focused(vcx), Some((Role::Button, "Add books".to_owned())));
    let line = focused_description(vcx).unwrap_or_default();
    assert!(
        line.contains("EPUB, MOBI, AZW3, PDF and OEB files, and CBZ, CB7 and CBT comics."),
        "{line:?}"
    );
}

#[test]
fn a_way_of_the_first_run_has_a_short_name() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    let nodes = tree(vcx);
    let add = with_role(&nodes, Role::Button)
        .into_iter()
        .find(|(n, _)| n.label() == Some("Add books"))
        .expect("the way Add books");
    assert!(add.0.description().is_some_and(|d| d.contains("EPUB")));
    assert!(add.0.keyboard_shortcut().is_some());
}

#[test]
fn the_way_to_other_libraries_says_another_computer() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    let way = find_node(vcx, Role::Button, "Use the libraries on another").expect("the way");
    assert_eq!(way.label(), Some("Use the libraries on another computer"));
    let line = way.description().unwrap_or_default();
    assert!(
        line.starts_with("Your books live on another computer; "),
        "{line:?}"
    );
}

#[test]
fn add_books_of_the_first_run_is_one_stop() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::Button)
            .iter()
            .all(|(_, n)| !n.starts_with("Choose files")),
        "the button in the row is not a node of its own"
    );
}

fn on_add_books(vcx: &mut VisualTestContext) -> bool {
    focused(vcx).is_some_and(|(role, name)| role == Role::Button && name == "Add books")
}

#[test]
fn the_end_of_the_first_run_says_the_library_and_that_it_has_no_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::first_run(), cx)
    });
    for _ in 0..7 {
        press(vcx, "enter");
    }
    assert!(on_add_books(vcx), "{:?}", focused(vcx));
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focused node");
    let line = nodes
        .get(&focus)
        .and_then(|n| n.description())
        .unwrap_or_default();
    assert!(line.contains("Home library, No books yet"), "{line:?}");
}

#[test]
fn the_switch_stronger_contrast_says_a_line_that_orca_keeps() {
    assert!(
        similarity(
            "Stronger contrast",
            "Stronger edges and lines, and a high-contrast page."
        ) >= 0.5,
        "the measure gives what Orca logged"
    );
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::first_run(), cx)
    });
    let nodes = tree(vcx);
    let switch = nodes
        .values()
        .find(|n| n.role() == Role::Switch && n.label() == Some("Stronger contrast"))
        .expect("the switch Stronger contrast");
    let line = switch.description().unwrap_or_default().to_owned();
    assert!(line.contains("edges and lines"), "{line:?}");
    assert!(
        line.contains(ryn_text::text!("settings-contrast-system")),
        "{line:?}"
    );
    assert!(
        similarity("Stronger contrast", &line) < 0.5,
        "{line:?}: {}",
        similarity("Stronger contrast", &line)
    );
}

#[test]
fn add_books_lets_go_of_the_focus_while_the_add_runs() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    assert!(on_add_books(vcx), "{:?}", focused(vcx));
    update(&view, vcx, |v, _, cx| {
        v.state
            .begin_call(Some(ryn_text::text!("import-adding-books")));
        cx.notify();
    });
    assert!(!on_add_books(vcx), "{:?}", focused(vcx));
    update(&view, vcx, |v, _, cx| {
        let _ = v.state.finish_call::<()>(
            Some(ryn_text::text!("import-adding-books")),
            Err(ApiError::other("The file is no book.")),
        );
        cx.notify();
    });
    assert!(on_add_books(vcx), "{:?}", focused(vcx));
}

fn ancestors(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Vec<NodeId> {
    let parents: HashMap<NodeId, NodeId> = nodes
        .iter()
        .flat_map(|(parent, node)| node.children().iter().map(move |child| (*child, *parent)))
        .collect();
    let mut found = Vec::new();
    let mut at = id;
    while let Some(parent) = parents.get(&at) {
        found.push(*parent);
        at = *parent;
    }
    found
}

#[test]
fn the_end_of_the_first_run_says_the_place_in_the_line_of_add_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::first_run(), cx)
    });
    for _ in 0..7 {
        press(vcx, "enter");
    }
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focused node");
    let node = nodes.get(&focus).expect("the focused node");
    assert_eq!(node.role(), Role::Button);
    assert_eq!(node.label(), Some("Add books"));
    let line = node.description().unwrap_or_default();
    assert!(
        line.starts_with("Home library, No books yet. "),
        "the place comes first: {line:?}"
    );
    assert!(line.contains("EPUB, MOBI"), "the formats stay: {line:?}");
    let named: Vec<String> = ancestors(&nodes, focus)
        .into_iter()
        .filter_map(|id| nodes.get(&id))
        .filter_map(|n| n.label().map(str::to_owned))
        .filter(|l| l.contains("No books yet"))
        .collect();
    assert!(named.is_empty(), "the place is said once: {named:?}");
}

fn intro_nodes(vcx: &mut VisualTestContext) -> (Node, Node) {
    let nodes = tree(vcx);
    let dialog = nodes
        .values()
        .find(|n| {
            n.role() == Role::Dialog
                && n.label()
                    .is_some_and(|l| l.starts_with("Readwyn introduction"))
        })
        .cloned()
        .expect("the dialog of the slides");
    let status = nodes
        .values()
        .find(|n| n.role() == Role::Status && n.label().is_some_and(|l| l.ends_with(" of 6")))
        .cloned()
        .expect("the status of the sentence");
    (dialog, status)
}

#[test]
fn the_end_of_the_first_run_in_an_empty_library_gives_the_focus_to_add_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![]));
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::first_run(), cx)
    });
    settle(vcx);
    for _ in 0..7 {
        press(vcx, "enter");
    }
    settle(vcx);
    assert!(update(&view, vcx, |_, _, cx| ryn_ui::a11y::choices(cx).introduced));
    assert_eq!(focused(vcx), Some((Role::Button, "Add books".to_owned())));
}

#[test]
fn the_introduction_says_its_name_before_its_first_sentence() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    let mut intro = ryn_view::intro::Intro::again();
    let first = intro.slide().expect("the first slide").sentence;
    update(&view, vcx, |v, _, cx| v.open_intro(intro, cx));
    settle(vcx);
    let (dialog, status) = intro_nodes(vcx);
    assert_eq!(dialog.description(), Some(first));
    assert!(
        !matches!(status.live(), Some(Live::Polite | Live::Assertive)),
        "the status speaks the first slide before the dialog: {:?}",
        status.live()
    );
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
    press(vcx, "right");
    intro.advance();
    let (dialog, status) = intro_nodes(vcx);
    let second = intro.slide().expect("the second slide").sentence;
    assert_eq!(dialog.description(), Some(second));
    assert_eq!(status.live(), Some(Live::Polite));
    assert_eq!(status.label(), intro.spoken().as_deref());
}

#[test]
fn the_last_slide_moves_the_focus_to_start_reading() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::again(), cx)
    });
    settle(vcx);
    for _ in 0..4 {
        press(vcx, "right");
    }
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
    let next = vcx.update(|window, _| window.a11y_focus());
    vcx.update(|window, _| window.a11y_take_focus_moves());
    press(vcx, "right");
    let moves = vcx.update(|window, _| window.a11y_take_focus_moves());
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Start reading".to_owned()))
    );
    let start = vcx.update(|window, _| window.a11y_focus());
    assert_ne!(start, next, "a button of its own");
    assert_eq!(moves.last().copied(), start, "the focus moved: {moves:?}");
    press(vcx, "left");
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
}

#[test]
fn the_last_slide_says_its_sentence_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    let mut intro = ryn_view::intro::Intro::again();
    update(&view, vcx, |v, _, cx| v.open_intro(intro, cx));
    settle(vcx);
    for _ in 0..5 {
        press(vcx, "right");
        intro.advance();
    }
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Start reading".to_owned()))
    );
    let last = intro.slide().expect("the last slide").sentence;
    let (dialog, status) = intro_nodes(vcx);
    assert_eq!(dialog.description(), Some(last));
    assert!(
        !matches!(status.live(), Some(Live::Polite | Live::Assertive)),
        "the status says the sentence that the dialog says: {:?}",
        status.live()
    );
}

#[test]
fn the_drawn_word_of_skip_is_no_text_of_its_own() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    press(vcx, "enter");
    let nodes = tree(vcx);
    let loose: Vec<&Node> = nodes
        .values()
        .filter(|n| n.role() != Role::Button)
        .filter(|n| n.label().or(n.value()).is_some_and(|w| w.trim() == "Skip"))
        .collect();
    assert!(loose.is_empty(), "a text says \"Skip\": {loose:?}");
    assert!(
        buttons(vcx).iter().any(|b| b == "Skip the introduction"),
        "{:?}",
        buttons(vcx)
    );
}

struct HeldSettings {
    read: std::sync::atomic::AtomicBool,
    stored: std::sync::Mutex<Appearance>,
}

const HELD: &str = "Another program holds the settings.";

impl PartialBackend for HeldSettings {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(Vec::new())
    }
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(Vec::new())
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn appearance(&self) -> ApiResult<Appearance> {
        if !self.read.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return Err(ApiError::other(HELD));
        }
        Ok(*self.stored.lock().unwrap())
    }
    fn set_appearance(&self, appearance: Appearance) -> ApiResult<()> {
        *self.stored.lock().unwrap() = appearance;
        Ok(())
    }
}

fn choices_of_the_user() -> Appearance {
    Appearance {
        accent: Accent::Mint,
        accessibility: Accessibility {
            larger_text: LargerText::Percent150,
            introduced: true,
            ..Accessibility::default()
        },
        ..Appearance::default()
    }
}

fn held_settings(of_the_user: Appearance) -> std::sync::Arc<HeldSettings> {
    std::sync::Arc::new(HeldSettings {
        read: Default::default(),
        stored: std::sync::Mutex::new(of_the_user),
    })
}

fn start_app(cx: &mut TestAppContext, backend: std::sync::Arc<HeldSettings>) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        let stored = ryn_ui::shared::appearance_store(cx).read(backend.as_ref());
        ryn_ui::theme::apply(stored, cx);
        ryn_ui::shared::set_backend(backend, cx);
    });
}

#[test]
fn settings_that_do_not_read_show_no_first_run_and_stay() {
    let mut cx = TestAppContext::single();
    let of_the_user = choices_of_the_user();
    let backend = held_settings(of_the_user);
    start_app(&mut cx, backend.clone());
    let of_the_app = backend.clone();
    let (view, vcx) = cx.add_window_view(move |window, cx| {
        let mut view = LibraryWindow::new(of_the_app, window, cx);
        view.start_first_run(cx);
        view
    });
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    assert!(!dialog_open(vcx), "the first run shows again");
    let alerts = names_of_role(vcx, Role::Alert);
    assert!(alerts.iter().any(|a| a.contains(HELD)), "{alerts:?}");

    update(&view, vcx, |_, _, cx| {
        ryn_ui::a11y::change(cx, |a| a.shapes = Some(true))
    });
    settle(vcx);
    let mut expected = of_the_user;
    expected.accessibility.shapes = Some(true);
    assert_eq!(*backend.stored.lock().unwrap(), expected);
}

#[test]
fn settings_that_do_not_read_stay_while_another_app_of_the_process_stores_its_own() {
    let mut cx = TestAppContext::single();
    let of_the_user = choices_of_the_user();
    let backend = held_settings(of_the_user);
    start_app(&mut cx, backend.clone());

    let mut other = TestAppContext::single();
    let of_the_other = std::sync::Arc::new(HeldSettings {
        read: true.into(),
        stored: Default::default(),
    });
    other.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
        ryn_ui::shared::set_backend(of_the_other.clone(), cx);
        ryn_ui::a11y::change(cx, |a| a.introduced = true);
    });
    other.run_until_parked();
    assert!(of_the_other.stored.lock().unwrap().accessibility.introduced);

    cx.update(|cx| ryn_ui::a11y::change(cx, |a| a.shapes = Some(true)));
    cx.run_until_parked();
    let mut expected = of_the_user;
    expected.accessibility.shapes = Some(true);
    assert_eq!(*backend.stored.lock().unwrap(), expected);
}

fn slides_show(vcx: &mut VisualTestContext) -> bool {
    let nodes = tree(vcx);
    with_role(&nodes, Role::Button)
        .iter()
        .any(|(_, name)| name == "Skip the introduction")
}

fn slides_show_and_escape_goes_back(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    let before = focused(vcx);
    for by_menu in [false, true] {
        if by_menu {
            vcx.dispatch_action(ryn_ui::menus::ShowIntroduction);
        } else {
            vcx.cx.update(ryn_ui::intro::show_in_library_window);
        }
        for _ in 0..3 {
            settle(vcx);
            assert!(slides_show(vcx), "by the menu: {by_menu}");
            assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
        }
        press(vcx, "right");
        press(vcx, "enter");
        let step = update(view, vcx, |v, _, _| v.intro.as_ref().map(|s| s.intro.step));
        assert_eq!(step, Some(ryn_view::intro::IntroStep::Slide(2)));
        press(vcx, "escape");
        assert!(!slides_show(vcx), "Escape closes the slides");
        assert_eq!(focused(vcx), before, "the focus goes back");
        assert!(update(view, vcx, |v, _, _| v.intro.is_none()));
    }
}

#[test]
fn the_slides_show_over_an_open_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = crate::quit_over_other_views::in_a_book(&mut cx);
    slides_show_and_escape_goes_back(&view, vcx);
    vcx.cx.update(ryn_ui::intro::show_in_library_window);
    settle(vcx);
    for _ in 1..ryn_view::intro::SLIDES.len() {
        press(vcx, "right");
    }
    let last = Some((Role::Button, "Start reading".to_owned()));
    assert_eq!(focused(vcx), last);
    press(vcx, "enter");
    assert!(update(&view, vcx, |v, _, _| v.intro.is_none()));
    let reader = view.read_with(vcx, |v, _| v.reader.clone());
    let reader = reader.expect("the book stays open");
    assert!(
        reader.update_in(vcx, |r, window, cx| r.focus_handle(cx).is_focused(window)),
        "the pages have the keys again"
    );
}

#[test]
fn a_book_that_opens_under_the_slides_leaves_them_the_keys() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = crate::quit_over_other_views::in_a_book(&mut cx);
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
    vcx.cx.update(ryn_ui::intro::show_in_library_window);
    settle(vcx);
    assert!(slides_show(vcx));

    for _ in ["the first book", "another book"] {
        update(&view, vcx, |v, window, cx| v.open_reader(window, cx));
        settle(vcx);
        assert!(view.read_with(vcx, |v, _| v.reader.is_some()));
        assert!(slides_show(vcx));
        assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
    }
    press(vcx, "escape");
    assert!(!slides_show(vcx), "Escape closes the slides");
    assert!(
        update_reader(&view, vcx, |r, window, cx| r
            .focus_handle(cx)
            .is_focused(window)),
        "the pages have the keys"
    );
}

#[test]
fn a_book_that_opens_under_the_choices_leaves_them_the_keys() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = crate::quit_over_other_views::in_a_book(&mut cx);
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    vcx.cx.update(ryn_ui::intro::show_in_library_window);
    settle(vcx);
    assert!(dialog_open(vcx));
    let first = focused(vcx);

    update(&view, vcx, |v, window, cx| v.open_reader(window, cx));
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()));
    assert_eq!(focused(vcx), first);
    press(vcx, "enter");
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
}

#[test]
fn a_note_that_the_user_writes_has_the_keys_again_after_the_slides() {
    let mut cx = TestAppContext::single();
    let highlights = vec![anchored("left", 5, 19, HighlightColor::Yellow)];
    let (view, vcx) = open_highlighted(&mut cx, annotated_middlemarch(highlights));
    let highlight = read_reader(&view, vcx, |r| {
        r.model.pages.chapters[&0].highlights[0].clone()
    });
    update_reader(&view, vcx, |r, _, cx| r.open_highlight(&highlight, cx));
    update_reader(&view, vcx, |r, window, cx| r.edit_note(window, cx));
    let note = |vcx: &mut VisualTestContext| {
        update_reader(&view, vcx, |r, _, cx| r.note_text(cx).to_string())
    };
    press(vcx, "a");
    assert_eq!(note(vcx), "a");
    slides_show_and_escape_goes_back(&view, vcx);
    press(vcx, "b");
    assert_eq!(note(vcx), "ab");
}

#[test]
fn the_first_run_waits_under_a_book_until_the_user_asks_for_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = crate::quit_over_other_views::in_a_book(&mut cx);
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    assert!(!dialog_open(vcx), "the book stays readable");
    vcx.cx.update(ryn_ui::intro::show_in_library_window);
    settle(vcx);
    assert!(dialog_open(vcx), "the choices show over the book");
    press(vcx, "enter");
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
    press(vcx, "escape");
    assert!(!dialog_open(vcx), "the slides closed");
    assert!(introduced(&view, vcx));
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()), "the book");
}

#[test]
fn the_slides_show_over_an_open_comic() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = crate::quit_over_other_views::in_a_comic(&mut cx);
    let place = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, cx| {
            v.comic.as_ref().map(|c| c.read(cx).spread_place())
        })
    };
    let page = place(vcx);
    assert!(page.is_some());
    slides_show_and_escape_goes_back(&view, vcx);
    assert_eq!(place(vcx), page, "the keys of the slides turn no page");
    press(vcx, "right");
    assert_ne!(place(vcx), page, "the pages have the keys again");
}

#[test]
fn the_slides_show_over_the_3d_library_and_free_the_pointer() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = crate::quit_over_other_views::in_the_3d_library(&mut cx);
    let l3d = view.read_with(vcx, |v, _| v.library3d.clone());
    let l3d = l3d.expect("the 3D library");
    l3d.update(vcx, |l, cx| l.lock_pointer(cx));
    slides_show_and_escape_goes_back(&view, vcx);
    assert!(
        !l3d.read_with(vcx, |l, _| l.pointer_locked()),
        "no pointer for the buttons of the slides"
    );
    assert!(
        view.read_with(vcx, |v, _| v.library3d.is_some()),
        "the 3D library stays open"
    );
}

#[test]
fn the_slides_show_over_the_story() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = crate::quit_over_other_views::in_the_story(&mut cx);
    slides_show_and_escape_goes_back(&view, vcx);
    assert!(
        view.read_with(vcx, |v, _| v.state.stats.story.is_some()),
        "the story stays open"
    );
}
