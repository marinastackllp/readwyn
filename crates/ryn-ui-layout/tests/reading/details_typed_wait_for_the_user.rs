//! The sheet "Edit details" that the app opens by itself: Return in its fields saves the book.

use crate::common;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use common::*;
use gpui::{
    AppContext as _, Bounds, Entity, EntityInputHandler, ExternalPaths, FileDropEvent, Modifiers,
    MouseButton, TestAppContext, VisualTestContext, WindowBounds, WindowOptions, point, px, size,
};
use ryn_api::edit_form::EditValues;
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::input;
use ryn_ui::window::Menu;
use ryn_view::state::Screen;

use crate::common::import_over_a_sheet::two_libraries;
use crate::quit_with_unsaved_details::{TYPED, click};

type View = Entity<LibraryWindow>;
type Edits = common::Shared<(BookId, BookEdit)>;
type Step = fn(&View, &mut VisualTestContext);

fn typed_in(library: &str) -> TypedDetails {
    TypedDetails {
        sheet: SheetOf {
            library: LibraryId(library.into()),
            books: vec![BookId(1)],
        },
        changes: TypedChanges::One(Box::new(TypedOfOne {
            values: EditValues {
                description: TYPED.into(),
                ..EditValues::default()
            },
            ..TypedOfOne::default()
        })),
    }
}

/// The app runs, and the library "work" with the typed changes is not in the list yet.
struct AwayLibrary {
    away: common::Shared<LibraryId>,
    edits: Edits,
}

impl AwayLibrary {
    fn open(cx: &mut TestAppContext) -> (AwayLibrary, View, &mut VisualTestContext) {
        let mut fake = two_libraries();
        fake.devices = vec![DeviceInfo {
            writing: true,
            ..kobo()
        }];
        fake.typed_details.lock().unwrap().push(typed_in("work"));
        let computer = AwayLibrary {
            away: fake.deleted_libraries.clone(),
            edits: fake.edits.clone(),
        };
        computer.away.lock().unwrap().push(LibraryId("work".into()));
        let (view, vcx) = open_a11y(cx, fake, Appearance::default(), 1280., 1100.);
        (computer, view, vcx)
    }

    fn comes_back(&self, vcx: &mut VisualTestContext) {
        self.away.lock().unwrap().clear();
        vcx.update(|_, cx| ryn_ui::shared::publish(ryn_ui::shared::Change::Libraries, cx));
        for _ in 0..4 {
            settle(vcx);
        }
    }

    fn has_no_save(&self) {
        assert!(self.edits.lock().unwrap().is_empty(), "the book changed");
    }
}

fn library_shown(view: &View, vcx: &mut VisualTestContext) -> String {
    view.read_with(vcx, |v, _| v.state.library.current.clone().unwrap().0)
}

fn sheet_is_open(view: &View, vcx: &mut VisualTestContext) -> bool {
    view.read_with(vcx, |v, _| v.edit_open())
}

fn searched(view: &View, vcx: &mut VisualTestContext) -> String {
    view.read_with(vcx, |v, cx| v.search_text(cx))
}

fn leave_the_search(vcx: &mut VisualTestContext) {
    press(vcx, "tab");
    assert!(!on_a_field(vcx), "{:?}", focused(vcx));
}

fn shows_the_typed_sheet(view: &View, vcx: &mut VisualTestContext) {
    view.read_with(vcx, |v, _| {
        let form = v.edit_form().expect("the sheet");
        assert_eq!(form.values.description, TYPED);
    });
}

/// The books show, the focus is in the search, and the typed changes still load.
fn start(cx: &mut TestAppContext) -> (Edits, View, &mut VisualTestContext) {
    let fake = Fake::new(numbered_books(3));
    fake.typed_details.lock().unwrap().push(typed_in("home"));
    let edits = fake.edits.clone();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend: Arc<dyn Backend> = Arc::new(fake);
    let bounds = Bounds::new(Default::default(), size(px(1280.), px(1100.)));
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        ..Default::default()
    };
    let window = cx
        .update(|cx| {
            cx.open_window(options, |window, cx| {
                cx.new(|cx| LibraryWindow::new(backend, window, cx))
            })
        })
        .unwrap();
    let view = window.root(cx).unwrap();
    let vcx = VisualTestContext::from_window(*window, cx).into_mut();
    while !view.read_with(vcx, |v, _| v.state.library.loaded) {
        assert!(vcx.executor().tick(), "the books did not come");
    }
    assert!(!sheet_is_open(&view, vcx));
    (edits, view, vcx)
}

#[test]
fn a_start_does_not_take_the_text_of_the_search() {
    let mut cx = TestAppContext::single();
    let (edits, view, vcx) = start(&mut cx);
    type_text(vcx, "mid");
    settle(vcx);
    type_text(vcx, "dle");
    rest(vcx);
    assert_eq!(searched(&view, vcx), "middle");
    assert!(!sheet_is_open(&view, vcx));

    press(vcx, "tab");
    rest(vcx);
    shows_the_typed_sheet(&view, vcx);
    assert!(edits.lock().unwrap().is_empty());
}

