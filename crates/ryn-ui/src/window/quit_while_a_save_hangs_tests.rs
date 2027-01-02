use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use ryn_api::{Appearance, BookId, LibraryId, PartialBackend};

use super::*;

/// The store ends then also if a fault makes the end of the app wait for it.
const AT_MOST: Duration = Duration::from_secs(20);

#[derive(Default)]
pub(super) struct Library {
    disk: parking_lot::Mutex<Vec<WaitingNote>>,
    stored: parking_lot::Mutex<Vec<WaitingNote>>,
    hangs: parking_lot::Mutex<Option<Waits>>,
}

impl PartialBackend for Library {
    fn keep_waiting_notes(&self, notes: &[WaitingNote], old: &[WaitingNote]) -> ApiResult<()> {
        let mut disk = self.disk.lock();
        disk.retain(|note| !old.contains(note));
        disk.extend_from_slice(notes);
        Ok(())
    }

    fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        if let Some(waits) = self.hangs.lock().take() {
            waits();
        }
        self.stored.lock().extend_from_slice(notes);
        self.disk.lock().retain(|note| !notes.contains(note));
        Vec::new()
    }
}

struct Hanging {
    library: Arc<Library>,
    view: Entity<LibraryWindow>,
    go: Sender<()>,
    thread: JoinHandle<()>,
}

/// Starts `work` on a thread of its own, and returns after the start.
pub(super) fn hang(
    work: impl FnOnce(Box<dyn FnOnce() + Send>) + Send + 'static,
) -> (Sender<()>, JoinHandle<()>) {
    let ((go, hangs), (begins, has_begun)) = (channel(), channel());
    let waits = move || {
        begins.send(()).unwrap();
        let _ = Receiver::recv_timeout(&hangs, AT_MOST);
    };
    let thread = std::thread::spawn(move || work(Box::new(waits)));
    has_begun.recv().unwrap();
    (go, thread)
}

pub(super) fn opened<'a>(
    library: &Arc<Library>,
    cx: &'a mut TestAppContext,
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
    let backend: Arc<dyn Backend> = library.clone();
    cx.update(|cx| {
        crate::install(cx);
        crate::theme::apply(Appearance::default(), cx);
        crate::shared::set_backend(backend.clone(), cx);
    });
    let (view, cx) = cx.add_window_view(|window, cx| LibraryWindow::new(backend, window, cx));
    cx.run_until_parked();
    cx.executor().set_block_on_ticks(0..=0);
    (view, cx)
}

fn quit_while_a_voice_is_stored(cx: &mut TestAppContext) -> (Hanging, &mut VisualTestContext) {
    let library = Arc::new(Library::default());
    let backend: Arc<dyn Backend> = library.clone();
    let (view, cx) = opened(&library, cx);
    let stores = cx.update(|_, cx| crate::shared::open_stores(cx));
    let (go, thread) = hang(move |waits| {
        let voice = Touched::voice(&LibraryId("home".into()), BookId(1));
        let store = stores.begin_change_without_limit(voice, |_| waits());
        store.run(backend.as_ref());
    });
    let stores = cx.update(|_, cx| crate::shared::open_stores(cx));
    let store = stores.at_end(0);
    view.update(cx, |view, _| {
        let of = Awaited {
            store,
            has_limit: false,
        };
        let take_reply = Box::new(|_: &mut LibraryWindow, _: &mut Context<LibraryWindow>| ());
        (view.quit_check.awaited).push(AwaitedStore { of, take_reply });
    });
    cx.dispatch_action(crate::Quit);
    let hanging = Hanging {
        library,
        view,
        go,
        thread,
    };
    (hanging, cx)
}

pub(super) fn after(seconds: u64, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_secs(seconds));
    cx.run_until_parked();
}

fn asks(view: &Entity<LibraryWindow>, cx: &mut VisualTestContext) -> bool {
    let title = view.read_with(cx, |view, _| view.state.quit_alert());
    let title = title.map(|(title, _)| title);
    assert!(title.is_none() || title.as_deref() == Some(text!("window-quit-saving-title")));
    assert_eq!(cx.debug_bounds("quit-alert").is_some(), title.is_some());
    title.is_some()
}

