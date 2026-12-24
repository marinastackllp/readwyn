use parking_lot::Mutex;
use ryn_api::{Level, PartialBackend};

use super::*;
use crate::library3d::Library3dScreen;
use crate::library3d::materials::MaterialsView;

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

    let visited = load(&backend, &library, &StoreOrder::default()).expect("the visit loads");
    let mut screen = Library3dScreen::new(library, Level::Admin, visited.books.len());
    screen.apply_loaded(
        visited.books.len(),
        Tier::Nook,
        None,
        visited.settings,
        visited.settings_unread,
    );

    screen.apply_materials(&Library3dMaterials {
        missing: 25_000_000,
        ..Library3dMaterials::default()
    });
    assert!(matches!(screen.materials, MaterialsView::Ask { .. }));

    assert!(screen.accept_materials().download);
    download_materials(&backend, Tier::Nook).expect("the download starts");
    assert!(
        backend.0.lock().materials,
        "the backend keeps the yes of the user"
    );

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
