use ryn_text::line_break;

const MIN_PROSE: usize = 100;

const ENOUGH: usize = 300;

/// The panel shows about 420 characters.
const MOST: usize = 480;

const MIN_SHORT_PROSE: usize = 30;
const SHORT_PROSE_RUN: usize = 3;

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

// Not UI text: the starts of the line between a book of Project Gutenberg and its licence.
const END_OF_BOOK: [&str; 3] = [
    "end of the project gutenberg",
    "end of this project gutenberg",
    "end of project gutenberg",
];

/// The text of a plain PalmDOC file is one line of the whole book: a word in its last chapter says
/// nothing about its start.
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

fn is_end_of_book(line: &str) -> bool {
    let line = line.trim_start_matches(['*', ' ']);
    END_OF_BOOK.iter().any(|end| {
        line.get(..end.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(end))
    })
}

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

/// A combining vowel sign of a script of India: `char::is_alphabetic` does not always count it.
fn is_mark(c: char) -> bool {
    ('\u{0900}'..='\u{0DFF}').contains(&c)
}

fn is_prose(line: &str) -> bool {
    line.chars().count() >= MIN_PROSE && !is_front_matter(line) && is_running_text(line)
}

fn is_short_prose(line: &str) -> bool {
    line.chars().count() >= MIN_SHORT_PROSE && !is_front_matter(line) && is_running_text(line)
}

pub fn first_lines(text: &str) -> Option<String> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .take_while(|line| !is_end_of_book(line))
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
