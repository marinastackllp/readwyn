use parking_lot::Mutex;
use ryn_api::PartialBackend;

use super::*;

#[derive(Default)]
struct Stored {
    defaults: Mutex<Option<DeviceOptions>>,
    of_the_kobo: Mutex<Option<DeviceOptions>>,
}

impl PartialBackend for Stored {
    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        *self.defaults.lock() = Some(options);
        Ok(())
    }

    fn set_device_options_for(&self, _: &str, options: DeviceOptions) -> ApiResult<()> {
        *self.of_the_kobo.lock() = Some(options);
        Ok(())
    }
}

/// The store runs after a newer choice for the defaults in Settings.
fn stored_after_a_choice_in_settings(key: Option<&str>) -> Stored {
    let (stored, settings) = (Stored::default(), DeviceOptionOrders::default());
    let request = DeviceOptionsRequest {
        key: key.map(str::to_owned),
        options: DeviceOptions::default(),
    };
    let store = begin_device_option(&OpenStores::default(), &settings, request);
    let _newer = settings.defaults.next();
    store.run(&stored).unwrap().unwrap();
    stored
}

#[test]
fn a_default_option_does_not_go_over_a_newer_choice_in_settings() {
    let stored = stored_after_a_choice_in_settings(None);
    assert_eq!(*stored.defaults.lock(), None);
}

#[test]
fn an_option_of_one_e_reader_is_stored_beside_a_newer_choice_for_the_defaults() {
    let stored = stored_after_a_choice_in_settings(Some("kobo:1"));
    assert_eq!(*stored.of_the_kobo.lock(), Some(DeviceOptions::default()));
}

#[test]
fn an_option_of_one_e_reader_does_not_replace_the_store_of_another() {
    let (stored, orders) = (Stored::default(), DeviceOptionOrders::default());
    let request = DeviceOptionsRequest {
        key: Some("kobo:1".to_owned()),
        options: DeviceOptions::default(),
    };
    let store = begin_device_option(&OpenStores::default(), &orders, request);
    let _of_another = orders.of(Some("kobo:2")).next();
    store.run(&stored).unwrap().unwrap();
    assert_eq!(*stored.of_the_kobo.lock(), Some(DeviceOptions::default()));
}

#[test]
fn an_option_of_one_e_reader_does_not_go_over_a_newer_one() {
    let (stored, orders) = (Stored::default(), DeviceOptionOrders::default());
    let request = DeviceOptionsRequest {
        key: Some("kobo:1".to_owned()),
        options: DeviceOptions::default(),
    };
    let store = begin_device_option(&OpenStores::default(), &orders, request);
    let _newer = orders.of(Some("kobo:1")).next();
    store.run(&stored).unwrap().unwrap();
    assert_eq!(*stored.of_the_kobo.lock(), None);
}
