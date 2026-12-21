//! The pages of the OPDS catalogue of the server (`docs/engine/server.md`, "Reader apps"). A
//! reader app reads a feed one page at a time, so a page reads only the books that it
//! shows, also in a library of 60,000 books.

use ryn_api::{ApiResult, BookDetail, BookQuery, LibraryId};

use ryn_covers as covers;
use ryn_host::store::store_error;

use crate::LibraryListHost;

#[derive(Debug, Clone, PartialEq)]
pub struct CataloguePage {
    /// The books that the query matches, on every page.
    pub total: u32,
    /// The books of the page, in the order of the query. Each has its grid thumbnail in
    /// `row.thumb_path`.
    pub books: Vec<BookDetail>,
}

/// A list of names that the catalogue shows, each with its number of books.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogueNames {
    Authors,
    Series,
    Shelves,
}

impl dyn LibraryListHost + '_ {
    /// The authors, the series, or the shelves of `library`, in byte order, each with
    /// its number of books.
    pub fn catalogue_names(
        &self,
        library: &LibraryId,
        names: CatalogueNames,
    ) -> ApiResult<Vec<ryn_api::FacetValue>> {
        let kind = match names {
            CatalogueNames::Authors => "authors",
            CatalogueNames::Series => "series",
            CatalogueNames::Shelves => "shelves",
        };
        self.with_store(library, |store| {
            store.cache().names(kind).map_err(store_error)
        })
    }

    pub fn catalogue_count(&self, library: &LibraryId, filter: &ryn_api::Filter) -> ApiResult<u32> {
        ryn_api::notebook::check_filter(filter)?;
        let query = BookQuery {
            filter: filter.clone(),
            ..BookQuery::default()
        };
        self.with_store(library, |store| {
            let (_, total) = store
                .cache()
                .list_books_page(&query, 0, 0, store.blobs())
                .map_err(store_error)?;
            Ok(total)
        })
    }

    pub fn catalogue_page(
        &self,
        library: &LibraryId,
        query: &BookQuery,
        offset: u32,
        limit: u32,
    ) -> ApiResult<CataloguePage> {
        ryn_api::notebook::check_filter(&query.filter)?;
        let (total, mut books) = self.with_store(library, |store| {
            let (rows, total) = store
                .cache()
                .list_books_page(query, offset, limit, store.blobs())
                .map_err(store_error)?;
            let mut books = Vec::with_capacity(rows.len());
            for row in rows {
                // A book removed between the two reads leaves the page.
                if let Some(detail) = store
                    .cache()
                    .book(row.id, store.blobs())
                    .map_err(store_error)?
                {
                    books.push(detail);
                }
            }
            Ok((total, books))
        })?;
        // Outside the store lock: the first page after an import makes the thumbnails.
        let mut rows: Vec<_> = books.iter().map(|b| b.row.clone()).collect();
        covers::add_thumbnails(
            &self.paths().cover_thumbs(library, covers::GRID),
            &mut rows,
            self.known_thumbs(),
        );
        for (book, row) in books.iter_mut().zip(rows) {
            book.row.thumb_path = row.thumb_path;
        }
        Ok(CataloguePage { total, books })
    }
}
