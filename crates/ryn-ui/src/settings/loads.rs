use std::sync::atomic::Ordering;
use std::time::Duration;

use gpui::Context;
use ryn_api::{ApiResult, Backend};
use ryn_view::open_stores::{OpenStore, Touched};
use ryn_view::store_order::{StoreOrder, StoreTurn};

use super::SettingsWindow;
use crate::background;
use crate::shared::{StoreOrders, open_stores, store_orders};

pub(super) type Load = (
    &'static str,
    fn(&mut SettingsWindow, &mut Context<SettingsWindow>),
);

pub(super) const AGAIN_AFTER: Duration = Duration::from_millis(500);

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
                Err(error) => (None, Some(error.message)),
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
            cx.background_executor().timer(AGAIN_AFTER).await;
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
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        self.state.message = None;
        cx.notify();
        background::run(&self.backend, cx, work, move |view, result, cx| {
            if let Some(value) = view.take_result(result) {
                done(view, value, cx);
            }
            cx.notify();
        })
        .detach();
    }

    pub(super) fn change<T: Send + 'static>(
        &mut self,
        touched: Touched,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let store = open_stores(cx).begin_change(touched, work);
        self.run_store(store, cx, done);
    }

    pub(super) fn run_store<T: Send + 'static>(
        &mut self,
        store: OpenStore<ApiResult<T>>,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        self.call(
            cx,
            move |backend| store.run(backend).transpose(),
            move |view, reply, cx| {
                if let Some(value) = reply {
                    done(view, value, cx);
                }
            },
        );
    }

    /// A newer store holds this choice too, so only the newest one shows its error.
    pub(super) fn store(
        &mut self,
        touched: Touched,
        turn: StoreTurn,
        cx: &mut Context<Self>,
        store: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
        done: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let order = turn.clone();
        self.change(
            touched,
            cx,
            move |backend| Ok(order.store(|| store(backend))),
            move |view, stored, cx| {
                if stored.is_err() && !turn.is_newest() {
                    return;
                }
                if view.take_result(stored).is_some() {
                    done(view, cx);
                }
            },
        );
    }

    pub(super) fn save(
        &mut self,
        touched: Touched,
        turn: StoreTurn,
        cx: &mut Context<Self>,
        store: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
        done: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let saved = turn.clone();
        self.store(touched, turn, cx, store, move |view, cx| {
            if saved.is_newest() {
                view.note_applied();
            }
            done(view, cx);
        });
    }

    pub(super) fn take_result<T>(&mut self, result: ApiResult<T>) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                self.state.message = Some(error.message);
                None
            }
        }
    }
}
