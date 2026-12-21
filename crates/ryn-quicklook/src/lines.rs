//! The first lines of a book: the text that the preview quotes.

use ryn_text::line_break;

/// The fewest characters of a line of prose. A title, a heading, an entry of the contents,
/// and a line of a title page are shorter.
const MIN_PROSE: usize = 100;

/// The first lines end at the first sentence end after this many characters.
const ENOUGH: usize = 300;

/// The most characters of the first lines. The panel shows about 420.
const MOST: usize = 480;

/// The fewest characters of a line of a verse or of a text with hard line breaks, and how
/// many such lines in a row make prose in a book that has no longer lines.
const MIN_SHORT_PROSE: usize = 30;
const SHORT_PROSE_RUN: usize = 3;

/// The words of a line that belongs to the front matter of a file, not to the book: a
/// licence, a copyright, or a note about the digital edition. Lower case. The list comes
/// from the files of `corpus/`.
// Not UI text: the words of the front matter of a book, data that the preview reads.
const FRONT_MATTER: [&str; 18] = [
    "gutenberg",
    "copyright",
    "all rights reserved",
    "ebook",
    "e-book",
    "licence",
    "license",
    "isbn",
    "transcriber",
    "digitized",
    "typeset",
    "printed in",
    "published by",
    "first published",
    "produced by",
    "credits:",
    "proofreading",
    "this header",
];

/// The part of a line that the checks read. The text of a plain PalmDOC file is one line of
/// the whole book: a word in its last chapter says nothing about its start.
fn head(line: &str) -> &str {
    let end = line
        .char_indices()
        .nth(MOST)
        .map_or(line.len(), |(at, _)| at);
    &line[..end]
}

fn is_front_matter(line: &str) -> bool {
    let lower = head(line).to_lowercase();
    FRONT_MATTER.iter().any(|word| lower.contains(word))
}

/// True for a line of words in running text: mostly letters, and not all in capitals. A line
/// of numerals and a heading in capitals are no prose. A script without case passes.
fn is_running_text(line: &str) -> bool {
    let (mut letters, mut others, mut upper, mut lower) = (0, 0, 0, 0);
    for c in head(line).chars().filter(|c| !c.is_whitespace()) {
        if c.is_alphabetic() || is_mark(c) {
            letters += 1;
            upper += usize::from(c.is_uppercase());
            lower += usize::from(c.is_lowercase());
        } else {
            others += 1;
        }
    }
    letters >= others * 3 && lower >= upper
}

/// True for a combining vowel sign of Tamil and the other scripts of India: a part of a
/// word, which `char::is_alphabetic` does not always count.
fn is_mark(c: char) -> bool {
    ('\u{0900}'..='\u{0DFF}').contains(&c)
}

fn is_prose(line: &str) -> bool {
    line.chars().count() >= MIN_PROSE && !is_front_matter(line) && is_running_text(line)
}

/// True for a line that may be part of a verse or of a text with hard line breaks.
fn is_short_prose(line: &str) -> bool {
    line.chars().count() >= MIN_SHORT_PROSE && !is_front_matter(line) && is_running_text(line)
}

/// The first lines of the text of a book, or `None` if the text has no prose. `text` holds
/// one block of the book on each line (`extract_text`). They start at the first line of
/// prose, or else at the first run of shorter lines. They go on over the next lines until
/// they have enough or the running text stops, and they end at the end of a sentence, or
/// with "…".
pub fn first_lines(text: &str) -> Option<String> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let start = lines.iter().position(|line| is_prose(line)).or_else(|| {
        lines
            .windows(SHORT_PROSE_RUN)
            .position(|run| run.iter().all(|line| is_short_prose(line)))
    })?;
    let mut quote = lines[start].to_owned();
    for line in &lines[start + 1..] {
        if quote.chars().count() >= ENOUGH || is_front_matter(line) || !is_running_text(line) {
            break;
        }
        quote.push(' ');
        quote.push_str(line);
    }
    Some(cut(&quote))
}

/// `text` cut to at most [`MOST`] characters: at the first sentence end after [`ENOUGH`],
/// else at the last space before [`MOST`] with "…", or at the last place where Japanese or
/// Chinese may break if it comes later. A text without such a place is cut where it must
/// be.
fn cut(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= ENOUGH {
        return text.to_owned();
    }
    let room = &chars[..chars.len().min(MOST)];
    let sentence_end = (ENOUGH..room.len()).find(|&at| is_sentence_end(&chars, at));
    if let Some(end) = sentence_end {
        return chars[..=end].iter().collect();
    }
    if chars.len() <= MOST {
        return text.to_owned();
    }
    // The last space, or the last place where Japanese or Chinese may break
    // (`ryn_text::line_break`): "「" never ends the quote, and "」" never starts its rest.
    let end = (1..=room.len())
        .rev()
        .find_map(|at| {
            if chars[at - 1].is_whitespace() {
                Some(at - 1)
            } else {
                let previous = at.checked_sub(2).map(|i| chars[i]);
                line_break::breaks_between(previous, chars[at - 1], chars[at]).then_some(at)
            }
        })
        .unwrap_or(room.len());
    let quote: String = chars[..end].iter().collect();
    format!("{}…", quote.trim_end_matches([',', ';', ':', ' ']))
}

/// True if the character at `at` ends a sentence: a stop that a space or the end of the
/// text follows. Japanese and Chinese write no space after a stop: their stop ends a
/// sentence unless a character that may not start a line follows it (a closing quote).
fn is_sentence_end(chars: &[char], at: usize) -> bool {
    match chars[at] {
        '.' | '!' | '?' | '।' => chars.get(at + 1).is_none_or(|next| next.is_whitespace()),
        '。' | '！' | '？' => chars
            .get(at + 1)
            .is_none_or(|next| next.is_whitespace() || !line_break::may_not_start_line(*next)),
        _ => false,
    }
}

#[cfg(test)]
#[path = "lines_tests.rs"]
mod tests;
