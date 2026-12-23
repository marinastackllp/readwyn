//! The selection of many books in the library and the edit details sheet in its form for
//! many books (`LibrarySelect.dc.html`, `LibrarySelectList.dc.html`,
//! `EditDetailsMany.dc.html`, `EditDetailsManySeries.dc.html`). The values that the books
//! share come from the backend (`Backend::books_details`); this module holds what the
//! user picked and typed, and the text that the screens show.

use std::collections::BTreeSet;
use std::path::PathBuf;

use ryn_api::details::{parse_pubdate, pubdate_text};
use ryn_api::edit_form::EditField;
use ryn_api::{BookId, BooksDetails, BooksEdit, DeviceKind, Genre, LibraryId, NamesChange, Shared};

use crate::edit::SectionItem;
use crate::state::grouped;
use ryn_text::text;

pub mod actions;
pub mod state;

pub use state::{
    ManyDraft, SaveManyRequest, SelectionShelf, SelectionTarget, ShelfCheck, StatusChoice,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    books: BTreeSet<BookId>,
    anchor: Option<BookId>,
    /// The selection started with "Merge with other books…" of the "…" menu of a book: the
    /// bar gives the hint while that book is the only selected book
    /// (`ViewState::selection_shows_merge_hint`). A second book or Clear ends it.
    merge_hint: bool,
}

impl Selection {
    /// "Merge with other books…": `book` is the only selected book, with the hint.
    pub fn start_merge(&mut self, book: BookId) {
        self.books = BTreeSet::from([book]);
        self.anchor = Some(book);
        self.merge_hint = true;
    }

    /// True while the selection that "Merge with other books…" started has one book.
    pub fn merge_hint(&self) -> bool {
        self.merge_hint && self.books.len() == 1
    }

    /// The hint ends once the selection has two books.
    fn end_hint_at_two(&mut self) {
        if self.books.len() >= 2 {
            self.merge_hint = false;
        }
    }

    pub fn len(&self) -> usize {
        self.books.len()
    }

    pub fn is_empty(&self) -> bool {
        self.books.is_empty()
    }

    pub fn contains(&self, book: BookId) -> bool {
        self.books.contains(&book)
    }

    /// Cmd+click: adds the book, or takes it out. The book is the start of the next
    /// Shift+click.
    pub fn toggle(&mut self, book: BookId) {
        if !self.books.remove(&book) {
            self.books.insert(book);
        }
        self.anchor = Some(book);
        self.end_hint_at_two();
    }

    /// Shift+click: selects the rows from the last selected book to `book`, in the order
    /// of the list. `rows` holds the books of each row: the row of a series has more than
    /// one. Without a start, it selects the row of `book`.
    pub fn extend_to(&mut self, book: BookId, rows: &[Vec<BookId>]) {
        let at = |id: BookId| rows.iter().position(|row| row.contains(&id));
        match (self.anchor.and_then(at), at(book)) {
            (Some(from), Some(to)) => {
                let (a, b) = if from <= to { (from, to) } else { (to, from) };
                self.books.extend(rows[a..=b].iter().flatten());
            }
            (_, to) => {
                self.books.insert(book);
                self.books.extend(to.iter().flat_map(|&to| &rows[to]));
                self.anchor = Some(book);
            }
        }
        self.end_hint_at_two();
    }

    pub fn select_all(&mut self, order: &[BookId]) {
        self.books.extend(order.iter().copied());
        self.end_hint_at_two();
    }

    pub fn clear(&mut self) {
        self.books.clear();
        self.anchor = None;
        self.merge_hint = false;
    }

    pub fn retain(&mut self, keep: impl Fn(BookId) -> bool) {
        self.books.retain(|b| keep(*b));
        if self.anchor.is_some_and(|a| !self.books.contains(&a)) {
            self.anchor = None;
        }
    }

    pub fn in_order(&self, order: &[BookId]) -> Vec<BookId> {
        order
            .iter()
            .copied()
            .filter(|b| self.books.contains(b))
            .collect()
    }
}

