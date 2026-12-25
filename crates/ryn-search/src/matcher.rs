use std::sync::LazyLock;

use ryn_parse::chars::is_invisible_in_word;
use ryn_parse::cut::word_reach;
use unicode_normalization::char::canonical_combining_class;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};

use crate::loose::is_accent;

/// The range is in characters of the chapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Match {
    pub chapter: u32,
    pub start: u32,
    pub end: u32,
}

/// One character folds to one character, so a folded text has the offsets of the text.
#[inline]
pub fn fold(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    let mut lower = c.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some('ς'), None) => 'σ',
        (Some(l), None) => l,
        _ => c,
    }
}

const MEMO_SLOTS: usize = 1024;

/// A caseless script (Tamil, CJK) uses a few hundred characters, and each of them then costs no
/// `char::to_lowercase`.
struct FoldMemo {
    slots: [(u32, char); MEMO_SLOTS],
}

impl FoldMemo {
    fn new() -> Self {
        Self {
            slots: [(u32::MAX, '\0'); MEMO_SLOTS],
        }
    }

    #[inline]
    fn fold(&mut self, c: char) -> char {
        if c.is_ascii() {
            return c.to_ascii_lowercase();
        }
        let slot = &mut self.slots[c as usize & (MEMO_SLOTS - 1)];
        if slot.0 == c as u32 {
            return slot.1;
        }
        let folded = fold(c);
        *slot = (c as u32, folded);
        folded
    }
}

pub fn query_chars(query: &str) -> Vec<char> {
    let mut chars: Vec<char> = query
        .chars()
        .filter(|&c| !is_invisible_in_word(c))
        .nfc()
        .map(|c| if c.is_whitespace() { ' ' } else { fold(c) })
        .collect();
    chars.dedup_by(|next, last| *next == ' ' && *last == ' ');
    chars
}

struct Composed {
    chars: Vec<char>,
    /// The place in the text of each composed character, and the length of the text at the end.
    /// The characters of one changed letter have one place.
    places: Vec<usize>,
}

impl Composed {
    fn of(text: &[char]) -> Option<Self> {
        let letters = || text.chunk_by(|_, &next| joins_a_letter(next));
        if letters().all(is_composed) {
            return None;
        }
        let mut composed = Self {
            chars: Vec::with_capacity(text.len()),
            places: Vec::with_capacity(text.len() + 1),
        };
        let mut place = 0;
        for letter in letters() {
            let mut same = 0;
            for (i, c) in letter.iter().copied().nfc().enumerate() {
                composed.chars.push(c);
                composed.places.push(place + same);
                if same == i && letter.get(i) == Some(&c) {
                    same += 1;
                }
            }
            place += letter.len();
        }
        composed.places.push(place);
        Some(composed)
    }

    /// `None` if the range cuts a letter.
    fn range_in_text(&self, start: usize, end: usize) -> Option<(usize, usize)> {
        let cuts = |at: usize| at > 0 && self.places[at - 1] == self.places[at];
        (!cuts(start) && !cuts(end)).then(|| (self.places[start], self.places[end]))
    }
}

/// Without this table, the lookups of each character make the find in Tamil or CJK up to five times
/// slower.
static PLAIN: LazyLock<Vec<bool>> = LazyLock::new(|| {
    let plain = |c| canonical_combining_class(c) == 0 && quick_check(c) == IsNormalized::Yes;
    (0..0x1_0000)
        .map(|c| char::from_u32(c).is_some_and(plain))
        .collect()
});

fn is_plain(c: char) -> bool {
    c < '\u{300}' || PLAIN.get(c as usize).is_some_and(|&plain| plain)
}

fn quick_check(c: char) -> IsNormalized {
    is_nfc_quick(std::iter::once(c))
}

fn joins_a_letter(c: char) -> bool {
    !is_plain(c) && (canonical_combining_class(c) != 0 || quick_check(c) == IsNormalized::Maybe)
}

fn is_composed(letter: &[char]) -> bool {
    if letter.iter().all(|&c| is_plain(c)) {
        return true;
    }
    match is_nfc_quick(letter.iter().copied()) {
        IsNormalized::Yes => true,
        IsNormalized::No => false,
        IsNormalized::Maybe => letter.iter().copied().nfc().eq(letter.iter().copied()),
    }
}

