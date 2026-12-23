//! The backend calls of the 3D library.

use ryn_api::{
    ApiResult, Backend, BookId, Library3dBook, Library3dMaterials, Library3dSettings,
    Library3dSpine, LibraryId, ReaderBook, ReaderSettings,
};
use ryn_library3d::Tier;

use super::screen::PrepareRequest;
use super::state::{self, Visit};

/// The books and the settings of a visit. The tier of [`Visit`] says the size of the layout
/// that the front end makes from the books.
pub struct Visited {
    pub books: Vec<Library3dBook>,
    pub settings: Library3dSettings,
    /// The stored settings did not read, so `settings` holds the defaults. The front end
    /// gives it to [`super::Library3dScreen::apply_loaded`].
    pub settings_unread: bool,
    pub visit: Visit,
}

/// Reads the books and the settings of a visit, and stores the settings with the state of
/// this library. A visit does not fail because the settings do not read or do not save. If
/// they do not read, the visit uses the defaults and stores nothing: a save writes all the
/// settings, so it would put the defaults over the settings of the user.
pub fn load(backend: &dyn Backend, library: &LibraryId) -> ApiResult<Visited> {
    let books = backend.library_3d_books(library)?;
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
}

/// Reads the books again, for the new markers of a status or of the progress.
pub fn refresh_reading(
    backend: &dyn Backend,
    library: &LibraryId,
) -> ApiResult<Vec<Library3dBook>> {
    backend.library_3d_books(library)
}

/// Reads the image of the cover of `book`. The front end decodes it for its renderer.
pub fn ask_covers(
    backend: &dyn Backend,
    library: &LibraryId,
    book: BookId,
) -> ApiResult<Option<Vec<u8>>> {
    backend.library_3d_cover(library, book)
}

/// Reads the spine image of each of `books`, in the same order. The front end decodes them
/// for its renderer.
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

/// Opens the book of a read at a table, and reads the settings of the reader.
pub fn prepare_reader(
    backend: &dyn Backend,
    request: &PrepareRequest,
) -> ApiResult<(ReaderBook, ReaderSettings)> {
    let book = if request.private {
        backend.open_reader_privately(&request.library, request.book)?
    } else {
        backend.open_reader(&request.library, request.book)?
    };
    Ok((book, backend.reader_settings()?))
}

/// The materials of this computer for the scene of `tier` (`docs/library/3d.md`, "Assets").
pub fn materials(backend: &dyn Backend, tier: Tier) -> ApiResult<Library3dMaterials> {
    backend.library_3d_materials(Some(tier.id()))
}

/// Starts the download of the files of `tier` that this computer does not have.
pub fn download_materials(backend: &dyn Backend, tier: Tier) -> ApiResult<()> {
    backend.download_library_3d_materials(tier.id())
}

/// Stops the download of the materials. The bytes so far stay.
pub fn stop_materials(backend: &dyn Backend) -> ApiResult<()> {
    backend.stop_library_3d_materials_download()
}

/// Releases the book of a read that stopped while the book opened.
pub fn close_reader(backend: &dyn Backend, request: &PrepareRequest) -> ApiResult<()> {
    backend.close_reader(&request.library, request.book)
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
