use crate::common;
use crate::common::quit_while_importing::importing;
use crate::quit_while_importing::alert_open;
use crate::reader_note_end_of_app::end;

use std::sync::{Arc, Mutex};

use common::*;
use common::{Shared, SlowCall};
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

#[derive(Clone, Default)]
struct OtherMac {
    slow: SlowCall,
    stored: Shared<String>,
    refuses: Arc<Mutex<bool>>,
    jobs: Shared<Job>,
    slow_stop: SlowCall,
}

impl OtherMac {
    fn store(&self, change: String) -> ApiResult<()> {
        let slow = self.slow.lock().unwrap().take();
        if let Some(others) = slow {
            others.run_until_parked();
        }
        if *self.refuses.lock().unwrap() {
            return Err(ApiError::other("The disk is full."));
        }
        self.stored.lock().unwrap().push(change);
        Ok(())
    }

    fn last(&self) -> Option<String> {
        self.stored.lock().unwrap().last().cloned()
    }
}

fn middlemarch() -> BookRow {
    row(1, "Middlemarch", &["George Eliot"])
}

impl PartialBackend for OtherMac {
    fn services(&self) -> ryn_api::ApiResult<Vec<ryn_api::ServiceInfo>> {
        Ok(Vec::new())
    }
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home library")])
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        Ok(vec![middlemarch()])
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets::default())
    }
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }
    fn book(&self, _: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        Ok(detail(middlemarch()))
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn app_jobs(&self) -> ApiResult<Vec<Job>> {
        Ok(self.jobs.lock().unwrap().clone())
    }
    fn stop_job(&self, _: JobId) -> ApiResult<()> {
        let others = self.slow_stop.lock().unwrap().take();
        if let Some(others) = others {
            others.run_until_parked();
        }
        self.jobs.lock().unwrap().clear();
        Ok(())
    }
    fn set_rating(&self, _: &LibraryId, _: BookId, rating: Option<u8>) -> ApiResult<()> {
        self.store(format!("{rating:?}"))
    }
    fn set_status(&self, _: &LibraryId, _: BookId, status: Option<ReadingStatus>) -> ApiResult<()> {
        self.store(format!("{status:?}"))
    }
    fn set_shelf(&self, _: &LibraryId, _: BookId, shelf: &str, on: bool) -> ApiResult<()> {
        self.store(format!("{shelf} {on}"))
    }
    fn set_books_status(
        &self,
        _: &LibraryId,
        _: &[BookId],
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.store(format!("many {status:?}"))
    }
    fn set_books_shelf(&self, _: &LibraryId, _: &[BookId], shelf: &str, on: bool) -> ApiResult<()> {
        self.store(format!("many {shelf} {on}"))
    }
}

fn open_book<'a>(
    cx: &'a mut TestAppContext,
    mac: &OtherMac,
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
    let backend: Arc<dyn Backend> = Arc::new(mac.clone());
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (view, vcx) = open_view(
        cx,
        gpui::size(gpui::px(1280.), gpui::px(800.)),
        false,
        move |window, cx| LibraryWindow::new(backend, window, cx),
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    (view, vcx)
}

type Change = fn(&mut LibraryWindow, &mut Context<LibraryWindow>);

#[test]
fn the_library_keeps_the_last_of_quick_changes_if_the_first_call_is_slow() {
    let cases: [(&[Change], &str); 3] = [
        (
            &[
                |v, cx| v.set_rating(Some(2), cx),
                |v, cx| v.set_rating(Some(3), cx),
                |v, cx| v.set_rating(Some(4), cx),
            ],
            "Some(4)",
        ),
        (
            &[
                |v, cx| v.set_shelf("Victorian".into(), true, cx),
                |v, cx| v.set_shelf("Victorian".into(), false, cx),
            ],
            "Victorian false",
        ),
        (
            &[
                |v, cx| v.set_status(Some(ReadingStatus::Read), cx),
                |v, cx| v.set_status(None, cx),
            ],
            "None",
        ),
    ];
    for (changes, last) in cases {
        let mut cx = TestAppContext::single();
        let mac = OtherMac::default();
        let (view, vcx) = open_book(&mut cx, &mac);
        *mac.slow.lock().unwrap() = Some(vcx.executor());
        view.update_in(vcx, |v, _, cx| {
            for change in changes {
                change(v, cx);
            }
        });
        settle(vcx);
        assert_eq!(
            mac.last().as_deref(),
            Some(last),
            "the library stored {:?}",
            mac.stored.lock().unwrap()
        );
    }
}

