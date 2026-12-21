//! The view state of the merge sheet (`EpubMerge.dc.html`) and the split sheet
//! (`EpubSplit.dc.html`): what each sheet shows, and the request that its button sends.
//! The backend makes the books (`Backend::merge_books`, `Backend::split_book`).

use std::collections::HashSet;
use std::path::PathBuf;

use ryn_api::{
    BookId, BookRow, LibraryId, MergeRequest, SeriesRef, SplitOutline, SplitPart, SplitRequest,
};

use crate::state::grouped;
use ryn_text::text;

/// A count of books: "3 books".
fn books(count: usize) -> String {
    text!(
        "omnibus-books",
        count = count,
        shown = grouped(count as u64)
    )
}

/// A count of pages: "312 pages".
fn pages(count: u64) -> String {
    text!("omnibus-pages", count = count, shown = grouped(count))
}

pub mod actions;
pub mod state;

pub use state::OpenSplitRequest;

#[derive(Debug, Clone, PartialEq)]
pub struct MergeBook {
    pub id: BookId,
    pub title: String,
    pub line: String,
    pub cover: Option<PathBuf>,
}

impl MergeBook {
    pub fn of(row: &BookRow, pages: Option<u32>) -> MergeBook {
        let mut parts = vec![ryn_text::join_list(&row.authors), "EPUB".to_owned()];
        if let Some(pages) = pages {
            parts.push(self::pages(u64::from(pages)));
        }
        MergeBook {
            id: row.id,
            title: row.title.clone(),
            line: parts
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
            cover: crate::covers::picture(row).cloned(),
        }
    }
}

/// The cover of the merged book: [`MergeCover::First`] by default. "Change cover" offers
/// the cover of each book and "No cover".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeCover {
    /// The cover of the first book, also after a change of the order.
    First,
    Book(BookId),
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeText {
    Title,
    Series,
    Number,
}

/// The form of the merge sheet. The books come in the order of the library, and "Move up"
/// and "Move down" change it ([`MergeForm::move_book`]). The first values: the title and
/// the authors of `ryn_api::merge_defaults`, no series, [`MergeCover::First`], "Start each
/// book with its cover" (`cover_pages`) on, and "Remove the merged books" (`remove_books`)
/// off.
#[derive(Debug, Clone, PartialEq)]
pub struct MergeForm {
    /// The library of the books. "Merge" goes to it: book IDs belong to one library.
    pub library: LibraryId,
    pub books: Vec<MergeBook>,
    /// The rows of the books, in the order of the sheet, for the default title.
    rows: Vec<BookRow>,
    pub title: String,
    /// The user typed the title: a new order keeps it.
    pub title_edited: bool,
    pub authors: Vec<String>,
    pub series: String,
    pub number: String,
    pub cover: MergeCover,
    pub cover_pages: bool,
    pub remove_books: bool,
    pages: Vec<Option<u32>>,
}

impl MergeForm {
    pub fn new(library: LibraryId, rows: Vec<BookRow>, pages: Vec<Option<u32>>) -> MergeForm {
        let defaults = ryn_api::merge_defaults(&rows);
        let books = rows
            .iter()
            .zip(pages.iter().chain(std::iter::repeat(&None)))
            .map(|(r, p)| MergeBook::of(r, *p))
            .collect();
        MergeForm {
            library,
            books,
            title: defaults.title,
            title_edited: false,
            authors: defaults.authors,
            series: String::new(),
            number: String::new(),
            cover: MergeCover::First,
            cover_pages: true,
            remove_books: false,
            pages,
            rows,
        }
    }

    pub fn heading(&self) -> String {
        let count = books(self.books.len());
        let authors = ryn_api::merge_defaults(&self.rows).authors;
        match authors.len() {
            0 => count,
            1 | 2 => format!("{count} · {}", ryn_text::join_list(&authors)),
            n => text!(
                "omnibus-heading-many-authors",
                books = count,
                first = authors[0].as_str(),
                second = authors[1].as_str(),
                others = n - 2
            ),
        }
    }

