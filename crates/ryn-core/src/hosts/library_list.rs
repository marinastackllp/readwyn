//! The glue of `ryn-library-list`: `impl LibraryListHost for Core`, `Core` as its host, and
//! the calls of the catalogue that `ryn-server` makes on `Core`.

use std::collections::HashMap;
use std::sync::Arc;

use ryn_api::{ApiResult, BookId, BookQuery, FacetValue, Filter, Genre, LibraryId};
use ryn_covers::KnownThumbs;
use ryn_library_list::catalogue::{CatalogueNames, CataloguePage};
use ryn_library_list::{LibraryListFields, LibraryListHost};

use crate::Core;

impl LibraryListHost for Core {
    fn library_list_fields(&self) -> &LibraryListFields {
        &self.library_list_fields
    }

    fn known_thumbs(&self) -> &KnownThumbs {
        &self.known_thumbs
    }

    fn book_genres(&self, library: &LibraryId) -> ApiResult<Arc<HashMap<BookId, Genre>>> {
        self.as_stats().book_genres(library)
    }

    fn books_of_chosen_genre(
        &self,
        library: &LibraryId,
        filter: &Filter,
    ) -> ApiResult<Option<Vec<BookId>>> {
        self.as_stats().books_of_chosen_genre(library, filter)
    }
}

impl Core {
    /// `Core` as the host of `ryn-library-list`.
    pub(crate) fn as_library_list(&self) -> &dyn LibraryListHost {
        self
    }

    /// The authors, the series, or the shelves of `library`, each with its number of books.
    pub fn catalogue_names(
        &self,
        library: &LibraryId,
        names: CatalogueNames,
    ) -> ApiResult<Vec<FacetValue>> {
        self.as_library_list().catalogue_names(library, names)
    }

    /// The number of books of `library` that `filter` matches, for the catalogue.
    pub fn catalogue_count(&self, library: &LibraryId, filter: &Filter) -> ApiResult<u32> {
        self.as_library_list().catalogue_count(library, filter)
    }

    /// One page of the books of `library` that `query` matches, for the catalogue.
    pub fn catalogue_page(
        &self,
        library: &LibraryId,
        query: &BookQuery,
        offset: u32,
        limit: u32,
    ) -> ApiResult<CataloguePage> {
        self.as_library_list()
            .catalogue_page(library, query, offset, limit)
    }
}

#[cfg(test)]
#[path = "library_list_kept_rows_tests.rs"]
mod kept_rows_tests;
