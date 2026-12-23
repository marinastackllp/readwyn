//! Opens a real library window over a fake backend and drives it.
//!
//! This test opens windows and takes keyboard focus. It runs only in the VM, through
//! `tools/readwyn-vm test`, which sets `RYN_WINDOW_TESTS=1`. Without the variable the
//! binary exits at once with status 0, so a plain `cargo test` opens no window. The
//! binary has no libtest harness, because GPUI must create its app on the process main
//! thread. Every check runs inside the app; a failed check panics and the process exits
//! non-zero.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use gpui::{
    App, AppContext, AsyncApp, Keystroke, Modifiers, MouseButton, MouseDownEvent, ScrollDelta,
    ScrollWheelEvent, TouchPhase, WindowHandle, point, px, size,
};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::input::MenuCommand;
use ryn_ui::reader::{ListenMenu, ReaderPanel, ReaderView};
use ryn_ui::window::Menu;
use ryn_view::reader::geometry::TOOLBAR_HEIGHT;
use ryn_view::reader::model::HighlightPopover;
use ryn_view::reader::selection::{MenuItem, MenuTarget};
use ryn_view::state::{BookTab, FacetKind, Layout, NotebookView, Screen};

#[path = "window/fake_backend.rs"]
mod fake_backend;
#[path = "window/library.rs"]
mod library;
#[path = "window/lookup.rs"]
mod lookup;
#[path = "window/performance.rs"]
mod performance;
#[path = "window/reader.rs"]
mod reader;
#[path = "window/selection.rs"]
mod selection;
#[path = "window/settings.rs"]
mod settings;

use fake_backend::*;
use library::*;
use lookup::*;
use performance::*;
use reader::*;
use selection::*;
use settings::*;

const TEST_NAME: &str = "library_window_lists_filters_and_edits_books";