#[test]
fn a_quit_stores_the_change_that_waits_for_the_one_before() {
    let mut cx = TestAppContext::single();
    let mac = OtherMac::default();
    let (view, vcx) = open_book(&mut cx, &mac);
    view.update_in(vcx, |v, _, cx| {
        v.set_rating(Some(3), cx);
        v.set_rating(Some(4), cx);
    });
    // Not `vcx`: the quit frees it.
    cx.quit();
    let stored = mac.stored.lock().unwrap();
    assert!(stored.iter().any(|s| s == "Some(4)"), "{stored:?}");
}

#[test]
fn the_end_stores_a_change_whose_call_did_not_run_and_stores_it_one_time() {
    let cases: [(Change, &str); 3] = [
        (|v, cx| v.set_rating(Some(4), cx), "Some(4)"),
        (
            |v, cx| v.set_status(Some(ReadingStatus::Read), cx),
            "Some(Read)",
        ),
        (
            |v, cx| v.set_shelf("Victorian".into(), true, cx),
            "Victorian true",
        ),
    ];
    for (change, value) in cases {
        for quit in [true, false] {
            let mut cx = TestAppContext::single();
            let mac = OtherMac::default();
            let (view, vcx) = open_book(&mut cx, &mac);
            // Not `update`: it lets the call run.
            view.update_in(vcx, |v, _, cx| change(v, cx));
            drop(view);
            assert_eq!(mac.last(), None, "the call must not have run yet");
            if quit {
                // A clone: the quit frees `vcx`.
                let app = vcx.cx.clone();
                app.quit();
            } else {
                vcx.update(|window, _| window.remove_window());
                vcx.run_until_parked();
            }
            assert_eq!(*mac.stored.lock().unwrap(), [value], "quit: {quit}");
        }
    }
}

#[test]
fn the_end_stores_the_changes_of_one_book_and_of_many_books_in_the_order_of_the_user() {
    let cases: [(&[Change], &[&str]); 3] = [
        (
            &[
                |v, cx| v.set_status(Some(ReadingStatus::CurrentlyReading), cx),
                |v, cx| v.set_status(None, cx),
                |v, cx| v.set_selection_status(Some(ReadingStatus::Read), cx),
            ],
            &["Some(CurrentlyReading)", "None", "many Some(Read)"],
        ),
        (
            &[
                |v, cx| v.set_shelf("Victorian".into(), true, cx),
                |v, cx| v.set_shelf("Victorian".into(), false, cx),
                |v, cx| v.set_selection_shelf("Victorian".into(), true, None, cx),
            ],
            &["Victorian true", "Victorian false", "many Victorian true"],
        ),
        (
            &[
                |v, cx| v.set_selection_status(Some(ReadingStatus::Read), cx),
                |v, cx| v.set_status(Some(ReadingStatus::CurrentlyReading), cx),
                |v, cx| v.set_status(None, cx),
            ],
            &["many Some(Read)", "Some(CurrentlyReading)", "None"],
        ),
    ];
    let mut wrong = Vec::new();
    for (changes, order) in cases {
        for quit in [true, false] {
            let mut cx = TestAppContext::single();
            let mac = OtherMac::default();
            let (view, vcx) = open_book(&mut cx, &mac);
            view.update_in(vcx, |v, _, cx| {
                v.state.selection.toggle(BookId(1));
                for change in changes {
                    change(v, cx);
                }
            });
            assert_eq!(mac.last(), None, "no call must have run yet");
            end(quit, view, vcx);
            let stored = mac.stored.lock().unwrap().clone();
            if stored != order {
                wrong.push(format!("quit: {quit}: {stored:?}, not {order:?}"));
            }
        }
    }
    let none: [&str; 0] = [];
    assert_eq!(wrong, none);
}

fn refuse(mac: &OtherMac, refuses: bool) {
    *mac.refuses.lock().unwrap() = refuses;
}

fn read_selected(v: &mut LibraryWindow, cx: &mut Context<LibraryWindow>) {
    v.set_selection_status(Some(ReadingStatus::Read), cx);
}

/// A check in no tick is late: the quit goes on or stops after it.
pub fn quit_with_check_in(ticks: usize, vcx: &mut VisualTestContext) {
    vcx.executor().set_block_on_ticks(ticks..=ticks);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
}

pub fn message(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| v.state.notices.message.clone())
}