/// The hint of the selection bar after "Merge with other books…" of the "…" menu of a book
/// (`EpubMergeStart.dc.html`): "⌘-click more books, then … › Merge into one book…" on a
/// Mac (`mac`), and "Ctrl+click" on Windows and Linux.
pub fn merge_hint(mac: bool) -> String {
    let system = if mac { "mac" } else { "linux" };
    text!("many-merge-hint", system = system)
}

/// A count of books: "3 books".
fn books(count: usize) -> String {
    text!("many-books", count = count, shown = grouped(count as u64))
}

/// The text of the held toast of "Remove…": "Removed 6 books.".
pub fn removed(count: usize) -> String {
    text!("many-removed", count = count, shown = grouped(count as u64))
}

pub fn bar_label(count: usize) -> String {
    text!("many-selected", books = books(count))
}

/// The name of the selection bar for a screen reader: "Actions for the 2 books selected".
pub fn bar_spoken(count: usize) -> String {
    text!("many-bar-spoken", books = books(count))
}

/// What a screen reader hears after a new shelf of "Add to shelf" took the selection:
/// "Added 2 books to Saga".
pub fn shelf_added(count: usize, shelf: &str) -> String {
    text!("many-shelf-added", books = books(count), shelf = shelf)
}

/// What a screen reader hears after "Status" of the selection bar set the status of
/// `count` books: "Status of 2 books set to Next up". `None` is "No status".
pub fn status_set(count: usize, status: Option<ryn_api::ReadingStatus>) -> String {
    text!(
        "many-status-set",
        books = books(count),
        status = crate::format::status_label(status)
    )
}

pub fn status_heading(count: usize) -> String {
    text!("many-status-heading", books = books(count))
}

pub fn shelves_heading(count: usize) -> String {
    text!("many-shelves-heading", books = books(count))
}

pub fn shelf_share(on: usize, count: usize) -> String {
    text!("many-shelf-share", on = on, count = count)
}

/// The alert of "Remove…" (`LibrarySelectRemove.dc.html`): the title, the text, and the
/// label of the button. It names the first three books.
pub fn remove_alert(
    titles: &[String],
    library: &str,
    highlights: u32,
    reviews: usize,
    on_device: Option<&str>,
) -> (String, String, String) {
    let count = titles.len();
    let books = books(count);
    let title = text!(
        "many-remove-title",
        books = books.as_str(),
        library = library
    );
    let named: Vec<String> = titles
        .iter()
        .take(3)
        .map(|t| text!("many-quoted-title", title = t.as_str()))
        .collect();
    let subject = match count {
        0..=3 => crate::book::join_and(&named),
        _ => text!(
            "many-remove-others",
            named = ryn_text::join_list(&named),
            others = count - 3
        ),
    };
    let mut text = match (highlights, reviews) {
        (0, 0) => text!("many-remove-go", subject = subject),
        (_, 0) => text!(
            "many-remove-go-highlights",
            subject = subject,
            highlights = highlights
        ),
        (0, _) => text!(
            "many-remove-go-reviews",
            subject = subject,
            reviews = reviews
        ),
        _ => text!(
            "many-remove-go-highlights-reviews",
            subject = subject,
            highlights = highlights,
            reviews = reviews
        ),
    };
    if let Some(kind) = on_device {
        text.push_str(ryn_text::sentence_separator());
        text.push_str(&text!("many-remove-copies-stay", kind = kind));
    }
    text.push_str(ryn_text::sentence_separator());
    text.push_str(text!("many-remove-cant-undo"));
    (title, text, text!("many-remove-button", books = books))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Replace,
    Add,
    Remove,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Replace, Mode::Add, Mode::Remove];

    pub fn label(self) -> &'static str {
        match self {
            Mode::Replace => text!("many-mode-replace"),
            Mode::Add => text!("many-mode-add"),
            Mode::Remove => text!("many-mode-remove"),
        }
    }
}

/// A field of the edit details sheet for many books. A field with the same value in every
/// book shows that value, and a field with different values shows "Mixed values"
/// ([`ManyForm::mixed`]). A field that the user does not change stays as it is in each book.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ManyField {
    Authors,
    Series,
    Number,
    Publisher,
    Published,
    Language,
    Genres,
    Tags,
    Section,
}

