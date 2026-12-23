//! The first run: "Skip introduction" of the sheet of the choices, the slides with Skip,
//! Back, and Escape, the choices of each slide, Add books, the last slide, and what a
//! screen reader hears at the end of the first run.

use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Live, Node, NodeId, Role};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::intro::Intro;

/// True if a dialog is open.
fn dialog_open(vcx: &mut VisualTestContext) -> bool {
    tree(vcx).values().any(|n| n.role() == Role::Dialog)
}

fn introduced(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    update(view, vcx, |_, _, cx| ryn_ui::a11y::choices(cx).introduced)
}

/// Escape closes the slides of the first run on any slide, as the last button does: the
/// first run ends, and "Add books" of the empty library has the focus.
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

/// The sheet of the choices of the first run stays: Escape does nothing there
/// (`FirstRunAccessibility.dc.html`).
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

/// The sheet of the choices has the quiet button "Skip introduction" left of "Next", with
/// the gap of the foot (`FirstRunAccessibility.dc.html`). Its label is its name for a screen
/// reader. The focus starts on the chosen size of Larger text; Tab goes through the
/// choices, then "Skip introduction", then "Next". Return on "Skip introduction" ends the
/// first run without the slides: the choice made on the sheet stays, the first run does not
/// show again, and "Add books" of the empty library has the focus.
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
    // A choice of the sheet applies at once.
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

/// Each slide but the last has "Skip", left of "Back" (`Introduction.dc.html`): Tab order
/// Skip, Back, Next. Return on "Skip" closes the slides: Return presses the focused button,
/// and does not go to the next slide. A screen reader hears "Skip" by its tooltip, "Skip
/// the introduction".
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

/// Return on a focused "Back" goes back, not forward.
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
    // "Back" is dimmed on the first slide: the focus goes to "Next", not to the window.
    assert_eq!(focused(vcx), Some((Role::Button, "Next".to_owned())));
}

/// The last slide over an empty library has no "Skip", and its last button is "Go to my
/// library" (`Introduction.dc.html`, right). It ends the first run with the focus on "Add
/// books".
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

/// Over a library with books, the last button stays "Start reading", and Escape closes the
/// last slide too (`IntroductionStartReading.dc.html`).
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

/// The line of "Add books" names the comic formats, so that the reader knows that a CBZ
/// file can be added. The line is the line of the welcome boards (`Welcome.dc.html`,
/// `library-welcome-add-line`).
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

/// "Add books" of the first run said the list of formats as its name: the line is its
/// description, and the button says its key.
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

/// The way to the books of another computer says "computer" in its name and its line: a
/// newcomer read "another device" as the e-reader beside it.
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

/// "Choose files…" in the row "Add books" of the first run was a second Tab stop that
/// said nothing: the row is the one stop.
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

/// True if the focus is on the button "Add books" of the welcome.
fn on_add_books(vcx: &mut VisualTestContext) -> bool {
    focused(vcx).is_some_and(|(role, name)| role == Role::Button && name == "Add books")
}

/// "Start reading" gives the focus to "Add books", and "Add books" names the library and
/// its books in its description: Orca says no group around it there, and the button alone
/// does not say that the library shows and has no books.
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

/// The line that the switch "Stronger contrast" says is not too like its name: Orca leaves
/// out a description that is too like the name, as it did with "Stronger edges and lines,
/// and a high-contrast page.".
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
        similarity("Stronger contrast", &line) < 0.5,
        "{line:?}: {}",
        similarity("Stronger contrast", &line)
    );
}

/// While the add runs, "Add books" lets go of the focus; an add that fails gives it back.
/// Otherwise the file chooser gives the focus back to "Add books" as the window comes to
/// the front, and Orca says the button before the result of the add.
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
        let _ = v
            .state
            .finish_call::<()>(true, Err(ApiError::other("The file is no book.")));
        cx.notify();
    });
    assert!(on_add_books(vcx), "{:?}", focused(vcx));
}

/// The nodes above the node `id`, from its parent to the root.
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

/// "Start reading" gives the focus to "Add books". A group around the welcome ("Home
/// library, No books yet") is not said: Orca says no ancestor, because the focus before
/// ("Start reading") went away with the dialog ("Changing locus of focus from None",
/// "newAncestors=[]" in the log of Orca). The description of "Add books", which Orca says
/// after the role, says the place first; no group around it says it again.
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

/// The dialog of the introduction, and the status of its sentence.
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

/// After "Start reading" in an empty library, the focus goes to "Add books" of the welcome,
/// which the last slide names: the library has no books, and the welcome has no search, so
/// the focus was on the window alone.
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

/// The dialog says the sentence of the slide on which it opened as its description, as the
/// focus goes into it, and the status of the sentence speaks only the later slides.
/// Otherwise Orca reads the sentence of the slide before the name of the dialog, and says
/// "1 of 6" twice.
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

/// On the last slide, the focus moves to the button "Start reading", so that a screen
/// reader names it as a button, and back to "Next". "Next" that only changed its name made
/// Orca say "Start reading" without a role.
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

/// On the last slide the focus moves to "Start reading", and Orca presents the dialog again
/// with the sentence as its description. A live status of the sentence would say it a
/// second time, so on the last slide the dialog says the sentence and the status is not
/// live.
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

/// "Skip" is the drawn word of a button whose name for a screen reader is "Skip the
/// introduction". The drawn word stayed in the tree as a text of its own, and Orca said it
/// as the description of the dialog in place of the sentence of the slide. Only the button
/// says "Skip".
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

/// The settings of a user who finished the first run. Their first read fails, as while
/// another program holds the file.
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

/// Settings that do not read at the start are not the settings of a new user: the first run
/// does not show, the toast says the fault, and a later choice keeps the stored ones.
#[test]
fn settings_that_do_not_read_show_no_first_run_and_stay() {
    let mut cx = TestAppContext::single();
    let of_the_user = Appearance {
        accent: Accent::Mint,
        accessibility: Accessibility {
            larger_text: LargerText::Percent150,
            introduced: true,
            ..Accessibility::default()
        },
        ..Appearance::default()
    };
    let backend = std::sync::Arc::new(HeldSettings {
        read: Default::default(),
        stored: std::sync::Mutex::new(of_the_user),
    });
    let of_the_app = backend.clone();
    cx.update(|cx| {
        ryn_ui::install(cx);
        let stored = ryn_view::settings::actions::stored_appearance(of_the_app.as_ref());
        ryn_ui::theme::apply(stored, cx);
        ryn_ui::shared::set_backend(of_the_app.clone(), cx);
    });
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
