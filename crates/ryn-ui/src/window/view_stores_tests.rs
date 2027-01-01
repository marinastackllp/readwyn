use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ryn_api::{Appearance, BookId, LibraryId, PartialBackend};
use ryn_view::open_stores::{OpenStores, Touched};

use super::*;

struct Nothing;

impl PartialBackend for Nothing {}

const LIMIT: Duration = Duration::from_millis(20);

type Store = OpenStore<ApiResult<()>>;
type Hangs = Box<dyn FnOnce(&dyn Backend) -> ApiResult<()> + Send>;
type Begin = fn(&OpenStores, Hangs) -> Store;
type Await = fn(&mut LibraryWindow, Store);

const OF_A_VIEW: Await = |view, store| {
    view.quit_waits_for_view(store.without_reply(), move |view, cx| {
        if store.take_reply().is_some_and(|reply| reply.is_err()) {
            view.change_refused(false, cx);
        }
    });
};

const OF_THE_WINDOW: Await = |view, store| {
    view.quit_waits_for(store, None, |_, _, _| {});
};

const OF_A_JOB: Await = |view, store| {
    OF_THE_WINDOW(view, store);
    view.limit_last_awaited();
};

fn of_the_voice() -> Touched {
    Touched::voice(&LibraryId("home".into()), BookId(1))
}

/// Two quits while the first of `count` stores hangs: how often the app ends, and how many of the
/// other stores ran.
fn quits_while_it_hangs(begin: Begin, awaits: Await, count: usize) -> (usize, usize) {
    let mut cx = gpui::TestAppContext::single();
    let backend: Arc<dyn Backend> = Arc::new(Nothing);
    cx.update(|cx| {
        crate::install(cx);
        crate::theme::apply(Appearance::default(), cx);
        crate::shared::set_backend(backend.clone(), cx);
        crate::shared::set_open_stores(OpenStores::with_limit(LIMIT), cx);
    });
    let library = cx.add_window(|window, cx| LibraryWindow::new(backend, window, cx));
    cx.run_until_parked();
    let executor = cx.executor();
    let stored = Arc::new(AtomicUsize::new(0));
    let begin_all = |view: &mut LibraryWindow, _: &mut Window, cx: &mut Context<LibraryWindow>| {
        let stores = crate::shared::open_stores(cx);
        let hangs = move |_: &dyn Backend| {
            for _ in 0..10 {
                executor.advance_clock(LIMIT);
                executor.run_until_parked();
            }
            Err(ApiError::other("The other computer is offline."))
        };
        awaits(view, begin(&stores, Box::new(hangs)));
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
    cx.executor().set_block_on_ticks(0..=0);
    for _ in 0..2 {
        cx.update(|cx| cx.dispatch_action(&crate::Quit));
    }
    cx.run_until_parked();
    (cx.quits(), stored.load(Ordering::SeqCst))
}

#[test]
fn a_quit_ends_with_a_change_that_hangs_if_the_end_of_the_app_does() {
    let limited: Begin = |stores, work| stores.begin_change(of_the_voice(), work);
    let in_turn: Begin = |stores, work| stores.begin_in_turn(of_the_voice(), work);
    let unlimited: Begin = |stores, work| stores.begin_change_without_limit(of_the_voice(), work);
    for (what, begin, awaits, count, ended) in [
        ("a change", limited, OF_A_VIEW, 1, (1, 0)),
        ("a change behind it", limited, OF_A_VIEW, 2, (1, 1)),
        ("a highlight behind it", in_turn, OF_A_VIEW, 2, (1, 1)),
        (
            "a voice, without a limit (#12)",
            unlimited,
            OF_A_VIEW,
            1,
            (0, 0),
        ),
        ("a newer voice", unlimited, OF_A_VIEW, 2, (1, 1)),
        (
            "a newer voice of an audiobook",
            unlimited,
            OF_THE_WINDOW,
            2,
            (1, 1),
        ),
        ("the start of a job", limited, OF_A_JOB, 1, (1, 0)),
    ] {
        assert_eq!(quits_while_it_hangs(begin, awaits, count), ended, "{what}");
    }
}