    /// Takes the typed text of a text field. A typed title stays after a new order.
    pub fn set_text(&mut self, text: MergeText, value: String) {
        match text {
            MergeText::Title => {
                self.title = value;
                self.title_edited = true;
            }
            MergeText::Series => self.series = value,
            MergeText::Number => self.number = value,
        }
    }

    /// Adds a typed author, without the spaces around it. A name that is empty, or that
    /// the list has in any case, adds nothing.
    pub fn add_author(&mut self, typed: &str) {
        let name = typed.trim().to_owned();
        if !name.is_empty()
            && !self
                .authors
                .iter()
                .any(|a| a.to_lowercase() == name.to_lowercase())
        {
            self.authors.push(name);
        }
    }

    /// Takes the author at `index` out of the list, if the list has it.
    pub fn remove_author(&mut self, index: usize) {
        if index < self.authors.len() {
            self.authors.remove(index);
        }
    }

    pub fn move_book(&mut self, index: usize, up: bool) {
        let other = if up {
            index.checked_sub(1)
        } else {
            Some(index + 1).filter(|i| *i < self.books.len())
        };
        let Some(other) = other else { return };
        if index >= self.books.len() {
            return;
        }
        self.books.swap(index, other);
        self.rows.swap(index, other);
        self.pages.swap(index, other);
        if !self.title_edited {
            self.title = ryn_api::merge_defaults(&self.rows).title;
        }
    }

    pub fn cover_book(&self) -> Option<&MergeBook> {
        match self.cover {
            MergeCover::First => self.books.first(),
            MergeCover::Book(id) => self.books.iter().find(|b| b.id == id),
            MergeCover::None => None,
        }
    }

    pub fn cover_line(&self) -> String {
        match self.cover_book() {
            Some(book) => cover_of(&book.title),
            None => text!("omnibus-no-cover").to_owned(),
        }
    }

    pub fn remove_line(&self) -> String {
        let n = self.books.len();
        if self.remove_books {
            text!("omnibus-remove-books-on", count = n)
        } else {
            text!("omnibus-remove-books-off", count = n)
        }
    }

    pub fn summary(&self) -> String {
        if self.pages.iter().all(Option::is_some) && !self.pages.is_empty() {
            let pages: u64 = self.pages.iter().flatten().map(|p| u64::from(*p)).sum();
            text!("omnibus-summary-pages", pages = self::pages(pages))
        } else {
            text!("omnibus-summary").to_owned()
        }
    }

    pub fn merge_label(&self) -> String {
        text!("omnibus-merge", books = books(self.books.len()))
    }

    /// The request of "Merge". A series without a number gets the number 1.
    pub fn request(&self) -> Result<MergeRequest, String> {
        let title = self.title.trim();
        if title.is_empty() {
            return Err(text!("omnibus-title-needed").to_owned());
        }
        let series = self.series.trim();
        let series = if series.is_empty() {
            None
        } else {
            let number = self.number.trim();
            let index = if number.is_empty() {
                1.0
            } else {
                number
                    .parse::<f64>()
                    .ok()
                    .filter(|n| n.is_finite() && *n >= 0.0)
                    .ok_or_else(|| text!("omnibus-number-invalid").to_owned())?
            };
            Some(SeriesRef {
                name: series.to_owned(),
                index,
            })
        };
        Ok(MergeRequest {
            books: self.books.iter().map(|b| b.id).collect(),
            title: title.to_owned(),
            authors: self.authors.clone(),
            series,
            cover: self.cover_book().map(|b| b.id),
            cover_pages: self.cover_pages,
            remove_books: self.remove_books,
        })
    }
}

/// The cover of a book of the merge, in the cover line and in its menu: "The cover of
/// Klara and the Sun".
pub fn cover_of(title: &str) -> String {
    text!("omnibus-cover-of", title = title)
}

