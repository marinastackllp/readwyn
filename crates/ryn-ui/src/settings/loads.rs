use std::sync::atomic::Ordering;

use gpui::Context;
use ryn_api::{ApiResult, Backend};
use ryn_view::store_order::StoreTurn;

use super::SettingsWindow;
use crate::background;

pub(super) type Load = (
    &'static str,
    fn(&mut SettingsWindow, &mut Context<SettingsWindow>),
);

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

    pub(super) fn poll_load(
        &mut self,
        load: fn(&mut Self, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) {
        self.polling = true;
        load(self, cx);
        self.polling = false;
    }

    pub(super) fn change<T: Send + 'static>(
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

    /// A newer store holds this choice too, so only the newest one shows its error.
    pub(super) fn store(
        &mut self,
        turn: StoreTurn,
        cx: &mut Context<Self>,
        store: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
        done: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let order = turn.clone();
        self.change(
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
        turn: StoreTurn,
        cx: &mut Context<Self>,
        store: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
        done: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let saved = turn.clone();
        self.store(turn, cx, store, move |view, cx| {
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
