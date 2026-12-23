//! A change in the Settings window while the stored settings did not read: the window holds
//! the defaults, and a save writes the whole group, so the change reads the settings again
//! and does not store the defaults.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::{ApiError, Library3dSettings, PartialBackend, ReaderSettings};

use super::*;

/// The settings of this computer. While `away` is true, they do not read.
struct ThisMac {
    library3d: Mutex<Library3dSettings>,
    reader: Mutex<ReaderSettings>,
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

/// The Settings window on `tab`, opened while the settings do not read. They read again
/// after it.
fn opened_while_away(
    cx: &mut gpui::TestAppContext,
    tab: Tab,
) -> (
    Arc<ThisMac>,
    Entity<SettingsWindow>,
    &mut gpui::VisualTestContext,
) {
    let backend = Arc::new(ThisMac {
        library3d: Mutex::new(library3d_of_the_user()),
        reader: Mutex::new(reader_of_the_user()),
        away: AtomicBool::new(true),
    });
    cx.update(|cx| {
        crate::install(cx);
        theme::apply(ryn_api::Appearance::default(), cx);
    });
    let shared: Arc<dyn Backend> = backend.clone();
    let (view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(shared, tab, window, cx));
    vcx.run_until_parked();
    backend.away.store(false, Ordering::SeqCst);
    (backend, view, vcx)
}

#[test]
fn look_speed_over_settings_that_did_not_read_keeps_the_other_3d_settings() {
    let mut cx = gpui::TestAppContext::single();
    let (backend, view, vcx) = opened_while_away(&mut cx, Tab::Library3d);
    view.update(vcx, |v, cx| v.set_look_speed(0.003, cx));
    vcx.run_until_parked();
    assert_eq!(*backend.library3d.lock().unwrap(), library3d_of_the_user());
    // The window now shows the settings of the user, and the next change is stored.
    view.update(vcx, |v, cx| v.set_look_speed(0.003, cx));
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
    // As a press of a radio of "Page colour" does it.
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
