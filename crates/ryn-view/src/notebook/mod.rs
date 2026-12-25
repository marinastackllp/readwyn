pub mod actions;
pub mod state;

pub use state::{BooksLoad, NotebookState};

use ryn_api::{Annotation, BookRow, HighlightColor, PageNumber};
use ryn_text::text;

pub fn book_line(highlights: u32, notes: u32) -> String {
    if notes > 0 {
        text!(
            "notebook-book-line-with-notes",
            highlights = highlights,
            notes = notes
        )
    } else {
        text!("notebook-book-line", highlights = highlights)
    }
}

pub fn section_counts<'a, I>(row: &BookRow, loaded: Option<I>) -> (u32, u32)
where
    I: IntoIterator<Item = &'a Annotation>,
{
    match loaded {
        Some(items) => {
            let (mut highlights, mut notes) = (0usize, 0usize);
            for annotation in items {
                highlights += 1;
                if annotation.note.is_some() {
                    notes += 1;
                }
            }
            (highlights as u32, notes as u32)
        }
        None => (row.highlights, row.notes),
    }
}

pub fn header_line(authors: &[String], highlights: u32, notes: u32) -> String {
    let counts = book_line(highlights, notes);
    if authors.is_empty() {
        counts
    } else {
        format!("{} · {counts}", ryn_text::join_list(authors))
    }
}

pub fn colour_chips(annotations: &[Annotation]) -> Vec<(Option<HighlightColor>, String)> {
    let mut chips = vec![(None, text!("notebook-chip-all", count = annotations.len()))];
    for colour in HighlightColor::ALL {
        let n = annotations.iter().filter(|a| a.color == colour).count();
        if n > 0 {
            chips.push((Some(colour), format!("{} {n}", colour.label())));
        }
    }
    chips
}

pub fn source_name(source: &str) -> String {
    match source {
        // Not UI text: the name of a device, the same in each language.
        "kobo" => "Kobo".to_owned(),
        // Not UI text: the name of a device, the same in each language.
        "tolino" | "kobo-tolino" => "Tolino".to_owned(),
        ryn_api::SOURCE_MAC => text!("notebook-source-this-mac").to_owned(),
        other => other.to_owned(),
    }
}

pub fn unplaced_text(source: &str) -> String {
    if source == "tolino" {
        return text!("notebook-unplaced-tolino").to_owned();
    }
    let from = match source {
        "kobo" | "kobo-tolino" => {
            text!("notebook-from-a-kobo", maker = source_name(source).as_str())
        }
        other => source_name(other),
    };
    text!("notebook-unplaced", from = from)
}

pub fn matches_line(count: usize) -> String {
    text!("notebook-matches", count = count)
}

pub fn words_book_line(words: u32) -> String {
    text!("notebook-words", count = words)
}

pub fn exported_text(path: &std::path::Path) -> String {
    let file = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    text!("notebook-exported-file", file = file)
}

pub fn all_words_line(words: u32) -> String {
    text!("notebook-all-words", count = words)
}

pub fn no_hits_text(query: &str) -> String {
    text!("notebook-no-hits", query = query)
}

pub fn no_book_text(load: &BooksLoad) -> &'static str {
    match load {
        BooksLoad::Waits => text!("notebook-loading"),
        BooksLoad::Loaded => text!("notebook-no-highlights-yet"),
        BooksLoad::Failed(_) => text!("notebook-highlights-not-loaded"),
    }
}

pub fn no_words_text(query: &str) -> String {
    text!("notebook-no-words-hold", query = query.trim())
}

pub fn term_book_line(title: &str) -> String {
    text!("notebook-term-in-book", title = title)
}

pub fn exported_said(file: &str, folder: &str) -> String {
    text!("notebook-exported-spoken", file = file, folder = folder)
}

const HIGHLIGHT_START_WORDS: usize = 6;

pub fn highlight_description(annotation: &Annotation) -> String {
    let colour = annotation.color.label();
    let highlight = match &annotation.page {
        Some(page) => text!(
            "notebook-highlight-spoken-page",
            colour = colour,
            page = spoken_page(page)
        ),
        None => text!("notebook-highlight-spoken", colour = colour),
    };
    match &annotation.note {
        Some(note) => text!(
            "notebook-highlight-spoken-note",
            highlight = highlight,
            note = note.as_str()
        ),
        None => highlight,
    }
}

pub fn highlight_row_description(annotation: &Annotation, place: usize, count: usize) -> String {
    let said = highlight_description(annotation);
    if place == 1 && count > 1 {
        text!(
            "notebook-highlight-spoken-keys",
            highlight = said,
            keys = text!("notebook-highlight-keys")
        )
    } else {
        said
    }
}

/// A screen reader reads "p." of `PageNumber::label` as a letter and "~" as "tilde".
pub fn spoken_page(page: &PageNumber) -> String {
    match page {
        PageNumber::Print(page) => text!("notebook-page-spoken", page = page.as_str()),
        PageNumber::Estimated { page, .. } => {
            text!("notebook-page-estimated-spoken", page = *page)
        }
        PageNumber::Percent(percent) => text!("notebook-percent-spoken", percent = *percent),
    }
}

pub fn highlight_start(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.len() <= HIGHLIGHT_START_WORDS {
        return words.join(" ");
    }
    text!(
        "notebook-highlight-start",
        start = words[..HIGHLIGHT_START_WORDS].join(" ")
    )
}

pub fn highlight_action_name(action: &str, text: &str) -> String {
    text!(
        "notebook-highlight-action",
        action = action,
        highlight = highlight_start(text)
    )
}

#[cfg(test)]
#[path = "mod_tests.rs"]
pub(crate) mod tests;