fn pause(vcx: &mut VisualTestContext, milliseconds: u64) {
    vcx.executor()
        .advance_clock(Duration::from_millis(milliseconds));
    settle(vcx);
}

const EMPTIES_THE_SEARCH: [(&str, Step); 4] = [
    ("Backspace", |_, vcx| {
        type_text(vcx, "mid");
        for _ in 0..3 {
            press(vcx, "backspace");
        }
    }),
    ("Select all and Backspace", |_, vcx| {
        type_text(vcx, "mid");
        press(vcx, &shortcut("cmd-a"));
        press(vcx, "backspace");
    }),
    ("Undo of a menu", |_, vcx| {
        type_text(vcx, "mid");
        vcx.dispatch_action(input::Undo);
    }),
    ("an input method", |view, vcx| {
        let field = view.read_with(vcx, |v, _| v.search_input());
        for text in ["か", ""] {
            field.update_in(vcx, |field, window, cx| {
                field.replace_and_mark_text_in_range(None, text, None, window, cx)
            });
        }
    }),
];

/// The app itself gave the focus to the search.
fn empty_the_search_at_a_start(milliseconds: u64) {
    for (way, empty) in EMPTIES_THE_SEARCH {
        let mut cx = TestAppContext::single();
        let (edits, view, vcx) = start(&mut cx);
        empty(&view, vcx);
        settle(vcx);
        assert_eq!(searched(&view, vcx), "", "{way}");
        pause(vcx, milliseconds);
        type_text(vcx, "Emma");
        press(vcx, "enter");
        assert!(edits.lock().unwrap().is_empty(), "{way}");
        assert!(!sheet_is_open(&view, vcx), "{way}");
        assert_eq!(searched(&view, vcx), "Emma", "{way}");
    }
}

#[test]
fn the_sheet_does_not_take_the_text_after_an_emptied_search_and_a_long_pause() {
    empty_the_search_at_a_start(1300);
}

#[test]
fn the_sheet_does_not_take_the_text_after_an_emptied_search_and_a_short_pause() {
    empty_the_search_at_a_start(500);
}

fn empty_the_search_while_the_library_comes_back(ways: &[(&str, Step)], milliseconds: u64) {
    for (way, empty) in ways {
        let mut cx = TestAppContext::single();
        let (computer, view, vcx) = AwayLibrary::open(&mut cx);
        empty(&view, vcx);
        computer.comes_back(vcx);
        pause(vcx, milliseconds);
        assert_eq!(library_shown(&view, vcx), "home", "{way}");
        type_text(vcx, "Emma");
        press(vcx, "enter");
        computer.has_no_save();
        assert_eq!(searched(&view, vcx), "Emma", "{way}");

        // Return opened the book that the search found.
        update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
        pause(vcx, 1300);
        shows_the_typed_sheet(&view, vcx);
    }
}

#[test]
fn a_library_that_comes_back_does_not_take_the_text_after_backspace_and_a_long_pause() {
    empty_the_search_while_the_library_comes_back(&EMPTIES_THE_SEARCH[..2], 1300);
}

#[test]
fn a_library_that_comes_back_does_not_take_the_text_after_backspace_and_a_short_pause() {
    empty_the_search_while_the_library_comes_back(&EMPTIES_THE_SEARCH[..2], 500);
}

#[test]
fn a_library_that_comes_back_does_not_take_the_text_after_undo_or_an_ime_and_a_long_pause() {
    empty_the_search_while_the_library_comes_back(&EMPTIES_THE_SEARCH[2..], 1300);
}

#[test]
fn a_library_that_comes_back_does_not_take_the_text_after_undo_or_an_ime_and_a_short_pause() {
    empty_the_search_while_the_library_comes_back(&EMPTIES_THE_SEARCH[2..], 500);
}

#[test]
fn the_sheet_waits_if_the_arrow_key_stays_in_a_search_without_a_result() {
    let mut cx = TestAppContext::single();
    let (computer, view, vcx) = AwayLibrary::open(&mut cx);
    type_text(vcx, "zzz");
    rest(vcx);
    press(vcx, "down");
    rest(vcx);
    assert!(on_a_field(vcx), "{:?}", focused(vcx));
    computer.comes_back(vcx);
    rest(vcx);
    assert_eq!(library_shown(&view, vcx), "home");
}

