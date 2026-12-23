//! Library health: the duplicates of a library, the checks of its details and files, and
//! the review of "Add books".

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, BookRow, Format, SeriesRef};

/// How strongly two books match, from the strongest to the weakest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MatchStrength {
    /// The file has the content hash of a stored file. "Add books" skips the file.
    SameFile,
    /// The same ISBN (compared as ISBN-13; an invalid ISBN matches nothing), or the same
    /// Open Library edition ID (the identifier `openlibrary`).
    SameEdition,
    /// The text fingerprints share 3 of their 4 samples (`ryn_match::print`).
    SameText,
    /// The same Open Library work ID (`identifiers["openlibrary_work"]`, compared without
    /// case), or the same normalized title and the same set of normalized authors. A book
    /// without an author, with the author "Unknown", or with the title "Untitled" has no
    /// match by title and author. A comic matches only another comic, by its normalized
    /// series, its number, and its volume (the extra field `volume`).
    OtherEdition,
}

impl MatchStrength {
    pub fn label(self) -> &'static str {
        match self {
            MatchStrength::SameFile => ryn_text::text!("health-match-same-file"),
            MatchStrength::SameEdition => ryn_text::text!("health-match-same-edition"),
            MatchStrength::SameText => ryn_text::text!("health-match-same-text"),
            MatchStrength::OtherEdition => ryn_text::text!("health-match-other-edition"),
        }
    }
}

/// One book of a duplicate group, with the facts that the panel shows beside it: its
/// cover, title, authors, formats, size (the original files), date added, status and
/// progress, number of highlights, and shelves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuplicateBook {
    pub row: BookRow,
    /// The size of the original files, in bytes.
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub strength: MatchStrength,
    /// What matches, for example "ISBN 9780141439549".
    pub reason: String,
    pub books: Vec<DuplicateBook>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckGroup {
    Details,
    Series,
    Names,
    Files,
}

impl CheckGroup {
    pub fn label(self) -> &'static str {
        match self {
            CheckGroup::Details => ryn_text::text!("health-group-details"),
            CheckGroup::Series => ryn_text::text!("health-group-series"),
            CheckGroup::Names => ryn_text::text!("health-group-names"),
            CheckGroup::Files => ryn_text::text!("health-group-files"),
        }
    }
}

/// One check of Library health. The ID of a check never changes: the record
/// `finding_ignored` holds it. Two books with the same ISBN go to Duplicates: no check finds
/// them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Check {
    /// The book has no value in a field that counts ([`DetailField`]).
    MissingDetails,
    /// The cover is lower than [`SMALL_COVER`]. A cover that the user chose does not count,
    /// and a cover that a search for a taller cover settled does not count.
    SmallCover,
    /// The ISBN has the wrong length, or 10 or 13 characters with a wrong check digit.
    InvalidIsbn,
    /// The library has books of the series with whole numbers before and after a missing
    /// whole number. The finding is on the book after the gap: "The Expanse: no book 3", "no
    /// books 3–5".
    SeriesGap,
    /// Two books of the series have the same number, and they are not in one duplicate group.
    /// The finding is on the second book: "Book 4 of Discworld, as “Mort”".
    SeriesSameNumber,
    /// A book came out (by the year of its published date) before a book with a lower number:
    /// "Book 4 came out in 2010, before book 2 (2012)".
    SeriesOrder,
    SeriesInTitle,
    Case,
    /// Two author names of the library have one normalized name. The finding is on each book
    /// with a spelling that is not the spelling of the most books, and names the first author
    /// of the book with such a spelling.
    AuthorSpellings,
    /// The file did not convert, with the recorded reason.
    DidNotConvert,
    /// The file converted, and the converter left out a part of it: the notes of the conversion
    /// (`ryn_convert::Conversion::notes`, kept in the record `conversion_added`). An EPUB 2 or OEB
    /// document over a limit of the converter (`MAX_DOCUMENT_BYTES`, `MAX_DOCUMENT_NODES`, or
    /// `MAX_BOOK_NODES` of `crates/ryn-convert/src/opf.rs`) keeps its first part, and its note
    /// names the document. The finding gives the first note, and the count of the other notes.
    PartlyConverted,
    BrokenEpub,
    Drm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckFix {
    /// "Edit details"; for missing details also "Fetch details", for a small cover also
    /// "Fetch a cover".
    EditDetails,
    /// "Fix case…" with a preview.
    FixCase,
    /// "Use one name…" with a preview.
    OneName,
    /// "Move to series…" with a preview.
    MoveToSeries,
}

