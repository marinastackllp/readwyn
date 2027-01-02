use serde::{Deserialize, Serialize};

use crate::{BookId, Computer, LibraryId, Timestamp};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnnotationKind {
    Highlight,
    Note,
}

impl AnnotationKind {
    pub fn of_note(note: Option<&str>) -> AnnotationKind {
        if note.is_some() {
            AnnotationKind::Note
        } else {
            AnnotationKind::Highlight
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnotationContext {
    pub before: String,
    pub after: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Footnote>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Footnote {
    pub label: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<LabelPlace>,
}

/// In bytes, in `before` or `after` of the [`AnnotationContext`], or in the highlight between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LabelPlace {
    Before(u32),
    Marked(u32),
    After(u32),
}

/// `start` and `end` count characters in the canonical text of the chapter
/// (`ryn_formats::ChapterText`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AnnotationAnchor {
    pub chapter: String,
    pub start: u32,
    pub end: u32,
    pub rules: u32,
    pub book_hash: String,
    pub before: String,
    pub after: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnnotationLocation {
    /// 0 to 1.
    pub position: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print_page: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PageNumber {
    Print(String),
    Estimated { page: u32, of: u32 },
    Percent(u32),
}

impl PageNumber {
    pub fn estimated_at(percent: f32, pages: u32) -> Option<PageNumber> {
        if pages == 0 {
            return None;
        }
        let share = percent.clamp(0.0, 100.0) / 100.0;
        let page = ((share * pages as f32).round() as u32).clamp(1, pages);
        Some(PageNumber::Estimated { page, of: pages })
    }

    pub fn label(&self) -> String {
        match self {
            PageNumber::Print(page) => ryn_text::text!("annotation-page", page = page.as_str()),
            PageNumber::Estimated { page, .. } => {
                ryn_text::text!("annotation-page-estimated", page = *page)
            }
            PageNumber::Percent(percent) => {
                ryn_text::text!("annotation-percent-estimated", percent = *percent)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HighlightColor {
    #[default]
    Yellow,
    Pink,
    Blue,
    Green,
}

impl HighlightColor {
    pub const ALL: [HighlightColor; 4] = [
        HighlightColor::Yellow,
        HighlightColor::Pink,
        HighlightColor::Blue,
        HighlightColor::Green,
    ];

    pub fn label(self) -> &'static str {
        match self {
            HighlightColor::Yellow => ryn_text::text!("annotation-yellow"),
            HighlightColor::Pink => ryn_text::text!("annotation-pink"),
            HighlightColor::Blue => ryn_text::text!("annotation-blue"),
            HighlightColor::Green => ryn_text::text!("annotation-green"),
        }
    }
}

/// It names only the changed fields: another Mac can have changed the other field meanwhile. The
/// library joins the note to one that the user did not see.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct HighlightChange {
    /// `Some(None)` removes the note.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "named"
    )]
    pub note: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<HighlightColor>,
    /// As in [`WaitingNote`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replaces: Vec<Option<String>>,
    /// As in [`WaitingNote`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub joined: Vec<(String, Option<String>)>,
    /// The change waited in the offline queue. If another Mac deleted the highlight meanwhile, a
    /// typed note brings it back.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub brings_back: bool,
}

impl HighlightChange {
    /// The user saw no note.
    pub fn note(note: Option<String>) -> Self {
        Self {
            note: Some(note),
            ..Self::default()
        }
    }

    pub fn color(color: HighlightColor) -> Self {
        Self {
            color: Some(color),
            ..Self::default()
        }
    }

    pub fn both(note: Option<String>, color: HighlightColor) -> Self {
        Self {
            color: Some(color),
            ..Self::note(note)
        }
    }

    /// The user saw the note `shown`.
    pub fn over(mut self, shown: Option<&str>) -> Self {
        self.replaces.push(shown.map(str::to_owned));
        self
    }

    pub fn applied(
        &self,
        note: Option<String>,
        color: HighlightColor,
    ) -> (Option<String>, HighlightColor) {
        (self.note_after(note), self.color.unwrap_or(color))
    }

    /// The note has the text one time, and keeps a note that the user did not see above it.
    pub fn note_after(&self, stored: Option<String>) -> Option<String> {
        let Some(text) = &self.note else {
            return stored;
        };
        let mut joined = self.joined.iter();
        if let Some((_, note)) = joined.find(|(left, _)| Some(left) == stored.as_ref()) {
            note.clone()
        } else if self.replaces.contains(&stored) {
            text.clone()
        } else {
            join_notes(stored.as_deref(), text.as_deref())
        }
    }

    pub fn changed(&self, stored: Option<String>) -> ChangedNote {
        ChangedNote {
            now: self.note_after(stored.clone()),
            before: stored,
        }
    }
}

/// The note of a highlight before and after a change. Only the place that made the change knows both.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ChangedNote {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now: Option<String>,
}

impl ChangedNote {
    /// The part that is not the `text` of the change. If the same words can be of another writer,
    /// it has them.
    pub fn above(&self, text: Option<&str>, replaces: &[Option<String>]) -> Option<String> {
        if replaces.contains(&self.before) {
            return None;
        }
        let before = self.before.as_deref();
        if join_notes(before, text) == self.now {
            return self.before.clone();
        }
        let now = self.now.as_deref()?;
        let was_there = before.is_some_and(|before| has_paragraphs(before, now));
        let above = text.and_then(|text| now.strip_suffix(text)?.strip_suffix("\n\n"));
        Some(above.filter(|_| !was_there).unwrap_or(now).to_owned())
    }
}

/// A field that the JSON names is `Some`, also when its value is `null`.
fn named<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

/// A typed note of a highlight, or a typed review of a book, that its library does not have yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingNote {
    /// Another computer can have a copy of the library.
    pub computer: Computer,
    pub library: LibraryId,
    pub book: BookId,
    /// `None`: the text is the review of the book.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highlight: Option<String>,
    /// `None` removes the note or the review.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The notes that the user replaced. The user did not see any other note.
    pub replaces: Vec<Option<String>>,
    /// Each whole note that the app can have left in the library, and the note that this text makes of
    /// it. If another writer changed the note since, no pair fits.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub joined: Vec<(String, Option<String>)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewStep {
    Done,
    Store,
    /// The library has a review that the user did not replace. Neither text may go.
    KeepBoth,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReviewChange {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<String>,
    #[serde(default)]
    pub replaces: Vec<Option<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReviewAnswer {
    Stored,
    Other(Option<String>),
}

impl ReviewChange {
    pub fn may_replace(&self, stored: Option<&str>) -> bool {
        let mut known = self.replaces.iter().chain([&self.review]);
        known.any(|review| review_text(review.as_deref()) == review_text(stored))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteEnd {
    InLibrary,
    BehindNewer,
    /// Only for a review: the connection went, and the library can have it.
    NoReply,
    Left,
}

impl NoteEnd {
    pub fn of_each(notes: &[WaitingNote], left: &[WaitingNote]) -> Vec<Self> {
        let end_of = |note| {
            if left.contains(note) {
                Self::Left
            } else {
                Self::InLibrary
            }
        };
        notes.iter().map(end_of).collect()
    }
}

/// The library stores a review without the spaces at its ends, and no empty review.
pub fn review_text(review: Option<&str>) -> Option<&str> {
    review.map(str::trim).filter(|review| !review.is_empty())
}

impl WaitingNote {
    pub fn is_of(&self, library: &LibraryId, book: BookId, highlight: Option<&str>) -> bool {
        self.library == *library && self.book == book && self.highlight.as_deref() == highlight
    }

    pub fn is_of_field_of(&self, other: &WaitingNote) -> bool {
        self.computer == other.computer
            && self.is_of(&other.library, other.book, other.highlight.as_deref())
    }

    /// Not `==`: `keep_later_save` can change one of the two.
    pub fn has_text_of(&self, other: &WaitingNote) -> bool {
        self.is_of_field_of(other) && self.text == other.text
    }

    pub fn is_same_entry(&self, written: &WaitingNote) -> bool {
        let mut replaces = self.replaces.iter();
        let is_rest = replaces.all(|text| written.replaces.contains(text));
        self.has_text_of(written) && (self.highlight.is_some() || is_rest)
    }

    pub fn until_the_end(&self) -> Self {
        let mut note = self.clone();
        if note.highlight.is_none() {
            (note.replaces).retain(|review| review_text(review.as_deref()).is_none());
        }
        note
    }

    fn is_same(&self, one: Option<&str>, other: Option<&str>) -> bool {
        match self.highlight {
            Some(_) => one == other,
            None => review_text(one) == review_text(other),
        }
    }

    pub fn review_step(&self, stored: Option<&str>) -> ReviewStep {
        let mut replaced = self.replaces.iter();
        if self.is_same(self.text.as_deref(), stored) {
            ReviewStep::Done
        } else if replaced.any(|review| self.is_same(review.as_deref(), stored)) {
            ReviewStep::Store
        } else if review_text(self.text.as_deref())
            .is_none_or(|text| stored.is_some_and(|stored| has_paragraphs(stored, text)))
        {
            ReviewStep::Done
        } else {
            ReviewStep::KeepBoth
        }
    }

    pub fn limit_replaces(&mut self) {
        let mut room = crate::MAX_REVIEW;
        let mut later = self.replaces.iter().skip(1).rev();
        let too_much = later.position(|review| {
            let bytes = review.as_ref().map_or(0, String::len);
            let has_room = bytes <= room;
            room = room.saturating_sub(bytes);
            !has_room
        });
        if let Some(newest) = too_much {
            let end = self.replaces.len() - newest;
            self.replaces.drain(1..end);
        }
    }

    pub fn review_change(&self) -> ReviewChange {
        ReviewChange {
            review: self.text.clone(),
            replaces: self.replaces.clone(),
        }
    }

    pub fn is_over(&self, older: &WaitingNote) -> bool {
        self.highlight.is_none()
            && older.text.is_some()
            && older.is_of_field_of(self)
            && (self.replaces.iter())
                .any(|text| self.is_same(text.as_deref(), older.text.as_deref()))
    }

    pub fn change(&self) -> HighlightChange {
        HighlightChange {
            note: Some(self.text.clone()),
            color: None,
            replaces: self.replaces.clone(),
            joined: self.joined.clone(),
            brings_back: false,
        }
    }

    /// `None`: the library needs no change.
    pub fn change_of(&self, stored: Option<&str>) -> Option<HighlightChange> {
        let change = self.change();
        let note = change.note_after(stored.map(str::to_owned));
        (note.as_deref() != stored).then_some(change)
    }

    /// The user saves `text` after this note: this note must not replace it.
    pub fn keep_later_save(&mut self, text: Option<&str>) {
        if !self.is_same(self.text.as_deref(), text) {
            let mut replaces = std::mem::take(&mut self.replaces);
            replaces.retain(|note| !self.is_same(note.as_deref(), text));
            self.replaces = replaces;
            self.joined.retain(|(left, _)| Some(left.as_str()) != text);
        }
    }
}

fn has_paragraphs(note: &str, part: &str) -> bool {
    format!("\n\n{note}\n\n").contains(&format!("\n\n{part}\n\n"))
}

/// `text` one time, below a `note` that does not have it. No paragraph goes.
pub fn join_notes(note: Option<&str>, text: Option<&str>) -> Option<String> {
    match (note, text) {
        (Some(note), Some(text)) if has_paragraphs(note, text) => Some(note.to_owned()),
        (Some(note), Some(text)) if !has_paragraphs(text, note) => {
            Some(format!("{note}\n\n{text}"))
        }
        _ => text.or(note).map(str::to_owned),
    }
}

pub const SOURCE_MAC: &str = "mac";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Annotation {
    pub id: String,
    pub source: String,
    pub kind: AnnotationKind,
    pub color: HighlightColor,
    pub text: String,
    pub note: Option<String>,
    pub chapter_title: Option<String>,
    pub chapter_index: Option<u32>,
    /// 0 to 1.
    pub chapter_progress: f32,
    pub created: Option<Timestamp>,
    pub modified: Option<Timestamp>,
    pub context: Option<AnnotationContext>,
    pub anchor: Option<AnnotationAnchor>,
    pub location: Option<AnnotationLocation>,
    pub page: Option<PageNumber>,
}

#[cfg(test)]
#[path = "annotation_change_tests.rs"]
mod change_tests;
#[cfg(test)]
#[path = "annotation_waiting_note_tests.rs"]
mod waiting_note_tests;
