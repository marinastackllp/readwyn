use std::sync::atomic::{AtomicUsize, Ordering};

use parking_lot::Mutex;
use ryn_api::{ApiError, Level, PartialBackend};

use super::*;
use crate::library3d::Library3dScreen;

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
    let visited = load(
        &backend,
        &LibraryId("home".to_owned()),
        &StoreOrder::default(),
    )
    .expect("the visit loads");
    assert_eq!(visited.settings.look_speed, ryn_api::DEFAULT_LOOK_SPEED);
    assert_eq!(*backend.stored.lock(), of_the_user());
}

#[test]
fn a_visit_stores_the_space_that_it_shows_beside_the_settings_of_the_user() {
    let backend = ThisMac {
        stored: Mutex::new(of_the_user()),
        fails: AtomicUsize::new(0),
    };
    let home = LibraryId("home".to_owned());
    let visited = load(&backend, &home, &StoreOrder::default()).expect("the visit loads");
    let stored = backend.stored.lock().clone();
    assert_eq!(stored, visited.settings);
    assert_eq!(stored.library(&home).shown.as_deref(), Some("nook"));
    assert_eq!(stored.look_speed, 0.004);
    let other = LibraryId("other".to_owned());
    assert_eq!(stored.library(&other).chosen.as_deref(), Some("hall"));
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
