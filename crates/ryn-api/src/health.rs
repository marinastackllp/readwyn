use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, BookRow, Format, SeriesRef};

/// From the strongest to the weakest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MatchStrength {
    SameFile,
    SameEdition,
    SameText,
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuplicateBook {
    pub row: BookRow,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub strength: MatchStrength,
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

/// The ID of a check never changes: the record `finding_ignored` holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Check {
    MissingDetails,
    SmallCover,
    InvalidIsbn,
    SeriesGap,
    SeriesSameNumber,
    SeriesOrder,
    SeriesInTitle,
    Case,
    AuthorSpellings,
    DidNotConvert,
    PartlyConverted,
    BrokenEpub,
    Drm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckFix {
    EditDetails,
    FixCase,
    OneName,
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
            Check::PartlyConverted => ryn_text::text!("health-about-converted-in-part"),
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

    pub fn reads_files(self) -> bool {
        matches!(self, Check::SmallCover | Check::BrokenEpub | Check::Drm)
    }

    pub fn fix(self) -> Option<CheckFix> {
        match self {
            Check::MissingDetails
            | Check::InvalidIsbn
            | Check::SeriesSameNumber
            | Check::SeriesOrder => Some(CheckFix::EditDetails),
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

    pub const DEFAULT: [DetailField; 5] = [
        DetailField::Cover,
        DetailField::Description,
        DetailField::Isbn,
        DetailField::Genre,
        DetailField::Pages,
    ];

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
    pub count: u32,
    pub ignored: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LibraryHealth {
    pub duplicates: Vec<DuplicateGroup>,
    pub duplicate_count: u32,
    pub checks: Vec<CheckCount>,
    pub fields: Vec<DetailField>,
    pub unchecked: u32,
}

impl LibraryHealth {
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

/// The largest number of duplicate groups in [`LibraryHealth`].
pub const MAX_GROUPS: usize = 200;
/// The largest number of findings in [`Findings`].
pub const MAX_FINDINGS: usize = 500;
/// In pixels: the height of the book-screen thumbnail.
pub const SMALL_COVER: u32 = 870;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    pub row: BookRow,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Findings {
    pub check: Check,
    pub findings: Vec<Finding>,
    pub total: u32,
    pub ignored: u32,
    #[serde(default)]
    pub settled: u32,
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FixChange {
    pub book: BookId,
    pub title: String,
    pub field: FixField,
    pub before: String,
    pub after: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<SeriesRef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "fix", rename_all = "kebab-case")]
pub enum FixRequest {
    Case {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        book: Option<BookId>,
    },
    OneName {
        book: BookId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        keep: Option<String>,
    },
    MoveToSeries {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        book: Option<BookId>,
    },
}

impl FixRequest {
    pub fn of(check: Check, book: Option<BookId>) -> Option<FixRequest> {
        match check.fix()? {
            CheckFix::FixCase => Some(FixRequest::Case { book }),
            CheckFix::MoveToSeries => Some(FixRequest::MoveToSeries { book }),
            CheckFix::OneName => book.map(|book| FixRequest::OneName { book, keep: None }),
            CheckFix::EditDetails => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NameSpelling {
    pub name: String,
    pub books: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct FixPreview {
    pub changes: Vec<FixChange>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spellings: Vec<NameSpelling>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeFile {
    pub book: BookId,
    pub size: u64,
    pub added: Option<crate::Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeFormat {
    pub format: Format,
    pub files: Vec<MergeFile>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BookProgress {
    pub book: BookId,
    pub percent: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressChoice {
    /// The kept book comes first.
    pub books: Vec<BookProgress>,
    /// The book that the user most likely wants. Nothing but the choice of the user uses it.
    pub likely: BookId,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergePlan {
    pub keep: BookId,
    pub formats: Vec<MergeFormat>,
    pub shelves: Vec<String>,
    pub reads: u32,
    pub highlights: u32,
    pub identifiers: Vec<String>,
    #[serde(default)]
    pub reading: Vec<ReadingData>,
    /// If it is there, `BookMerge::progress` must name a book.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<ProgressChoice>,
}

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookMerge {
    pub keep: BookId,
    pub others: Vec<BookId>,
    #[serde(default)]
    pub files: Vec<(Format, BookId)>,
    /// The book whose progress and place the kept book has after the merge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<BookId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AddMatch {
    pub path: PathBuf,
    pub title: String,
    pub authors: Vec<String>,
    pub format: Format,
    pub book: BookRow,
    pub strength: MatchStrength,
    pub can_add_to: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "kebab-case")]
pub enum AddAction {
    NewBook,
    AddTo { book: BookId },
    Skip,
}

impl AddMatch {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "kebab-case")]
pub enum FoundValue {
    Text(String),
    Names(Vec<String>),
    Number(u32),
    Cover {
        file: PathBuf,
        size: crate::CoverSize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundField {
    pub field: DetailField,
    pub value: FoundValue,
    pub source: String,
    pub source_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetailsChange {
    pub book: BookId,
    pub title: String,
    pub authors: Vec<String>,
    pub thumb: Option<PathBuf>,
    pub fields: Vec<FoundField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DetailsKept {
    NotFound,
    NoValues,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptDetails {
    pub book: BookId,
    pub title: String,
    pub reason: DetailsKept,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundDetails {
    pub job: Option<crate::JobId>,
    pub books: u32,
    pub changes: Vec<DetailsChange>,
    pub kept: Vec<KeptDetails>,
}

impl FoundDetails {
    pub fn looked(&self) -> u64 {
        (self.changes.len() + self.kept.len()) as u64
    }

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