/// Waits until `done` holds for the view and no backend call runs.
async fn wait_for(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    what: &str,
    done: impl Fn(&LibraryWindow) -> bool,
) {
    let started = Instant::now();
    loop {
        let ready = window
            .update(cx, |view, _, _| !view.is_busy() && done(view))
            .expect("the window is open");
        if ready {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "timed out waiting for {what}"
        );
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
}

async fn wait_reader(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    what: &str,
    done: impl Fn(&ReaderView) -> bool,
) {
    let started = Instant::now();
    loop {
        let ready = window
            .update(cx, |view, window, cx| {
                window.refresh();
                view.reader
                    .as_ref()
                    .is_some_and(|reader| done(reader.read(cx)))
            })
            .expect("the window is open");
        if ready {
            return;
        }
        if started.elapsed() >= Duration::from_secs(10) {
            let state = window
                .update(cx, |view, _, cx| {
                    view.reader.as_ref().map(|r| {
                        let r = r.read(cx);
                        format!(
                            "spread {:?}, layout 0 {:?}, notice {:?}, position {:?}",
                            r.model.place.spread,
                            r.layout(0).map(|l| (l.complete, l.pages.len())),
                            r.model.doc.notices.shown(),
                            r.model.doc.book.position
                        )
                    })
                })
                .unwrap();
            panic!("timed out waiting for {what}: {state:?}");
        }
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
}

fn with_reader<T>(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    f: impl FnOnce(&mut ReaderView, &mut gpui::Context<ReaderView>) -> T,
) -> T {
    window
        .update(cx, |view, _, cx| {
            let reader = view.reader.clone().expect("the reader is open");
            reader.update(cx, f)
        })
        .unwrap()
}

fn drag(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
) {
    cx.update_window(window.into(), |view, window, cx| {
        let reader = view
            .downcast::<LibraryWindow>()
            .unwrap()
            .read(cx)
            .reader
            .clone()
            .expect("the reader is open");
        reader.update(cx, |reader, cx| {
            reader.mouse_down(from, window, cx);
            let middle = point((from.x + to.x) / 2.0, (from.y + to.y) / 2.0);
            reader.mouse_move(middle, window, cx);
            reader.mouse_move(to, window, cx);
            reader.mouse_up(to, window, cx);
        });
        window.refresh();
    })
    .unwrap();
}

fn click_at(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>, at: gpui::Point<gpui::Pixels>) {
    cx.update_window(window.into(), |view, window, cx| {
        let reader = view
            .downcast::<LibraryWindow>()
            .unwrap()
            .read(cx)
            .reader
            .clone()
            .expect("the reader is open");
        let event = MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        };
        reader.update(cx, |reader, cx| reader.click(&event, window, cx));
        window.refresh();
    })
    .unwrap();
}

fn popover_of(id: &str, color: HighlightColor, note: Option<&str>) -> HighlightPopover {
    HighlightPopover {
        id: id.into(),
        color,
        note: note.map(Into::into),
        editing: false,
    }
}

/// Sends the GPUI view of the window one notch of a mouse wheel: a scroll of `lines`
/// lines without precise deltas (negative: the content moves up). The pointer is at the
/// middle of the window.
fn wheel_notch(lines: i32) {
    wheel_notch_at(lines, None);
}

/// `wheel_notch` with the pointer `x` points from the left of the window, at its middle
/// height. Without `x`, the pointer is at the middle of the window.
#[cfg(target_os = "macos")]
fn wheel_notch_at(lines: i32, x: Option<f64>) {
    use core_graphics::geometry::{CGPoint, CGRect};
    use objc::runtime::{Class, Object};
    use objc::{class, msg_send, sel, sel_impl};
    use std::ffi::c_void;

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventCreateScrollWheelEvent2(
            source: *const c_void,
            units: u32,
            wheel_count: u32,
            wheel1: i32,
            wheel2: i32,
            wheel3: i32,
        ) -> *mut c_void;
        fn CGEventSetLocation(event: *mut c_void, location: CGPoint);
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFRelease(cf: *const c_void);
    }
    /// `kCGScrollEventUnitLine`.
    const UNIT_LINE: u32 = 1;

    unsafe {
        let gpui = Class::get("GPUIView").expect("GPUI has a view class");
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let windows: *mut Object = msg_send![app, windows];
        let count: usize = msg_send![windows, count];
        let view = (0..count)
            .find_map(|i| {
                let window: *mut Object = msg_send![windows, objectAtIndex: i];
                let content: *mut Object = msg_send![window, contentView];
                if content.is_null() {
                    return None;
                }
                let subviews: *mut Object = msg_send![content, subviews];
                let n: usize = msg_send![subviews, count];
                (0..n).find_map(|j| {
                    let view: *mut Object = msg_send![subviews, objectAtIndex: j];
                    let is_gpui: bool = msg_send![view, isKindOfClass: gpui];
                    is_gpui.then_some(view)
                })
            })
            .expect("the window has a GPUI view");
        let frame: CGRect = msg_send![view, frame];
        let screens: *mut Object = msg_send![class!(NSScreen), screens];
        let primary: *mut Object = msg_send![screens, objectAtIndex: 0usize];
        let screen: CGRect = msg_send![primary, frame];
        let event = CGEventCreateScrollWheelEvent2(std::ptr::null(), UNIT_LINE, 1, lines, 0, 0);
        // An event without a window has its location in screen coordinates, which GPUI
        // reads as the location in its window: from the bottom left.
        CGEventSetLocation(
            event,
            CGPoint::new(
                x.unwrap_or(frame.size.width / 2.),
                screen.size.height - frame.size.height / 2.,
            ),
        );
        let ns_event: *mut Object = msg_send![class!(NSEvent), eventWithCGEvent: event];
        let _: () = msg_send![view, scrollWheel: ns_event];
        CFRelease(event);
    }
}

/// The wheel events go through AppKit. This target runs only in the macOS VM; on Linux
/// it only compiles.
#[cfg(not(target_os = "macos"))]
fn wheel_notch_at(_lines: i32, _x: Option<f64>) {
    panic!("the wheel events of this test need AppKit");
}

fn titles(view: &LibraryWindow) -> Vec<String> {
    view.state
        .library
        .rows
        .iter()
        .map(|r| r.title.clone())
        .collect()
}

