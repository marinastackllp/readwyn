//! Durable anchors: where a highlight is in a book, in a form that survives a change of
//! the canonical-text rules and a new edition of the book.
//!
//! An anchor records the chapter, the start and end in the chapter's canonical text, the
//! version of the canonical-text rules ([`CANONICAL_RULES`]), the content hash of the EPUB
//! (the blob hash), and [`ANCHOR_CONTEXT`] characters of shown text on each side of the
//! highlight (fewer at the start or the end of a chapter). An anchor has all of these
//! fields. The anchor as a whole is optional: a highlight that a sync could not place in the
//! EPUB of the library has none (`AnnotationSet::anchor` of `ryn_store::Event`).
//! [`place`] and [`place_in_group`] find the highlight again:
//!
//! 1. In the same EPUB (same hash, or the hash of another file of the book's file group)
//!    with the current rules version, the stored offsets apply. The text there, or its
//!    shown text, must equal the highlight text; if it does not, rule 2 applies. For each
//!    format other than PDF, the converted EPUB 3 keeps the chapters and the canonical text
//!    of each chapter, so the offsets of one file of the group apply to the other. A PDF
//!    original has no canonical text, so no anchor has the hash of a PDF. A changed rules
//!    version does not trust the stored offsets, even in the same EPUB.
//! 2. Otherwise the chapter is searched for the text before, the highlight text, and the
//!    text after, together: first in the canonical text, then in the shown text. One
//!    occurrence is used as it is. Of several, the one whose start is closest to the stored
//!    start is used; of two equally close ones, the first.
//! 3. The search uses the highlight text as the book has it and in composed Unicode form
//!    (NFC), each with every run of white space as one space.
//! 4. Without an occurrence, the highlight is unplaced.
//!
//! The shown text is the canonical text without the text that the markup hides
//! ([`crate::booktext::hidden_by_markup`]). A highlight made in the reader stores its
//! shown text, and its anchor holds the shown text before and after it.
//!
//! The markup hides the readings of ruby (`rt`, `rp`), an element with the attribute
//! `hidden`, a script, a style, and the annotations of a formula (the reader uses
//! `hidden_by_markup` too). A footnote `aside` is shown text: the reader prints it.
//! A hidden element between two spaces leaves one space. A highlight made in the reader
//! stores the shown text of its range as its text (`ChapterText::shown_slice`), so the
//! Notebook, the copy, the export, and a Kobo get
//! what the page showed. Example: a highlight over `<ruby>東京<rt>とうきょう</rt></ruby>へ`
//! stores "東京へ". The context of a highlight ("Show context") is shown text too
//! (`ChapterText::context`): the paragraph before, the own paragraph, and the paragraph after
//! of the shown text. A hidden block (an element with the attribute `hidden` between two
//! paragraphs) is no paragraph of the context, and a footnote reference in a hidden block
//! brings no note. A bookmark keeps the shown text at its place (`ChapterText::shown_from`).
//! Text that a style sheet hides (`display: none`)
//! stays in the shown text: the canonical text does not read the style sheets. In a chapter
//! without hidden text, the shown text is the canonical text. A highlight whose text is the
//! canonical text of its range, with the hidden text, places too: [`place`] compares both
//! forms.

use std::collections::HashSet;
use std::ops::Range;

use ryn_api::{AnnotationAnchor, Bookmark, ReadingPosition};
use unicode_normalization::UnicodeNormalization;

use crate::booktext::{BookText, CANONICAL_RULES, ChapterText};

pub const ANCHOR_CONTEXT: usize = 32;

