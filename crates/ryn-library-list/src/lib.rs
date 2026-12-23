//! The library list that the core keeps and pages: the scope of a book query, the rows of the last
//! list, the counts of the filters, the smart shelves with their counts, and the pages of the OPDS
//! catalogue.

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

#[derive(Default)]
pub struct LibraryListFields {
    pub known_facets: facets::KnownFacets,
    pub kept_rows: kept_rows::KeptRows,
    pub(crate) known_smart: smart::KnownSmartShelves,
}

pub trait LibraryListHost: Host {
    fn library_list_fields(&self) -> &LibraryListFields;
    fn known_thumbs(&self) -> &ryn_covers::KnownThumbs;
    fn book_genres(&self, library: &LibraryId) -> ApiResult<Arc<HashMap<BookId, Genre>>>;
    fn books_of_chosen_genre(
        &self,
        library: &LibraryId,
        filter: &Filter,
    ) -> ApiResult<Option<Vec<BookId>>>;
}

impl dyn LibraryListHost + '_ {
    pub(crate) fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut ryn_store::Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }

    pub fn book_scope(&self, library: &LibraryId, filter: &Filter) -> ApiResult<BookScope> {
        ryn_api::notebook::check_filter(filter)?;
        let among = self.books_of_chosen_genre(library, filter)?;
        let smart = self.chosen_smart_sql(library, filter)?;
        Ok(BookScope::new(among.as_deref(), smart))
    }
}