pub(super) fn click(button: &'static str, cx: &mut VisualTestContext) {
    let button = cx.debug_bounds(button).expect("the button shows");
    cx.simulate_click(button.center(), Modifiers::none());
    cx.run_until_parked();
}

#[test]
fn a_quit_asks_after_30_seconds_and_goes_on_when_the_change_is_stored() {
    let mut cx = TestAppContext::single();
    let (hanging, cx) = quit_while_a_voice_is_stored(&mut cx);
    let view = &hanging.view;
    after(29, cx);
    assert!(!asks(view, cx), "the quit asks too early");
    after(2, cx);
    assert!(asks(view, cx));
    click("quit-alert-wait", cx);
    assert!(!asks(view, cx));
    after(29, cx);
    assert!(!asks(view, cx), "the quit asks again too early");
    after(2, cx);
    assert!(asks(view, cx), "a change that hangs asks again");
    cx.simulate_keystrokes("escape");
    assert!(!asks(view, cx), "Escape keeps the quit");
    after(31, cx);
    assert!(asks(view, cx));
    assert_eq!(cx.cx.quits(), 0);
    hanging.go.send(()).unwrap();
    hanging.thread.join().unwrap();
    cx.run_until_parked();
    assert_eq!(cx.cx.quits(), 1, "the quit waits for no answer");
    assert!(!asks(view, cx), "the system can refuse a restart");
}

#[test]
fn a_quit_that_went_on_leaves_no_question_to_the_next_one() {
    let mut cx = TestAppContext::single();
    let (hanging, cx) = quit_while_a_voice_is_stored(&mut cx);
    after(20, cx);
    hanging.go.send(()).unwrap();
    hanging.thread.join().unwrap();
    cx.run_until_parked();
    assert_eq!(cx.cx.quits(), 1);
    let waits = |view: &LibraryWindow, _: &App| view.quit_check.asks_later.is_some();
    assert!(!hanging.view.read_with(cx, waits));
}

#[test]
fn quit_anyway_ends_the_app_while_the_change_hangs_and_keeps_a_typed_note() {
    let mut cx = TestAppContext::single();
    let (hanging, cx) = quit_while_a_voice_is_stored(&mut cx);
    after(31, cx);
    assert!(asks(&hanging.view, cx));
    click("quit-alert-anyway", cx);
    assert_eq!(cx.cx.quits(), 1);

    // The store of a note hangs too: the end of the app must not wait for its turn.
    let note = typed_note(cx);
    let (go, of_note) = hang(move |waits| {
        let _ = note.run(&HangingNote(parking_lot::Mutex::new(Some(waits))));
    });
    let Hanging {
        library,
        view,
        go: of_voice,
        thread,
    } = hanging;
    drop(view);
    // A clone: the quit frees `cx`.
    let app = cx.cx.clone();
    app.quit();
    assert!(!thread.is_finished(), "the end waits for the change");
    assert!(!of_note.is_finished(), "the end waits for the note");
    let disk = library.disk.lock();
    let texts: Vec<_> = disk.iter().map(|note| note.text.as_deref()).collect();
    assert_eq!(texts, [Some("typed")]);
    drop((go, of_voice));
}

#[test]
fn quit_anyway_ends_the_app_while_the_check_of_the_typed_texts_hangs() {
    let mut cx = TestAppContext::single();
    let (hanging, cx) = quit_while_a_voice_is_stored(&mut cx);
    hanging.go.send(()).unwrap();
    hanging.thread.join().unwrap();
    hanging.view.update(cx, |view, cx| {
        view.quit_check.late = Some(cx.spawn(async |_, _| futures::future::pending().await));
    });
    after(31, cx);
    assert!(asks(&hanging.view, cx));
    assert_eq!(cx.cx.quits(), 0);
    click("quit-alert-anyway", cx);
    assert_eq!(cx.cx.quits(), 1);
}

