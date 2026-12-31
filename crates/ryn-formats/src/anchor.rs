use std::collections::HashSet;
use std::ops::Range;

use ryn_api::{AnnotationAnchor, Bookmark, ReadingPosition};
use ryn_parse::clean::is_unseen;
use unicode_normalization::UnicodeNormalization;

use crate::booktext::{BookText, CANONICAL_RULES, ChapterText};

pub const ANCHOR_CONTEXT: usize = 32;

pub fn make_anchor(
    path: &str,
    chapter: &ChapterText,
    range: Range<usize>,
    book_hash: &str,
) -> AnnotationAnchor {
    let before = chapter.shown_before(range.start, ANCHOR_CONTEXT);
    let after: String = chapter
        .shown(range.end..chapter.len(), true, ANCHOR_CONTEXT)
        .into_iter()
        .map(|(_, c)| c)
        .collect();
    AnnotationAnchor {
        chapter: path.to_owned(),
        // `u32::MAX` stays past every chapter. A wrapped value can point into it.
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

fn spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn forms(text: &str) -> Vec<String> {
    let mut forms = vec![spaced(text)];
    let composed: String = forms[0].nfc().collect();
    if composed != forms[0] {
        forms.push(composed);
    }
    forms
}

fn seen(chars: impl IntoIterator<Item = (usize, char)>) -> (Vec<usize>, Vec<char>) {
    let mut positions = Vec::new();
    let mut seen: Vec<char> = Vec::new();
    for (position, c) in chars {
        if !is_unseen(c) && !(c == ' ' && seen.last() == Some(&' ')) {
            positions.push(position);
            seen.push(c);
        }
    }
    (positions, seen)
}

/// Knuth-Morris-Pratt: a compare of each window takes minutes for a long highlight in a repetitive
/// chapter.
fn occurrences(haystack: &[char], needle: &[char]) -> Vec<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return Vec::new();
    }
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
    let forms = forms(text);
    let mut closest: Option<Range<usize>> = None;
    for form in &forms {
        let needle: Vec<char> = format!("{before}{form}{after}").chars().collect();
        let length = form.chars().count();
        let starts = occurrences(&chars, &needle);
        // Every occurrence holds the same text, so one check serves all. A check at each takes the
        // product of the occurrences and the length.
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
    let unseen = |text: &str| text.contains(is_unseen);
    if closest.is_none()
        && (chapter.has_hidden()
            || chars.iter().any(|&c| is_unseen(c))
            || [before, after, text].into_iter().any(unseen))
    {
        let (positions, shown) = seen(chapter.shown(0..chapter.len(), false, usize::MAX));
        for form in &forms {
            let (origins, needle) = seen(format!("{before}{form}{after}").chars().enumerate());
            let text_end = before_len + form.chars().count();
            let mut first_char = origins.partition_point(|&at| at < before_len);
            let mut end = origins.partition_point(|&at| at < text_end);
            while first_char < end && needle[first_char] == ' ' {
                first_char += 1;
            }
            while first_char < end && needle[end - 1] == ' ' {
                end -= 1;
            }
            if first_char == end {
                continue;
            }
            let starts = occurrences(&shown, &needle);
            let range_at = |at: usize| positions[at + first_char]..positions[at + end - 1] + 1;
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

/// Two files of a book can name their chapters alike and cut them at other places, also in the
/// middle of the text of a bookmark.
pub fn carry_bookmarks(book: &BookText, bookmarks: &mut [Bookmark]) {
    struct Wanted {
        needles: Vec<Vec<char>>,
        chapter: Option<String>,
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
                        if wanted.found.len() < 2 {
                            wanted
                                .found
                                .push(ReadingPosition::new(path.clone(), *offset as u32));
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
            _ if wanted.stays || bookmark.text.trim().is_empty() => {}
            [place] => {
                bookmark.position = ReadingPosition {
                    block: bookmark.position.block,
                    ..place.clone()
                }
            }
            _ if wanted.chapter.is_none() => {}
            _ => bookmark.position = ReadingPosition::default(),
        }
    }
}

/// For a bookmark without text: `carry_bookmarks` has nothing to find. Two chapters are the same
/// one only if the chapters beside them are the same too: a chapter of pictures has no text.
pub fn carry_by_chapter_number(old: &BookText, new: &BookText, position: &mut ReadingPosition) {
    let Some(number) = old.spine_index(&position.chapter) else {
        return;
    };
    let same = |number: usize| match (old.spine().get(number), new.spine().get(number)) {
        (Some(from), Some(to)) => match (old.chapter(from), new.chapter(to)) {
            (Some(from), Some(to)) => from.chars() == to.chars() && from.end() == to.end(),
            _ => false,
        },
        (from, to) => from.is_none() && to.is_none(),
    };
    let mut beside = number.saturating_sub(1)..=number + 1;
    if old.spine().len() == new.spine().len() && beside.all(same) {
        position.chapter.clone_from(&new.spine()[number]);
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
