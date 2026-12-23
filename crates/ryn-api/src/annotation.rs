//! Highlights and notes: the annotation of a book, its place, its context, and its colour.

use serde::{Deserialize, Serialize};

use crate::Timestamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnnotationKind {
    Highlight,
    /// Highlighted text with a note.
    Note,
}

/// The text around a highlight in the book. `before` ends where the highlight starts and
/// `after` starts where it ends. A line break separates paragraphs. A footnote reference
/// shows as its label, for example `⁴⁷`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnotationContext {
    pub before: String,
    pub after: String,
    /// The footnotes that the context and the highlight refer to, in reading order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Footnote>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Footnote {
    /// The reference as the context shows it, for example `⁴⁷`.
    pub label: String,
    pub text: String,
    /// Where the context shows the label. `None` if that is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<LabelPlace>,
}

/// The start of a footnote label, in bytes: in `before` or `after` of its
/// [`AnnotationContext`], or in the text of the highlight between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LabelPlace {
    Before(u32),
    Marked(u32),
    After(u32),
}

/// Where a highlight is in the library's EPUB, independent of the device's file format.
/// `chapter` is the chapter's path inside the EPUB. `start` and `end` count characters
/// in the chapter's canonical text (see `ryn_formats::ChapterText`). A reader places the
/// highlight only if the text there equals the highlight text.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AnnotationAnchor {
    pub chapter: String,
    pub start: u32,
    pub end: u32,
    /// The version of the canonical-text rules that measured `start` and `end`
    /// (`ryn_formats::CANONICAL_RULES`).
    pub rules: u32,
    /// The content hash (SHA-256, hex) of the EPUB that `start` and `end` were measured on.
    pub book_hash: String,
    /// About 32 characters of the chapter's canonical text before the highlight.
    pub before: String,
    /// About 32 characters of the chapter's canonical text after the highlight.
    pub after: String,
}

/// Where a highlight is in the book as a whole.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnnotationLocation {
    /// The share of the book's text before the highlight, 0 to 1.
    pub position: f32,
    /// The printed page, from the publisher's page list in the book.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print_page: Option<String>,
}

/// The page of a highlight, as the library shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PageNumber {
    /// The printed page from the book's page list.
    Print(String),
    /// The position in the book applied to the book's page count.
    Estimated { page: u32, of: u32 },
    /// The position in the book, if the book has no page count.
    Percent(u32),
}

impl PageNumber {
    /// The estimated page of a percent read in a book of `pages` pages, from the first page
    /// to the last. A book without pages has no page.
    pub fn estimated_at(percent: f32, pages: u32) -> Option<PageNumber> {
        if pages == 0 {
            return None;
        }
        let share = percent.clamp(0.0, 100.0) / 100.0;
        let page = ((share * pages as f32).round() as u32).clamp(1, pages);
        Some(PageNumber::Estimated { page, of: pages })
    }

    /// The page as the app shows it: `p. 142` printed, `~p. 142` estimated, or `~37%`.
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

/// The colour of a highlight. The app has its own four colours; a device's own colour
/// values convert to and from these at the device boundary.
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

/// A change of a highlight. It names only the fields that the user changed; each field that
/// it does not name keeps its stored value. So a change of the colour does not put back an
/// older note that the reader showed, and a save of the note does not put back an older
/// colour: another Mac can have changed the other field meanwhile.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct HighlightChange {
    /// The new note, if the change names it. `Some(None)` removes the note.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "named"
    )]
    pub note: Option<Option<String>>,
    /// The new colour, if the change names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<HighlightColor>,
}

impl HighlightChange {
    /// A change of the note only. `None` removes the note.
    pub fn note(note: Option<String>) -> Self {
        Self {
            note: Some(note),
            color: None,
        }
    }

    /// A change of the colour only.
    pub fn color(color: HighlightColor) -> Self {
        Self {
            note: None,
            color: Some(color),
        }
    }

    /// A change of the note and of the colour.
    pub fn both(note: Option<String>, color: HighlightColor) -> Self {
        Self {
            note: Some(note),
            color: Some(color),
        }
    }

    /// The note and the colour of a highlight with `note` and `color` after the change.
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

/// Where an annotation was made: `kobo` for a Kobo device, `mac` for the reader of this
/// app.
pub const SOURCE_MAC: &str = "mac";

/// A highlight, or a highlight with a note, made on a device or in the reader.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Annotation {
    /// The ID of the annotation, for example a Kobo `BookmarkID`. A highlight made in
    /// the reader has a new UUID.
    pub id: String,
    /// Where the annotation was made, for example `kobo` or `mac`.
    pub source: String,
    pub kind: AnnotationKind,
    pub color: HighlightColor,
    pub text: String,
    pub note: Option<String>,
    /// The nearest table-of-contents heading at or before the highlight.
    pub chapter_title: Option<String>,
    /// The reading order of the chapter file.
    pub chapter_index: Option<u32>,
    /// The position in the chapter, 0 to 1.
    pub chapter_progress: f32,
    pub created: Option<Timestamp>,
    pub modified: Option<Timestamp>,
    /// The surrounding text, if the device's book file gave it exactly.
    pub context: Option<AnnotationContext>,
    /// The position in the library's EPUB, if the highlight text is there exactly.
    pub anchor: Option<AnnotationAnchor>,
    pub location: Option<AnnotationLocation>,
    /// The page to show. The backend fills it from `location` and the page count.
    pub page: Option<PageNumber>,
}

#[cfg(test)]
#[path = "annotation_change_tests.rs"]
mod change_tests;