impl ManyField {
    pub const ALL: [ManyField; 9] = [
        ManyField::Authors,
        ManyField::Series,
        ManyField::Number,
        ManyField::Publisher,
        ManyField::Published,
        ManyField::Language,
        ManyField::Genres,
        ManyField::Tags,
        ManyField::Section,
    ];

    /// The same field in the sheet of one book.
    fn of_one(self) -> EditField {
        match self {
            ManyField::Authors => EditField::Authors,
            ManyField::Series => EditField::Series,
            ManyField::Number => EditField::Number,
            ManyField::Publisher => EditField::Publisher,
            ManyField::Published => EditField::Published,
            ManyField::Language => EditField::Language,
            ManyField::Genres => EditField::Genres,
            ManyField::Tags => EditField::Tags,
            ManyField::Section => EditField::Section,
        }
    }

    fn name(self) -> (&'static str, bool) {
        match self {
            ManyField::Authors => (text!("many-field-authors"), true),
            ManyField::Series => (text!("many-field-series"), false),
            ManyField::Number => (text!("many-field-number"), true),
            ManyField::Publisher => (text!("many-field-publisher"), false),
            ManyField::Published => (text!("many-field-published"), false),
            ManyField::Language => (text!("many-field-language"), false),
            ManyField::Genres => (text!("many-field-genres"), true),
            ManyField::Tags => (text!("many-field-tags"), true),
            ManyField::Section => (text!("many-field-section"), false),
        }
    }
}

/// A text field of the sheet for many books. `From` is the first number of "Number in
/// order".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManyText {
    Series,
    From,
    Publisher,
    Published,
}

impl ManyText {
    pub const ALL: [ManyText; 4] = [
        ManyText::Series,
        ManyText::From,
        ManyText::Publisher,
        ManyText::Published,
    ];