/// The second line of "Merge into one book…" in the "…" menu of the selection bar.
/// `merges` tells if the selection can merge; `count` is the number of selected books.
/// With fewer than two books, the line asks for two or more.
pub fn merge_line(merges: bool, count: usize) -> String {
    if merges {
        text!("omnibus-merge-line", books = books(count))
    } else if count < 2 {
        text!("omnibus-merge-needs-two").to_owned()
    } else {
        text!("omnibus-merge-needs-epub").to_owned()
    }
}

pub fn merged_message(count: usize, title: &str) -> String {
    text!("omnibus-merged", books = books(count), title = title.trim())
}

#[derive(Debug, Clone, PartialEq)]
pub struct SplitRow {
    pub entry: usize,
    pub label: String,
    pub depth: u32,
    pub checked: bool,
    pub splittable: bool,
    pub has_children: bool,
    pub expanded: bool,
    pub count: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SplitForm {
    /// The library of the book. "Split" goes to it: book IDs belong to one library.
    pub library: LibraryId,
    pub book: BookId,
    pub heading: String,
    pub source_title: String,
    pub outline: SplitOutline,
    pub checked: Vec<bool>,
    pub titles: Vec<String>,
    pub expanded: HashSet<usize>,
    pub remove_book: bool,
}

/// The entry at `entry` has entries under it: the next entry is deeper.
fn has_entries_under(outline: &SplitOutline, entry: usize) -> bool {
    outline
        .entries
        .get(entry)
        .zip(outline.entries.get(entry + 1))
        .is_some_and(|(e, next)| next.depth > e.depth)
}

impl SplitForm {
    /// The sheet for a book. The sheet checks the top-level entries that can start a
    /// book, have entries under them, and are no front page (the cover, the title page,
    /// or the dedication), if the book has two or more of them at different places. Else
    /// no entry is checked, and "Split" stays off until the user checks one
    /// (`EpubSplitNone.dc.html`): one entry alone is not checked, because a new book from
    /// one entry is the rest of the book, not a split. The title of each new book is the
    /// label of its entry until the user types one. "Remove the source book" is off.
    pub fn new(
        library: LibraryId,
        book: BookId,
        title: &str,
        authors: &[String],
        outline: SplitOutline,
    ) -> SplitForm {
        let n = outline.entries.len();
        let mut form = SplitForm {
            library,
            book,
            heading: if authors.is_empty() {
                title.to_owned()
            } else {
                format!("{title} · {}", ryn_text::join_list(authors))
            },
            source_title: title.to_owned(),
            titles: outline.entries.iter().map(|e| e.label.clone()).collect(),
            checked: vec![false; n],
            expanded: HashSet::new(),
            remove_book: false,
            outline,
        };
        let mut places = HashSet::new();
        let top: Vec<usize> = form
            .outline
            .entries
            .iter()
            .enumerate()
            .filter(|(i, e)| {
                e.depth == 0
                    && e.splittable
                    && !e.front_page
                    && has_entries_under(&form.outline, *i)
                    && places.insert(e.words_before)
            })
            .map(|(i, _)| i)
            .collect();
        if top.len() >= 2 {
            for i in top {
                form.checked[i] = true;
            }
        }
        form
    }

    fn has_children(&self, entry: usize) -> bool {
        has_entries_under(&self.outline, entry)
    }

    pub fn checked_entries(&self) -> Vec<usize> {
        let mut entries: Vec<usize> = (0..self.checked.len())
            .filter(|&i| self.checked[i])
            .collect();
        entries.sort_by_key(|&i| (self.outline.entries[i].words_before, i));
        entries
    }