fn main() {
    if std::env::var_os("RYN_WINDOW_TESTS").is_none() {
        eprintln!(
            "{TEST_NAME}: skipped: this test opens windows; run it with tools/readwyn-vm test"
        );
        return;
    }
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.iter().any(|a| a == "--list") {
        if !arguments.iter().any(|a| a == "--ignored") {
            println!("{TEST_NAME}: test");
        }
        return;
    }

    let started = Instant::now();
    let backend = Arc::new(FakeBackend::new());
    let calls = backend.clone();
    ryn_ui::application().run(move |cx: &mut App| {
        ryn_ui::install(cx);
        let window = cx
            .open_window(ryn_ui::window_options(cx), |window, cx| {
                cx.new(|cx| LibraryWindow::new(backend, window, cx))
            })
            .expect("the window opens");
        cx.activate(true);
        cx.spawn(async move |cx| {
            wait_for(cx, window, "the first load", |v| v.state.library.rows.len() == 3).await;
            window
                .update(cx, |view, _, _| {
                    assert_eq!(view.state.library.current, Some(LibraryId("main".into())));
                    assert_eq!(titles(view), ["Dune", "Emma", "அறம்"]);
                    assert_eq!(view.state.library.layout, Layout::Grid);
                    assert_eq!(view.state.screen, Screen::Library);
                    assert_eq!(view.state.sync.services[0].name, "Goodreads");
                })
                .unwrap();

            window
                .update(cx, |view, _, cx| view.set_layout(Layout::List, cx))
                .unwrap();
            wait_for(cx, window, "list", |v| v.state.library.layout == Layout::List).await;
            window
                .update(cx, |view, _, cx| view.set_layout(Layout::Grid, cx))
                .unwrap();
            wait_for(cx, window, "grid", |v| v.state.library.layout == Layout::Grid).await;

            screen_checks(cx, window, &calls).await;
            find_checks(cx, window, &calls).await;

            window
                .update(cx, |view, _, cx| {
                    view.toggle_facet(FacetKind::Language, "tam", cx)
                })
                .unwrap();
            wait_for(cx, window, "the language filter", |v| {
                v.state.library.rows.len() == 1
            })
            .await;
            window
                .update(cx, |view, _, _| assert_eq!(titles(view), ["அறம்"]))
                .unwrap();
            assert!(
                calls
                    .calls
                    .lock()
                    .unwrap()
                    .iter()
                    .any(|c| c == "list Some(\"tam\")")
            );
            window
                .update(cx, |view, _, cx| {
                    view.toggle_facet(FacetKind::Language, "tam", cx)
                })
                .unwrap();
            wait_for(cx, window, "the cleared filter", |v| {
                v.state.library.rows.len() == 3
            })
            .await;

            window
                .update(cx, |view, window, cx| {
                    view.focus_search(window, cx);
                    window.refresh();
                })
                .unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
            // The keystrokes go through the window, not through the view, so the
            // search field can report its change to the view.
            for key in ["e", "m"] {
                cx.update_window(window.into(), |_, window, cx| {
                    window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
                })
                .unwrap();
            }
            wait_for(cx, window, "the search", |v| v.state.library.rows.len() == 1).await;
            window
                .update(cx, |view, _, _| {
                    assert_eq!(view.state.library.query.filter.text.as_deref(), Some("em"));
                    assert_eq!(titles(view), ["Emma"]);
                })
                .unwrap();

            window
                .update(cx, |view, _, cx| view.select_book(BookId(2), cx))
                .unwrap();
            wait_for(cx, window, "the detail", |v| {
                v.state.book.detail.as_ref().is_some_and(|d| d.row.id == BookId(2))
            })
            .await;
            window
                .update(cx, |view, _, _| {
                    assert_eq!(view.state.screen, Screen::Book);
                    assert_eq!(view.state.book.book_tab, BookTab::Overview);
                })
                .unwrap();
            window
                .update(cx, |view, window, cx| {
                    assert_eq!(view.state.book.detail.as_ref().unwrap().row.title, "Emma");
                    view.focus_review(window, cx);
                    window.refresh();
                })
                .unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(300))
                .await;
            for key in ["shift-enter", "x", "home", "y", "home", "up", "z", "enter"] {
                cx.update_window(window.into(), |_, window, cx| {
                    window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
                    window.refresh();
                })
                .unwrap();
                // Each key needs a drawn frame, because Up uses the last layout.
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
            }
            wait_for(cx, window, "the review", |_| {
                calls
                    .calls
                    .lock()
                    .unwrap()
                    .iter()
                    .any(|c| c.starts_with("review 2"))
            })
            .await;
            let expected = format!("review 2 {:?}", Some("First line.\nzSecond line.\nyx"));
            assert!(
                calls.calls.lock().unwrap().contains(&expected),
                "{:?}",
                calls.calls.lock().unwrap()
            );

            window
                .update(cx, |view, window, cx| {
                    assert!(!view.annotations_open());
                    view.open_annotations(window, cx);
                    assert!(view.annotations_open());
                    view.focus_annotation(0, window, cx);
                    window.refresh();
                })
                .unwrap();
            cx.background_executor().timer(Duration::from_millis(200)).await;
            let press = |cx: &mut AsyncApp, key: &str| {
                cx.update_window(window.into(), |_, window, cx| {
                    window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
                    window.refresh();
                })
                .unwrap();
            };
            let quote = window
                .update(cx, |view, _, _| view.annotation_input(0).unwrap())
                .unwrap();
            let bounds = cx
                .update(|cx| quote.read(cx).text_bounds())
                .unwrap()
                .expect("the highlight was drawn");
            let at = bounds.origin + point(px(40.), px(8.));
            let click = |cx: &mut AsyncApp, button: MouseButton, count: usize| {
                cx.update_window(window.into(), |_, window, cx| {
                    let event = MouseDownEvent {
                        button,
                        position: at,
                        modifiers: Modifiers::default(),
                        click_count: count,
                        first_mouse: false,
                    };
                    quote.update(cx, |input, cx| input.mouse_down(&event, window, cx));
                    window.refresh();
                })
                .unwrap();
            };
            let selected = |cx: &mut AsyncApp| cx.update(|cx| quote.read(cx).selected_text()).unwrap();
            click(cx, MouseButton::Left, 1);
            click(cx, MouseButton::Left, 2);
            assert_eq!(selected(cx).as_deref(), Some("highlighted"));
            click(cx, MouseButton::Left, 3);
            assert_eq!(selected(cx).as_deref(), Some("A highlighted line."));
            click(cx, MouseButton::Right, 1);
            assert!(cx.update(|cx| quote.read(cx).menu_open()).unwrap());
            cx.background_executor().timer(Duration::from_millis(100)).await;
            cx.update_window(window.into(), |_, window, cx| {
                quote.update(cx, |input, cx| input.run_menu(MenuCommand::Copy, window, cx));
            })
            .unwrap();
            let copied = cx
                .update(|cx| cx.read_from_clipboard().and_then(|item| item.text()))
                .unwrap();
            assert_eq!(copied.as_deref(), Some("A highlighted line."));
            click(cx, MouseButton::Right, 1);
            press(cx, "escape");
            assert!(!cx.update(|cx| quote.read(cx).menu_open()).unwrap());
            window.update(cx, |view, _, _| assert!(view.annotations_open())).unwrap();

            for key in ["cmd-a", "x", "backspace", "cmd-c"] {
                press(cx, key);
                cx.background_executor().timer(Duration::from_millis(100)).await;
            }
            let copied = cx
                .update(|cx| cx.read_from_clipboard().and_then(|item| item.text()))
                .unwrap();
            assert_eq!(copied.as_deref(), Some("A highlighted line."));
            assert!(selected(cx).is_some());
            let note = window
                .update(cx, |view, _, _| view.note_input(0).unwrap())
                .unwrap();
            let note_at = cx
                .update(|cx| note.read(cx).text_bounds())
                .unwrap()
                .expect("the note was drawn")
                .origin
                + point(px(10.), px(8.));
            cx.update_window(window.into(), |_, window, cx| {
                let event = MouseDownEvent {
                    button: MouseButton::Left,
                    position: note_at,
                    modifiers: Modifiers::default(),
                    click_count: 2,
                    first_mouse: false,
                };
                note.update(cx, |input, cx| input.mouse_down(&event, window, cx));
                window.refresh();
            })
            .unwrap();
            cx.background_executor().timer(Duration::from_millis(100)).await;
            assert_eq!(
                cx.update(|cx| note.read(cx).selected_text()).unwrap().as_deref(),
                Some("First")
            );
            assert_eq!(selected(cx), None);
            window
                .update(cx, |view, _, cx| view.copy_all_annotations(cx))
                .unwrap();
            let all = cx
                .update(|cx| cx.read_from_clipboard().and_then(|item| item.text()))
                .unwrap();
            assert_eq!(
                all.as_deref(),
                Some(
                    "Emma — Jane Austen\n\n## Chapter One\n\n“A highlighted line.” (p. 142)\n\nFirst line of the note.\nSecond line.\n"
                )
            );
            window
                .update(cx, |view, _, cx| {
                    assert!(view.context_input(0).is_none());
                    view.toggle_context(0, cx);
                })
                .unwrap();
            let context = window
                .update(cx, |view, _, _| view.context_input(0).unwrap())
                .unwrap();
            let shown = cx.update(|cx| context.read(cx).text()).unwrap();
            assert_eq!(
                shown,
                "The paragraph before.\n\nThe start of the paragraph. A highlighted line.¹"
            );
            let rest = window
                .update(cx, |view, _, _| view.context_rest_input(0).unwrap())
                .unwrap();
            assert_eq!(
                cx.update(|cx| rest.read(cx).text()).unwrap(),
                "The rest."
            );
            window
                .update(cx, |view, _, cx| view.toggle_context(0, cx))
                .unwrap();
            window
                .update(cx, |view, _, _| {
                    assert!(view.context_input(0).is_none());
                    assert!(view.context_rest_input(0).is_none());
                })
                .unwrap();

            press(cx, "escape");
            wait_for(cx, window, "the dialog to close", |v| !v.annotations_open()).await;

            window
                .update(cx, |view, _, cx| view.set_rating(Some(8), cx))
                .unwrap();
            wait_for(cx, window, "the rating", |v| {
                v.state
                    .book.detail
                    .as_ref()
                    .is_some_and(|d| d.row.rating == Some(8))
            })
            .await;
            window
                .update(cx, |view, _, cx| {
                    view.set_status(Some(ReadingStatus::ToRead), cx)
                })
                .unwrap();
            wait_for(cx, window, "the status", |v| {
                v.state
                    .book.detail
                    .as_ref()
                    .is_some_and(|d| d.row.status == Some(ReadingStatus::ToRead))
            })
            .await;
            let recorded = calls.calls.lock().unwrap().clone();
            assert!(
                recorded.contains(&"rating 2 Some(8)".to_owned()),
                "{recorded:?}"
            );
            assert!(
                recorded.contains(&"status 2 Some(ToRead)".to_owned()),
                "{recorded:?}"
            );

            window
                .update(cx, |view, _, cx| {
                    assert!(view.state.sync.device().is_none());
                    view.state.library.set_search("");
                    view.refresh(cx);
                })
                .unwrap();
            wait_for(cx, window, "all books", |v| v.state.library.rows.len() == 3).await;
            *calls.device.lock().unwrap() = Some(DeviceInfo {
                name: "KOBOeReader".into(),
                mount_point: PathBuf::from("/Volumes/KOBOeReader"),
                model: Some("Kobo Libra Colour".into()),
                firmware: Some("4.45.23792".into()),
                art: Some("kobo-390".into()),
                id: None,
                needs_access: false,
                blocked: None,
                ..Default::default()
            });
            wait_for(cx, window, "the device and its books", |v| {
                v.state.sync.device().is_some() && v.state.sync.device_contents.is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| {
                    assert_eq!(view.state.sync.device().unwrap().name, "KOBOeReader");
                    assert!(view.state.sync.on_device(BookId(1)));
                    assert!(!view.state.sync.on_device(BookId(2)));
                    view.toggle_only_on_device(cx);
                })
                .unwrap();
            window
                .update(cx, |view, window, _| {
                    window.refresh();
                    let shown: Vec<String> = view
                        .state
                        .visible_rows()
                        .iter()
                        .map(|r| r.title.clone())
                        .collect();
                    assert_eq!(shown, ["Dune", "அறம்"]);
                    let extras = &view.state.sync.device_contents.as_ref().unwrap().not_in_library;
                    assert_eq!(extras[0].title, "A Stranger");
                })
                .unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
            sync_checks(cx, window, &calls).await;
            edit_checks(cx, window, &calls).await;
            new_shelf_checks(cx, window, &calls).await;
            ereader_change_checks(cx, window, &calls).await;

            *calls.device.lock().unwrap() = None;
            wait_for(cx, window, "the device to go", |v| {
                v.state.sync.device().is_none() && v.state.sync.shown_options().is_some()
            })
            .await;
            window
                .update(cx, |view, _, _| {
                    assert!(!view.state.sync.only_on_device);
                    assert_eq!(view.state.visible_rows().len(), view.state.library.rows.len());
                })
                .unwrap();

            window
                .update(cx, |view, _, cx| view.toggle_skip_finished(cx))
                .unwrap();
            wait_for(cx, window, "the device option", |v| {
                v.state.sync.device_options.skip_finished_when_reopened
            })
            .await;
            assert!(
                calls
                    .calls
                    .lock()
                    .unwrap()
                    .contains(&"options true".to_owned())
            );

            window
                .update(cx, |view, _, cx| view.count_words(cx))
                .unwrap();
            wait_for(cx, window, "the error", |v| v.state.notices.is_error).await;

            reader_checks(cx, window, &calls).await;
            reader_scroll_checks(cx, window, &calls).await;
            private_reading_checks(cx, window, &calls).await;
            words_checks(cx, window, &calls).await;
            image_cache_checks(cx, window, &calls).await;
            long_chapter_checks(cx, window, &calls).await;
            far_chapter_checks(cx, window, &calls).await;
            reopen_checks(cx, window, &calls).await;
            large_library_checks(cx, window, &calls).await;
            notebook_list_checks(cx, window, &calls).await;
            drop_checks(cx, window, &calls).await;
            idle_checks(cx, window, &calls).await;
            library_switch_checks(cx, window, &calls).await;

            println!("test {TEST_NAME} ... ok");
            // The result line in the form of libtest: `ryn-test-log target` passes a log
            // only if it has one (docs/build-and-test.md, "Checks that ran nothing").
            println!(
                "\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; \
                 finished in {:.2}s",
                started.elapsed().as_secs_f64()
            );
            std::process::exit(0);
        })
        .detach();
    });
}

