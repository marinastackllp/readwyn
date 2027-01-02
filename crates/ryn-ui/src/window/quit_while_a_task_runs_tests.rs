use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::thread::JoinHandle;

use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::{BookId, Computer, LibraryId};

use super::save_hangs_tests::{Library, after, click, hang, opened};
use super::*;

fn title(view: &Entity<LibraryWindow>, cx: &mut VisualTestContext) -> Option<String> {
    let alert = view.read_with(cx, |view, _| view.state.quit_alert());
    assert_eq!(cx.debug_bounds("quit-alert").is_some(), alert.is_some());
    alert.map(|(title, _)| title)
}

type Work = Box<dyn FnOnce(&dyn Backend) + Send>;

/// The task runs until the returned work is dropped.
fn runs(task: LongTask, cx: &mut VisualTestContext) -> Work {
    let tasks = cx.update(|_, cx| long_tasks(cx));
    Box::new(tasks.during(task, Computer::default(), |_| ()))
}

#[test]
fn keep_working_keeps_the_app_and_a_later_quit_asks_again() {
    let mut cx = TestAppContext::single();
    let (view, cx) = opened(&Arc::new(Library::default()), &mut cx);
    let work = runs(LongTask::ConvertBooks, cx);
    for _ in 0..2 {
        cx.dispatch_action(crate::Quit);
        let asks = title(&view, cx);
        assert_eq!(asks.as_deref(), Some(text!("window-quit-convert-title")));
        click("quit-alert-keep", cx);
        assert_eq!(title(&view, cx), None);
        assert_eq!(cx.cx.quits(), 0);
    }
    drop(work);
    cx.dispatch_action(crate::Quit);
    assert_eq!(title(&view, cx), None);
    assert_eq!(cx.cx.quits(), 1);
}

#[test]
fn the_close_of_the_last_window_asks_too() {
    let mut cx = TestAppContext::single();
    let (view, cx) = opened(&Arc::new(Library::default()), &mut cx);
    let _work = runs(LongTask::CheckFiles, cx);
    let goes_on = view.update_in(cx, |view, window, cx| view.close_may_go_on(window, cx));
    assert!(!goes_on);
    cx.run_until_parked();
    let asks = title(&view, cx);
    assert_eq!(asks.as_deref(), Some(text!("window-quit-check-title")));
}

#[test]
fn stop_and_quit_ends_the_app_at_once_while_a_count_of_words_runs() {
    let mut cx = TestAppContext::single();
    let (view, cx) = opened(&Arc::new(Library::default()), &mut cx);
    let _work = runs(LongTask::CountWords, cx);
    cx.dispatch_action(crate::Quit);
    assert!(title(&view, cx).is_some());
    click("quit-alert-quit", cx);
    assert_eq!(title(&view, cx), None, "the quit asks twice");
    assert_eq!(cx.cx.quits(), 1);
}

#[test]
fn stop_and_quit_lets_the_write_to_a_device_end_first() {
    let mut cx = TestAppContext::single();
    let (view, cx) = opened(&Arc::new(Library::default()), &mut cx);
    let work = runs(LongTask::SendToDevice, cx);
    cx.dispatch_action(crate::Quit);
    assert!(title(&view, cx).is_some());
    let has_ended = Arc::new(AtomicBool::new(false));
    let ends = has_ended.clone();
    let device = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        ends.store(true, Ordering::Relaxed);
        drop(work);
    });
    click("quit-alert-quit", cx);
    assert!(
        has_ended.load(Ordering::Relaxed),
        "the device is half-written"
    );
    assert_eq!(cx.cx.quits(), 1);
    device.join().unwrap();
}

/// A change that hangs, and that a quit waits for.
fn stores(
    view: &Entity<LibraryWindow>,
    task: Option<LongTask>,
    cx: &mut VisualTestContext,
) -> (Sender<()>, JoinHandle<()>) {
    let stores = cx.update(|_, cx| open_stores(cx));
    let of = match task {
        Some(_) => Touched::whole_books(&LibraryId("home".into()), [BookId(1)]),
        None => Touched::voice(&LibraryId("home".into()), BookId(2)),
    };
    let (tell, begun) = std::sync::mpsc::channel();
    let hanging = hang(move |waits| {
        let store = stores.begin_change_without_limit(of, |_| waits());
        tell.send(store.without_reply()).unwrap();
        store.run(&Library::default());
    });
    let store = begun.recv().unwrap();
    if let Some(task) = task {
        cx.update(|_, cx| long_tasks(cx).of_store(task, Computer::default(), store.clone()));
    }
    view.update(cx, |view, _| {
        let of = Awaited {
            store,
            has_limit: false,
        };
        let take_reply = Box::new(|_: &mut LibraryWindow, _: &mut Context<LibraryWindow>| ());
        (view.quit_check.awaited).push(AwaitedStore { of, take_reply });
    });
    hanging
}

/// The merge is a change too: "Still saving your changes" would ask about it a second time.
#[test]
fn stop_and_quit_does_not_wait_for_the_merge() {
    let mut cx = TestAppContext::single();
    let (view, cx) = opened(&Arc::new(Library::default()), &mut cx);
    let (go, merge) = stores(&view, Some(LongTask::Merge), cx);
    cx.dispatch_action(crate::Quit);
    let asks = title(&view, cx);
    assert_eq!(asks.as_deref(), Some(text!("window-quit-merge-title")));
    click("quit-alert-quit", cx);
    assert_eq!(title(&view, cx), None);
    assert_eq!(cx.cx.quits(), 1);
    assert!(!merge.is_finished());
    go.send(()).unwrap();
    merge.join().unwrap();
}

