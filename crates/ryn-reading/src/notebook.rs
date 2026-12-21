//! The Notebook search in the highlights and notes of a library.

use std::collections::{BTreeMap, HashSet};

use ryn_api::notebook::{check_query, matches_query};
use ryn_api::{ApiResult, BookId, HighlightHits, LibraryId};

use ryn_host::store::store_error;

use crate::ReadingHost;

impl dyn ReadingHost + '_ {
    /// The highlights and notes whose text or note holds `query`, by book in title order.
    pub fn find_highlights(
        &self,
        library: &LibraryId,
        query: &str,
    ) -> ApiResult<Vec<HighlightHits>> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }
        // The query comes from a client, and `matches_query` compares it at each place of
        // each text: the cost of a search is the size of the texts times the length of the
        // query, while the store lock is held. A query over the limit is refused before
        // the lock is taken. `docs/security.md` gives the rule.
        check_query(query)?;
        // A fold keeps the number of characters (`ryn_search::fold`), so a
        // text with fewer characters than the query cannot hold it, and is not compared.
        let query_chars = query.chars().count();
        let holds = |text: &str| text.chars().count() >= query_chars && matches_query(text, query);
        self.with_store(library, |store| {
            let mut found: BTreeMap<BookId, HashSet<String>> = BTreeMap::new();
            for (book, id, text, note) in store.cache().annotation_texts().map_err(store_error)? {
                if holds(&text) || note.as_deref().is_some_and(holds) {
                    found.entry(book).or_default().insert(id);
                }
            }
            let titles = store.cache().sort_titles().map_err(store_error)?;
            let mut hits = Vec::new();
            for (book, ids) in found {
                let detail = self.detail(store, book)?;
                hits.push(HighlightHits {
                    book,
                    title: detail.row.title,
                    authors: detail.row.authors,
                    annotations: detail
                        .annotations
                        .into_iter()
                        .filter(|a| ids.contains(&a.id))
                        .collect(),
                });
            }
            hits.sort_by(|a, b| {
                titles
                    .get(&a.book)
                    .cmp(&titles.get(&b.book))
                    .then(a.book.cmp(&b.book))
            });
            Ok(hits)
        })
    }
}
