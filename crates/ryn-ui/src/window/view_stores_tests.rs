use std::time::Duration;

use ryn_api::{Appearance, PartialBackend};
use ryn_view::import::quit::STORES_WAIT;
use ryn_view::open_stores::{OpenStores, Touched};

use super::*;

struct Nothing;

impl PartialBackend for Nothing {}

type Begin = fn(&OpenStores, gpui::BackgroundExecutor) -> OpenStore<ApiResult<()>>;

/// Its refusal comes after the limit.
fn hangs(executor: gpui::BackgroundExecutor) -> ApiResult<()> {
    executor.advance_clock(STORES_WAIT + Duration::from_secs(1));
    executor.run_until_parked();
    Err(ApiError::other("The other computer is offline."))
}

fn quits_while_it_hangs(begin: Begin) -> usize {
    let mut cx = gpui::TestAppContext::single();
    let backend: Arc<dyn Backend> = Arc::new(Nothing);
    cx.update(|cx| {
        crate::install(cx);
        crate::theme::apply(Appearance::default(), cx);
        crate::shared::set_backend(backend.clone(), cx);
    });
    let library = cx.add_window(|window, cx| LibraryWindow::new(backend, window, cx));
    cx.run_until_parked();
    let executor = cx.executor();
    library
        .update(&mut cx, |view, _, cx| {
            let store = begin(&crate::shared::open_stores(cx), executor);
            view.quit_waits_for_view(store.without_reply(), move |view, cx| {
                if store.take_reply().is_some() {
                    view.change_refused(false, cx);
                }
            });
        })
        .unwrap();
    cx.executor().set_block_on_ticks(0..=0);
    cx.update(|cx| cx.dispatch_action(&crate::Quit));
    cx.run_until_parked();
    cx.quits()
}

#[test]
fn a_quit_lets_go_of_a_change_of_a_view_that_hangs_as_the_end_of_the_app_does() {
    let quits = quits_while_it_hangs(|stores, executor| {
        stores.begin_change(Touched::default(), move |_| hangs(executor))
    });
    assert_eq!(quits, 1, "a change with a limit");
    let quits = quits_while_it_hangs(|stores, executor| {
        stores.begin_change_without_limit(Touched::default(), move |_| hangs(executor))
    });
    assert_eq!(quits, 0, "a change without a limit");
}