impl Check {
    pub const ALL: [Check; 13] = [
        Check::MissingDetails,
        Check::SmallCover,
        Check::InvalidIsbn,
        Check::SeriesGap,
        Check::SeriesSameNumber,
        Check::SeriesOrder,
        Check::SeriesInTitle,
        Check::Case,
        Check::AuthorSpellings,
        Check::DidNotConvert,
        Check::PartlyConverted,
        Check::BrokenEpub,
        Check::Drm,
    ];

    /// The stored ID of the check.
    pub fn id(self) -> &'static str {
        match self {
            Check::MissingDetails => "missing-details",
            Check::SmallCover => "small-cover",
            Check::InvalidIsbn => "invalid-isbn",
            Check::SeriesGap => "series-gap",
            Check::SeriesSameNumber => "series-same-number",
            Check::SeriesOrder => "series-order",
            Check::SeriesInTitle => "series-in-title",
            Check::Case => "case",
            Check::AuthorSpellings => "author-spellings",
            Check::DidNotConvert => "did-not-convert",
            Check::PartlyConverted => "partly-converted",
            Check::BrokenEpub => "broken-epub",
            Check::Drm => "drm",
        }
    }

    pub fn from_id(id: &str) -> Option<Check> {
        Check::ALL.into_iter().find(|c| c.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            Check::MissingDetails => ryn_text::text!("health-check-missing-details"),
            Check::SmallCover => ryn_text::text!("health-check-small-cover"),
            Check::InvalidIsbn => ryn_text::text!("health-check-invalid-isbn"),
            Check::SeriesGap => ryn_text::text!("health-check-series-gap"),
            Check::SeriesSameNumber => ryn_text::text!("health-check-series-same-number"),
            Check::SeriesOrder => ryn_text::text!("health-check-series-order"),
            Check::SeriesInTitle => ryn_text::text!("health-check-series-in-title"),
            Check::Case => ryn_text::text!("health-check-case"),
            Check::AuthorSpellings => ryn_text::text!("health-check-author-spellings"),
            Check::DidNotConvert => ryn_text::text!("health-check-did-not-convert"),
            Check::PartlyConverted => ryn_text::text!("health-check-partly-converted"),
            Check::BrokenEpub => ryn_text::text!("health-check-broken-epub"),
            Check::Drm => ryn_text::text!("health-check-drm"),
        }
    }

    /// What the check finds, for the head of its findings.
    pub fn description(self) -> &'static str {
        match self {
            Check::MissingDetails => ryn_text::text!("health-about-missing-details"),
            Check::SmallCover => ryn_text::text!("health-about-small-cover"),
            Check::InvalidIsbn => ryn_text::text!("health-about-invalid-isbn"),
            Check::SeriesGap => ryn_text::text!("health-about-series-gap"),
            Check::SeriesSameNumber => ryn_text::text!("health-about-series-same-number"),
            Check::SeriesOrder => ryn_text::text!("health-about-series-order"),
            Check::SeriesInTitle => ryn_text::text!("health-about-series-in-title"),
            Check::Case => ryn_text::text!("health-about-case"),
            Check::AuthorSpellings => ryn_text::text!("health-about-author-spellings"),
            Check::DidNotConvert => ryn_text::text!("health-about-did-not-convert"),
            Check::PartlyConverted => ryn_text::text!("health-about-partly-converted"),
            Check::BrokenEpub => ryn_text::text!("health-about-broken-epub"),
            Check::Drm => ryn_text::text!("health-about-drm"),
        }
    }

    pub fn group(self) -> CheckGroup {
        match self {
            Check::MissingDetails | Check::SmallCover | Check::InvalidIsbn => CheckGroup::Details,
            Check::SeriesGap
            | Check::SeriesSameNumber
            | Check::SeriesOrder
            | Check::SeriesInTitle => CheckGroup::Series,
            Check::Case | Check::AuthorSpellings => CheckGroup::Names,
            Check::DidNotConvert | Check::PartlyConverted | Check::BrokenEpub | Check::Drm => {
                CheckGroup::Files
            }
        }
    }

    /// True if the findings of the check come from the files that the file checks read:
    /// the size of a cover, the parts of an EPUB, its encryption. While files are not read
    /// ([`LibraryHealth::unchecked`]), a count of 0 of such a check is not "nothing to fix".
    pub fn reads_files(self) -> bool {
        matches!(self, Check::SmallCover | Check::BrokenEpub | Check::Drm)
    }

    /// The fix of the check. A check without one only reports.
    pub fn fix(self) -> Option<CheckFix> {
        match self {
            Check::MissingDetails
            | Check::InvalidIsbn
            | Check::SeriesSameNumber
            | Check::SeriesOrder => Some(CheckFix::EditDetails),
            // "Fetch a cover" fetches the tallest cover, then opens Edit details with it.
            Check::SmallCover => Some(CheckFix::EditDetails),
            Check::SeriesInTitle => Some(CheckFix::MoveToSeries),
            Check::Case => Some(CheckFix::FixCase),
            Check::AuthorSpellings => Some(CheckFix::OneName),
            Check::SeriesGap
            | Check::DidNotConvert
            | Check::PartlyConverted
            | Check::BrokenEpub
            | Check::Drm => None,
        }
    }
}