fn keys(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>, keys: &[&str]) {
    for key in keys {
        cx.update_window(window.into(), |_, window, cx| {
            window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
        })
        .unwrap();
    }
}

/// Lets the window draw `n` frames.
async fn frames(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>, n: usize) {
    for _ in 0..n {
        window
            .update(cx, |_, window, _| window.refresh())
            .expect("the window is open");
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
}

fn mouse(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    f: impl FnOnce(&mut ReaderView, &mut gpui::Window, &mut gpui::Context<ReaderView>),
) {
    cx.update_window(window.into(), |view, window, cx| {
        let reader = view
            .downcast::<LibraryWindow>()
            .unwrap()
            .read(cx)
            .reader
            .clone()
            .expect("the reader is open");
        reader.update(cx, |reader, cx| f(reader, window, cx));
        window.refresh();
    })
    .unwrap();
}

/// The window position of the start or the end of fragment `fragment` of the `line`-th
/// line with at least six words on the first page of the spread, and its offset.
fn fragment_point(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    width: f32,
    line: usize,
    fragment: usize,
    from_end: bool,
) -> (gpui::Point<gpui::Pixels>, u32) {
    with_reader(cx, window, |r, _| {
        let layout = r.layout(r.model.place.spread.chapter).unwrap();
        let page = &layout.pages[r.model.place.spread.page];
        let line = page
            .lines
            .iter()
            .filter(|l| l.fragments.len() >= 6)
            .nth(line)
            .expect("a line with six words");
        let f = &line.fragments[fragment];
        let (left, top) = r.text_origin(width, 0).unwrap();
        let x = if from_end {
            f.x + f.width - 1.0
        } else {
            f.x + 1.0
        };
        let offset = if from_end { f.end() } else { f.start };
        (
            point(px(left + x), px(top + line.top + line.height / 2.0)),
            offset,
        )
    })
}
