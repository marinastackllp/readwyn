//! "Got it" in a visit whose settings did not read, or have not read yet: the defaults of
//! the visit do not go over the settings of the user.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::{ApiError, ApiResult, Library3dBook, PartialBackend};

use super::*;

/// The settings of this computer. While `away` is true, they do not read.
struct ThisMac {
    stored: Mutex<Library3dSettings>,
    away: AtomicBool,
}

impl PartialBackend for ThisMac {
    fn library_3d_books(&self, _library: &LibraryId) -> ApiResult<Vec<Library3dBook>> {
        Ok(Vec::new())
    }

    fn library_3d_settings(&self) -> ApiResult<Library3dSettings> {
        if self.away.load(Ordering::SeqCst) {
            return Err(ApiError::other("settings.json does not read"));
        }
        Ok(self.stored.lock().unwrap().clone())
    }

    fn set_library_3d_settings(&self, settings: &Library3dSettings) -> ApiResult<()> {
        if self.away.load(Ordering::SeqCst) {
            return Err(ApiError::other("settings.json does not read"));
        }
        *self.stored.lock().unwrap() = settings.clone();
        Ok(())
    }
}

fn of_the_user() -> Library3dSettings {
    Library3dSettings {
        look_speed: 0.004,
        controls_shown: true,
        materials: true,
        ..Library3dSettings::default()
    }
}

/// The settings that the visit gives the Settings window, which saves them as a whole.
type Shares = Arc<Mutex<Vec<Library3dSettings>>>;

/// Enters the 3D library of `backend`. The load has not run yet.
fn enter<'a>(
    backend: &Arc<ThisMac>,
    cx: &'a mut gpui::TestAppContext,
) -> (
    Entity<Library3dView>,
    Shares,
    &'a mut gpui::VisualTestContext,
) {
    cx.update(|cx| {
        crate::install(cx);
        theme::apply(ryn_api::Appearance::default(), cx);
    });
    let shared: Arc<dyn Backend> = backend.clone();
    // No window draws the view: a frame would start the renderer.
    let vcx = cx.add_empty_window();
    let shares = Shares::default();
    let seen = shares.clone();
    let view = vcx.update(|window, cx| {
        let library = LibraryId("home".into());
        let view =
            cx.new(|cx| Library3dView::new(shared, library, Level::Admin, 0, None, window, cx));
        cx.subscribe(&view, move |_, event: &Library3dEvent, _| {
            if let Library3dEvent::Settings(settings) = event {
                seen.lock().unwrap().push(settings.clone());
            }
        })
        .detach();
        view
    });
    (view, shares, vcx)
}

#[test]
fn got_it_after_settings_that_did_not_read_keeps_the_settings_of_the_user() {
    let backend = Arc::new(ThisMac {
        stored: Mutex::new(of_the_user()),
        away: AtomicBool::new(true),
    });
    let mut cx = gpui::TestAppContext::single();
    let (view, shares, vcx) = enter(&backend, &mut cx);
    vcx.run_until_parked();
    // The visit goes on with the defaults, so the card of the controls shows.
    assert_eq!(
        view.read_with(vcx, |v, _| v.screen.card().cloned()),
        Some(state::Card::Controls)
    );

    // The file reads again, and the user clicks "Got it".
    backend.away.store(false, Ordering::SeqCst);
    view.update(vcx, |v, cx| v.close_card(cx));
    vcx.run_until_parked();
    assert!(view.read_with(vcx, |v, _| v.screen.card().is_none()));
    assert_eq!(*backend.stored.lock().unwrap(), of_the_user());
    assert_eq!(*shares.lock().unwrap(), []);
}

#[test]
fn got_it_while_the_library_opens_keeps_the_settings_of_the_user() {
    let backend = Arc::new(ThisMac {
        stored: Mutex::new(of_the_user()),
        away: AtomicBool::new(false),
    });
    let mut cx = gpui::TestAppContext::single();
    let (view, shares, vcx) = enter(&backend, &mut cx);
    // The help button, then "Got it", while "Opening your library…" shows.
    view.update(vcx, |v, cx| {
        assert!(v.library.is_none());
        v.show_controls(cx);
        v.close_card(cx);
    });
    vcx.run_until_parked();
    assert!(view.read_with(vcx, |v, _| v.library.is_some()));
    // The visit stores only its state of this library, and shares only what it stored.
    let stored = backend.stored.lock().unwrap().clone();
    let mut expected = of_the_user();
    expected.set_library(
        &LibraryId("home".into()),
        stored.library(&LibraryId("home".into())),
    );
    assert_eq!(stored, expected);
    assert_eq!(*shares.lock().unwrap(), [stored]);
}
