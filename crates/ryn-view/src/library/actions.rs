//! The actions of the library.

use ryn_api::{
    ApiResult, Appearance, Backend, BookId, BookRow, Connection, ConversionReport, DeviceOptions,
    Facets, Filter, LibraryId, LibraryInfo, NotebookCounts, ServiceInfo,
};

use crate::library::state::{LibraryBooksRequest, RefreshRequest};
use crate::reader::place::BookClose;

/// The reply of [`reload_libraries`]. `services` keeps its own result: see the function.
pub struct LibrariesReply {
    pub connection: Connection,
    pub libraries: Vec<LibraryInfo>,
    pub services: ApiResult<Vec<ServiceInfo>>,
    pub device_options: DeviceOptions,
}

/// The sync services read the keychain. If it cannot be read (for example with no default
/// keychain), the libraries still show, with the error.
pub fn reload_libraries(backend: &dyn Backend) -> ApiResult<LibrariesReply> {
    Ok(LibrariesReply {
        connection: backend.connection()?,
        libraries: backend.libraries()?,
        services: backend.services(),
        device_options: backend.device_options()?,
    })
}

/// The reply of [`refresh_then`].
pub struct RefreshReply {
    pub rows: Vec<BookRow>,
    pub facets: Facets,
    pub query_facets: Facets,
    pub notebook_counts: Option<NotebookCounts>,
    pub offline: Vec<BookId>,
}

pub fn refresh_then(backend: &dyn Backend, request: &RefreshRequest) -> ApiResult<RefreshReply> {
    let RefreshRequest { library, query, .. } = request;
    // The list first: a list of all books gives the facets too (`Core::list_books`).
    let rows = backend.list_books(library, query)?;
    let facets = backend.facets(library)?;
    let query_facets = if query.filter == Filter::default() {
        facets.clone()
    } else {
        backend.facets_for(library, &query.filter)?
    };
    Ok(RefreshReply {
        rows,
        facets,
        query_facets,
        notebook_counts: backend.notebook_counts(library).ok(),
        offline: backend.offline_books(library).unwrap_or_default(),
    })
}

/// Ends the reading of a book ([`crate::reader::place::finish_close`]), then lists the
/// library again ([`refresh_then`]). The list comes after the writes of the close: it reads
/// the version that the close left, so the facets come with the list (`Core::list_books`)
/// and are not counted again.
pub fn refresh_after_close(
    backend: &dyn Backend,
    close: &BookClose,
    request: &RefreshRequest,
) -> ApiResult<RefreshReply> {
    crate::reader::place::finish_close(backend, close);
    refresh_then(backend, request)
}

/// Gives each book in an older format of `library` its converted EPUB 3.
pub fn convert_library(backend: &dyn Backend, library: &LibraryId) -> ApiResult<ConversionReport> {
    backend.convert_library(library)
}

/// The reply of [`load_library_books`].
pub struct LibraryBooksReply {
    /// Each library, its books, and whether it had books.
    pub counts: Vec<(LibraryId, u32, bool)>,
    /// The number of books available offline in each library, while the app shows another
    /// device.
    pub offline: Vec<(LibraryId, u32)>,
    /// The number of libraries of this Mac, while the app shows another device.
    pub this_mac: Option<usize>,
}

pub fn load_library_books(
    backend: &dyn Backend,
    request: LibraryBooksRequest,
) -> ApiResult<LibraryBooksReply> {
    let LibraryBooksRequest { libraries, remote } = request;
    let mut offline = Vec::new();
    let counts = libraries
        .into_iter()
        .filter_map(|id| {
            if remote {
                let kept = backend.offline_books(&id).map_or(0, |b| b.len() as u32);
                offline.push((id.clone(), kept));
            }
            let stats = backend.library_stats(&id).ok()?;
            Some((id, stats.books, stats.had_books))
        })
        .collect::<Vec<_>>();
    let this_mac = if remote {
        backend.this_mac_libraries().ok().map(|l| l.len())
    } else {
        None
    };
    Ok(LibraryBooksReply {
        counts,
        offline,
        this_mac,
    })
}

pub fn set_appearance(backend: &dyn Backend, appearance: Appearance) -> ApiResult<()> {
    crate::settings::actions::set_appearance(backend, appearance)
}

#[cfg(test)]
#[path = "actions_close_tests.rs"]
mod close_tests;
