use ryn_view::sync::actions::begin_device_option;
use ryn_view::sync::option_orders::DeviceOptionRead;
use ryn_view::sync::{DeviceOption, SyncLoadRequest};

use crate::settings::device_options_try;
use crate::shared::{Change, READ_AGAIN_AFTER, publish, store_orders};
use crate::window::prelude::*;

impl LibraryWindow {
    pub(crate) fn toggle_device_option(&mut self, option: DeviceOption, cx: &mut Context<Self>) {
        let Some(chosen) = self.state.sync.device_options_request(option) else {
            return;
        };
        let key = chosen.key.as_deref();
        let before = self.state.sync.shown_options().unwrap_or(chosen.options);
        let tried = device_options_try(key, &before, &chosen.options);
        let tried = self.state.notices.begin_try(tried);
        self.state.sync.show_choice(&chosen);
        let is_default = chosen.key.is_none();
        if is_default {
            publish(Change::DefaultOptions(chosen.options), cx);
        }
        cx.notify();
        let orders = store_orders(cx).device_options.clone();
        let store = begin_device_option(&open_stores(cx), &orders, chosen.clone());
        let turn = orders.of(chosen.key.as_deref()).last();
        self.store_try_before_quit(cx, store, move |view, stored, cx| {
            // A newer choice holds this one too, and its store shows how it ended.
            if !turn.is_newest() {
                view.state.notices.replaced(&tried);
                return;
            }
            match stored {
                Ok(options) => {
                    view.state.notices.saved(&tried);
                    if view.state.sync.shown_options() == Some(options) {
                        view.state.sync.apply_device_options(&chosen, options);
                    }
                }
                Err(error) => view.state.notices.refused(&tried, &error.message),
            }
            if is_default {
                publish(Change::EreaderOptions, cx);
            }
            view.load_sync(cx);
        });
    }

    pub(crate) fn begin_options_read(
        &self,
        key: Option<&str>,
        cx: &mut Context<Self>,
    ) -> DeviceOptionRead {
        store_orders(cx).device_options.begin_read(key)
    }

    /// Options without the last choice of the user would put the old value on the screen, and the
    /// next choice would store it. If the read missed a choice, a later read follows.
    pub(crate) fn takes_options(
        &mut self,
        read: &DeviceOptionRead,
        cx: &mut Context<Self>,
    ) -> bool {
        if read.has_last_choice() {
            return true;
        }
        self.state.sync.options_missed_a_choice();
        self.load_options_again(cx);
        false
    }

    pub(crate) fn missed_a_choice(
        &mut self,
        asked: &SyncLoadRequest,
        read: &DeviceOptionRead,
        cx: &mut Context<Self>,
    ) -> bool {
        self.state.sync.is_last_load(asked) && !self.takes_options(read, cx)
    }

    pub(crate) fn load_options(&mut self, cx: &mut Context<Self>) {
        let key = self.state.ereader_options_request();
        let read = self.begin_options_read(key.as_deref(), cx);
        let asked = key.clone();
        self.call(
            None,
            |reason| ryn_text::text!("sync-not-loaded", reason = reason),
            cx,
            move |backend| ryn_view::server::actions::load_ereader_options(backend, key.as_deref()),
            move |view, options, cx| {
                if view.takes_options(&read, cx)
                    && view
                        .state
                        .apply_ereader_options(asked.as_deref(), options)
                        .load_sync
                {
                    view.load_sync(cx);
                }
            },
        );
    }

    /// It does not read while a store is open: the store can hang.
    pub(crate) fn load_options_again(&mut self, cx: &mut Context<Self>) {
        self.desk.options_again = Some(cx.spawn(async move |this, cx| {
            let mut is_storing = true;
            while is_storing {
                cx.background_executor().timer(READ_AGAIN_AFTER).await;
                let look = this.update(cx, |view, cx| {
                    let key = view.state.ereader_options_request();
                    let read = view.begin_options_read(key.as_deref(), cx);
                    if read.has_last_choice() {
                        view.load_options(cx);
                    }
                    !read.has_last_choice()
                });
                let Ok(storing) = look else {
                    return;
                };
                is_storing = storing;
            }
        }));
    }
}