/// A field that "Missing details" can count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DetailField {
    Cover,
    Description,
    Isbn,
    Publisher,
    Published,
    Language,
    Genre,
    Pages,
}

impl DetailField {
    pub const ALL: [DetailField; 8] = [
        DetailField::Cover,
        DetailField::Description,
        DetailField::Isbn,
        DetailField::Publisher,
        DetailField::Published,
        DetailField::Language,
        DetailField::Genre,
        DetailField::Pages,
    ];

    /// The fields that count until the user picks others: the fields that "Fetch missing
    /// details" can fill ([`DetailField::fetched`]).
    pub const DEFAULT: [DetailField; 5] = [
        DetailField::Cover,
        DetailField::Description,
        DetailField::Isbn,
        DetailField::Genre,
        DetailField::Pages,
    ];

    /// True if the metadata sources give the field, so a fetch can fill it. They give no
    /// publisher, no published date, and no language.
    pub fn fetched(self) -> bool {
        !matches!(
            self,
            DetailField::Publisher | DetailField::Published | DetailField::Language
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            DetailField::Cover => ryn_text::text!("health-field-cover"),
            DetailField::Description => ryn_text::text!("health-field-description"),
            DetailField::Isbn => ryn_text::text!("health-field-isbn"),
            DetailField::Publisher => ryn_text::text!("health-field-publisher"),
            DetailField::Published => ryn_text::text!("health-field-published"),
            DetailField::Language => ryn_text::text!("health-field-language"),
            DetailField::Genre => ryn_text::text!("health-field-genre"),
            DetailField::Pages => ryn_text::text!("health-field-pages"),
        }
    }

