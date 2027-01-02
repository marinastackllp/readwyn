//! A call of the [`Backend`] can wait for the disk or for another computer, so no view calls it on
//! the main thread.

use std::sync::Arc;
use std::time::Duration;

use gpui::{App, Context, Task, Window};
use ryn_api::Backend;
use ryn_view::open_stores::OpenStores;

use crate::shared::{Change, publish};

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

/// If the view is closed or gone when the reply comes, `closed` gives the changes for the windows.
pub fn run_past_close<V: 'static, T: Send + 'static, I: IntoIterator<Item = Change>>(
    backend: &Arc<dyn Backend>,
    cx: &mut Context<V>,
    store: impl FnOnce(&dyn Backend) -> Option<T> + Send + 'static,
    is_open: impl FnOnce(&V) -> bool + 'static,
    done: impl FnOnce(&mut V, T, &mut Context<V>) + 'static,
    closed: impl FnOnce(T) -> I + 'static,
) {
    let backend = backend.clone();
    cx.spawn(async move |this, cx| {
        let mut reply = cx
            .background_executor()
            .spawn(async move { store(backend.as_ref()) })
            .await;
        let _ = this.update(cx, |view, cx| {
            if is_open(view)
                && let Some(reply) = reply.take()
            {
                done(view, reply, cx);
            }
        });
        for change in reply.map(closed).into_iter().flatten() {
            let _ = cx.update(|cx| publish(change, cx));
        }
    })
    .detach();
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
    wait_or_go_on(backend, cx, limit, work).ok()
}

/// As [`wait_for`], but the work goes on after the limit: the error has its later reply.
pub fn wait_or_go_on<T: Send + 'static, W>(
    backend: &Arc<dyn Backend>,
    cx: &App,
    limit: Duration,
    work: W,
) -> Result<T, impl Future<Output = T> + use<T, W>>
where
    W: FnOnce(&dyn Backend) -> T + Send + 'static,
{
    let backend = backend.clone();
    let executor = cx.background_executor();
    let result = executor.spawn(async move { work(backend.as_ref()) });
    executor.block_with_timeout(limit, result)
}

/// `None`: the work did not end before the limit. The pool can hang at the end of the app, so the
/// work has a thread of its own.
pub fn wait_at_end<T: Send + 'static>(
    backend: &Arc<dyn Backend>,
    limit: Duration,
    work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
) -> Option<T> {
    let (tell, ended) = std::sync::mpsc::channel();
    let work = Arc::new(parking_lot::Mutex::new(Some(work)));
    let (library, of_thread) = (backend.clone(), work.clone());
    let started = std::thread::Builder::new()
        .name("work-at-end".into())
        .spawn(move || {
            let work = of_thread.lock().take();
            let _ = tell.send(work.map(|work| work(library.as_ref())));
        });
    if started.is_err() {
        let work = work.lock().take();
        return work.map(|work| work(backend.as_ref()));
    }
    ended.recv_timeout(limit).ok().flatten()
}

pub fn end_stores(stores: &OpenStores, backend: &Arc<dyn Backend>) {
    for store in stores.begin_end() {
        let (one, library) = (store.clone(), backend.clone());
        let started = std::thread::Builder::new()
            .name("store-at-end".into())
            .spawn(move || one.run(library.as_ref()));
        if started.is_err() {
            store.run_with_older(backend.as_ref());
        }
    }
    if !stores.wait_until_each_ended() {
        log::warn!("the app ends before each store of the user ended");
    }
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

#[cfg(test)]
#[path = "background_end_stores_tests.rs"]
mod end_stores_tests;
