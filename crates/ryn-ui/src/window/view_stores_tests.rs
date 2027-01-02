use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use ryn_api::{Appearance, BookId, LibraryId, PartialBackend, Script};
use ryn_view::open_stores::{OpenStores, Touched};

use super::*;

struct Nothing;

impl PartialBackend for Nothing {}

#[derive(Default)]
struct FullDisk {
    has_space: AtomicBool,
}

impl PartialBackend for FullDisk {
    fn download_script_font(&self, _: Script) -> ApiResult<()> {
        match self.has_space.load(Ordering::Relaxed) {
            true => Ok(()),
            false => Err(ApiError::other("The disk is full.")),
        }
    }
}

const LIMIT: Duration = Duration::from_millis(20);

type Store = OpenStore<ApiResult<()>>;
type Hangs = Box<dyn FnOnce(&dyn Backend) -> ApiResult<()> + Send>;
type Begin = fn(&OpenStores, Hangs) -> Store;
type Await = fn(&mut LibraryWindow, Store);

const OF_A_VIEW: Await = |view, store| {
    view.quit_waits_for_view(store.without_reply(), false, move |view, cx| {
        if store.take_reply().is_some_and(|reply| reply.is_err()) {
            view.change_refused(false, cx);
        }
    });
};

const OF_A_JOB_OF_A_VIEW: Await = |view, store| {
    view.quit_waits_for_view(store.without_reply(), true, |_, _| {});
};

const OF_THE_WINDOW: Await = |view, store| {
    view.quit_waits_for(store, None, |_, _, _| {});
};

const OF_A_JOB: Await = |view, store| {
    view.quit_waits_for(store, None, |view, reply, cx| {
        if reply.is_err() {
            view.change_refused(false, cx);
        }
    });
    view.limit_last_awaited();
};

fn of_the_voice() -> Touched {
    Touched::voice(&LibraryId("home".into()), BookId(1))
}

fn opened(limit: Duration, cx: &mut gpui::TestAppContext) -> gpui::WindowHandle<LibraryWindow> {
    opened_on(Arc::new(Nothing), limit, cx)
}

fn opened_on(
    backend: Arc<dyn Backend>,
    limit: Duration,
    cx: &mut gpui::TestAppContext,
) -> gpui::WindowHandle<LibraryWindow> {
    cx.update(|cx| {
        crate::install(cx);
        crate::theme::apply(Appearance::default(), cx);
        crate::shared::set_backend(backend.clone(), cx);
        crate::shared::set_open_stores(OpenStores::with_limit(limit), cx);
    });
    let library = cx.add_window(|window, cx| LibraryWindow::new(backend, window, cx));
    cx.run_until_parked();
    cx.executor().set_block_on_ticks(0..=0);
    library
}

fn offline() -> ApiResult<()> {
    Err(ApiError::other("The other computer is offline."))
}

fn takes(
    (limits, limit): (u32, Duration),
    reply: ApiResult<()>,
    cx: &gpui::TestAppContext,
) -> Hangs {
    let executor = cx.executor();
    Box::new(move |_| {
        for _ in 0..2 * limits {
            executor.advance_clock(limit / 2);
            executor.run_until_parked();
        }
        reply
    })
}

/// If the quit shows its message before the end of `time`.
fn asks_within(
    time: Duration,
    library: gpui::WindowHandle<LibraryWindow>,
    cx: &gpui::TestAppContext,
) -> Rc<Cell<bool>> {
    let asked = Rc::new(Cell::new(false));
    let seen = asked.clone();
    cx.spawn(|cx| async move {
        for _ in 0..time.as_secs() {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let asks = library.read_with(&cx, |view, _| view.state.quit.saving);
            seen.set(seen.get() || asks.unwrap_or_default());
        }
    })
    .detach();
    asked
}

/// More than the time until the message of the quit.
const LATE: Duration = Duration::from_secs(40);

