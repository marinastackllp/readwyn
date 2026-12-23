//! A load that starts after a change of the user while an earlier load of the same list
//! runs: the reply of the earlier load is older than the change.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_api::{ApiError, LibraryInfo, PartialBackend};

use super::*;

/// The e-reader options and the libraries of this computer.
struct ThisMac {
    options: Mutex<DeviceOptions>,
    libraries: Mutex<Vec<LibraryInfo>>,
    /// The loads that read all they show: their reply is on its way to the window.
    read: AtomicUsize,
}

impl PartialBackend for ThisMac {
    fn known_devices(&self) -> ApiResult<Vec<ryn_api::devices::KnownDevice>> {
        Ok(Vec::new())
    }

    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(*self.options.lock().unwrap())
    }

    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        *self.options.lock().unwrap() = options;
        Ok(())
    }

    fn on_device_connect(&self) -> ApiResult<OnDeviceConnect> {
        Ok(OnDeviceConnect::default())
    }

    fn device_backups(&self) -> ApiResult<Vec<ryn_api::DeviceBackup>> {
        self.read.fetch_add(1, Ordering::SeqCst);
        Ok(Vec::new())
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(self.libraries.lock().unwrap().clone())
    }

    fn set_library_order(&self, order: &[LibraryId]) -> ApiResult<()> {
        let place = |l: &LibraryInfo| order.iter().position(|id| *id == l.id);
        self.libraries.lock().unwrap().sort_by_key(place);
        Ok(())
    }

    fn unread_libraries(&self) -> ApiResult<Vec<String>> {
        self.read.fetch_add(1, Ordering::SeqCst);
        Err(ApiError::other("not in this test"))
    }
}

type Opened<'a> = (
    Arc<ThisMac>,
    Entity<SettingsWindow>,
    &'a mut gpui::VisualTestContext,
);

/// Settings on `tab` after its loads.
fn opened(cx: &mut gpui::TestAppContext, tab: Tab) -> Opened<'_> {
    let library = |id: &str| LibraryInfo {
        id: LibraryId(id.into()),
        name: id.into(),
        data_folder: Default::default(),
    };
    let backend = Arc::new(ThisMac {
        options: Mutex::new(DeviceOptions::default()),
        libraries: Mutex::new(vec![library("home"), library("kids"), library("comics")]),
        read: AtomicUsize::new(0),
    });
    cx.update(|cx| {
        crate::install(cx);
        theme::apply(ryn_api::Appearance::default(), cx);
    });
    let shared: Arc<dyn Backend> = backend.clone();
    let (view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(shared, tab, window, cx));
    vcx.run_until_parked();
    (backend, view, vcx)
}

/// Settings on `tab` while the reply of a load of the tab is on its way.
fn with_a_reply_on_its_way(cx: &mut gpui::TestAppContext, tab: Tab) -> Opened<'_> {
    let (backend, view, vcx) = opened(cx, tab);
    let before = backend.read.load(Ordering::SeqCst);
    view.update(vcx, |v, cx| v.load_tab(cx));
    while backend.read.load(Ordering::SeqCst) == before {
        assert!(vcx.executor().tick(), "the load runs");
    }
    (backend, view, vcx)
}

#[test]
fn an_option_that_changes_while_the_e_readers_load_stays() {
    let mut cx = gpui::TestAppContext::single();
    let (backend, view, vcx) = with_a_reply_on_its_way(&mut cx, Tab::Ereaders);
    let old = DeviceOptions::default();
    let changed = DeviceOptions {
        skip_finished_when_reopened: !old.skip_finished_when_reopened,
        ..old
    };
    // The end of the save of `SettingsWindow::set_device_options`.
    PartialBackend::set_device_options(backend.as_ref(), changed).unwrap();
    view.update(vcx, |v, cx| {
        v.state.device_options = changed;
        shared::publish(Change::EreaderOptions, cx);
    });
    vcx.run_until_parked();
    let shown = view.read_with(vcx, |v, _| v.state.device_options);
    assert_eq!(shown, changed);
}

#[test]
fn an_order_that_changes_while_the_libraries_load_stays() {
    let mut cx = gpui::TestAppContext::single();
    let (backend, view, vcx) = with_a_reply_on_its_way(&mut cx, Tab::Libraries);
    // The end of the save of `SettingsWindow::move_library`.
    view.update(vcx, |v, cx| {
        let order = v.state.begin_move_library(2, 0).unwrap();
        PartialBackend::set_library_order(backend.as_ref(), &order).unwrap();
        v.run_reload(state::library_order_set(), cx);
    });
    vcx.run_until_parked();
    let shown: Vec<String> = view.read_with(vcx, |v, _| {
        v.state.libraries.iter().map(|l| l.id.0.clone()).collect()
    });
    assert_eq!(shown, ["comics", "home", "kids"]);
}

/// The window hears its own change, and the activation of a new window asks for its lists:
/// neither loads a list a second time.
#[test]
fn an_opening_and_a_change_load_a_list_once() {
    for (tab, reload) in [
        (Tab::Ereaders, Confirmed::EreaderForgotten.reload()),
        (Tab::Libraries, state::library_order_set()),
    ] {
        let mut cx = gpui::TestAppContext::single();
        let (backend, view, vcx) = opened(&mut cx, tab);
        assert_eq!(backend.read.load(Ordering::SeqCst), 1, "opening {tab:?}");
        view.update(vcx, |v, cx| v.run_reload(reload, cx));
        vcx.run_until_parked();
        assert_eq!(
            backend.read.load(Ordering::SeqCst),
            2,
            "a change of {tab:?}"
        );
    }
}
