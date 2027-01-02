use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::AnyWindowHandle;
use ryn_api::{ApiError, ApiResult};
use ryn_view::open_stores::{OpenStore, StoreAtEnd};

use crate::shared::{Change, publish};
use crate::window::prelude::*;

pub(crate) trait ShowsFailures: Sized + 'static {
    /// Another number after a reply means that the view shows a new failure.
    fn failures_given(&self) -> u64;

    /// `None`: the view is in the library window.
    fn own_window(&self, _: &App) -> Option<AnyWindowHandle> {
        None
    }
}

type Work<T> = Box<dyn FnOnce(&dyn Backend) -> Option<T> + Send>;

/// A store of a view, and the work that follows it. A quit waits only for the store.
pub(crate) struct ViewStore<T> {
    store: StoreAtEnd,
    /// For an end of the store that the main thread sees before the end of `work`.
    reply: Box<dyn Fn() -> Option<T>>,
    /// The failure of the work that follows the store stops no quit.
    may_refuse: Box<dyn Fn() -> bool>,
    /// A quit goes on without the start of a job, but never without a change of the user.
    starts_job: bool,
    work: Work<T>,
}

impl<T: Send + 'static> From<OpenStore<T>> for ViewStore<T> {
    fn from(store: OpenStore<T>) -> Self {
        let (at_end, run) = (store.without_reply(), store.without_reply());
        ViewStore {
            store: at_end,
            reply: Box::new(move || store.take_reply()),
            may_refuse: Box::new(|| true),
            starts_job: false,
            work: Box::new(move |backend| {
                run.run_with_older(backend);
                None
            }),
        }
    }
}

impl<T: 'static> ViewStore<T> {
    /// `work` runs the store first. `refused` gives the reply of `work` for a refused store.
    pub(crate) fn with_work(
        store: &OpenStore<ApiResult<()>>,
        refused: impl Fn(ApiError) -> T + 'static,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
    ) -> Self {
        let (of_reply, of_refusal) = (store.clone(), store.clone());
        ViewStore {
            store: store.without_reply(),
            reply: Box::new(move || of_reply.refusal().map(&refused)),
            may_refuse: Box::new(move || of_refusal.refusal().is_some()),
            starts_job: false,
            work: Box::new(move |backend| Some(work(backend))),
        }
    }

    /// A job that did not start loses nothing of the user.
    pub(crate) fn of_job(self) -> Self {
        ViewStore {
            starts_job: true,
            ..self
        }
    }
}

struct Ended {
    is_refused: bool,
    window: Option<AnyWindowHandle>,
    changes: Vec<Change>,
}

type End<T> = Box<dyn FnOnce(T, &mut App) -> Ended>;

/// The call of the view and the check of a quit both end it: the first one takes `end`.
struct Pending<T> {
    came: RefCell<Option<T>>,
    reply: Box<dyn Fn() -> Option<T>>,
    end: Cell<Option<End<T>>>,
}

impl<T> Pending<T> {
    fn end(&self, cx: &mut App) -> Option<Ended> {
        let reply = self.came.take().or_else(&self.reply)?;
        Some(self.end.take()?(reply, cx))
    }
}

/// A quit waits for the store. The rest is as in [`background::run_past_close`].
pub(crate) fn store_before_quit<
    V: ShowsFailures,
    T: Send + 'static,
    I: IntoIterator<Item = Change>,
>(
    backend: &Arc<dyn Backend>,
    cx: &mut Context<V>,
    store: impl Into<ViewStore<T>>,
    is_open: impl FnOnce(&V) -> bool + 'static,
    done: impl FnOnce(&mut V, T, &mut Context<V>) + 'static,
    closed: impl FnOnce(T) -> I + 'static,
) {
    let ViewStore {
        store,
        reply,
        may_refuse,
        starts_job,
        work,
    } = store.into();
    let view = cx.weak_entity();
    let end: End<T> = Box::new(move |reply, cx| {
        let mut reply = Some(reply);
        let shown = view.update(cx, |view, cx| {
            if !is_open(view) {
                return None;
            }
            let given = view.failures_given();
            done(view, reply.take()?, cx);
            Some((view.failures_given() != given, view.own_window(cx)))
        });
        let (shows_failure, window) = shown.ok().flatten().unwrap_or_default();
        Ended {
            is_refused: shows_failure && may_refuse(),
            window,
            changes: reply.map(closed).into_iter().flatten().collect(),
        }
    });
    let pending = Rc::new(Pending {
        came: RefCell::default(),
        reply,
        end: Cell::new(Some(end)),
    });
    let (awaited, of_quit) = (store.clone(), pending.clone());
    // The store can begin in an update of the library window.
    cx.defer(move |cx| {
        if let Some(library) = crate::library_window(cx) {
            let _ = library.update(cx, |library, _, _| {
                library.quit_waits_for_view(awaited, starts_job, move |library, cx| {
                    if let Some(ended) = of_quit.end(cx) {
                        library.view_store_ended(ended, cx);
                    }
                });
            });
        }
    });
    let backend = backend.clone();
    cx.spawn(async move |_, cx| {
        let came = cx
            .background_executor()
            .spawn(async move { work(backend.as_ref()) })
            .await;
        let _ = cx.update(|cx| {
            pending.came.replace(came);
            if let Some(library) = crate::library_window(cx) {
                let _ = library.update(cx, |library, _, cx| {
                    library.awaited_store_ended(&store, cx);
                });
            }
            let ended = pending.end(cx);
            for change in ended.into_iter().flat_map(|ended| ended.changes) {
                publish(change, cx);
            }
        });
    })
    .detach();
}

impl LibraryWindow {
    fn view_store_ended(&mut self, ended: Ended, cx: &mut Context<Self>) {
        let of_closed = ended.changes.iter().any(Change::is_refusal);
        let of_voice = |change: &Change| matches!(change, Change::VoiceOfSettingsNotStored(..));
        let in_settings = ended.changes.iter().any(of_voice);
        for change in ended.changes {
            publish(change, cx);
        }
        if !ended.is_refused && !of_closed {
            return;
        }
        let shows_refusal = self.shows_refusal_of_quit();
        let stops_quit = self.stop_quit(cx);
        if of_closed && (stops_quit || shows_refusal) {
            self.refusal_comes();
        }
        if !stops_quit {
            return;
        }
        // The message can be in another window than the one where the user quit.
        cx.defer(move |cx| {
            cx.activate(true);
            let settings = in_settings.then(|| crate::settings::window(cx)).flatten();
            let settings = settings.map(AnyWindowHandle::from);
            let library = || crate::library_window(cx).map(AnyWindowHandle::from);
            if let Some(window) = ended.window.or(settings).or_else(library) {
                let _ = window.update(cx, |_, window, _| window.activate_window());
            }
        });
    }
}

#[cfg(test)]
#[path = "view_stores_tests.rs"]
mod tests;
