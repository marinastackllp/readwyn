//! The sample matches of find in a book for the capture screens.

use super::*;

fn chapter_chars(screen: &str) -> Vec<char> {
    let text: String = chapter_for(screen)
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => Some(
                t.inlines
                    .iter()
                    .filter_map(|i| match i {
                        Inline::Text(run) => Some(run.text.clone()),
                        _ => None,
                    })
                    .collect::<String>(),
            ),
            _ => None,
        })
        .collect::<Vec<_>>()
        // One character between two paragraphs, as the offsets of the chapter count it;
        // a line break, so that the context of Find stops at the paragraph.
        .join("\n");
    text.chars().collect()
}

/// The matches of "heart" after the spread of `ReaderFind.dc.html`: chapter of the mid
/// book, the share of the chapter before the match in thousandths, and the text before
/// and after the match. The board lists "…a sweet*heart*’s letter that he had kept…" in
/// Chapter XXI and "…sitting by the *heart*h with her work…" in Chapter XXVII: matches
/// inside words. The screen opens none of these chapters, so their text does not hold the
/// samples. With the two matches of the spread, the board counts 41.
pub(crate) const LATER_HEARTS: [(u32, u32, &str, &str); 8] = [
    (
        MID_CHAPTER + 1,
        450,
        "a sweet",
        "’s letter that he had kept",
    ),
    (MID_CHAPTER + 7, 200, "sitting by the ", "h with her work"),
    (MID_CHAPTER + 9, 300, "spoke from the ", " of the parish"),
    (
        MID_CHAPTER + 12,
        500,
        "she gave a light",
        "ed laugh at the door",
    ),
    (
        MID_CHAPTER + 15,
        400,
        "took ",
        " again after the letter came",
    ),
    (MID_CHAPTER + 18, 600, "the ", "h was cold by morning"),
    (
        MID_CHAPTER + 21,
        250,
        "answered with all her ",
        ", and said nothing more",
    ),
    (
        MID_CHAPTER + 24,
        700,
        "it seemed a ",
        "less answer to a kind question",
    ),
];

/// The 39 matches of "heart" of `ReaderFind.dc.html` after the spread, in reading order,
/// with their contexts: [`LATER_HEARTS`], then their samples again, two in each chapter
/// after them.
fn later_hearts(screen: &str) -> Vec<(BookMatch, MatchContext)> {
    let lengths = mid_book_lengths(screen);
    let toc = mid_book_toc();
    let word = "heart".chars().count() as u32;
    let last = LATER_HEARTS[LATER_HEARTS.len() - 1].0;
    (0..39)
        .map(|i| {
            let (n, share, before, after) = match LATER_HEARTS.get(i) {
                Some(sample) => *sample,
                None => {
                    let j = i - LATER_HEARTS.len();
                    let (_, _, before, after) = LATER_HEARTS[j % LATER_HEARTS.len()];
                    let share = if j.is_multiple_of(2) { 250 } else { 750 };
                    (last + 1 + j as u32 / 2, share, before, after)
                }
            };
            let file = mid_book_file(n);
            let start = lengths[file as usize] / 1000 * share;
            let found = BookMatch {
                chapter: file,
                start,
                end: start + word,
            };
            let context = MatchContext {
                before: format!("…{before}"),
                text: "heart".into(),
                after: format!("{after}…"),
                chapter_title: ryn_api::reading_place::chapter_path(&toc, file, start),
                percent: ryn_api::reading_place::percent_at(&lengths, file, start) as f32,
            };
            (found, context)
        })
        .collect()
}

pub(crate) fn chapter_matches(screen: &str, query: &str) -> Vec<BookMatch> {
    let mut out = spread_matches(screen, query);
    if mid_book(screen) && query.eq_ignore_ascii_case("heart") {
        out.extend(later_hearts(screen).into_iter().map(|(m, _)| m));
    }
    out
}

/// The matches of `query` in the sample chapter of `screen`: in any case, also inside
/// words.
pub(crate) fn spread_matches(screen: &str, query: &str) -> Vec<BookMatch> {
    let chars = chapter_chars(screen);
    let (chapter, _) = reading_place(screen);
    let word: Vec<char> = query.to_lowercase().chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while !word.is_empty() && i + word.len() <= chars.len() {
        let end = i + word.len();
        if chars[i..end]
            .iter()
            .zip(&word)
            .all(|(a, b)| a.to_lowercase().eq(std::iter::once(*b)))
        {
            out.push(BookMatch {
                chapter,
                start: i as u32,
                end: end as u32,
            });
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

/// The context of a match of Find, as the backend gives it: about 40 characters on each
/// side, cut at a space and never inside a word, and within the paragraph of the match.
/// A cut inside the paragraph has "…" (`ReaderFind.dc.html`).
pub(crate) fn chapter_context(screen: &str, m: &BookMatch) -> MatchContext {
    if m.chapter != reading_place(screen).0
        && let Some((_, context)) = later_hearts(screen).into_iter().find(|(l, _)| l == m)
    {
        return context;
    }
    let chars = chapter_chars(screen);
    let (i, end) = (m.start as usize, m.end as usize);
    let mut lo = i.saturating_sub(40);
    if let Some(at) = chars[lo..i].iter().rposition(|c| *c == '\n') {
        lo += at + 1;
    } else if lo > 0
        && !chars[lo - 1].is_whitespace()
        && let Some(at) = chars[lo..i].iter().position(|c| c.is_whitespace())
    {
        lo += at + 1;
    }
    let mut hi = (end + 40).min(chars.len());
    if let Some(at) = chars[end..hi].iter().position(|c| *c == '\n') {
        hi = end + at;
    } else if hi < chars.len()
        && !chars[hi].is_whitespace()
        && let Some(at) = chars[end..hi].iter().rposition(|c| c.is_whitespace())
    {
        hi = end + at;
    }
    let starts = lo == 0 || chars[lo - 1] == '\n';
    let ends = hi == chars.len() || chars[hi] == '\n';
    let before: String = chars[lo..i].iter().collect();
    let after: String = chars[end..hi].iter().collect();
    MatchContext {
        before: format!("{}{}", if starts { "" } else { "…" }, before.trim_start()),
        text: chars[i..end].iter().collect(),
        after: format!("{}{}", after.trim_end(), if ends { "" } else { "…" }),
        chapter_title: Some("Book II · Chapter XX".into()),
        percent: 22.0 + i as f32 * 4.0 / chars.len() as f32,
    }
}
