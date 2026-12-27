use ryn_api::BookEntry;
use ryn_api::server::download_size_label;
use ryn_text::{join_sentences, text};

use super::EntryState;
use crate::format::grouped;
use crate::state::ViewState;

/// The bar of the selected books.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionBar {
    pub count: usize,
    pub words: String,
    /// `None`: no selected book is left to download.
    pub download: Option<String>,
}

/// The question of "Download all…".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadQuestion {
    pub title: String,
    pub line: String,
    pub download: String,
}

fn size_of(books: &[&BookEntry]) -> String {
    download_size_label(books.iter().map(|book| book.epub.size).sum())
}

/// The bar and the head count the books in each frame, so nothing here clones an entry.
impl ViewState {
    fn can_download(&self, book: &BookEntry) -> bool {
        self.entry_state(&book.id).can_download()
    }

    pub fn selected_entries(&self) -> impl Iterator<Item = &BookEntry> {
        let sources = &self.book_sources;
        sources
            .shown_entries()
            .filter(|entry| sources.selection.contains(&entry.id))
    }

    pub fn selected_to_download(&self) -> impl Iterator<Item = &BookEntry> {
        self.selected_entries()
            .filter(|book| self.can_download(book))
    }

    pub fn source_selection_bar(&self) -> Option<SelectionBar> {
        let selected: Vec<&BookEntry> = self.selected_entries().collect();
        let count = selected.len();
        if count == 0 {
            return None;
        }
        let words = text!(
            "book-sources-selected",
            shown = grouped(count as u64),
            count = count
        );
        let books: Vec<&BookEntry> = self.selected_to_download().collect();
        let size = size_of(&books);
        let owned =
            |entry: &&BookEntry| matches!(self.entry_state(&entry.id), EntryState::Owned(_));
        let (words, download) = if books.is_empty() {
            let words = if selected.iter().all(owned) {
                text!(
                    "book-sources-selected-owned",
                    selected = words,
                    count = count,
                    library = self.window_library_name()
                )
            } else {
                text!("book-sources-selected-nothing", selected = words)
            };
            (words, None)
        } else if books.len() == count {
            (
                words,
                Some(text!("book-sources-download-size", size = size)),
            )
        } else {
            let some = text!(
                "book-sources-download-some",
                shown = grouped(books.len() as u64),
                count = books.len(),
                size = size
            );
            (words, Some(some))
        };
        Some(SelectionBar {
            count,
            words,
            download,
        })
    }

    /// "Download all…". `None`: no book is left to download.
    pub fn download_shown_label(&self) -> Option<String> {
        let count = self.shown_to_download().count();
        (count > 0).then(|| {
            if self.book_sources.genre.is_none() {
                text!("book-sources-download-all").to_owned()
            } else {
                text!(
                    "book-sources-download-genre",
                    shown = grouped(count as u64),
                    count = count
                )
            }
        })
    }

    pub fn shown_to_download(&self) -> impl Iterator<Item = &BookEntry> {
        self.book_sources
            .shown_entries()
            .filter(|book| self.can_download(book))
    }

    pub fn download_question(&self) -> Option<DownloadQuestion> {
        let books: Vec<&BookEntry> = self.shown_to_download().collect();
        let count = books.len();
        if count == 0 {
            return None;
        }
        let shown = grouped(count as u64);
        let size = text!(
            "book-sources-ask-size",
            count = count,
            size = size_of(&books),
            library = self.window_library_name()
        );
        let owned = self.book_sources.owned_count();
        let owned = (owned > 0).then(|| {
            text!(
                "book-sources-ask-owned",
                shown = grouped(owned as u64),
                count = owned
            )
        });
        Some(DownloadQuestion {
            title: text!(
                "book-sources-ask-title",
                shown = shown.as_str(),
                count = count
            ),
            line: join_sentences([Some(size), owned].into_iter().flatten()),
            download: text!("book-sources-ask-download", shown = shown, count = count),
        })
    }
}

#[cfg(test)]
#[path = "selection_tests.rs"]
mod tests;