pub fn make_anchor(
    path: &str,
    chapter: &ChapterText,
    range: Range<usize>,
    book_hash: &str,
) -> AnnotationAnchor {
    // The shown text on each side: the text that the markup hides is not context. In a
    // chapter without hidden text, it is the canonical text.
    let before = chapter.shown_before(range.start, ANCHOR_CONTEXT);
    let after: String = chapter
        .shown(range.end..chapter.len(), true, ANCHOR_CONTEXT)
        .into_iter()
        .map(|(_, c)| c)
        .collect();
    AnnotationAnchor {
        chapter: path.to_owned(),
        // A position past `u32` is past every chapter. `u32::MAX` stays past it; a wrapped
        // value can point into the chapter.
        start: u32::try_from(range.start).unwrap_or(u32::MAX),
        end: u32::try_from(range.end).unwrap_or(u32::MAX),
        rules: CANONICAL_RULES,
        book_hash: book_hash.to_owned(),
        before,
        after,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Placement {
    Stored(Range<usize>),
    Found(Range<usize>),
    /// Not in the chapter. The highlight stays in the highlights list only.
    Unplaced,
}

impl Placement {
    pub fn range(&self) -> Option<Range<usize>> {
        match self {
            Placement::Stored(range) | Placement::Found(range) => Some(range.clone()),
            Placement::Unplaced => None,
        }
    }
}

/// Every whitespace run as one space, without outer spaces.
fn spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `text` with every whitespace run as one space, and in composed form if that differs.
fn forms(text: &str) -> Vec<String> {
    let mut forms = vec![spaced(text)];
    let composed: String = forms[0].nfc().collect();
    if composed != forms[0] {
        forms.push(composed);
    }
    forms
}

/// The start of each occurrence of `needle` in `haystack`, in characters. Occurrences
/// can overlap.
///
/// The search is Knuth-Morris-Pratt: its time is linear in the two lengths. A compare
/// of each window with the needle takes the product of the two lengths, and a long
/// highlight in a repetitive chapter of an outside EPUB then takes minutes.
fn occurrences(haystack: &[char], needle: &[char]) -> Vec<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return Vec::new();
    }
    // `border[i]`: the length of the longest proper prefix of `needle[..=i]` that is
    // also its suffix.
    let mut border = vec![0usize; needle.len()];
    let mut matched = 0;
    for i in 1..needle.len() {
        while matched > 0 && needle[i] != needle[matched] {
            matched = border[matched - 1];
        }
        if needle[i] == needle[matched] {
            matched += 1;
        }
        border[i] = matched;
    }
    let mut out = Vec::new();
    let mut matched = 0;
    for (i, c) in haystack.iter().enumerate() {
        while matched > 0 && *c != needle[matched] {
            matched = border[matched - 1];
        }
        if *c == needle[matched] {
            matched += 1;
        }
        if matched == needle.len() {
            out.push(i + 1 - needle.len());
            matched = border[matched - 1];
        }
    }
    out
}

pub fn place(
    chapter: &ChapterText,
    book_hash: &str,
    anchor: &AnnotationAnchor,
    text: &str,
) -> Placement {
    place_in_group(chapter, &[book_hash], anchor, text)
}

/// Like [`place`], for a book whose file group has the content hashes `group`: the
/// converted EPUB 3 and its original keep the same chapters and canonical text, so the
/// stored offsets of an anchor made in any file of the group apply (rule 1).
pub fn place_in_group(
    chapter: &ChapterText,
    group: &[&str],
    anchor: &AnnotationAnchor,
    text: &str,
) -> Placement {
    let stored = anchor.start as usize..anchor.end as usize;
    let same_book = group.contains(&anchor.book_hash.as_str());
    if same_book
        && anchor.rules == CANONICAL_RULES
        && let Some(range) = chapter.quote(stored.clone(), text)
    {
        return Placement::Stored(range);
    }
    let (before, after) = (&anchor.before, &anchor.after);
    let chars: Vec<char> = chapter.text().chars().collect();
    let before_len = before.chars().count();
    // The highlight text as the book has it, and in composed form.
    let forms = forms(text);
    // The occurrence closest to the stored start; of equally close ones, the first.
    let mut closest: Option<Range<usize>> = None;
    for form in &forms {
        let needle: Vec<char> = format!("{before}{form}{after}").chars().collect();
        let length = form.chars().count();
        let starts = occurrences(&chars, &needle);
        // Every occurrence holds the same text, so the check of the highlight text gives
        // the same answer at each. The check runs once, at the first occurrence, and its
        // result moves to the others: a check at each occurrence takes the product of
        // the occurrences and the length of the highlight.
        let Some(&first) = starts.first() else {
            continue;
        };
        let first_start = first + before_len;
        let Some(checked) = chapter.quote(first_start..first_start + length, text) else {
            continue;
        };
        let (lead, trail) = (checked.start - first_start, checked.end - first_start);
        for at in starts {
            let start = at + before_len;
            let range = start + lead..start + trail;
            let distance = range.start.abs_diff(stored.start);
            if closest
                .as_ref()
                .is_none_or(|best| distance < best.start.abs_diff(stored.start))
            {
                closest = Some(range);
            }
        }
    }
    // A highlight whose text leaves out hidden text: the same search in the shown text.
    // Each occurrence maps back to the canonical positions of its first and last
    // character.
    if closest.is_none() && chapter.has_hidden() {
        let (positions, shown): (Vec<usize>, Vec<char>) = chapter
            .shown(0..chapter.len(), false, usize::MAX)
            .into_iter()
            .unzip();
        for form in &forms {
            let length = form.chars().count();
            if length == 0 {
                continue;
            }
            let needle: Vec<char> = format!("{before}{form}{after}").chars().collect();
            let starts = occurrences(&shown, &needle);
            let range_at = |at: usize| {
                let start = at + before_len;
                positions[start]..positions[start + length - 1] + 1
            };
            // As above: the check runs once, at the first occurrence.
            let Some(&first) = starts.first() else {
                continue;
            };
            if chapter.quote(range_at(first), text).is_none() {
                continue;
            }
            for at in starts {
                let range = range_at(at);
                let distance = range.start.abs_diff(stored.start);
                if closest
                    .as_ref()
                    .is_none_or(|best| distance < best.start.abs_diff(stored.start))
                {
                    closest = Some(range);
                }
            }
        }
    }
    closest.map_or(Placement::Unplaced, Placement::Found)
}

