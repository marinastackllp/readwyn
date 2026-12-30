use ryn_view::sync::DeviceOption;
use ryn_view::sync::actions::begin_device_option;

use crate::shared::{Change, publish, store_orders};
use crate::window::prelude::*;

impl LibraryWindow {
    pub(crate) fn toggle_device_option(&mut self, option: DeviceOption, cx: &mut Context<Self>) {
        let Some(chosen) = self.state.sync.device_options_request(option) else {
            return;
        };
        self.state.sync.show_choice(&chosen);
        let is_default = chosen.key.is_none();
        if is_default {
            publish(Change::DefaultOptions(chosen.options), cx);
        }
        cx.notify();
        let orders = store_orders(cx).device_options.clone();
        let store = begin_device_option(&open_stores(cx), &orders, chosen.clone());
        let order = orders.of(chosen.key.as_deref());
        self.store_result(None, cx, store, move |view, stored, cx| {
            // A newer choice holds this one too, and its store shows how it ended.
            if order.is_storing() {
                return;
            }
            match stored {
                Ok(options) if view.state.sync.shown_options() == Some(options) => {
                    view.state.sync.apply_device_options(&chosen, options);
                }
                Ok(_) => {}
                Err(error) if order.last_store_failed() => view.state.notices.error(error.message),
                Err(_) => {}
            }
            if is_default {
                publish(Change::EreaderOptions, cx);
            }
            view.load_sync(cx);
        });
    }
}
