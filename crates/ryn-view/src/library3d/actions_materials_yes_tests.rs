//! The yes to the download of the materials of the 3D library
//! (`Library3dSettings::materials`) stays stored when the visit saves its settings after
//! "Download", for example at "Got it" on the card of the controls.

use parking_lot::Mutex;
use ryn_api::{Level, PartialBackend};

use super::*;
use crate::library3d::Library3dScreen;
use crate::library3d::materials::MaterialsView;

/// The settings of the 3D library of this Mac, kept as the core keeps them in
/// `settings.json`: `download_library_3d_materials` stores the yes
/// (`Library3dCalls::download_library_3d_materials`: "It sets
/// [`Library3dSettings::materials`]").
#[derive(Default)]
struct ThisMac(Mutex<Library3dSettings>);

impl PartialBackend for ThisMac {
    fn library_3d_books(&self, _library: &LibraryId) -> ApiResult<Vec<Library3dBook>> {
        Ok(Vec::new())
    }

    fn library_3d_settings(&self) -> ApiResult<Library3dSettings> {
        Ok(self.0.lock().clone())
    }

    fn set_library_3d_settings(&self, settings: &Library3dSettings) -> ApiResult<()> {
        *self.0.lock() = settings.clone();
        Ok(())
    }

    fn download_library_3d_materials(&self, _tier: &str) -> ApiResult<()> {
        self.0.lock().materials = true;
        Ok(())
    }
}

#[test]
fn a_save_of_the_settings_after_download_keeps_the_yes_to_the_materials() {
    let backend = ThisMac::default();
    let library = LibraryId("home".to_owned());

    // The first visit of the 3D library: `Library3dView` loads the books and the settings
    // (`actions::load`) and gives them to its screen (`apply_loaded`).
    let visited = load(&backend, &library).expect("the visit loads");
    let mut screen = Library3dScreen::new(library, Level::Admin, visited.books.len());
    screen.apply_loaded(
        visited.books.len(),
        Tier::Nook,
        None,
        visited.settings,
        visited.settings_unread,
    );

    // The tier needs files that this computer does not have: the question shows.
    screen.apply_materials(&Library3dMaterials {
        missing: 25_000_000,
        ..Library3dMaterials::default()
    });
    assert!(matches!(screen.materials, MaterialsView::Ask { .. }));

    // "Download": `Library3dView::accept_materials` → `materials_step` →
    // `actions::download_materials`. The backend stores the yes.
    assert!(screen.accept_materials().download);
    download_materials(&backend, Tier::Nook).expect("the download starts");
    assert!(
        backend.0.lock().materials,
        "the backend keeps the yes of the user"
    );

    // "Got it" on the card of the controls: `Library3dView::close_card` →
    // `save_settings` with the settings of the screen.
    let closed = screen.close_card().expect("the card of the controls shows");
    assert!(closed.save_settings);
    save_settings(&backend, &screen.settings).expect("the settings save");

    assert!(
        backend.0.lock().materials,
        "\"Got it\" wrote the settings that the visit read before \"Download\" over \
         settings.json, so the yes to the download of the 3D materials is lost, and the next \
         tier that needs files asks again"
    );
}
