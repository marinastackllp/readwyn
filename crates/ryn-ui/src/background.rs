//! The calls of the backend off the main thread. A call of the [`Backend`] can wait for the
//! disk or for another computer, so no view calls it on the main thread. Each window has a
//! short method over [`run`] that shows an error in its own place (the toast of the library
//! window, the foot of a tab of Settings, the footer of the reader).

use std::sync::Arc;

use gpui::{App, Context, Task, Window};
use ryn_api::Backend;

/// Runs `work` on a background thread, then `done` with its result on the main thread. If
/// the view is gone, or if the task is dropped, `done` does not run. `done` asks for the next
/// frame itself.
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

/// [`run`] for a `done` that needs the window, for example to open a sheet.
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

/// Runs `work` on a background thread for a call whose result no view shows, for example the
/// stop of a speech. It runs to its end also if the view closes.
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
