use std::collections::HashMap;

use ryn_api::{
    ApiResult, Backend, BookId, BookRow, Connection, ConversionReport, DeviceOptions, Facets,
    Filter, LibraryId, LibraryInfo, NotebookCounts, ReadingStatus, ServiceInfo,
};

use crate::library::QueueFound;
use crate::library::state::{LibraryBooksRequest, RefreshRequest};
use crate::reader::place::BookClose;

pub struct LibrariesReply {
    pub connection: Connection,
    pub libraries: Vec<LibraryInfo>,
    pub services: ApiResult<Vec<ServiceInfo>>,
    pub device_options: ApiResult<DeviceOptions>,
}

/// The sync services read the keychain, and the device options read the settings file. If one
/// cannot be read, the libraries still show, with the error.
/// The inner error is the reason why the connection does not read.
pub fn reload_libraries(backend: &dyn Backend) -> ApiResult<Result<LibrariesReply, String>> {
    let connection = match backend.connection() {
        Ok(connection) => connection,
        Err(error) => return Ok(Err(error.message)),
    };
    Ok(Ok(LibrariesReply {
        connection,
        libraries: backend.libraries()?,
        services: backend.services(),
        device_options: backend.device_options(),
    }))
}

/// The caller reads the connection first: a flush that ends between the two reads leaves no old
/// count.
pub fn read_queue(backend: &dyn Backend, connection: &Connection) -> Option<QueueFound> {
    Some(QueueFound {
        changes: backend.pending_changes().ok()?,
        away: connection.is_unreachable(),
    })
}

pub struct RefreshReply {
    pub rows: Vec<BookRow>,
    pub facets: Facets,
    pub query_facets: Facets,
    pub notebook_counts: Option<NotebookCounts>,
    pub offline: Vec<BookId>,
    pub tab_books: Option<TabBooks>,
}

pub type TabBooks = HashMap<BookId, Option<ReadingStatus>>;

fn tab_books(
    backend: &dyn Backend,
    request: &RefreshRequest,
    rows: &[BookRow],
) -> ApiResult<TabBooks> {
    let statuses = |rows: &[BookRow]| {
        ryn_api::book_rows(rows)
            .map(|row| (row.id, row.status))
            .collect()
    };
    if request.query.filter.status.is_none() {
        return Ok(statuses(rows));
    }
    let mut query = request.query.clone();
    query.filter.status = None;
    Ok(statuses(&backend.list_books(&request.library, &query)?))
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
    let tab_books = request
        .counts_tab_books
        .then(|| tab_books(backend, request, &rows))
        .transpose()?;
    Ok(RefreshReply {
        tab_books,
        rows,
        facets,
        query_facets,
        notebook_counts: backend.notebook_counts(library).ok(),
        offline: backend.offline_books(library).unwrap_or_default(),
    })
}

/// The list comes after the writes of the close. A write changes the version of the library, and
/// then the facets are counted again.
pub fn refresh_after_close(
    backend: &dyn Backend,
    close: &BookClose,
    request: &RefreshRequest,
) -> ApiResult<RefreshReply> {
    crate::reader::place::finish_close(backend, close);
    refresh_then(backend, request)
}

pub fn convert_library(backend: &dyn Backend, library: &LibraryId) -> ApiResult<ConversionReport> {
    backend.convert_library(library)
}

pub struct LibraryBooksReply {
    pub counts: Vec<(LibraryId, u32, bool)>,
    pub offline: Vec<(LibraryId, u32)>,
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

#[cfg(test)]
#[path = "actions_close_tests.rs"]
mod close_tests;

#[cfg(test)]
#[path = "actions_unread_settings_tests.rs"]
mod unread_settings_tests;