pub fn find(chapters: &[&[char]], query: &[char]) -> Vec<Match> {
    let mut matches = Vec::new();
    let Some((&first, rest)) = query.split_first() else {
        return matches;
    };
    let mut memo = FoldMemo::new();
    for (chapter, text) in chapters.iter().enumerate() {
        let composed = Composed::of(text);
        let chars = composed.as_ref().map_or(*text, |c| &c.chars);
        let mut i = 0;
        while i < chars.len() {
            let after_first = match_one(chars, i, first, &mut memo);
            let found = if let Some(from) = after_first {
                match_rest(chars, from, rest, &mut memo)
                    .filter(|&end| !chars.get(end).copied().is_some_and(is_accent))
                    .and_then(|end| {
                        let range = match &composed {
                            Some(composed) => composed.range_in_text(i, end)?,
                            None => (i, end),
                        };
                        Some((end, range))
                    })
            } else {
                None
            };
            match found {
                Some((next, (start, end))) => {
                    matches.push(Match {
                        chapter: chapter as u32,
                        start: start as u32,
                        end: end as u32,
                    });
                    i = next;
                }
                // From inside a run of spaces, the scan of a long run is quadratic.
                None if first == ' ' => i = after_first.unwrap_or(i + 1),
                None => i += 1,
            }
        }
    }
    matches
}

fn match_rest(text: &[char], from: usize, rest: &[char], memo: &mut FoldMemo) -> Option<usize> {
    let mut at = from;
    for &q in rest {
        while is_invisible_in_word(*text.get(at)?) {
            at += 1;
        }
        at = match_one(text, at, q, memo)?;
    }
    Some(at)
}

#[inline]
fn match_one(text: &[char], at: usize, q: char, memo: &mut FoldMemo) -> Option<usize> {
    let &c = text.get(at)?;
    if q != ' ' {
        return (memo.fold(c) == q).then_some(at + 1);
    }
    if !c.is_whitespace() {
        return None;
    }
    let mut end = at + 1;
    for (i, &c) in text.iter().enumerate().skip(end) {
        if c.is_whitespace() {
            end = i + 1;
        } else if !is_invisible_in_word(c) {
            break;
        }
    }
    Some(end)
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Snippet {
    pub before: String,
    pub text: String,
    pub after: String,
}

pub fn snippet(chars: &[char], start: u32, end: u32, context: usize) -> Snippet {
    let len = chars.len();
    let end = (end as usize).min(len);
    let start = (start as usize).min(end);
    let mut lo = start.saturating_sub(context);
    if lo > 0
        && !chars[lo - 1].is_whitespace()
        && let Some(i) = chars[lo..start]
            .iter()
            .take(word_reach(context))
            .position(|c| c.is_whitespace())
    {
        lo += i + 1;
    }
    let mut hi = (end + context).min(len);
    if hi < len
        && !chars[hi].is_whitespace()
        && let Some(i) = chars[end..hi]
            .iter()
            .rev()
            .take(word_reach(context))
            .position(|c| c.is_whitespace())
    {
        hi -= i + 1;
    }
    let mut before = String::new();
    if lo > 0 {
        before.push('…');
    }
    push_collapsed(&mut before, &chars[lo..start]);
    let mut text = String::new();
    push_collapsed(&mut text, &chars[start..end]);
    let mut after = String::new();
    push_collapsed(&mut after, &chars[end..hi]);
    if hi < len {
        after.push('…');
    }
    Snippet {
        before,
        text,
        after,
    }
}

fn push_collapsed(out: &mut String, chars: &[char]) {
    let mut space = false;
    for &c in chars {
        if is_invisible_in_word(c) {
            continue;
        }
        if c.is_whitespace() {
            if !space {
                out.push(' ');
            }
            space = true;
        } else {
            out.push(c);
            space = false;
        }
    }
}

#[cfg(test)]
#[path = "matcher_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "matcher_soft_hyphens_tests.rs"]
mod soft_hyphens_tests;

#[cfg(test)]
#[path = "matcher_white_space_tests.rs"]
mod white_space_tests;
