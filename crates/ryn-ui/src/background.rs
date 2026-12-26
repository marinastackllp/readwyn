//! A call of the [`Backend`] can wait for the disk or for another computer, so no view calls it on
//! the main thread.

use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use gpui::{App, Context, Task, Window};
use ryn_api::Backend;
use ryn_view::open_stores::{OpenStore, OpenStores, StoreAtEnd, Wait};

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

/// If the view is closed or gone when the reply comes, `closed` gives the change for the windows.
pub fn run_past_close<V: 'static, T: Send + 'static>(
    backend: &Arc<dyn Backend>,
    cx: &mut Context<V>,
    store: OpenStore<T>,
    is_open: impl FnOnce(&V) -> bool + 'static,
    done: impl FnOnce(&mut V, T, &mut Context<V>) + 'static,
    closed: impl FnOnce(T) -> Option<Change> + 'static,
) {
    let backend = backend.clone();
    cx.spawn(async move |this, cx| {
        let mut reply = cx
            .background_executor()
            .spawn(async move { store.run(backend.as_ref()) })
            .await;
        let _ = this.update(cx, |view, cx| {
            if is_open(view)
                && let Some(reply) = reply.take()
            {
                done(view, reply, cx);
            }
        });
        if let Some(change) = reply.and_then(closed) {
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

pub fn end_stores(stores: &OpenStores, backend: &Arc<dyn Backend>, limit: Duration) {
    let (ends, end) = channel();
    let stores = stores.take_at_end();
    let is_last = |store: &StoreAtEnd| store.wait == Wait::Last;
    let (mut last, others): (Vec<_>, Vec<_>) = stores.each().into_iter().partition(is_last);
    let mut open: Vec<Wait> = Vec::new();
    let start = |stores: Vec<StoreAtEnd>, open: &mut Vec<Wait>| {
        open.extend(stores.iter().map(|store| store.wait));
        for store in stores {
            end_store(store, backend, &ends);
        }
    };
    start(others, &mut open);
    let mut is_silent = false;
    loop {
        // A removal makes an older change of the same books fail.
        let is_over = is_silent && !open.contains(&Wait::ForField);
        if !last.is_empty() && (open.is_empty() || is_over) {
            start(std::mem::take(&mut last), &mut open);
        }
        if open.is_empty() {
            return;
        }
        let ended = end.recv_timeout(limit);
        is_silent = ended.is_err();
        if let Ok(ended) = ended {
            let at = open.iter().position(|wait| *wait == ended);
            at.map(|at| open.swap_remove(at));
        } else {
            let goes_on = stores.go_past_stuck() || !last.is_empty();
            if !goes_on && open.iter().all(|wait| *wait == Wait::Limited) {
                log::warn!("the app ends before each store of the user ended");
                return;
            }
        }
    }
}

fn end_store(store: StoreAtEnd, backend: &Arc<dyn Backend>, to: &Sender<Wait>) {
    let ends = Ends {
        wait: store.wait,
        to: to.clone(),
    };
    let (one, library) = (store.clone(), backend.clone());
    let started = std::thread::Builder::new()
        .name("store-at-end".into())
        .spawn(move || {
            let _ends = ends;
            one.run(library.as_ref());
        });
    if started.is_err() {
        store.run_with_older(backend.as_ref());
    }
}

struct Ends {
    wait: Wait,
    to: Sender<Wait>,
}

impl Drop for Ends {
    fn drop(&mut self) {
        let _ = self.to.send(self.wait);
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