#[test]
fn stop_and_quit_still_waits_for_another_change() {
    let mut cx = TestAppContext::single();
    let (view, cx) = opened(&Arc::new(Library::default()), &mut cx);
    let (_merge_goes, _merge) = stores(&view, Some(LongTask::Merge), cx);
    let (go, voice) = stores(&view, None, cx);
    cx.dispatch_action(crate::Quit);
    let asks = title(&view, cx);
    assert_eq!(asks.as_deref(), Some(text!("window-quit-merge-title")));
    click("quit-alert-quit", cx);
    assert_eq!(cx.cx.quits(), 0, "the quit loses the voice");
    assert_eq!(title(&view, cx), None);
    after(31, cx);
    let asks = title(&view, cx);
    assert_eq!(asks.as_deref(), Some(text!("window-quit-saving-title")));
    go.send(()).unwrap();
    voice.join().unwrap();
    cx.run_until_parked();
    assert_eq!(cx.cx.quits(), 1);
    assert_eq!(title(&view, cx), None);
}

/// Each pair: the task of the question, and the one that begins after it.
const PAIRS: [(LongTask, LongTask); 3] = [
    (LongTask::CountWords, LongTask::RestoreBackup),
    (LongTask::CountWords, LongTask::ConvertBooks),
    (LongTask::SendToDevice, LongTask::SendToDevice),
];

fn title_of(task: LongTask) -> &'static str {
    match task {
        LongTask::RestoreBackup => text!("window-quit-restore-title"),
        LongTask::ConvertBooks => text!("window-quit-convert-title"),
        LongTask::SendToDevice => text!("window-quit-send-title"),
        _ => unreachable!("{task:?} is in no pair"),
    }
}

#[test]
fn a_quit_asks_about_a_task_that_begins_while_the_question_shows() {
    for (first, second) in PAIRS {
        let mut cx = TestAppContext::single();
        let (view, cx) = opened(&Arc::new(Library::default()), &mut cx);
        let asked = runs(first, cx);
        cx.dispatch_action(crate::Quit);
        assert!(title(&view, cx).is_some());
        let later = runs(second, cx);
        drop(asked);
        click("quit-alert-quit", cx);
        let asks = title(&view, cx);
        assert_eq!(asks.as_deref(), Some(title_of(second)));
        assert_eq!(cx.cx.quits(), 0, "{second:?} ends without a word");
        click("quit-alert-keep", cx);
        assert_eq!(title(&view, cx), None);
        drop(later);
        cx.dispatch_action(crate::Quit);
        assert_eq!(cx.cx.quits(), 1);
    }
}

#[test]
fn a_quit_asks_about_a_task_that_begins_during_the_stop() {
    for (_, second) in PAIRS {
        let mut cx = TestAppContext::single();
        let (view, cx) = opened(&Arc::new(Library::default()), &mut cx);
        let tasks = cx.update(|_, cx| long_tasks(cx));
        let sends = runs(LongTask::SendToDevice, cx);
        cx.dispatch_action(crate::Quit);
        let device = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            let later: Work = Box::new(tasks.during(second, Computer::default(), |_| ()));
            drop(sends);
            later
        });
        click("quit-alert-quit", cx);
        let later = device.join().unwrap();
        let asks = title(&view, cx);
        assert_eq!(asks.as_deref(), Some(title_of(second)));
        assert_eq!(cx.cx.quits(), 0, "{second:?} ends without a word");
        drop(later);
        click("quit-alert-quit", cx);
        assert_eq!(title(&view, cx), None);
        assert_eq!(cx.cx.quits(), 1);
    }
}

#[test]
fn a_quit_after_a_restart_that_the_system_refused_asks_again() {
    let mut cx = TestAppContext::single();
    let (view, cx) = opened(&Arc::new(Library::default()), &mut cx);
    let _work = runs(LongTask::CountWords, cx);
    cx.update(|_, cx| crate::restart(cx));
    cx.run_until_parked();
    assert!(title(&view, cx).is_some());
    click("quit-alert-quit", cx);
    assert!(cx.cx.restarted_program().is_some());
    assert_eq!(title(&view, cx), None);
    cx.dispatch_action(crate::Quit);
    let asks = title(&view, cx);
    assert_eq!(asks.as_deref(), Some(text!("window-quit-count-title")));
    assert_eq!(cx.cx.quits(), 0);
}

#[test]
fn a_quit_asks_about_a_task_of_this_computer_while_another_one_shows() {
    let mut cx = TestAppContext::single();
    let (view, cx) = opened(&Arc::new(Library::default()), &mut cx);
    let here = runs(LongTask::ConvertBooks, cx);
    let connection = ryn_api::Connection {
        target: ryn_api::Target::AnotherMac {
            address: "imac.local:4242".into(),
        },
        ..ryn_api::Connection::this_mac("iMac")
    };
    view.update(cx, |view, cx| view.set_connection(connection, cx));
    cx.run_until_parked();
    let tasks = cx.update(|_, cx| long_tasks(cx));
    let computer = view.read_with(cx, |view, _| view.state.server.computer());
    let _there = tasks.during(LongTask::CountWords, computer, |_| ());
    cx.dispatch_action(crate::Quit);
    let asks = title(&view, cx);
    assert_eq!(asks.as_deref(), Some(text!("window-quit-convert-title")));
    click("quit-alert-keep", cx);
    drop(here);
    cx.dispatch_action(crate::Quit);
    assert_eq!(title(&view, cx), None, "the other computer goes on");
    assert_eq!(cx.cx.quits(), 1);
}