#[test]
fn a_quit_stops_with_the_message_of_a_change_that_the_library_refuses() {
    a_quit_stops_with_the_message_of_each(&[
        (
            &[|v, cx| v.set_rating(Some(4), cx)],
            "The rating of Middlemarch was not saved. The disk is full.",
            "Some(4)",
        ),
        (
            &[
                |v, cx| v.set_rating(Some(3), cx),
                |v, cx| v.set_rating(Some(4), cx),
            ],
            "The rating of Middlemarch was not saved. The disk is full.",
            "Some(4)",
        ),
        (
            &[|v, cx| v.set_status(Some(ReadingStatus::Read), cx)],
            "The status of Middlemarch was not saved. The disk is full.",
            "Some(Read)",
        ),
        (
            &[|v, cx| v.set_shelf("Victorian".into(), true, cx)],
            "Middlemarch was not added to Victorian. The disk is full.",
            "Victorian true",
        ),
    ]);
}

#[test]
fn a_quit_stops_with_the_message_of_a_change_of_many_books_that_the_library_refuses() {
    a_quit_stops_with_the_message_of_each(&[
        (
            &[read_selected],
            "The status of the books was not saved. The disk is full.",
            "many Some(Read)",
        ),
        (
            &[
                |v, cx| v.set_selection_shelf("Victorian".into(), false, None, cx),
                |v, cx| v.set_selection_shelf("Victorian".into(), true, None, cx),
            ],
            "The books were not added to Victorian. The disk is full.",
            "many Victorian true",
        ),
        (
            &[|v, cx| v.set_selection_shelf("Victorian".into(), false, None, cx)],
            "The books were not removed from Victorian. The disk is full.",
            "many Victorian false",
        ),
    ]);
}

/// The changes, the words of the refusal, and the value that the library stores after it.
fn a_quit_stops_with_the_message_of_each(cases: &[(&[Change], &str, &str)]) {
    for &(changes, words, value) in cases {
        for ticks in [1000, 0] {
            let mut cx = TestAppContext::single();
            let mac = OtherMac::default();
            let (view, vcx) = open_book(&mut cx, &mac);
            view.update(vcx, |v, _| v.state.selection.toggle(BookId(1)));
            let shown = |vcx: &mut VisualTestContext| {
                view.read_with(vcx, |v, _| {
                    v.state.book.detail.as_ref().unwrap().row.clone()
                })
            };
            let before = shown(vcx);
            let change = |vcx: &mut VisualTestContext| {
                // Not `update`: it lets the call run.
                view.update_in(vcx, |v, _, cx| {
                    for change in changes {
                        change(v, cx);
                    }
                });
            };

            refuse(&mac, true);
            change(vcx);
            quit_with_check_in(ticks, vcx);
            assert_eq!(vcx.cx.quits(), 0, "{words} {ticks}");
            assert_eq!(message(&view, vcx).as_deref(), Some(words));
            assert_eq!(shown(vcx), before, "{words} {ticks}");

            refuse(&mac, false);
            change(vcx);
            quit_with_check_in(ticks, vcx);
            assert_eq!(vcx.cx.quits(), 1, "the change is stored: {value} {ticks}");
            assert_eq!(mac.last().as_deref(), Some(value));
        }
    }
}

#[test]
fn a_quit_shows_the_message_of_each_of_two_changes_that_the_library_refuses() {
    for ticks in [1000, 0] {
        let mut cx = TestAppContext::single();
        let mac = OtherMac::default();
        let (view, vcx) = open_book(&mut cx, &mac);
        refuse(&mac, true);
        // Not `update`: it lets the calls run.
        view.update_in(vcx, |v, _, cx| {
            v.set_rating(Some(4), cx);
            v.set_status(Some(ReadingStatus::Read), cx);
        });
        quit_with_check_in(ticks, vcx);
        assert_eq!(vcx.cx.quits(), 0, "{ticks}");
        let message = message(&view, vcx).expect("the refusals show");
        for field in ["rating", "status"] {
            let words = format!("The {field} of Middlemarch was not saved. The disk is full.");
            assert_eq!(message.matches(&words).count(), 1, "{ticks}: {message}");
        }
    }
}

