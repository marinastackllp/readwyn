use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::{ApiError, Library3dSettings, PartialBackend, ReaderSettings};

use super::*;

struct ThisMac {
    library3d: Mutex<Library3dSettings>,
    reader: Mutex<ReaderSettings>,
    ereaders: Mutex<DeviceOptions>,
    away: AtomicBool,
}

impl ThisMac {
    fn readable(&self) -> ApiResult<()> {
        if self.away.load(Ordering::SeqCst) {
            return Err(ApiError::other("settings.json does not read"));
        }
        Ok(())
    }
}

impl PartialBackend for ThisMac {
    fn library_3d_settings(&self) -> ApiResult<Library3dSettings> {
        self.readable()?;
        Ok(self.library3d.lock().unwrap().clone())
    }

    fn set_library_3d_settings(&self, settings: &Library3dSettings) -> ApiResult<()> {
        self.readable()?;
        *self.library3d.lock().unwrap() = settings.clone();
        Ok(())
    }

    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        self.readable()?;
        Ok(*self.reader.lock().unwrap())
    }

    fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()> {
        self.readable()?;
        *self.reader.lock().unwrap() = settings;
        Ok(())
    }

    fn known_devices(&self) -> ApiResult<Vec<ryn_api::devices::KnownDevice>> {
        Err(ApiError::other("the other computer is away"))
    }

    fn device_options(&self) -> ApiResult<DeviceOptions> {
        self.readable()?;
        Ok(*self.ereaders.lock().unwrap())
    }

    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        self.readable()?;
        *self.ereaders.lock().unwrap() = options;
        Ok(())
    }

    fn on_device_connect(&self) -> ApiResult<OnDeviceConnect> {
        self.readable()?;
        Ok(OnDeviceConnect::Stay)
    }
}

fn library3d_of_the_user() -> Library3dSettings {
    Library3dSettings {
        look_speed: 0.004,
        controls_shown: true,
        materials: true,
        ..Library3dSettings::default()
    }
}

fn reader_of_the_user() -> ReaderSettings {
    ReaderSettings {
        always_one_page: true,
        turn_on_side_click: !ReaderSettings::default().turn_on_side_click,
        ..ReaderSettings::default()
    }
}

fn ereaders_of_the_user() -> DeviceOptions {
    let default = DeviceOptions::default();
    DeviceOptions {
        merge: !default.merge,
        skip_finished_when_reopened: !default.skip_finished_when_reopened,
        ..default
    }
}

type Opened<'a> = (
    Arc<ThisMac>,
    Entity<SettingsWindow>,
    &'a mut gpui::VisualTestContext,
);

fn opened(cx: &mut gpui::TestAppContext, tab: Tab, away: bool) -> Opened<'_> {
    let backend = Arc::new(ThisMac {
        library3d: Mutex::new(library3d_of_the_user()),
        reader: Mutex::new(reader_of_the_user()),
        ereaders: Mutex::new(ereaders_of_the_user()),
        away: AtomicBool::new(away),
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

fn opened_while_away(cx: &mut gpui::TestAppContext, tab: Tab) -> Opened<'_> {
    let (backend, view, vcx) = opened(cx, tab, true);
    backend.away.store(false, Ordering::SeqCst);
    (backend, view, vcx)
}

#[test]
fn look_speed_over_settings_that_did_not_read_keeps_the_other_3d_settings() {
    let mut cx = gpui::TestAppContext::single();
    let (backend, view, vcx) = opened_while_away(&mut cx, Tab::Library3d);
    view.update(vcx, |v, cx| v.set_look_speed(0.003, SlidBy::Press, cx));
    vcx.run_until_parked();
    assert_eq!(*backend.library3d.lock().unwrap(), library3d_of_the_user());
    view.update(vcx, |v, cx| v.set_look_speed(0.003, SlidBy::Press, cx));
    vcx.run_until_parked();
    assert_eq!(
        *backend.library3d.lock().unwrap(),
        Library3dSettings {
            look_speed: 0.003,
            ..library3d_of_the_user()
        }
    );
}

#[test]
fn a_reader_setting_over_settings_that_did_not_read_keeps_the_other_ones() {
    let mut cx = gpui::TestAppContext::single();
    let (backend, view, vcx) = opened_while_away(&mut cx, Tab::Reading);
    let sepia = |v: &mut SettingsWindow, cx: &mut Context<SettingsWindow>| {
        let next = ReaderSettings {
            page_theme: Some(ryn_api::PageTheme::Sepia),
            ..v.state.reader
        };
        v.set_reader(next, cx);
    };
    view.update(vcx, sepia);
    vcx.run_until_parked();
    assert_eq!(*backend.reader.lock().unwrap(), reader_of_the_user());
    view.update(vcx, sepia);
    vcx.run_until_parked();
    assert_eq!(
        *backend.reader.lock().unwrap(),
        ReaderSettings {
            page_theme: Some(ryn_api::PageTheme::Sepia),
            ..reader_of_the_user()
        }
    );
}

fn toggle_kepub(v: &mut SettingsWindow, cx: &mut Context<SettingsWindow>) {
    let shown = v.state.device_options;
    let next = DeviceOptions {
        convert_to_kepub: !shown.convert_to_kepub,
        ..shown
    };
    v.set_device_options(next, cx);
}

#[test]
fn the_e_reader_options_of_this_computer_show_and_save_without_the_list_of_e_readers() {
    let mut cx = gpui::TestAppContext::single();
    let (backend, view, vcx) = opened(&mut cx, Tab::Ereaders, false);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.device_options, ereaders_of_the_user());
        assert_eq!(v.state.on_connect, OnDeviceConnect::Stay);
        let not_loaded = "The settings did not load. the other computer is away";
        assert_eq!(v.state.error(), Some(not_loaded));
    });
    view.update(vcx, toggle_kepub);
    vcx.run_until_parked();
    let user = ereaders_of_the_user();
    let changed = DeviceOptions {
        convert_to_kepub: !user.convert_to_kepub,
        ..user
    };
    assert_eq!(*backend.ereaders.lock().unwrap(), changed);
}

#[test]
fn an_e_reader_option_over_options_that_did_not_read_keeps_the_other_ones() {
    let mut cx = gpui::TestAppContext::single();
    let (backend, view, vcx) = opened_while_away(&mut cx, Tab::Ereaders);
    view.update(vcx, toggle_kepub);
    vcx.run_until_parked();
    let user = ereaders_of_the_user();
    assert_eq!(*backend.ereaders.lock().unwrap(), user);
    view.update(vcx, toggle_kepub);
    vcx.run_until_parked();
    let changed = DeviceOptions {
        convert_to_kepub: !user.convert_to_kepub,
        ..user
    };
    assert_eq!(*backend.ereaders.lock().unwrap(), changed);
}
