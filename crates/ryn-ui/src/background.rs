//! A call of the [`Backend`] can wait for the disk or for another computer, so no view calls it on
//! the main thread.

use std::sync::Arc;
use std::time::Duration;

use gpui::{App, Context, Task, Window};
use ryn_api::Backend;

pub fn run<V: 'static, T: Send + 'static>(
    backend: &Arc<dyn Backend>,
    cx: &mut Context<V>,
    work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    done: impl FnOnce(&mut V, T, &mut Context<V>) + 'static,
) -> Task<()> {
    let backend = backend.clone();
    cx.spawn(async move |this, cx| {
        let result = cx
            .background_executor()
            .spawn(async move { work(backend.as_ref()) })
            .await;
        let _ = this.update(cx, |view, cx| done(view, result, cx));
    })
}

pub fn run_in<V: 'static, T: Send + 'static>(
    backend: &Arc<dyn Backend>,
    window: &mut Window,
    cx: &mut Context<V>,
    work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    done: impl FnOnce(&mut V, T, &mut Window, &mut Context<V>) + 'static,
) -> Task<()> {
    let backend = backend.clone();
    cx.spawn_in(window, async move |this, cx| {
        let result = cx
            .background_executor()
            .spawn(async move { work(backend.as_ref()) })
            .await;
        let _ = this.update_in(cx, |view, window, cx| done(view, result, window, cx));
    })
}

/// Blocks the main thread: only for an answer that the system takes at once, for example whether a
/// quit may go on.
pub fn wait_for<T: Send + 'static>(
    backend: &Arc<dyn Backend>,
    cx: &App,
    limit: Duration,
    work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
) -> Option<T> {
    let backend = backend.clone();
    let executor = cx.background_executor();
    let result = executor.spawn(async move { work(backend.as_ref()) });
    executor.block_with_timeout(limit, result).ok()
}

pub fn run_app<T: Send + 'static>(
    backend: &Arc<dyn Backend>,
    cx: &App,
    work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    done: impl FnOnce(T, &mut App) + 'static,
) {
    let backend = backend.clone();
    let result = cx
        .background_executor()
        .spawn(async move { work(backend.as_ref()) });
    cx.spawn(async move |cx| {
        let result = result.await;
        let _ = cx.update(|cx| done(result, cx));
    })
    .detach();
}

pub fn send<T: Send + 'static>(
    backend: &Arc<dyn Backend>,
    cx: &App,
    work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
) {
    let backend = backend.clone();
    cx.background_executor()
        .spawn(async move {
            work(backend.as_ref());
        })
        .detach();
}
