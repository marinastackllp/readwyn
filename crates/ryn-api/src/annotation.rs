use serde::{Deserialize, Serialize};

use crate::{BookId, LibraryId, Timestamp};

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

/// It names only the changed fields: another Mac can have changed the other field meanwhile.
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
}

impl HighlightChange {
    pub fn note(note: Option<String>) -> Self {
        Self {
            note: Some(note),
            color: None,
        }
    }

    pub fn color(color: HighlightColor) -> Self {
        Self {
            note: None,
            color: Some(color),
        }
    }

    pub fn both(note: Option<String>, color: HighlightColor) -> Self {
        Self {
            note: Some(note),
            color: Some(color),
        }
    }

    pub fn applied(
        &self,
        note: Option<String>,
        color: HighlightColor,
    ) -> (Option<String>, HighlightColor) {
        (
            self.note.clone().unwrap_or(note),
            self.color.unwrap_or(color),
        )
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
    /// The earlier texts of the same field that the library took. The library can have one in a note
    /// with the text of another page or computer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drafts: Vec<String>,
    /// The paragraphs of another page or computer that the library had in the note. This field takes
    /// none of them out, also if a draft has the same words.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub others: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewStep {
    Done,
    Store,
    /// The library has a review that the user did not replace. Neither text may go.
    KeepBoth,
}

/// The library stores a review without the spaces at its ends, and no empty review.
pub fn review_text(review: Option<&str>) -> Option<&str> {
    review.map(str::trim).filter(|review| !review.is_empty())
}

impl WaitingNote {
    pub fn is_of(&self, library: &LibraryId, book: BookId, highlight: Option<&str>) -> bool {
        self.library == *library && self.book == book && self.highlight.as_deref() == highlight
    }

    /// Not `==`: `keep_later_save` can change one of the two.
    pub fn has_text_of(&self, other: &WaitingNote) -> bool {
        self.is_of(&other.library, other.book, other.highlight.as_deref())
            && self.text == other.text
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
        } else if self.text.is_none() {
            ReviewStep::Done
        } else {
            ReviewStep::KeepBoth
        }
    }

    /// The change that gives the library the text one time, and keeps a note that the user did not
    /// see above it. `None`: the library needs no change.
    pub fn change_of(&self, stored: Option<&str>) -> Option<HighlightChange> {
        if self.text.as_deref() == stored {
            return None;
        }
        let note = match (&self.text, stored) {
            (text, _) if self.replaces_note(stored) => text.clone(),
            (text, Some(stored)) if let Some(note) = self.after_draft(text.as_deref(), stored) => {
                Some(note).filter(|note| !note.is_empty())
            }
            (None, _) => return None,
            (Some(text), Some(stored)) if has_paragraphs(stored, text) => return None,
            (Some(text), Some(stored)) if !has_paragraphs(text, stored) => {
                Some(format!("{stored}\n\n{text}"))
            }
            (Some(text), _) => Some(text.clone()),
        };
        Some(HighlightChange::note(note))
    }

    fn replaces_note(&self, stored: Option<&str>) -> bool {
        self.replaces.iter().any(|note| note.as_deref() == stored)
    }

    fn draft_in(&self, stored: &str) -> Option<&String> {
        let mut newest = self.drafts.iter().rev();
        newest.find(|draft| !draft.trim().is_empty() && has_paragraphs(stored, draft))
    }

    /// `stored` with `text` in the place of the draft in it. `None`: there is no such draft, `text`
    /// needs no place, or a text of another page or computer would go with the draft.
    fn after_draft(&self, text: Option<&str>, stored: &str) -> Option<String> {
        let draft = self.draft_in(stored)?;
        let has_all = |text| {
            has_paragraphs(text, stored)
                || has_paragraphs(stored, text) && has_paragraphs(text, draft)
        };
        if text.is_some_and(has_all) {
            return None;
        }
        let rest = replace_paragraphs(stored, draft, None)?;
        let note = match text {
            Some(text) if !has_paragraphs(&rest, text) => {
                replace_paragraphs(stored, draft, Some(text))?
            }
            _ => rest,
        };
        let has = |note: &str, other: &str| paragraphs(note).any(|part| part == other);
        let mut others = self.others.iter();
        let keeps_others = others.all(|other| has(&note, other) || !has(stored, other));
        keeps_others.then_some(note)
    }

    /// Call it with the note that the library has before it gets this text.
    pub fn keep_others(&mut self, stored: Option<&str>) {
        let Some(stored) = stored.filter(|stored| !self.replaces_note(Some(stored))) else {
            return;
        };
        let draft = self.draft_in(stored);
        let rest = draft.and_then(|draft| replace_paragraphs(stored, draft, None));
        self.add_others([rest.as_deref().unwrap_or(stored)]);
    }

    /// Another page or computer gave these texts to the library.
    pub fn add_others<'a>(&mut self, texts: impl IntoIterator<Item = &'a str>) {
        for part in texts.into_iter().flat_map(paragraphs) {
            if !self.others.iter().any(|other| other == part) {
                self.others.push(part.to_owned());
            }
        }
    }

    /// The user saves `text` after this note: this note must not replace it.
    pub fn keep_later_save(&mut self, text: Option<&str>) {
        if !self.is_same(self.text.as_deref(), text) {
            let mut replaces = std::mem::take(&mut self.replaces);
            replaces.retain(|note| !self.is_same(note.as_deref(), text));
            self.replaces = replaces;
            let is_in_text = |draft: &String| text.is_some_and(|text| has_paragraphs(text, draft));
            self.drafts.retain(|draft| !is_in_text(draft));
        }
    }
}

fn has_paragraphs(note: &str, part: &str) -> bool {
    format!("\n\n{note}\n\n").contains(&format!("\n\n{part}\n\n"))
}

fn paragraphs(note: &str) -> impl Iterator<Item = &str> {
    let parts = note.split("\n\n").map(str::trim);
    parts.filter(|part| !part.is_empty())
}

fn replace_paragraphs(note: &str, part: &str, text: Option<&str>) -> Option<String> {
    let note = format!("\n\n{note}\n\n");
    let (before, after) = note.split_once(&format!("\n\n{part}\n\n"))?;
    let before = before.strip_prefix("\n\n");
    let after = after.strip_suffix("\n\n");
    let parts: Vec<_> = before.into_iter().chain(text).chain(after).collect();
    Some(parts.join("\n\n"))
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
