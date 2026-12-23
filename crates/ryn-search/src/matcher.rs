use ryn_parse::chars::is_invisible_in_word;
use ryn_parse::cut::word_reach;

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
    query
        .chars()
        .filter(|&c| !is_invisible_in_word(c))
        .map(fold)
        .collect()
}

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