    /// The word of the field in a finding: "No cover, ISBN".
    pub fn missing(self) -> &'static str {
        match self {
            DetailField::Cover => ryn_text::text!("health-missing-cover"),
            DetailField::Description => ryn_text::text!("health-missing-description"),
            DetailField::Isbn => ryn_text::text!("health-missing-isbn"),
            DetailField::Publisher => ryn_text::text!("health-missing-publisher"),
            DetailField::Published => ryn_text::text!("health-missing-published"),
            DetailField::Language => ryn_text::text!("health-missing-language"),
            DetailField::Genre => ryn_text::text!("health-missing-genre"),
            DetailField::Pages => ryn_text::text!("health-missing-pages"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckCount {
    pub check: Check,
    /// The findings that show.
    pub count: u32,
    pub ignored: u32,
}

/// What the panel "Library health" shows first.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LibraryHealth {
    /// The duplicate groups, strongest first, at most [`MAX_GROUPS`].
    pub duplicates: Vec<DuplicateGroup>,
    /// The number of duplicate groups, also those past [`MAX_GROUPS`].
    pub duplicate_count: u32,
    /// Each check of [`Check::ALL`], in that order.
    pub checks: Vec<CheckCount>,
    /// The fields that "Missing details" counts.
    pub fields: Vec<DetailField>,
    /// The book files that the file checks and the text fingerprint did not read yet.
    pub unchecked: u32,
}

impl LibraryHealth {
    /// The number of the sidebar: the duplicate groups and the findings that show.
    pub fn total(&self) -> u32 {
        self.checks
            .iter()
            .fold(self.duplicate_count, |sum, c| sum.saturating_add(c.count))
    }

    pub fn count(&self, check: Check) -> u32 {
        self.checks
            .iter()
            .find(|c| c.check == check)
            .map_or(0, |c| c.count)
    }
}

/// The largest number of duplicate groups in [`LibraryHealth`]. The panel shows the total
/// too.
pub const MAX_GROUPS: usize = 200;
/// The largest number of findings in [`Findings`]: the first findings of a check. The panel
/// shows the total too, and if a check has more findings, the line under the check says
/// so.
pub const MAX_FINDINGS: usize = 500;
/// A cover lower than this, in pixels, is small ([`Check::SmallCover`]): the height of the
/// book-screen thumbnail. The review of "Fetch missing details" warns of a found cover lower
/// than this.
pub const SMALL_COVER: u32 = 870;

/// One finding of a check: a book and what is wrong with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    pub row: BookRow,
    /// What is wrong, for example "No description, ISBN".
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Findings {
    pub check: Check,
    /// At most [`MAX_FINDINGS`] findings, by title.
    pub findings: Vec<Finding>,
    /// The number of findings, also those past [`MAX_FINDINGS`].
    pub total: u32,
    pub ignored: u32,
    /// The books that a search for a taller cover settled: their cover is small, and no
    /// source had a taller one (the record `taller_cover_not_found`). Only Small cover
    /// has them.
    #[serde(default)]
    pub settled: u32,
    /// The findings that the user ignored with "Ignore for this book", at most
    /// [`MAX_FINDINGS`], by title: the list under "Show N ignored", each with "Show again".
    #[serde(default)]
    pub ignored_findings: Vec<Finding>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FixField {
    Title,
    Authors,
    Series,
}

impl FixField {
    pub fn label(self) -> &'static str {
        match self {
            FixField::Title => ryn_text::text!("health-fix-title"),
            FixField::Authors => ryn_text::text!("health-fix-authors"),
            FixField::Series => ryn_text::text!("health-fix-series"),
        }
    }
}

/// One change of a fix. The fix applies it only if the field still has `before`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FixChange {
    pub book: BookId,
    /// The title of the book, for the row of the preview.
    pub title: String,
    pub field: FixField,
    /// The value now: the title, the authors joined with " & ", or the series.
    pub before: String,
    pub after: String,
    /// The new authors of a change of [`FixField::Authors`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<String>,
    /// The new series of a change of [`FixField::Series`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<SeriesRef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "fix", rename_all = "kebab-case")]
pub enum FixRequest {
    /// "Fix case" of one book, or of every finding of [`Check::Case`].
    Case {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        book: Option<BookId>,
    },
    /// "Use one name" of the spellings of the finding of `book`. `keep` is the name that
    /// every book gets; `None` takes the spelling of the most books.
    OneName {
        book: BookId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        keep: Option<String>,
    },
    /// "Move to series" of one book, or of every finding of [`Check::SeriesInTitle`].
    MoveToSeries {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        book: Option<BookId>,
    },
}

impl FixRequest {
    /// The request of the fix of a check for every finding, or for the book of one
    /// finding. "One name" needs a book, and "Edit details" has no request.
    pub fn of(check: Check, book: Option<BookId>) -> Option<FixRequest> {
        match check.fix()? {
            CheckFix::FixCase => Some(FixRequest::Case { book }),
            CheckFix::MoveToSeries => Some(FixRequest::MoveToSeries { book }),
            CheckFix::OneName => book.map(|book| FixRequest::OneName { book, keep: None }),
            CheckFix::EditDetails => None,
        }
    }
}

/// One spelling of an author, with its number of books.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NameSpelling {
    pub name: String,
    pub books: u32,
}

/// The preview of a fix: each change, and for "Use one name" the spellings.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct FixPreview {
    pub changes: Vec<FixChange>,
    /// The spellings of "Use one name", the most books first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spellings: Vec<NameSpelling>,
    /// The name that the changes give, for "Use one name".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep: Option<String>,
}

/// One file of a book in the merge sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeFile {
    pub book: BookId,
    pub size: u64,
    pub added: Option<crate::Timestamp>,
}

/// A format of a merge: where the kept book gets its file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeFormat {
    pub format: Format,
    /// The books that have a file of the format, the kept book first. More than one: the
    /// user chooses the file.
    pub files: Vec<MergeFile>,
}

/// What a merge does, for the merge sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergePlan {
    pub keep: BookId,
    pub formats: Vec<MergeFormat>,
    /// The shelves that the kept book gets.
    pub shelves: Vec<String>,
    /// The reads that the kept book gets.
    pub reads: u32,
    /// The highlights and notes that move to the kept book.
    pub highlights: u32,
    /// The identifier schemes that the kept book gets, for example `goodreads`.
    pub identifiers: Vec<String>,
    /// The other reading data that the kept book gets from the other books.
    #[serde(default)]
    pub reading: Vec<ReadingData>,
}

