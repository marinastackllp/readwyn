use ryn_api::{Accent, PartialBackend, Scheme};

use super::*;

/// A backend that answers only `appearance`, with the value that it holds.
struct Stored(Option<Appearance>);

impl PartialBackend for Stored {
    fn appearance(&self) -> ApiResult<Appearance> {
        self.0
            .ok_or_else(|| ryn_api::ApiError::invalid("No appearance."))
    }
}

#[test]
fn the_stored_appearance_comes_from_the_backend() {
    let dark = Appearance {
        scheme: Scheme::Dark,
        accent: Accent::Mint,
        ..Appearance::default()
    };
    assert_eq!(stored_appearance(&Stored(Some(dark))), dark);
}

/// A backend that keeps the files that "Reset…" asked for.
#[derive(Default)]
struct Resets(parking_lot::Mutex<Vec<ryn_api::DamagedFile>>);

impl PartialBackend for Resets {
    fn reset_damaged_file(&self, file: ryn_api::DamagedFile) -> ApiResult<()> {
        self.0.lock().push(file);
        Ok(())
    }
}

#[test]
fn a_confirmed_reset_resets_its_file() {
    let backend = Resets::default();
    let file = ryn_api::DamagedFile::FolderAccess;
    assert_eq!(
        confirmed(&backend, &ConfirmCall::ResetDamagedFile(file)),
        Ok(Confirmed::FileReset(file))
    );
    assert_eq!(*backend.0.lock(), vec![file]);
}

#[test]
fn a_failed_read_gives_the_default_appearance() {
    assert_eq!(stored_appearance(&Stored(None)), Appearance::default());
}

/// A backend that answers only `reader_fonts`, with the fonts that it holds.
struct Fonts(Vec<AddedFont>);

impl PartialBackend for Fonts {
    fn reader_fonts(&self) -> ApiResult<Vec<AddedFont>> {
        Ok(self.0.clone())
    }
}

#[test]
fn the_added_fonts_come_from_the_backend() {
    let font = AddedFont {
        id: 7,
        family: "Garamond".to_owned(),
        faces: vec![vec![1, 2, 3]],
    };
    assert_eq!(
        load_reader_fonts(&Fonts(vec![font.clone()])),
        Ok(vec![font])
    );
}

/// A backend that answers only `services`, with the services that it holds.
struct Services(Vec<ServiceInfo>);

impl PartialBackend for Services {
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(self.0.clone())
    }
}

/// Settings › Reading services loads only the services, not the libraries with their
/// figures (`SettingsReadingServices.dc.html`).
#[test]
fn reading_services_loads_only_the_services() {
    let goodreads = ServiceInfo {
        id: "goodreads".to_owned(),
        name: "Goodreads".to_owned(),
        connected: true,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::Configured,
    };
    assert_eq!(
        load_services(&Services(vec![goodreads.clone()])),
        Ok(vec![goodreads])
    );
}
