pub mod actions;
pub mod state;

pub use state::NotebookState;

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

/// The highlights and the notes of the section of a book: of its loaded annotations, else of
/// its row. `loaded` is `None` while the annotations of another book, or none, are loaded.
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

/// The colour chips (`.chip`): "All" with the count of every highlight, then each
/// colour that has highlights, with its count.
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
        "tolino" => "Tolino".to_owned(),
        ryn_api::SOURCE_MAC => text!("notebook-source-this-mac").to_owned(),
        other => other.to_owned(),
    }
}

pub fn unplaced_text(source: &str) -> String {
    // A highlight of `notes.txt` of an Android Tolino has no place of the device: it has a
    // place only if its marked text is in the book once.
    if source == "tolino" {
        return text!("notebook-unplaced-tolino").to_owned();
    }
    let from = match source {
        "kobo" => text!("notebook-from-a-kobo").to_owned(),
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

/// The toast after an export: the name of the saved file ("Exported “Middlemarch - Highlights.md”.").
pub fn exported_text(path: &std::path::Path) -> String {
    let file = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    text!("notebook-exported-file", file = file)
}

/// The line of "All books" in the Words view: My Words belongs to the app, not to one
/// library.
pub fn all_words_line(words: u32) -> String {
    text!("notebook-all-words", count = words)
}

/// What the highlights section says when a search of the highlights found nothing.
pub fn no_hits_text(query: &str) -> String {
    text!("notebook-no-hits", query = query)
}

/// What the highlights section says without a book: `loaded` is true once the library
/// has loaded.
pub fn no_book_text(loaded: bool) -> &'static str {
    if loaded {
        text!("notebook-no-highlights-yet")
    } else {
        text!("notebook-loading")
    }
}

/// What the Words view says when its search found no word. `query` is the text of the
/// search.
pub fn no_words_text(query: &str) -> String {
    text!("notebook-no-words-hold", query = query.trim())
}

/// The book of a looked-up term in a word group, after the term.
pub fn term_book_line(title: &str) -> String {
    text!("notebook-term-in-book", title = title)
}

/// What a screen reader hears after an export: the name of the file and its folder. The
/// toast of the Notebook names only the file ([`exported_text`]), and the notice of the
/// reader says only "Exported.".
pub fn exported_said(file: &str, folder: &str) -> String {
    text!("notebook-exported-spoken", file = file, folder = folder)
}

/// The most words of a highlight in the names of its actions.
const HIGHLIGHT_START_WORDS: usize = 6;

/// What a screen reader says of a highlight after its text: its colour, its page if it
/// has one, and its note. The list shows the colour only as a dot.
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

/// What a screen reader says of the row of the highlight in `place` (from 1) of a list of
/// `count`: [`highlight_description`], and on the first row of a list of more than one, the
/// keys that move in the list. Readers who tab through the actions of each highlight do not
/// find ↓ (`docs/ui/accessibility.md`, "The robots").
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

/// The page of a highlight in words: "page 3", "about page 3", "at about 37%". The list
/// shows "p. 3", "~p. 3", and "~37%" (`PageNumber::label`), and a screen reader reads "p."
/// as a letter and "~" as "tilde".
pub fn spoken_page(page: &PageNumber) -> String {
    match page {
        PageNumber::Print(page) => text!("notebook-page-spoken", page = page.as_str()),
        PageNumber::Estimated { page, .. } => {
            text!("notebook-page-estimated-spoken", page = *page)
        }
        PageNumber::Percent(percent) => text!("notebook-percent-spoken", percent = *percent),
    }
}

/// The start of a highlight: its first words, so that the name of each of its actions
/// says which highlight it acts on.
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

/// The name of an action of a highlight for a screen reader: the label of its button,
/// then the start of the highlight ("Add note: “The log book lay open on the…”").
pub fn highlight_action_name(action: &str, text: &str) -> String {
    text!(
        "notebook-highlight-action",
        action = action,
        highlight = highlight_start(text)
    )
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