    /// The rows of the table of contents, as a tree in the order of the table. An entry with
    /// children has a disclosure button, and its children hide until the user opens it. A
    /// checked entry shows its number among the checked entries and the pages of its new
    /// book (`omnibus-split-count`): its words ([`SplitOutline::words_of`]) as pages
    /// ([`SplitOutline::pages`]).
    pub fn rows(&self) -> Vec<SplitRow> {
        let checked = self.checked_entries();
        let mut rows = Vec::new();
        // The depth under which the rows hide: a closed entry hides its children.
        let mut hide_below: Option<u32> = None;
        for (i, e) in self.outline.entries.iter().enumerate() {
            if let Some(depth) = hide_below {
                if e.depth > depth {
                    continue;
                }
                hide_below = None;
            }
            let has_children = self.has_children(i);
            let expanded = self.expanded.contains(&i);
            if has_children && !expanded {
                hide_below = Some(e.depth);
            }
            let count = self.checked[i].then(|| {
                let number = checked.iter().position(|&c| c == i).unwrap_or(0) + 1;
                let pages = self.outline.pages(self.outline.words_of(i, &checked));
                text!(
                    "omnibus-split-count",
                    number = number,
                    pages = self::pages(pages)
                )
            });
            rows.push(SplitRow {
                entry: i,
                label: e.label.clone(),
                depth: e.depth,
                checked: self.checked[i],
                splittable: e.splittable,
                has_children,
                expanded,
                count,
            });
        }
        rows
    }

    /// Checks or unchecks an entry. The user can check each entry that can start a book,
    /// also a front page and an entry without entries under it. An entry that cannot start
    /// a book stays off.
    pub fn toggle(&mut self, entry: usize) {
        if self
            .outline
            .entries
            .get(entry)
            .is_some_and(|e| e.splittable)
        {
            self.checked[entry] = !self.checked[entry];
        }
    }

    pub fn toggle_expanded(&mut self, entry: usize) {
        if !self.expanded.remove(&entry) {
            self.expanded.insert(entry);
        }
    }

    /// The line under the table if text comes before the first checked entry, which goes
    /// into no new book: with the one top-level entry before it (`omnibus-before-entry`),
    /// with no top-level entry before it (`omnibus-before-text`), or with several
    /// (`omnibus-before-entries`).
    pub fn before_line(&self) -> Option<String> {
        let first = *self.checked_entries().first()?;
        let start = self.outline.entries[first].words_before;
        if start == 0 {
            return None;
        }
        let before: Vec<&str> = self
            .outline
            .entries
            .iter()
            .filter(|e| e.depth == 0 && e.words_before < start)
            .map(|e| e.label.as_str())
            .collect();
        Some(match before.as_slice() {
            [one] => text!("omnibus-before-entry", entry = *one),
            [] => text!("omnibus-before-text").to_owned(),
            _ => text!("omnibus-before-entries").to_owned(),
        })
    }

    pub fn remove_line(&self) -> String {
        if self.remove_book {
            text!(
                "omnibus-remove-source-on",
                title = self.source_title.as_str()
            )
        } else {
            text!(
                "omnibus-remove-source-off",
                title = self.source_title.as_str()
            )
        }
    }

    pub fn count_line(&self) -> String {
        let n = self.checked_entries().len() as u64;
        text!("omnibus-new-books", count = n, shown = grouped(n))
    }

    pub fn note(&self) -> &'static str {
        if self.remove_book {
            text!("omnibus-note-source-goes")
        } else {
            text!("omnibus-note-source-stays")
        }
    }

    pub fn split_label(&self) -> String {
        text!("omnibus-split", books = books(self.checked_entries().len()))
    }

    pub fn request(&self) -> Result<SplitRequest, String> {
        let entries = self.checked_entries();
        if entries.is_empty() {
            return Err(text!("omnibus-check-an-entry").to_owned());
        }
        let mut parts = Vec::new();
        for i in entries {
            let title = self.titles[i].trim();
            if title.is_empty() {
                return Err(text!(
                    "omnibus-part-title-needed",
                    entry = self.outline.entries[i].label.as_str()
                ));
            }
            parts.push(SplitPart {
                entry: i as u32,
                title: title.to_owned(),
            });
        }
        Ok(SplitRequest {
            book: self.book,
            parts,
            remove_book: self.remove_book,
        })
    }
}

pub fn split_message(count: usize, title: &str) -> String {
    text!("omnibus-made", books = books(count), title = title)
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
