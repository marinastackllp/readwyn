use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::Mutex;

use crate::store_order::{StoreOrder, StoreRead};

/// The own options of one e-reader are another value than the defaults: a choice for one of them
/// must not replace the store of another.
#[derive(Debug, Clone, Default)]
pub struct DeviceOptionOrders {
    pub defaults: StoreOrder,
    own: Arc<Mutex<HashMap<String, StoreOrder>>>,
}

impl DeviceOptionOrders {
    pub fn of(&self, key: Option<&str>) -> StoreOrder {
        match key {
            Some(key) => self.own.lock().entry(key.to_owned()).or_default().clone(),
            None => self.defaults.clone(),
        }
    }
}

/// A read of the options that an e-reader has.
#[derive(Debug, Clone)]
pub struct DeviceOptionRead {
    defaults: StoreRead,
    own: Option<StoreRead>,
}

impl DeviceOptionRead {
    pub fn has_last_choice(&self) -> bool {
        self.defaults.has_last_choice() && self.own.as_ref().is_none_or(StoreRead::has_last_choice)
    }
}

impl DeviceOptionOrders {
    /// An e-reader without its own options has the defaults, so its read can miss a choice for them
    /// too.
    pub fn begin_read(&self, key: Option<&str>) -> DeviceOptionRead {
        DeviceOptionRead {
            defaults: self.defaults.begin_read(),
            own: key.map(|key| self.of(Some(key)).begin_read()),
        }
    }
}

#[cfg(test)]
#[path = "option_orders_read_tests.rs"]
mod read_tests;