/// Moves `bookmarks`, which another file of the book has, to the places of their texts in
/// `book`: two files can name their chapters alike and cut them at other places. A bookmark
/// whose text is at its own place stays there. A bookmark without text, or whose text the book
/// does not have or has at several other places, gets no page: a place in no chapter. The text
/// can go on in the next chapters, because a cut can be in the middle of it.
pub fn carry_bookmarks(book: &BookText, bookmarks: &mut [Bookmark]) {
    struct Wanted {
        needles: Vec<Vec<char>>,
        /// The chapter of the book with the path of the bookmark.
        chapter: Option<String>,
        /// The text is at the place of the bookmark.
        stays: bool,
        found: Vec<ReadingPosition>,
    }
    let mut wanted: Vec<Wanted> = bookmarks
        .iter()
        .map(|b| Wanted {
            needles: forms(&b.text).iter().map(|f| f.chars().collect()).collect(),
            chapter: book.chapter_path(&b.position.chapter).map(str::to_owned),
            stays: false,
            found: Vec::new(),
        })
        .collect();
    let needles = wanted.iter().flat_map(|w| &w.needles);
    let longest = needles.map(Vec::len).max().unwrap_or(0);
    // From the last chapter to the first: `after` is the start of the text after a chapter.
    let mut after: Vec<char> = Vec::new();
    let mut searched: HashSet<&str> = HashSet::new();
    for path in book.spine().iter().rev() {
        let (Some(name), Some(chapter)) = (book.chapter_path(path), book.chapter(path)) else {
            continue;
        };
        let followed = |mut text: Vec<char>| {
            if text.last().is_some_and(|c| *c != ' ') {
                text.push(' ');
            }
            text.extend(&after);
            text
        };
        // A document that the spine repeats is searched once.
        if searched.insert(name) {
            let (positions, shown): (Vec<usize>, Vec<char>) = chapter
                .shown(0..chapter.len(), false, usize::MAX)
                .into_iter()
                .unzip();
            let text = followed(shown);
            for (bookmark, wanted) in bookmarks.iter().zip(&mut wanted) {
                let own = (wanted.chapter.as_deref() == Some(name)).then(|| {
                    let offset = bookmark.position.offset as usize;
                    let at = positions.partition_point(|p| *p < offset);
                    at + usize::from(text.get(at) == Some(&' '))
                });
                for needle in &wanted.needles {
                    for at in occurrences(&text, needle) {
                        let Some(offset) = positions.get(at) else {
                            break;
                        };
                        wanted.stays |= own == Some(at);
                        // Two places are enough to know that the text has no single place.
                        if wanted.found.len() < 2 {
                            wanted.found.push(ReadingPosition {
                                chapter: path.clone(),
                                offset: *offset as u32,
                            });
                        }
                    }
                }
            }
        }
        let start = chapter.shown(0..chapter.len(), false, longest);
        let mut text = followed(start.into_iter().map(|(_, c)| c).collect());
        text.truncate(longest);
        after = text;
    }
    for (bookmark, wanted) in bookmarks.iter_mut().zip(wanted) {
        match wanted.found.as_slice() {
            _ if wanted.stays => {}
            [place] => bookmark.position = place.clone(),
            // A chapter that the book does not have gives no page as it is.
            _ if wanted.chapter.is_none() => {}
            _ => bookmark.position = ReadingPosition::default(),
        }
    }
}

#[cfg(test)]
#[path = "anchor_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "anchor_carry_bookmarks_tests.rs"]
mod carry_bookmarks_tests;

#[cfg(test)]
#[path = "anchor_offsets_past_u32_tests.rs"]
mod anchor_offsets_past_u32_tests;

#[cfg(test)]
#[path = "anchor_shown_text_tests.rs"]
mod anchor_shown_text_tests;
