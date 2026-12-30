use std::sync::Mutex;

use gpui::{Modifiers, VisualTestContext};
use ryn_api::{ApiError, Library3dSettings, PartialBackend, ReaderMargins, ReaderSettings};

use super::*;

#[derive(Default)]
struct ThisMac {
    is_full: Mutex<bool>,
    asked: Mutex<usize>,
    reader: Mutex<ReaderSettings>,
    library3d: Mutex<Library3dSettings>,
}

impl ThisMac {
    fn store<T: Clone>(&self, place: &Mutex<T>, value: &T) -> ApiResult<()> {
        *self.asked.lock().unwrap() += 1;
        if *self.is_full.lock().unwrap() {
            return Err(ApiError::other("The disk is full."));
        }
        *place.lock().unwrap() = value.clone();
        Ok(())
    }
}

impl PartialBackend for ThisMac {
    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        Ok(*self.reader.lock().unwrap())
    }

    fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()> {
        self.store(&self.reader, &settings)
    }

    fn library_3d_settings(&self) -> ApiResult<Library3dSettings> {
        Ok(self.library3d.lock().unwrap().clone())
    }

    fn set_library_3d_settings(&self, settings: &Library3dSettings) -> ApiResult<()> {
        self.store(&self.library3d, settings)
    }
}

fn opened(
    cx: &mut gpui::TestAppContext,
    tab: Tab,
) -> (Arc<ThisMac>, Entity<SettingsWindow>, &mut VisualTestContext) {
    let backend = Arc::new(ThisMac::default());
    let shared: Arc<dyn Backend> = backend.clone();
    cx.update(|cx| {
        crate::install(cx);
        theme::apply(Appearance::default(), cx);
    });
    let (view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(shared, tab, window, cx));
    vcx.run_until_parked();
    (backend, view, vcx)
}

/// It presses the slider near its end, drags in the same stop, and lets go.
fn press_end(slider: Slider, view: &Entity<SettingsWindow>, vcx: &mut VisualTestContext) {
    let bounds = view.read_with(vcx, |v, _| v.slider_bounds.borrow()[&slider]);
    let at = gpui::point(bounds.right() - px(1.), bounds.center().y);
    vcx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    vcx.run_until_parked();
    for _ in 0..3 {
        vcx.simulate_mouse_move(at, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
    }
    vcx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    vcx.run_until_parked();
}

fn stores_after_a_full_disk(tab: Tab, slider: Slider) -> Arc<ThisMac> {
    let mut cx = gpui::TestAppContext::single();
    let (backend, view, vcx) = opened(&mut cx, tab);
    *backend.is_full.lock().unwrap() = true;
    press_end(slider, &view, vcx);
    let message = view.read_with(vcx, |v, _| v.state.message.clone());
    assert_eq!(message.as_deref(), Some("The disk is full."));
    let asked = || *backend.asked.lock().unwrap();
    assert_eq!(asked(), 1, "a drag in one stop does not try again");

    *backend.is_full.lock().unwrap() = false;
    press_end(slider, &view, vcx);
    assert_eq!(asked(), 2, "the same place is stored");
    press_end(slider, &view, vcx);
    assert_eq!(asked(), 2, "a stored place is not stored again");
    backend
}

#[test]
fn the_margins_that_a_full_disk_refused_are_stored_at_the_next_press() {
    let backend = stores_after_a_full_disk(Tab::Reading, Slider::Margins);
    let stored = backend.reader.lock().unwrap().margins;
    assert_eq!(Some(&stored), ReaderMargins::ALL.last());
}

#[test]
fn the_look_speed_that_a_full_disk_refused_is_stored_at_the_next_press() {
    let backend = stores_after_a_full_disk(Tab::Library3d, Slider::LookSpeed);
    let stored = backend.library3d.lock().unwrap().look_speed;
    assert!(stored > Library3dSettings::default().look_speed);
}
