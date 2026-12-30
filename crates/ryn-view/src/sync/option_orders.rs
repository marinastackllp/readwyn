use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::Mutex;

use crate::store_order::StoreOrder;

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
