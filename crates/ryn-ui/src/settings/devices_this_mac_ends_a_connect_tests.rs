use std::sync::{Arc, Mutex};

use ryn_api::{ApiError, PartialBackend};

use super::*;

#[derive(Default)]
struct Devices {
    calls: Mutex<Vec<String>>,
    refuses: bool,
}

impl Devices {
    fn called(&self, call: &str) {
        self.calls.lock().unwrap().push(call.to_owned());
    }
}

impl PartialBackend for Devices {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }

    fn connect_to(&self, address: &str) -> ApiResult<Connection> {
        self.called(address);
        if self.refuses {
            return Err(ApiError::invalid("no address"));
        }
        Ok(Connection::this_mac("This Mac"))
    }

    fn use_this_mac(&self) -> ApiResult<Connection> {
        self.called("this Mac");
        Ok(Connection::this_mac("This Mac"))
    }
}

#[test]
fn this_mac_ends_a_connect_that_still_runs() {
    for refuses in [false, true] {
        let mut cx = gpui::TestAppContext::single();
        cx.update(|cx| {
            crate::install(cx);
            theme::apply(ryn_api::Appearance::default(), cx);
        });
        let backend = Arc::new(Devices {
            refuses,
            ..Devices::default()
        });
        let shared: Arc<dyn Backend> = backend.clone();
        let (view, vcx) = cx.add_window_view(move |window, cx| {
            SettingsWindow::new(shared, Tab::Devices, window, cx)
        });
        vcx.run_until_parked();
        view.update(vcx, |v, cx| {
            v.type_address("192.168.1.2:7313", cx);
            v.connect_to_address(cx);
            v.choose_this_mac(cx);
        });
        vcx.run_until_parked();
        assert_eq!(
            *backend.calls.lock().unwrap(),
            ["192.168.1.2:7313", "this Mac"]
        );
        view.update(vcx, |v, cx| {
            v.state.choosing_another = true;
            v.choose_this_mac(cx);
        });
        vcx.run_until_parked();
        assert_eq!(backend.calls.lock().unwrap().len(), 2, "no connect runs");
    }
}