/// Two quits while the first of `count` stores hangs: how often the app ends, how many of the other
/// stores ran, and if the quit asked the user.
fn quits_while_it_hangs(begin: Begin, awaits: Await, count: usize) -> (usize, usize, bool) {
    let mut cx = gpui::TestAppContext::single();
    let library = opened(LIMIT, &mut cx);
    let hangs = takes((4, LATE), offline(), &cx);
    let stored = Arc::new(AtomicUsize::new(0));
    let begin_all = |view: &mut LibraryWindow, _: &mut Window, cx: &mut Context<LibraryWindow>| {
        let stores = crate::shared::open_stores(cx);
        awaits(view, begin(&stores, hangs));
        for _ in 1..count {
            let stored = stored.clone();
            let ends = move |_: &dyn Backend| {
                stored.fetch_add(1, Ordering::SeqCst);
                Ok(())
            };
            awaits(view, begin(&stores, Box::new(ends)));
        }
    };
    library.update(&mut cx, begin_all).unwrap();
    for _ in 0..2 {
        cx.update(|cx| cx.dispatch_action(&crate::Quit));
    }
    let asked = asks_within(4 * LATE, library, &cx);
    cx.run_until_parked();
    (cx.quits(), stored.load(Ordering::SeqCst), asked.get())
}

#[test]
fn a_quit_asks_about_each_change_that_hangs_and_goes_on_only_without_a_job() {
    let limited: Begin = |stores, work| stores.begin_change(of_the_voice(), work);
    let in_turn: Begin = |stores, work| stores.begin_in_turn(of_the_voice(), work);
    let unlimited: Begin = |stores, work| stores.begin_change_without_limit(of_the_voice(), work);
    for (what, begin, awaits, count, ended) in [
        ("a change", limited, OF_A_VIEW, 1, (0, 0, true)),
        ("a highlight", in_turn, OF_A_VIEW, 1, (0, 0, true)),
        ("a change behind it", limited, OF_A_VIEW, 2, (1, 1, false)),
        (
            "a highlight behind it",
            in_turn,
            OF_A_VIEW,
            2,
            (1, 1, false),
        ),
        (
            "a voice, without a limit",
            unlimited,
            OF_A_VIEW,
            1,
            (0, 0, true),
        ),
        ("a newer voice", unlimited, OF_A_VIEW, 2, (1, 1, false)),
        (
            "a newer voice of an audiobook",
            unlimited,
            OF_THE_WINDOW,
            2,
            (1, 1, false),
        ),
        ("the start of a job", limited, OF_A_JOB, 1, (1, 0, false)),
        (
            "a job of a view",
            limited,
            OF_A_JOB_OF_A_VIEW,
            1,
            (1, 0, false),
        ),
    ] {
        assert_eq!(quits_while_it_hangs(begin, awaits, count), ended, "{what}");
    }
}

/// The real time of the test is nothing beside it.
const LONG: Duration = Duration::from_secs(1_000);

/// A change hangs, then the user makes another one and quits. Gives the number of the half of a
/// limit in which the app ends. Another quit comes at the start of the half `again`.
fn end_of_a_quit(
    awaits_hung: Await,
    (begin, limits, reply): (Begin, u32, ApiResult<()>),
    again: Option<u32>,
) -> Option<u32> {
    let mut cx = gpui::TestAppContext::single();
    let library = opened(LONG, &mut cx);
    let (hangs, other) = (
        takes((4, LONG), offline(), &cx),
        takes((limits, LONG), reply, &cx),
    );
    let store = library.update(&mut cx, |view, _, cx| {
        let store = LIMITED(&crate::shared::open_stores(cx), hangs);
        awaits_hung(view, store.clone());
        store.without_reply()
    });
    let (ended, test) = (Rc::new(Cell::new(None)), cx.clone());
    let seen = ended.clone();
    let user = cx.spawn(|cx| async move {
        let other = |view: &mut LibraryWindow, _: &mut Window, cx: &mut Context<LibraryWindow>| {
            OF_A_VIEW(view, begin(&crate::shared::open_stores(cx), other));
        };
        let _ = cx.update(|cx| library.update(cx, other));
        for half in 0..8 {
            if half == 0 || again == Some(half) {
                let _ = cx.update(|cx| cx.dispatch_action(&crate::Quit));
            }
            cx.background_executor().timer(LONG / 2).await;
            if test.quits() > 0 && seen.get().is_none() {
                seen.set(Some(half));
            }
        }
    });
    store.unwrap().run(&Nothing);
    user.detach();
    ended.get()
}

const LIMITED: Begin = |stores, work| stores.begin_change(Touched::default(), work);
const UNLIMITED: Begin = |stores, work| stores.begin_change_without_limit(of_the_voice(), work);

#[test]
fn a_quit_goes_on_without_a_job_that_hangs_after_a_later_change_ended_and_never_without_a_change() {
    for (awaits, end) in [(OF_A_JOB_OF_A_VIEW, Some(6)), (OF_A_VIEW, None)] {
        assert_eq!(end_of_a_quit(awaits, (UNLIMITED, 3, Ok(())), None), end);
    }
}

