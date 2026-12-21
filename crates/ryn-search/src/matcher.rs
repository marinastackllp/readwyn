use ryn_parse::chars::is_invisible_in_word;

/// A match: a range of character offsets in one chapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Match {
    pub chapter: u32,
    pub start: u32,
    pub end: u32,
}

/// The fold of a character: its lowercase form if that is one character, else the
/// character itself. The final sigma "ς" folds to "σ", so "λόγος" matches "ΛΌΓΟΣ". So a
/// folded text has the offsets of the text.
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

/// The number of slots of [`FoldMemo`]: a power of two.
const MEMO_SLOTS: usize = 1024;

/// A memo of [`fold`] for one scan of [`find`], direct-mapped: the slot of a character is
/// its code point modulo [`MEMO_SLOTS`]. A slot holds a character and its fold; the key
/// of an empty slot is `u32::MAX`, which is no character. So the memo gives exactly
/// `fold(c)`. A caseless script (Tamil, CJK) uses a few hundred characters, and each of
/// them then costs no `char::to_lowercase`. ASCII does not use the memo. The memo lives on
/// the stack of one call (8 KB): the calls share nothing.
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

/// The folded query of the text that the user typed. An invisible character inside a
/// word (`ryn_parse::chars::is_invisible_in_word`, a soft hyphen of a pasted text) is left
/// out: the text of a book matches without it too.
pub fn query_chars(query: &str) -> Vec<char> {
    query
        .chars()
        .filter(|&c| !is_invisible_in_word(c))
        .map(fold)
        .collect()
}

/// The matches of the folded query `query` (see [`query_chars`]) in the chapters of a
/// book (canonical text, spine order), in reading order. In each chapter, the matches are
/// taken from the start and do not overlap. An empty query matches nothing.
///
/// An invisible character inside a word of the text (a soft hyphen of a hyphenated book,
/// `ryn_parse::chars::is_invisible_in_word`) is no character for a match: the compare
/// steps over it, so "wonderful" matches "won\u{AD}der\u{AD}ful". A match starts and
/// ends on a character of the query, and keeps the offsets of the text.
///
/// The search folds each character of the text as it reads it: it keeps no copy of the
/// book. It keeps the fold of the non-ASCII characters that it read in a small memo of its
/// own (`FoldMemo`).
pub fn find(chapters: &[&[char]], query: &[char]) -> Vec<Match> {
    let mut matches = Vec::new();
    let Some((&first, rest)) = query.split_first() else {
        return matches;
    };
    let len = query.len();
    let mut memo = FoldMemo::new();
    for (chapter, text) in chapters.iter().enumerate() {
        let mut i = 0;
        while i + len <= text.len() {
            let end = if memo.fold(text[i]) == first {
                match_rest(text, i + 1, rest, &mut memo)
            } else {
                None
            };
            match end {
                Some(end) => {
                    matches.push(Match {
                        chapter: chapter as u32,
                        start: i as u32,
                        end: end as u32,
                    });
                    i = end;
                }
                None => i += 1,
            }
        }
    }
    matches
}

/// The end of a match of `rest` that starts at `from` in `text`, stepping over each
/// invisible character inside a word of the text. `None` if the text does not hold it
/// there.
fn match_rest(text: &[char], from: usize, rest: &[char], memo: &mut FoldMemo) -> Option<usize> {
    let mut at = from;
    for &q in rest {
        while is_invisible_in_word(*text.get(at)?) {
            at += 1;
        }
        if memo.fold(*text.get(at)?) != q {
            return None;
        }
        at += 1;
    }
    Some(at)
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Snippet {
    pub before: String,
    pub text: String,
    pub after: String,
}

/// The text of `start..end` in `chars`, with about `context` characters on each side.
///
/// The context is cut at a space where it can be. A cut that is not at the start or the
/// end of `chars` has "…". Each run of whitespace becomes one space, and an invisible
/// character inside a word (a soft hyphen) is left out.
pub fn snippet(chars: &[char], start: u32, end: u32, context: usize) -> Snippet {
    let len = chars.len();
    let end = (end as usize).min(len);
    let start = (start as usize).min(end);
    let mut lo = start.saturating_sub(context);
    if lo > 0 && !chars[lo - 1].is_whitespace() {
        // The cut is inside a word: start after the next space, if there is one.
        if let Some(i) = chars[lo..start].iter().position(|c| c.is_whitespace()) {
            lo += i + 1;
        }
    }
    let mut hi = (end + context).min(len);
    if hi < len && !chars[hi].is_whitespace() {
        // The cut is inside a word: stop at the space before it, if there is one.
        if let Some(i) = chars[end..hi].iter().rposition(|c| c.is_whitespace()) {
            hi = end + i;
        }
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
