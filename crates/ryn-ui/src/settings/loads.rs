use std::sync::atomic::Ordering;

use gpui::Context;
use ryn_api::{ApiResult, Backend};

use super::SettingsWindow;
use crate::background;

pub(super) type Load = (
    &'static str,
    fn(&mut SettingsWindow, &mut Context<SettingsWindow>),
);

impl SettingsWindow {
    pub(super) fn call<T: Send + 'static>(
        &mut self,
        load: Option<Load>,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let mut reads = None;
        if let Some((name, _)) = load {
            reads = self.state.begin_load(name, !self.polling);
            if reads.is_none() {
                return;
            }
        }
        let work = move |backend: &dyn Backend| {
            if let Some(reads) = reads {
                reads.store(true, Ordering::SeqCst);
            }
            work(backend)
        };
        background::run(&self.backend, cx, work, move |view, result, cx| {
            if let Some((name, start)) = load
                && view.state.end_load(name)
            {
                start(view, cx);
                return;
            }
            if let Some(value) = view.take_result(result) {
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
