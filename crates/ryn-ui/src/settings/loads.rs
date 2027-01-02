use std::sync::atomic::Ordering;

use gpui::{AnyWindowHandle, App, Context};
use ryn_api::{ApiResult, Backend};
use ryn_view::failure::{already_said, not_done};
use ryn_view::open_stores::Touched;
use ryn_view::reader::place::setting_not_saved;
use ryn_view::settings::notices::{OpenTry, Tried};
use ryn_view::store_order::{StoreOrder, StoreTurn};

use super::{SettingsWindow, window};
use crate::background;
use crate::shared::{Change, READ_AGAIN_AFTER, StoreOrders, open_stores, store_orders};
use crate::window::view_stores::{ShowsFailures, ViewStore, store_before_quit};

pub(super) type Load = (
    &'static str,
    fn(&mut SettingsWindow, &mut Context<SettingsWindow>),
);

impl ShowsFailures for SettingsWindow {
    fn failures_given(&self) -> u64 {
        self.state.notices.given() + self.state.service_key.refusals_shown()
    }

    fn own_window(&self, cx: &App) -> Option<AnyWindowHandle> {
        window(cx).map(AnyWindowHandle::from)
    }
}

impl SettingsWindow {
    pub(super) fn load<T: Send + 'static>(
        &mut self,
        (name, start): Load,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let Some(reads) = self.state.begin_load(name, !self.polling) else {
            return;
        };
        let work = move |backend: &dyn Backend| {
            reads.store(true, Ordering::SeqCst);
            work(backend)
        };
        background::run(&self.backend, cx, work, move |view, result, cx| {
            if view.state.end_load(name) {
                start(view, cx);
                return;
            }
            let (value, error) = match result {
                Ok(value) => (Some(value), None),
                Err(error) => (None, Some(error)),
            };
            view.state.set_load_error(name, error);
            if let Some(value) = value {
                done(view, value, cx);
            }
            cx.notify();
        })
        .detach();
    }

    /// For values that a store writes back whole: a reply without the last choice of the user would
    /// put the old value on the screen, and the next choice would store it.
    pub(super) fn load_choices<T: Send + 'static>(
        &mut self,
        load: Load,
        orders: impl FnOnce(&StoreOrders) -> Vec<&StoreOrder>,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let orders = orders(store_orders(cx));
        let reads: Vec<_> = orders.into_iter().map(StoreOrder::begin_read).collect();
        self.load(load, cx, work, move |view, value, cx| {
            if reads.iter().all(|read| read.has_last_choice()) {
                done(view, value, cx);
            } else {
                Self::load_again(load.1, cx);
            }
        });
    }

    fn load_again(start: fn(&mut Self, &mut Context<Self>), cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(READ_AGAIN_AFTER).await;
            let _ = this.update(cx, |view, cx| view.poll_load(start, cx));
        })
        .detach();
    }

    pub(super) fn poll_load(
        &mut self,
        load: fn(&mut Self, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) {
        self.polling = true;
        load(self, cx);
        self.polling = false;
    }

    /// The end of the app does not wait for it: a change that the user makes goes to
    /// [`Self::change`].
    pub(super) fn call<T: Send + 'static>(
        &mut self,
        tried: impl Tried,
        failed: impl FnOnce(&str) -> String + Send + 'static,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        self.call_and_tell(tried, failed, cx, work, done, |_| None);
    }

    /// If Settings closes before the end, the windows get the change of `told`, or the failure.
    pub(super) fn call_and_tell<T: Send + 'static>(
        &mut self,
        tried: impl Tried,
        failed: impl FnOnce(&str) -> String + Send + 'static,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
        told: impl FnOnce(&T) -> Option<Change> + 'static,
    ) {
        let tried = self.begin_try(tried);
        let closed = tried.clone();
        self.run_past_close(
            cx,
            move |backend| Some(work(backend).map_err(not_done(failed))),
            move |view, reply, cx| {
                if let Some(value) = view.take_result(&tried, already_said, reply) {
                    done(view, value, cx);
                }
            },
            move |reply| after_close(&closed, already_said, reply, told),
        );
    }

    /// As [`Self::call_and_tell`] for the start of a job, and a quit waits for its answer.
    pub(super) fn start_job<T: Send + 'static>(
        &mut self,
        tried: impl Tried,
        failed: impl FnOnce(&str) -> String + Send + 'static,
        cx: &mut Context<Self>,
        start: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
        told: impl FnOnce(&T) -> Option<Change> + 'static,
    ) {
        let start = |backend: &dyn Backend| start(backend).map_err(not_done(failed));
        let store = open_stores(cx).begin_change(Touched::default(), start);
        self.run_store(tried, ViewStore::from(store).of_job(), cx, done, told);
    }

    pub(super) fn begin_try(&self, tried: impl Tried) -> OpenTry {
        let tried = tried.at(&self.state.connection);
        self.state.notices.begin(tried)
    }

    pub(crate) fn store_before_quit<T: Send + 'static, I: IntoIterator<Item = Change>>(
        &mut self,
        cx: &mut Context<Self>,
        store: impl Into<ViewStore<T>>,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
        closed: impl FnOnce(T) -> I + 'static,
    ) {
        self.state.message = None;
        cx.notify();
        store_before_quit(
            &self.backend,
            cx,
            store,
            |_| true,
            |view, reply, cx| {
                done(view, reply, cx);
                cx.notify();
            },
            closed,
        );
    }

    pub(super) fn run_past_close<T: Send + 'static, I: IntoIterator<Item = Change>>(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> Option<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
        closed: impl FnOnce(T) -> I + 'static,
    ) {
        self.state.message = None;
        cx.notify();
        background::run_past_close(
            &self.backend,
            cx,
            work,
            |_| true,
            |view, reply, cx| {
                done(view, reply, cx);
                cx.notify();
            },
            closed,
        );
    }

    pub(super) fn change<T: Send + 'static>(
        &mut self,
        tried: impl Tried,
        touched: Touched,
        told: Option<Change>,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let work = |backend: &dyn Backend| work(backend).map_err(setting_not_saved);
        let store = open_stores(cx).begin_change(touched, work);
        self.run_store(tried, store, cx, done, |_| told);
    }

    pub(super) fn change_with_reply<T: Send + 'static, I: IntoIterator<Item = Change>>(
        &mut self,
        touched: Touched,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> T + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
        closed: impl FnOnce(T) -> I + 'static,
    ) {
        let store = open_stores(cx).begin_change(touched, work);
        self.store_before_quit(cx, store, done, closed);
    }

    /// The `store` puts the sentence of what was not done on its error.
    pub(super) fn run_store<T: Send + 'static>(
        &mut self,
        tried: impl Tried,
        store: impl Into<ViewStore<ApiResult<T>>>,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
        told: impl FnOnce(&T) -> Option<Change> + 'static,
    ) {
        let tried = self.begin_try(tried);
        let of_closed = tried.clone();
        let done = move |view: &mut Self, reply, cx: &mut Context<Self>| {
            if let Some(value) = view.take_result(&tried, already_said, reply) {
                done(view, value, cx);
            }
        };
        let closed = move |reply| after_close(&of_closed, already_said, reply, told);
        self.store_before_quit(cx, store, done, closed);
    }

    /// A newer store holds this choice too, so only the newest one shows how it ended.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn store(
        &mut self,
        tried: impl Tried,
        touched: Touched,
        turn: StoreTurn,
        told: Option<Change>,
        cx: &mut Context<Self>,
        store: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
        done: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let (order, last) = (turn.clone(), turn.clone());
        let tried = self.begin_try(tried);
        let closed = tried.clone();
        self.change_with_reply(
            touched,
            cx,
            move |backend| order.store(|| store(backend)).map_err(setting_not_saved),
            move |view, stored, cx| {
                if !turn.is_newest() {
                    tried.replaced();
                    if stored.is_ok() {
                        done(view, cx);
                    }
                } else if view.take_result(&tried, already_said, stored).is_some() {
                    done(view, cx);
                }
            },
            move |stored| {
                if last.is_newest() {
                    after_close(&closed, already_said, stored, |()| told)
                } else {
                    closed.replaced();
                    told.filter(|_| stored.is_ok())
                }
            },
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn save(
        &mut self,
        tried: impl Tried,
        touched: Touched,
        turn: StoreTurn,
        told: Option<Change>,
        cx: &mut Context<Self>,
        store: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
        done: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let saved = turn.clone();
        self.store(tried, touched, turn, told, cx, store, move |view, cx| {
            if saved.is_newest() {
                view.note_applied();
            }
            done(view, cx);
        });
    }

    pub(super) fn take_result<T>(
        &mut self,
        tried: &OpenTry,
        failed: impl FnOnce(&str) -> String,
        result: ApiResult<T>,
    ) -> Option<T> {
        match result.map_err(not_done(failed)) {
            Ok(value) => {
                tried.saved();
                Some(value)
            }
            Err(error) => {
                self.refused(tried, &error.message);
                None
            }
        }
    }

    pub(super) fn refused(&mut self, tried: &OpenTry, error: &str) {
        tried.refused(error);
        self.applied_wait = None;
    }
}

pub(super) fn after_close<T>(
    tried: &OpenTry,
    failed: impl FnOnce(&str) -> String,
    reply: ApiResult<T>,
    told: impl FnOnce(&T) -> Option<Change>,
) -> Option<Change> {
    match reply.map_err(not_done(failed)) {
        Ok(value) => {
            tried.saved();
            told(&value)
        }
        Err(error) => {
            tried.replaced();
            Some(Change::SettingNotStored(error.message))
        }
    }
}

/// For a step after which the library window loads again also if the step failed, as with Settings
/// open.
pub(super) fn after_close_always<T>(
    tried: &OpenTry,
    failed: impl FnOnce(&str) -> String,
    reply: ApiResult<T>,
    change: Change,
) -> Vec<Change> {
    [Some(change), after_close(tried, failed, reply, |_| None)]
        .into_iter()
        .flatten()
        .collect()
}
