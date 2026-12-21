//! The library list that the core keeps and pages: the scope of a book query, the rows of the
//! last list, the counts of the filters, the smart shelves with their counts, and the pages
//! of the OPDS catalogue.
//!
//! `ryn-core` keeps this state in one field of `Core` ([`LibraryListFields`]), and gives the
//! smart shelves their handles through [`LibraryListHost`]
//! (`crates/ryn-core/src/hosts/library_list.rs`). The calls of `BookCalls` that list the
//! books and count the filters are in `crates/ryn-core/src/calls/book.rs`. `ryn-server` reads
//! the pages of the catalogue through `Core::catalogue_names`, `Core::catalogue_count`, and
//! `Core::catalogue_page`. The grouped list and the page of a series are in `ryn_api::series`.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod catalogue;
pub mod facets;
pub mod kept_rows;
pub mod smart;

use std::collections::HashMap;
use std::sync::Arc;

use ryn_api::{ApiResult, BookId, Filter, Genre, LibraryId};
use ryn_host::Host;
use ryn_store::BookScope;

/// The state of the library list. `Core` holds it as one field.
#[derive(Default)]
pub struct LibraryListFields {
    /// The facets counted from the last list of all books of each library.
    pub known_facets: facets::KnownFacets,
    /// The rows of all books of the last listed library.
    pub kept_rows: kept_rows::KeptRows,
    /// The smart shelves of each library, with their counts.
    pub(crate) known_smart: smart::KnownSmartShelves,
}

/// The handles of this crate beyond [`Host`]: the state of the smart shelves, which `Core`
/// holds, and the calls into the reading stats. `ryn-core` implements it for `Core`.
pub trait LibraryListHost: Host {
    /// The state of the library list, which `Core` holds.
    fn library_list_fields(&self) -> &LibraryListFields;
    /// The cover thumbnails known to exist (`Core::known_thumbs`).
    fn known_thumbs(&self) -> &ryn_covers::KnownThumbs;
    /// The primary genre of each book of `library` (`book_genres` of `ryn-stats`).
    fn book_genres(&self, library: &LibraryId) -> ApiResult<Arc<HashMap<BookId, Genre>>>;
    /// The books of the genre that `filter` chooses, or `None` without a chosen genre
    /// (`books_of_chosen_genre` of `ryn-stats`).
    fn books_of_chosen_genre(
        &self,
        library: &LibraryId,
        filter: &Filter,
    ) -> ApiResult<Option<Vec<BookId>>>;
}

impl dyn LibraryListHost + '_ {
    /// Runs `f` with the store of a library ([`ryn_host::with_store`]).
    pub(crate) fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut ryn_store::Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }

    /// What a query with `filter` needs beyond the filter: the books of its genre and the
    /// condition of its smart shelves.
    pub fn book_scope(&self, library: &LibraryId, filter: &Filter) -> ApiResult<BookScope> {
        // Before the library lock: a text filter of a client over the limit is refused.
        ryn_api::notebook::check_filter(filter)?;
        let among = self.books_of_chosen_genre(library, filter)?;
        let smart = self.chosen_smart_sql(library, filter)?;
        Ok(BookScope::new(among.as_deref(), smart))
    }
}