type Waits = Box<dyn FnOnce() + Send>;

struct HangingNote(parking_lot::Mutex<Option<Waits>>);

impl PartialBackend for HangingNote {
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        change: &ryn_api::HighlightChange,
    ) -> ApiResult<ryn_api::ChangedNote> {
        if let Some(waits) = self.0.lock().take() {
            waits();
        }
        Ok(change.changed(None))
    }
}

fn typed_note(cx: &mut VisualTestContext) -> ryn_view::reader::unsaved::NoteStore {
    let unsaved = cx.update(|_, cx| crate::shared::unsaved_notes(cx));
    let target = ryn_view::book::BookTarget {
        library: LibraryId("home".into()),
        book: BookId(1),
    };
    let edit = ryn_view::book::NoteEdit::note("h".into(), "typed".into());
    unsaved.book_page_note(target, edit, Some(None))
}

fn texts(notes: &parking_lot::Mutex<Vec<WaitingNote>>) -> Vec<Option<String>> {
    notes.lock().iter().map(|note| note.text.clone()).collect()
}

/// The store holds the turn of the typed texts, and the end of the app would wait for it.
#[test]
fn a_quit_asks_while_only_the_store_of_a_typed_note_hangs() {
    for is_anyway in [true, false] {
        let mut cx = TestAppContext::single();
        let library = Arc::new(Library::default());
        let (view, cx) = opened(&library, &mut cx);
        let note = typed_note(cx);
        let (go, of_note) = hang(move |waits| {
            let _ = note.run(&HangingNote(parking_lot::Mutex::new(Some(waits))));
        });
        cx.dispatch_action(crate::Quit);
        after(29, cx);
        assert!(!asks(&view, cx), "the quit asks too early");
        after(2, cx);
        assert!(asks(&view, cx));
        assert_eq!(cx.cx.quits(), 0);
        if is_anyway {
            click("quit-alert-anyway", cx);
            assert_eq!(cx.cx.quits(), 1);
            drop(view);
            let app = cx.cx.clone();
            app.quit();
            assert!(!of_note.is_finished(), "the end waits for the note");
            assert_eq!(texts(&library.disk), [Some("typed".to_owned())]);
            drop(go);
        } else {
            go.send(()).unwrap();
            of_note.join().unwrap();
            after(1, cx);
            assert_eq!(cx.cx.quits(), 1, "the quit waits for no answer");
            assert_eq!(texts(&library.stored), [], "the library has the note");
        }
    }
}

/// The note has no store of its own yet, and no window can ask about the store of the end.
#[test]
fn the_end_of_the_app_leaves_a_typed_note_to_the_next_start_if_the_library_hangs() {
    for hangs in [true, false] {
        let mut cx = TestAppContext::single();
        let library = Arc::new(Library::default());
        let (view, cx) = opened(&library, &mut cx);
        let limit = Duration::from_millis(if hangs { 20 } else { 20_000 });
        cx.update(|_, cx| crate::shared::set_open_stores(OpenStores::with_limit(limit), cx));
        let _note = typed_note(cx);
        let (go, waits) = channel::<()>();
        if hangs {
            *library.hangs.lock() = Some(Box::new(move || {
                let _ = waits.recv_timeout(AT_MOST);
            }));
        }
        cx.dispatch_action(crate::Quit);
        assert_eq!(cx.cx.quits(), 1);
        drop(view);
        let app = cx.cx.clone();
        let began = std::time::Instant::now();
        app.quit();
        assert!(
            began.elapsed() < AT_MOST / 2,
            "the end waits for the library"
        );
        let typed = [Some("typed".to_owned())];
        let (disk, stored) = (texts(&library.disk), texts(&library.stored));
        let (on_disk, in_library): (&[_], &[_]) = if hangs { (&typed, &[]) } else { (&[], &typed) };
        assert_eq!((&disk[..], &stored[..]), (on_disk, in_library));
        drop(go);
    }
}
