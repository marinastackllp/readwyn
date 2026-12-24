use std::collections::{BTreeMap, HashSet};

use ryn_api::notebook::{check_query, matches_query};
use ryn_api::{ApiResult, BookId, HighlightHits, LibraryId};

use ryn_host::store::store_error;

use crate::ReadingHost;

impl dyn ReadingHost + '_ {
    pub fn find_highlights(
        &self,
        library: &LibraryId,
        query: &str,
    ) -> ApiResult<Vec<HighlightHits>> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }
        check_query(query)?;
        let query_chars = ryn_search::query_chars(query).len();
        // The composed form of a text can have more characters than the text, but never more than
        // its bytes.
        let holds = |text: &str| text.len() >= query_chars && matches_query(text, query);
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