    pub fn field(self) -> ManyField {
        match self {
            ManyText::Series => ManyField::Series,
            ManyText::From => ManyField::Number,
            ManyText::Publisher => ManyField::Publisher,
            ManyText::Published => ManyField::Published,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    pub mode: Mode,
    pub names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Was {
    Was(String),
    Note(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ManyForm {
    /// The library of the books. Save goes there, also if the window shows another
    /// library.
    pub library: LibraryId,
    pub books: Vec<BookId>,
    pub heading: String,
    pub titles: Vec<String>,
    pub covers: Vec<Option<PathBuf>>,
    pub shared: BooksDetails,
    /// The books on the connected e-reader, without the comics: a send gives an e-reader no
    /// details of a comic.
    pub on_device: usize,
    pub device: Option<String>,
    pub device_kind: DeviceKind,
    pub order: String,
    pub authors: Names,
    pub genres: Names,
    pub tags: Names,
    pub series: String,
    pub number_in_order: bool,
    pub number_from: String,
    pub publisher: String,
    pub published: String,
    /// The language that the user chose; `None` keeps the language of each book.
    pub language: Option<Option<String>>,
    /// The section that the user chose; `None` keeps the section of each book.
    pub section: Option<Option<Genre>>,
}

fn start_text(shared: &Shared<Option<String>>) -> String {
    match shared {
        Shared::Same(Some(value)) => value.clone(),
        _ => String::new(),
    }
}

fn start_list(shared: &Shared<Vec<String>>) -> Vec<String> {
    shared.same().cloned().unwrap_or_default()
}

fn authors_line(authors: &[String]) -> String {
    match authors.len() {
        0 => String::new(),
        1..=3 => crate::book::join_and(authors),
        n => text!(
            "many-authors-others",
            first = authors[0].as_str(),
            second = authors[1].as_str(),
            others = n - 2
        ),
    }
}

impl ManyForm {
    /// The form for `books` (in the order of the library), with their `titles`,
    /// `covers`, and `authors` (each author once, in the order of the books), and the
    /// values that they share.
    pub fn new(
        library: LibraryId,
        books: Vec<BookId>,
        titles: Vec<String>,
        covers: Vec<Option<PathBuf>>,
        authors: &[String],
        shared: BooksDetails,
        order: String,
    ) -> ManyForm {
        let count = self::books(books.len());
        let mut heading = count.clone();
        let by = authors_line(authors);
        if !by.is_empty() {
            heading.push_str(" · ");
            heading.push_str(&by);
        }
        ManyForm {
            library,
            books,
            heading,
            titles: titles.into_iter().take(3).collect(),
            covers: covers.into_iter().take(3).collect(),
            authors: Names {
                mode: Mode::Replace,
                names: start_list(&shared.authors),
            },
            genres: Names {
                mode: Mode::Replace,
                names: start_list(&shared.genres),
            },
            tags: Names {
                mode: Mode::Replace,
                names: start_list(&shared.tags),
            },
            series: start_text(&shared.series),
            number_in_order: false,
            number_from: "1".to_owned(),
            publisher: start_text(&shared.publisher),
            published: shared
                .pubdate
                .same()
                .and_then(|d| d.as_deref())
                .map(pubdate_text)
                .unwrap_or_default(),
            language: None,
            section: None,
            on_device: 0,
            device: None,
            device_kind: DeviceKind::default(),
            order,
            shared,
        }
    }

    pub fn title(&self) -> String {
        text!("many-title", books = books(self.books.len()))
    }

    pub fn more_line(&self) -> Option<String> {
        let more = self.books.len().saturating_sub(self.titles.len());
        (more > 0).then(|| text!("many-more", count = more))
    }

    pub fn text(&self, text: ManyText) -> &str {
        match text {
            ManyText::Series => &self.series,
            ManyText::From => &self.number_from,
            ManyText::Publisher => &self.publisher,
            ManyText::Published => &self.published,
        }
    }

    /// Takes the typed text of a text field. A number typed in From turns on "Number in
    /// order".
    pub fn set_text(&mut self, text: ManyText, value: String) {
        match text {
            ManyText::Series => self.series = value,
            ManyText::From => {
                self.number_from = value;
                self.number_in_order = true;
            }
            ManyText::Publisher => self.publisher = value,
            ManyText::Published => self.published = value,
        }
    }

    /// The placeholder of a text field. From shows the first number, 1.
    pub fn text_placeholder(&self, text: ManyText) -> &'static str {
        match text {
            ManyText::From => "1",
            text => self.placeholder(text.field()),
        }
    }

    pub fn names(&self, field: ManyField) -> &Names {
        match field {
            ManyField::Authors => &self.authors,
            ManyField::Genres => &self.genres,
            _ => &self.tags,
        }
    }

    pub fn names_mut(&mut self, field: ManyField) -> &mut Names {
        match field {
            ManyField::Authors => &mut self.authors,
            ManyField::Genres => &mut self.genres,
            _ => &mut self.tags,
        }
    }

    /// Adds a typed name to the list of `field`, without the spaces around it. A name
    /// that is empty, or that the list has in any case, adds nothing.
    pub fn add_name(&mut self, field: ManyField, typed: &str) {
        let name = typed.trim().to_owned();
        if name.is_empty() {
            return;
        }
        let list = &mut self.names_mut(field).names;
        if !list.iter().any(|n| n.to_lowercase() == name.to_lowercase()) {
            list.push(name);
        }
    }

    pub fn remove_name(&mut self, field: ManyField, index: usize) {
        let list = &mut self.names_mut(field).names;
        if index < list.len() {
            list.remove(index);
        }
    }

    fn shared_list(&self, field: ManyField) -> &Shared<Vec<String>> {
        match field {
            ManyField::Authors => &self.shared.authors,
            ManyField::Genres => &self.shared.genres,
            _ => &self.shared.tags,
        }
    }

    pub fn mixed(&self, field: ManyField) -> bool {
        match field {
            ManyField::Authors | ManyField::Genres | ManyField::Tags => {
                self.shared_list(field) == &Shared::Mixed
            }
            ManyField::Series | ManyField::Number => self.shared.series == Shared::Mixed,
            ManyField::Publisher => self.shared.publisher == Shared::Mixed,
            ManyField::Published => self.shared.pubdate == Shared::Mixed,
            ManyField::Language => self.shared.language == Shared::Mixed,
            ManyField::Section => self.shared.section == Shared::Mixed,
        }
    }

    /// Sets the mode of the names of `field`. "Replace with" starts from the names that every
    /// selected book has. "Add" and "Remove" start empty.
    pub fn set_mode(&mut self, field: ManyField, mode: Mode) {
        let start = start_list(self.shared_list(field));
        let names = self.names_mut(field);
        if names.mode == mode {
            return;
        }
        names.mode = mode;
        names.names = match mode {
            Mode::Replace => start,
            Mode::Add | Mode::Remove => Vec::new(),
        };
    }

    pub fn placeholder(&self, field: ManyField) -> &'static str {
        if matches!(
            field,
            ManyField::Authors | ManyField::Genres | ManyField::Tags
        ) {
            let names = self.names(field);
            if names.mode == Mode::Replace && names.names.is_empty() && self.mixed(field) {
                return text!("many-mixed");
            }
            return match field {
                ManyField::Authors => text!("many-add-author"),
                ManyField::Genres => text!("many-add-genre"),
                _ => text!("many-add-tag"),
            };
        }
        if self.mixed(field) {
            return text!("many-mixed");
        }
        match field {
            ManyField::Published => "–",
            _ => text!("many-not-set"),
        }
    }

    pub fn changed(&self, field: ManyField) -> bool {
        let differs = |a: &str, b: &str| a.trim() != b.trim();
        match field {
            ManyField::Authors | ManyField::Genres | ManyField::Tags => {
                let names = self.names(field);
                match names.mode {
                    Mode::Replace => self.shared_list(field).replaced_by(&names.names),
                    Mode::Add | Mode::Remove => !names.names.is_empty(),
                }
            }
            ManyField::Series => differs(&self.series, &start_text(&self.shared.series)),
            ManyField::Number => self.number_in_order,
            ManyField::Publisher => differs(&self.publisher, &start_text(&self.shared.publisher)),
            ManyField::Published => {
                let start = self
                    .shared
                    .pubdate
                    .same()
                    .and_then(|d| d.as_deref())
                    .map(pubdate_text)
                    .unwrap_or_default();
                differs(&self.published, &start)
            }
            ManyField::Language => self
                .language
                .as_ref()
                .is_some_and(|l| self.shared.language.same() != Some(l)),
            ManyField::Section => self
                .section
                .is_some_and(|s| self.shared.section.same() != Some(&s)),
        }
    }

    pub fn changes(&self) -> usize {
        ManyField::ALL.iter().filter(|f| self.changed(**f)).count()
    }

    /// The note of "Number in order": the numbers that the books get and the order of
    /// the library that they follow ("1 to 12, in the order of the library: Title, A to
    /// Z"). It shows before the box is ticked too.
    pub fn number_note(&self) -> String {
        let from = ryn_api::details::parse_series_index(&self.number_from)
            .ok()
            .flatten()
            .unwrap_or(1.);
        let last = from + self.books.len().saturating_sub(1) as f64;
        text!(
            "many-was-number",
            from = ryn_api::details::series_index_text(from),
            last = ryn_api::details::series_index_text(last),
            order = self.order.as_str()
        )
    }

    pub fn was(&self, field: ManyField) -> Option<Was> {
        if !self.changed(field) {
            return None;
        }
        // The key of the field in the message many-was-add.
        let plural = match field {
            ManyField::Authors => "authors",
            ManyField::Genres => "genres",
            _ => "tags",
        };
        if matches!(
            field,
            ManyField::Authors | ManyField::Genres | ManyField::Tags
        ) {
            match self.names(field).mode {
                Mode::Add => {
                    return Some(Was::Note(text!("many-was-add", field = plural)));
                }
                Mode::Remove => {
                    return Some(Was::Note(text!("many-was-remove").to_owned()));
                }
                Mode::Replace => {}
            }
        }
        if field == ManyField::Number {
            return Some(Was::Note(self.number_note()));
        }
        let old =
            match field {
                ManyField::Authors | ManyField::Genres | ManyField::Tags => {
                    self.shared_list(field).same().map(ryn_text::join_list)
                }
                ManyField::Series => self
                    .shared
                    .series
                    .same()
                    .map(|s| s.clone().unwrap_or_default()),
                ManyField::Publisher => self
                    .shared
                    .publisher
                    .same()
                    .map(|s| s.clone().unwrap_or_default()),
                ManyField::Published => self
                    .shared
                    .pubdate
                    .same()
                    .map(|d| d.as_deref().map(pubdate_text).unwrap_or_default()),
                ManyField::Language => self.shared.language.same().map(|l| {
                    l.as_deref()
                        .map(|code| crate::state::language_name(code).to_owned())
                        .unwrap_or_default()
                }),
                ManyField::Section => self.shared.section.same().map(|s| {
                    s.map_or(text!("many-automatic").to_owned(), |g| g.label().to_owned())
                }),
                ManyField::Number => None,
            };
        Some(Was::Was(match old {
            None => text!("many-mixed").to_owned(),
            Some(text) if text.trim().is_empty() => text!("many-not-set").to_owned(),
            Some(text) => text,
        }))
    }

    pub fn undo(&mut self, field: ManyField) {
        match field {
            ManyField::Authors | ManyField::Genres | ManyField::Tags => {
                let start = start_list(self.shared_list(field));
                let names = self.names_mut(field);
                names.names = match names.mode {
                    Mode::Replace => start,
                    _ => Vec::new(),
                };
            }
            ManyField::Series => self.series = start_text(&self.shared.series),
            ManyField::Number => self.number_in_order = false,
            ManyField::Publisher => self.publisher = start_text(&self.shared.publisher),
            ManyField::Published => {
                self.published = self
                    .shared
                    .pubdate
                    .same()
                    .and_then(|d| d.as_deref())
                    .map(pubdate_text)
                    .unwrap_or_default()
            }
            ManyField::Language => self.language = None,
            ManyField::Section => self.section = None,
        }
    }

    /// The language that the choice shows: the chosen one, or the shared one; `None`
    /// for mixed values.
    pub fn language_shown(&self) -> Option<Option<String>> {
        self.language
            .clone()
            .or_else(|| self.shared.language.same().cloned())
    }

    /// The section that the choice shows; `None` for mixed values.
    pub fn section_shown(&self) -> Option<Option<Genre>> {
        self.section.or_else(|| self.shared.section.same().copied())
    }

    /// The text of the language choice, and true if it names a language: "Mixed values",
    /// the name of the language, or "Not set".
    pub fn language_text(&self) -> (String, bool) {
        match self.language_shown() {
            None => (text!("many-mixed").to_owned(), false),
            Some(Some(code)) => (crate::state::language_name(&code).to_owned(), true),
            Some(None) => (text!("many-not-set").to_owned(), false),
        }
    }

    pub fn section_text(&self) -> String {
        match self.section_shown() {
            None => text!("many-mixed").to_owned(),
            Some(None) => text!("many-automatic").to_owned(),
            Some(Some(genre)) => genre.label().to_owned(),
        }
    }

    /// The footer: the count of the changes and, if a send gives the connected device a
    /// changed field of some books, how many books are on it, and that they keep the old
    /// details until the user sends them again.
    pub fn summary_parts(&self) -> (String, Option<String>) {
        let count = text!("many-changes", count = self.changes());
        let note = self
            .device
            .as_ref()
            .filter(|_| self.on_device > 0)
            .filter(|_| {
                ManyField::ALL
                    .iter()
                    .any(|f| f.of_one().goes_to(self.device_kind) && self.changed(*f))
            })
            .map(|kind| {
                text!(
                    "many-on-device",
                    count = self.on_device,
                    kind = kind.as_str()
                )
            });
        (count, note)
    }

    pub fn save_label(&self) -> String {
        text!("many-save", books = books(self.books.len()))
    }

    /// True if Cancel or Escape asks before the sheet closes: the form has changes.
    pub fn needs_discard_confirm(&self) -> bool {
        self.changes() > 0
    }

    /// The items of the section menu: "Automatic", a rule, each family with its genres, a
    /// rule, and Other. The section that the choice shows has the check. With mixed
    /// values, no item has the check.
    pub fn section_menu(&self) -> Vec<SectionItem> {
        let shown = self.section_shown();
        let mut items = vec![
            SectionItem::Automatic {
                label: text!("many-automatic").to_owned(),
                chosen: shown == Some(None),
            },
            SectionItem::Rule,
        ];
        for family in ryn_api::Family::ALL {
            if family == ryn_api::Family::Other {
                items.push(SectionItem::Rule);
            } else {
                items.push(SectionItem::Family(family.label()));
            }
            items.extend(family.genres().map(|genre| SectionItem::Genre {
                genre,
                chosen: shown == Some(Some(genre)),
            }));
        }
        items
    }

    pub fn discard_title(&self) -> String {
        text!("many-discard-title", count = self.changes())
    }

    pub fn discard_text(&self) -> String {
        let changed: Vec<(&str, bool)> = ManyField::ALL
            .iter()
            .filter(|f| self.changed(**f))
            .map(|f| f.name())
            .collect();
        let names: Vec<String> = changed.iter().map(|(n, _)| (*n).to_owned()).collect();
        let subject = match names.len() {
            0 => return String::new(),
            1..=3 => crate::book::join_and(&names),
            n => text!(
                "many-fields-others",
                first = names[0].as_str(),
                second = names[1].as_str(),
                others = n - 2
            ),
        };
        // The key of the verb in the message: one field with a name in the singular, or
        // more.
        let number = if changed.len() == 1 && !changed[0].1 {
            "one"
        } else {
            "other"
        };
        let sentence = text!("many-discard-text", fields = subject, number = number);
        let mut chars = sentence.chars();
        let first = chars
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default();
        format!("{first}{}", chars.as_str())
    }

    pub fn edit(&self) -> Result<BooksEdit, String> {
        let text = |value: &str| {
            let value = value.trim();
            (!value.is_empty()).then(|| value.to_owned())
        };
        let names = |field: ManyField| -> Option<NamesChange> {
            if !self.changed(field) {
                return None;
            }
            let names = self.names(field).names.clone();
            Some(match self.names(field).mode {
                Mode::Replace => NamesChange::Replace(names),
                Mode::Add => NamesChange::Add(names),
                Mode::Remove => NamesChange::Remove(names),
            })
        };
        let mut edit = BooksEdit {
            authors: names(ManyField::Authors),
            genres: names(ManyField::Genres),
            tags: names(ManyField::Tags),
            ..BooksEdit::default()
        };
        if self.changed(ManyField::Series) {
            edit.series = Some(text(&self.series));
        }
        if self.number_in_order {
            let from = ryn_api::details::parse_series_index(&self.number_from)?.unwrap_or(1.);
            edit.number_from = Some(from);
        }
        if self.changed(ManyField::Publisher) {
            edit.publisher = Some(text(&self.publisher));
        }
        if self.changed(ManyField::Published) {
            edit.pubdate = Some(parse_pubdate(&self.published)?);
        }
        if self.changed(ManyField::Language) {
            edit.language = self.language.clone();
        }
        if self.changed(ManyField::Section) {
            edit.section = self.section;
        }
        Ok(edit)
    }

    /// The request of a save of the sheet. The error is the text of the toast.
    pub fn save_request(&self) -> Result<SaveManyRequest, String> {
        Ok(SaveManyRequest {
            library: self.library.clone(),
            books: self.books.clone(),
            edit: self.edit()?,
        })
    }

    /// The request of "Save", or `None` if no field changed: the sheet closes without a
    /// call. The error is the text of the toast.
    pub fn save(&self) -> Result<Option<SaveManyRequest>, String> {
        let request = self.save_request()?;
        Ok((!request.edit.is_empty()).then_some(request))
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