#[test]
fn a_library_that_comes_back_does_not_take_the_text_of_the_search() {
    let mut cx = TestAppContext::single();
    let (computer, view, vcx) = AwayLibrary::open(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    type_text(vcx, "mid");
    computer.comes_back(vcx);
    type_text(vcx, "dle");
    rest(vcx);
    assert_eq!(searched(&view, vcx), "middle");
    assert_eq!(library_shown(&view, vcx), "home");

    leave_the_search(vcx);
    rest(vcx);
    assert_eq!(library_shown(&view, vcx), "work");
    shows_the_typed_sheet(&view, vcx);
    computer.has_no_save();
}

#[test]
fn the_sheet_does_not_take_the_return_key_after_the_key_that_left_the_search() {
    let mut cx = TestAppContext::single();
    let (computer, view, vcx) = AwayLibrary::open(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    type_text(vcx, "Book");
    computer.comes_back(vcx);
    leave_the_search(vcx);
    assert_eq!(library_shown(&view, vcx), "home");
    press(vcx, "enter");
    assert!(!sheet_is_open(&view, vcx));
    computer.has_no_save();
}

const ACTS: [(&str, Step, Step); 7] = [
    (
        "an empty field",
        |_, vcx| {
            press(vcx, &shortcut("cmd-f"));
            assert!(on_a_field(vcx), "{:?}", focused(vcx));
        },
        |_, vcx| leave_the_search(vcx),
    ),
    (
        "a menu",
        |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.desk.menu = Some(Menu::Libraries);
                cx.notify();
            })
        },
        |_, vcx| press(vcx, "escape"),
    ),
    (
        "a selection of books",
        |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.state.selection.toggle(BookId(2));
                cx.notify();
            })
        },
        |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.state.selection.toggle(BookId(2));
                cx.notify();
            })
        },
    ),
    (
        "a drag of a file",
        |_, vcx| {
            vcx.simulate_event(FileDropEvent::Entered {
                position: point(px(640.), px(400.)),
                paths: ExternalPaths::for_test(vec![PathBuf::from("/books/Emma.epub")]),
            })
        },
        |_, vcx| vcx.simulate_event(FileDropEvent::Exited),
    ),
    (
        "a mouse button that is down",
        |_, vcx| {
            let at = point(px(1270.), px(1090.));
            vcx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        },
        |_, vcx| {
            let at = point(px(1270.), px(1090.));
            vcx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        },
    ),
    (
        "the question before an eject",
        |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.state.sync.eject_alert = true;
                cx.notify();
            })
        },
        |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.state.sync.eject_alert = false;
                cx.notify();
            })
        },
    ),
    (
        "another screen",
        |view, vcx| update(view, vcx, |v, _, cx| v.go(Screen::Stats, cx)),
        |view, vcx| update(view, vcx, |v, _, cx| v.go(Screen::Library, cx)),
    ),
];

fn waits_for_the_end_of(acts: &[(&str, Step, Step)]) {
    for (act, begin, end) in acts {
        let mut cx = TestAppContext::single();
        let (computer, view, vcx) = AwayLibrary::open(&mut cx);
        begin(&view, vcx);
        settle(vcx);
        computer.comes_back(vcx);
        rest(vcx);
        assert_eq!(library_shown(&view, vcx), "home", "{act}");
        assert!(!sheet_is_open(&view, vcx), "{act}");
        end(&view, vcx);
        pause(vcx, 1300);
        assert_eq!(library_shown(&view, vcx), "work", "{act}");
        assert!(sheet_is_open(&view, vcx), "{act}");
    }
}

#[test]
fn the_sheet_waits_for_the_end_of_a_field_a_menu_and_a_selection() {
    waits_for_the_end_of(&ACTS[..3]);
}

#[test]
fn the_sheet_waits_for_the_end_of_a_drag_a_press_a_question_and_another_screen() {
    waits_for_the_end_of(&ACTS[3..]);
}

#[test]
fn the_sheet_waits_until_the_user_in_the_list_is_quiet() {
    let steps: [(&str, Step); 3] = [
        ("a key that does nothing", |_, vcx| press(vcx, "enter")),
        ("an arrow key", |_, vcx| {
            a11y_focus_on(vcx, "Book 1");
            rest(vcx);
            press(vcx, "down");
        }),
        ("a screen reader", |_, vcx| a11y_focus_on(vcx, "Book 1")),
    ];
    for (act, step) in steps {
        let mut cx = TestAppContext::single();
        let (computer, view, vcx) = AwayLibrary::open(&mut cx);
        step(&view, vcx);
        computer.comes_back(vcx);
        assert_eq!(library_shown(&view, vcx), "home", "{act}");
        pause(vcx, 1300);
        assert_eq!(library_shown(&view, vcx), "work", "{act}");
        shows_the_typed_sheet(&view, vcx);
    }
}

#[test]
fn the_second_sheet_comes_after_the_end_of_the_first() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(3));
    let of_book = |book: u64| {
        let mut typed = typed_in("home");
        typed.sheet.books = vec![BookId(book)];
        typed
    };
    let kept = fake.typed_details.clone();
    kept.lock().unwrap().extend([of_book(1), of_book(2)]);
    let (view, vcx) = common::open(&mut cx, fake, Appearance::default(), 1280., 1100.);
    let mut books = Vec::new();
    for _ in 0..2 {
        rest(vcx);
        shows_the_typed_sheet(&view, vcx);
        books.push(view.read_with(vcx, |v, _| v.edit_form().unwrap().book));
        press(vcx, "escape");
        click(vcx, "discard-changes");
        assert!(!sheet_is_open(&view, vcx));
    }
    rest(vcx);
    assert!(!sheet_is_open(&view, vcx));
    assert!(kept.lock().unwrap().is_empty());
    // Both books load at the same time.
    books.sort_unstable();
    assert_eq!(books, [BookId(1), BookId(2)]);
}