/// A kind of reading data of [`MergePlan::reading`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadingData {
    Status,
    Progress,
    Rating,
    Review,
    Bookmarks,
    TimeRead,
}

/// A merge that the user confirmed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookMerge {
    pub keep: BookId,
    /// The books that go into the kept book and are removed.
    pub others: Vec<BookId>,
    /// For a format that more than one book has: the book whose file the kept book
    /// keeps. A format that is not here keeps the file of the kept book, or the file of
    /// the first other book that has it.
    #[serde(default)]
    pub files: Vec<(Format, BookId)>,
}

/// A file of "Add books" that looks like a book of the library: it waits for the review.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AddMatch {
    pub path: PathBuf,
    /// The title and the authors that the file gives.
    pub title: String,
    pub authors: Vec<String>,
    pub format: Format,
    /// The book of the library that it matches.
    pub book: BookRow,
    pub strength: MatchStrength,
    /// True if the book has no file of this format: "Add to that book" shows.
    pub can_add_to: bool,
}

/// What to do with a file of the review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "kebab-case")]
pub enum AddAction {
    NewBook,
    /// "Add to that book": the file becomes another format of the book.
    AddTo {
        book: BookId,
    },
    Skip,
}

impl AddMatch {
    /// The action that the review starts with: "Add to that book" where it shows, else
    /// "Skip".
    pub fn first_action(&self) -> AddAction {
        if self.can_add_to {
            AddAction::AddTo { book: self.book.id }
        } else {
            AddAction::Skip
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddChoice {
    pub path: PathBuf,
    pub action: AddAction,
}

/// A value that "Fetch missing details" found for a missing field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "kebab-case")]
pub enum FoundValue {
    /// A description as plain text, or an ISBN.
    Text(String),
    /// The genres.
    Names(Vec<String>),
    /// A page count.
    Number(u32),
    /// A cover: its file in the cache of the server, and its size.
    Cover {
        file: PathBuf,
        size: crate::CoverSize,
    },
}

/// One missing field of a book, with the value that a source has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundField {
    pub field: DetailField,
    pub value: FoundValue,
    /// The ID of the source, for example `openlibrary`.
    pub source: String,
    /// The name of the source, for example "Open Library".
    pub source_name: String,
}

/// A book of a run of "Fetch missing details" with the values that the sources have
/// for its missing fields. Nothing is stored until
/// [`crate::calls::HealthCalls::apply_found_details`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetailsChange {
    pub book: BookId,
    pub title: String,
    pub authors: Vec<String>,
    /// The thumbnail of the cover of the book, or `None` if it has no cover.
    pub thumb: Option<PathBuf>,
    /// Only the fields that count and that the book has no value in, in the order of
    /// [`DetailField::ALL`].
    pub fields: Vec<FoundField>,
}

/// Why "Fetch missing details" leaves a book as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DetailsKept {
    /// No source knows the book.
    NotFound,
    /// The sources know the book, but none has a value for a missing field.
    NoValues,
    /// The sources did not answer. The value is the error.
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptDetails {
    pub book: BookId,
    pub title: String,
    pub reason: DetailsKept,
}

/// What a run of "Fetch missing details" found so far. The run is a job
/// ([`crate::JobKind::FetchDetails`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundDetails {
    pub job: Option<crate::JobId>,
    pub books: u32,
    /// The books with values to review, in the order of the findings.
    pub changes: Vec<DetailsChange>,
    /// The books whose details stay, in the order of the findings.
    pub kept: Vec<KeptDetails>,
}

impl FoundDetails {
    /// The books that the run looked at: all of them, or fewer after a stop.
    pub fn looked(&self) -> u64 {
        (self.changes.len() + self.kept.len()) as u64
    }

    /// The number of kept books with `reason`, compared by kind.
    pub fn kept_count(&self, reason: &DetailsKept) -> usize {
        self.kept
            .iter()
            .filter(|k| std::mem::discriminant(&k.reason) == std::mem::discriminant(reason))
            .count()
    }

    pub fn field_count(&self) -> usize {
        self.changes.iter().map(|c| c.fields.len()).sum()
    }
}

/// A ticked field of the review of "Fetch missing details".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FieldPick {
    pub book: BookId,
    pub field: DetailField,
}

#[cfg(test)]
#[path = "health_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "health_tests.rs"]
mod tests;