#[test]
fn a_quit_after_a_refusal_gives_a_job_that_hangs_its_time_again() {
    let end = end_of_a_quit(OF_A_JOB_OF_A_VIEW, (LIMITED, 0, offline()), Some(5));
    assert_eq!(end, Some(6));
}

struct Player {
    failures: u64,
}

impl ShowsFailures for Player {
    fn failures_given(&self) -> u64 {
        self.failures
    }
}

#[test]
fn only_a_refused_store_stops_a_quit_not_the_work_after_it() {
    for (stored, quits) in [(Ok(()), 1), (offline(), 0)] {
        let mut cx = gpui::TestAppContext::single();
        let library = opened(LIMIT, &mut cx);
        let other = takes((2, LIMIT), Ok(()), &cx);
        let player = cx.new(|_| Player { failures: 0 });
        cx.update(|cx| {
            let stores = crate::shared::open_stores(cx);
            let other = LIMITED(&stores, other);
            let store = LIMITED(&stores, Box::new(move |_| stored));
            let _ = library.update(cx, |view, _, _| OF_A_VIEW(view, other));
            let work = ViewStore::with_work(&store.clone(), Err, move |backend| {
                store.store(backend)?;
                offline()
            });
            player.update(cx, |_, cx| {
                let failed = |player: &mut Player, reply: ApiResult<()>, _: &mut Context<_>| {
                    player.failures += u64::from(reply.is_err());
                };
                store_before_quit(
                    &(Arc::new(Nothing) as _),
                    cx,
                    work,
                    |_| true,
                    failed,
                    |_| None,
                );
            });
        });
        cx.update(|cx| cx.dispatch_action(&crate::Quit));
        cx.run_until_parked();
        let failures = player.read_with(&cx, |player, _| player.failures);
        assert_eq!((cx.quits(), failures), (quits, 1));
    }
}

#[test]
fn a_quit_goes_on_without_the_store_of_a_view_only_if_it_starts_a_job() {
    for (starts_job, limit) in [(true, LIMIT), (true, LATE), (false, LIMIT), (false, LATE)] {
        let mut cx = gpui::TestAppContext::single();
        let library = opened(limit, &mut cx);
        let hangs = takes((4, LATE), offline(), &cx);
        let player = cx.new(|_| Player { failures: 0 });
        player.update(&mut cx, |_, cx| {
            let store = LIMITED(&crate::shared::open_stores(cx), hangs);
            let mut store = ViewStore::from(store);
            if starts_job {
                store = store.of_job();
            }
            let done = |_: &mut Player, _: ApiResult<()>, _: &mut Context<_>| {};
            store_before_quit(
                &(Arc::new(Nothing) as _),
                cx,
                store,
                |_| true,
                done,
                |_| None,
            );
        });
        // The call of the view runs the store then, and the quit does not begin it too.
        cx.spawn(|cx| async move {
            cx.background_executor().timer(LIMIT).await;
            let _ = cx.update(|cx| cx.dispatch_action(&crate::Quit));
        })
        .detach();
        let asked = asks_within(4 * LATE, library, &cx);
        cx.run_until_parked();
        // The change ends at last, and its end ends the quit that waited.
        assert_eq!((asked.get(), cx.quits()), (!starts_job, 1), "{limit:?}");
    }
}

#[test]
fn only_a_second_try_of_a_download_of_a_font_ends_its_failure() {
    let mut cx = gpui::TestAppContext::single();
    let backend = Arc::new(FullDisk::default());
    let library = opened_on(backend.clone(), LONG, &mut cx);
    for (script, has_failure) in [
        (Script::Japanese, true),
        (Script::Korean, true),
        (Script::Japanese, false),
    ] {
        let download = |view: &mut LibraryWindow, _: &mut Window, cx: &mut Context<_>| {
            view.download_script_font(script, cx);
        };
        library.update(&mut cx, download).unwrap();
        cx.run_until_parked();
        let said = library.read_with(&cx, |view, _| view.state.notices.message.clone());
        let said = said.unwrap().unwrap_or_default();
        let shows = said.contains("The download did not start.");
        assert_eq!(shows, has_failure, "{script:?}: {said}");
        backend.has_space.store(true, Ordering::Relaxed);
    }
}