#[test]
fn a_second_quit_goes_on_without_the_change_that_the_library_refused() {
    let changes: [Change; 2] = [|v, cx| v.set_rating(Some(4), cx), read_selected];
    for change in changes {
        let mut cx = TestAppContext::single();
        let mac = OtherMac::default();
        let (view, vcx) = open_book(&mut cx, &mac);
        refuse(&mac, true);
        view.update_in(vcx, |v, _, cx| {
            v.state.selection.toggle(BookId(1));
            change(v, cx);
        });
        quit_with_check_in(1000, vcx);
        assert_eq!(vcx.cx.quits(), 0);
        quit_with_check_in(1000, vcx);
        assert_eq!(vcx.cx.quits(), 1);
        assert_eq!(mac.last(), None);
    }
}

#[test]
fn stop_and_quit_keeps_the_app_open_if_the_library_refuses_a_change_meanwhile() {
    let cases: [(Change, &str); 2] = [
        (
            |v, cx| v.set_rating(Some(4), cx),
            "The rating of Middlemarch was not saved. The disk is full.",
        ),
        (
            read_selected,
            "The status of the books was not saved. The disk is full.",
        ),
    ];
    for ((change, words), is_before_the_quit) in cases
        .into_iter()
        .flat_map(|case| [(case, true), (case, false)])
    {
        let mut cx = TestAppContext::single();
        let mac = OtherMac::default();
        let (view, vcx) = open_book(&mut cx, &mac);
        importing(&view, vcx, &mac.jobs);
        view.update(vcx, |v, _| v.state.selection.toggle(BookId(1)));
        refuse(&mac, true);
        vcx.executor().set_block_on_ticks(1000..=1000);
        // No `settle` before the stop: it lets the call run.
        view.update_in(vcx, |v, window, cx| {
            if is_before_the_quit {
                change(v, cx);
            }
            v.request_quit(window, cx);
        });
        vcx.update(|window, cx| window.draw(cx).clear());
        assert!(alert_open(&view, vcx));
        *mac.slow_stop.lock().unwrap() = Some(vcx.executor());
        let quit = bounds(vcx, "quit-alert-quit").center();
        click_before_the_calls(vcx, quit);
        assert!(view.read_with(vcx, |v, _| v.state.quit.stopping));
        let before = message(&view, vcx).unwrap_or_default();
        assert!(before != words, "the refusal comes later");
        if !is_before_the_quit {
            view.update_in(vcx, |v, _, cx| change(v, cx));
        }
        settle(vcx);
        assert_eq!(vcx.cx.quits(), 0, "{words} {is_before_the_quit}");
        assert_eq!(message(&view, vcx).as_deref(), Some(words));
        quit_with_check_in(1000, vcx);
        assert_eq!(vcx.cx.quits(), 1, "the next quit goes on");
    }
}

#[test]
fn a_change_of_many_books_refused_after_a_cancelled_quit_shows_and_the_next_quit_goes_on() {
    let mut cx = TestAppContext::single();
    let mac = OtherMac::default();
    let (view, vcx) = open_book(&mut cx, &mac);
    importing(&view, vcx, &mac.jobs);
    refuse(&mac, true);
    view.update_in(vcx, |v, window, cx| {
        v.state.selection.toggle(BookId(1));
        read_selected(v, cx);
        v.request_quit(window, cx);
    });
    vcx.update(|window, cx| window.draw(cx).clear());
    assert!(alert_open(&view, vcx));
    let keep = bounds(vcx, "quit-alert-keep").center();
    click_before_the_calls(vcx, keep);
    let words = "The status of the books was not saved. The disk is full.";
    assert_ne!(message(&view, vcx).as_deref(), Some(words));
    settle(vcx);
    assert_eq!(message(&view, vcx).as_deref(), Some(words));
    assert!(!alert_open(&view, vcx));
    assert_eq!(vcx.cx.quits(), 0);
    mac.jobs.lock().unwrap().clear();
    quit_with_check_in(1000, vcx);
    assert_eq!(vcx.cx.quits(), 1);
}

/// `simulate_click` lets each open call run.
fn click_before_the_calls(vcx: &mut VisualTestContext, position: gpui::Point<gpui::Pixels>) {
    vcx.update(|window, cx| {
        let down = gpui::MouseDownEvent {
            position,
            modifiers: gpui::Modifiers::none(),
            button: gpui::MouseButton::Left,
            click_count: 1,
            first_mouse: false,
        };
        window.dispatch_event(gpui::PlatformInput::MouseDown(down), cx);
        let up = gpui::MouseUpEvent {
            position,
            modifiers: gpui::Modifiers::none(),
            button: gpui::MouseButton::Left,
            click_count: 1,
        };
        window.dispatch_event(gpui::PlatformInput::MouseUp(up), cx);
    });
}
