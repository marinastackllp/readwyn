use ryn_api::{
    ApiResult, Backend, BookId, Library3dBook, Library3dMaterials, Library3dSettings,
    Library3dSpine, LibraryId, ReaderBook, ReaderSettings,
};
use ryn_library3d::Tier;

use super::screen::PrepareRequest;
use super::state::{self, Visit};
use crate::store_order::StoreOrder;

pub struct Visited {
    pub books: Vec<Library3dBook>,
    pub settings: Library3dSettings,
    pub settings_unread: bool,
    pub visit: Visit,
}

/// If the settings do not read, nothing is stored: a save writes all the settings, so the defaults
/// would replace those of the user.
pub fn load(backend: &dyn Backend, library: &LibraryId, order: &StoreOrder) -> ApiResult<Visited> {
    let books = backend.library_3d_books(library)?;
    order.hold(|| {
        let read = backend.library_3d_settings();
        let settings_unread = read.is_err();
        let mut settings = read.unwrap_or_default();
        let visit = state::visit(books.len(), &settings.library(library));
        settings.set_library(library, visit.stored.clone());
        if !settings_unread {
            backend.set_library_3d_settings(&settings).ok();
        }
        Ok(Visited {
            books,
            settings,
            settings_unread,
            visit,
        })
    })
}

pub fn refresh_reading(
    backend: &dyn Backend,
    library: &LibraryId,
) -> ApiResult<Vec<Library3dBook>> {
    backend.library_3d_books(library)
}

pub fn ask_covers(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<Option<Vec<u8>>> {
    backend.library_3d_cover(library, book)
}

pub fn spines(
    backend: &dyn Backend,
    library: &LibraryId,
    books: &[BookId],
) -> ApiResult<Vec<Option<Library3dSpine>>> {
    backend.library_3d_spines(library, books)
}

pub fn save_settings(backend: &dyn Backend, settings: &Library3dSettings) -> ApiResult<()> {
    backend.set_library_3d_settings(settings)
}

pub fn prepare_reader(
    backend: &dyn Backend,
    request: &PrepareRequest,
) -> ApiResult<Option<(ReaderBook, ReaderSettings)>> {
    if backend.book(&request.library, request.book)?.is_comic() {
        return Ok(None);
    }
    let book = if request.private {
        backend.open_reader_privately(&request.library, request.book)?
    } else {
        backend.open_reader(&request.library, request.book)?
    };
    Ok(Some((book, backend.reader_settings()?)))
}

pub fn materials(backend: &dyn Backend, tier: Tier) -> ApiResult<Library3dMaterials> {
    backend.library_3d_materials(Some(tier.id()))
}

pub fn download_materials(backend: &dyn Backend, tier: Tier) -> ApiResult<()> {
    backend.download_library_3d_materials(tier.id())
}

pub fn stop_materials(backend: &dyn Backend) -> ApiResult<()> {
    backend.stop_library_3d_materials_download()
}

#[cfg(test)]
#[path = "actions_materials_yes_tests.rs"]
mod materials_yes_tests;
#[cfg(test)]
#[path = "actions_settings_unread_tests.rs"]
mod settings_unread_tests;
#[cfg(test)]
#[path = "actions_tests.rs"]
mod tests;
