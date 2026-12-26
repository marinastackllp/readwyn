//! A call of the [`Backend`] can wait for the disk or for another computer, so no view calls it on
//! the main thread.

use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use gpui::{App, Context, Task, Window};
use ryn_api::Backend;
use ryn_view::open_stores::{OpenStores, StoresAtEnd};

use crate::shared::{Change, open_stores, publish};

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

/// The end of the app waits for `work`. If the view is closed or gone when the reply comes,
/// `closed` gives the change for the windows.
pub fn run_past_close<V: 'static, T: Send + 'static>(
    backend: &Arc<dyn Backend>,
    cx: &mut Context<V>,
    work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    is_open: impl FnOnce(&V) -> bool + 'static,
    done: impl FnOnce(&mut V, T, &mut Context<V>) + 'static,
    closed: impl FnOnce(T) -> Option<Change> + 'static,
) {
    let backend = backend.clone();
    let store = open_stores(cx).begin(work);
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

/// Blocks the main thread at the end of the app until each store ended. If only stores with a limit
/// are open and none of them ends for `limit`, the app goes on. The stores get threads of their
/// own, because calls that wait can hold each thread of the executor.
pub fn end_stores(stores: &OpenStores, backend: &Arc<dyn Backend>, limit: Duration) {
    let (ends, end) = channel();
    let (mut with_limit, mut without_limit) = (0, 0);
    for part in stores.take_at_end().parts() {
        if part.has_limit() {
            with_limit += part.len();
        } else {
            without_limit += part.len();
        }
        let (stores, library, to) = (part.clone(), backend.clone(), ends.clone());
        let started = std::thread::Builder::new()
            .name("stores-at-end".into())
            .spawn(move || run_part(&stores, library.as_ref(), to));
        if started.is_err() {
            run_part(&part, backend.as_ref(), ends.clone());
        }
    }
    while with_limit + without_limit > 0 {
        let ended = if without_limit > 0 {
            end.recv().ok()
        } else {
            end.recv_timeout(limit).ok()
        };
        match ended {
            Some(HasLimit(true)) => with_limit -= 1,
            Some(HasLimit(false)) => without_limit -= 1,
            None => {
                log::warn!("the app ends before each store of the user ended");
                return;
            }
        }
    }
}

struct HasLimit(bool);

/// Its drop counts the stores that a panic left, so that the end does not wait for them.
struct Ends {
    left: usize,
    has_limit: bool,
    to: Sender<HasLimit>,
}

impl Ends {
    fn one(&mut self) {
        self.left -= 1;
        let _ = self.to.send(HasLimit(self.has_limit));
    }
}

impl Drop for Ends {
    fn drop(&mut self) {
        while self.left > 0 {
            self.one();
        }
    }
}

fn run_part(part: &StoresAtEnd, backend: &dyn Backend, to: Sender<HasLimit>) {
    let mut ends = Ends {
        left: part.len(),
        has_limit: part.has_limit(),
        to,
    };
    part.run_each(backend, || ends.one());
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
