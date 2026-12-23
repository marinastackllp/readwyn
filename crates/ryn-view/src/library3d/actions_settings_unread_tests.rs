//! A visit whose settings do not read uses the defaults and never stores them: the settings
//! of the user stay in `settings.json`.

use std::sync::atomic::{AtomicUsize, Ordering};

use parking_lot::Mutex;
use ryn_api::{ApiError, Level, PartialBackend};

use super::*;
use crate::library3d::Library3dScreen;

/// The settings of this computer. The first `fails` reads of them give an error.
struct ThisMac {
    stored: Mutex<Library3dSettings>,
    fails: AtomicUsize,
}

impl PartialBackend for ThisMac {
    fn library_3d_books(&self, _library: &LibraryId) -> ApiResult<Vec<Library3dBook>> {
        Ok(Vec::new())
    }

    fn library_3d_settings(&self) -> ApiResult<Library3dSettings> {
        let fails = self.fails.load(Ordering::SeqCst);
        if fails > 0 {
            self.fails.store(fails - 1, Ordering::SeqCst);
            return Err(ApiError::other("settings.json does not read"));
        }
        Ok(self.stored.lock().clone())
    }

    fn set_library_3d_settings(&self, settings: &Library3dSettings) -> ApiResult<()> {
        *self.stored.lock() = settings.clone();
        Ok(())
    }
}

/// The settings of a user: a look speed, the yes to the materials, the controls seen, and
/// the space "Hall" of another library.
fn of_the_user() -> Library3dSettings {
    let mut settings = Library3dSettings {
        look_speed: 0.004,
        controls_shown: true,
        materials: true,
        ..Library3dSettings::default()
    };
    settings.set_library(
        &LibraryId("other".to_owned()),
        ryn_api::Library3dState {
            chosen: Some(Tier::Hall.id().to_owned()),
            ..ryn_api::Library3dState::default()
        },
    );
    settings
}

#[test]
fn a_visit_whose_settings_do_not_read_once_keeps_the_settings_of_the_user() {
    let backend = ThisMac {
        stored: Mutex::new(of_the_user()),
        fails: AtomicUsize::new(1),
    };
    let visited = load(&backend, &LibraryId("home".to_owned())).expect("the visit loads");
    assert_eq!(visited.settings.look_speed, ryn_api::DEFAULT_LOOK_SPEED);
    assert_eq!(*backend.stored.lock(), of_the_user());
}

#[test]
fn a_visit_shares_and_saves_its_settings_only_if_they_are_the_stored_ones() {
    let library = LibraryId("home".to_owned());
    let mut screen = Library3dScreen::new(library, Level::Admin, 3);
    screen.apply_loaded(3, Tier::Nook, None, Library3dSettings::default(), true);
    assert_eq!(screen.settings_to_share(), None);
    assert!(
        !screen
            .close_card()
            .expect("the controls show")
            .save_settings
    );

    // A change in Settings › 3D library gives the stored settings to the visit.
    let mut stored = of_the_user();
    stored.controls_shown = false;
    screen.take_settings(stored.clone());
    assert_eq!(screen.settings_to_share(), Some(stored));
    screen.show_controls();
    assert!(
        screen
            .close_card()
            .expect("the controls show")
            .save_settings
    );
}
