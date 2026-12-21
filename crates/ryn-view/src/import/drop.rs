//! A drop of files from Finder: what the overlay (`LibraryDrop`) says while the files
//! are over the window, and how the library shows the dropped books after the drop.
//! The backend decides which files "Add books" reads ([`ryn_api::calls::BookCalls::check_files`]).
//! This module only words it.

use std::path::PathBuf;
use std::time::Duration;

use ryn_api::{AddReport, BookId, FileCheck, Format};
use ryn_text::text;

/// The most dropped files that the overlay lists by name. For the rest, the overlay says
/// "and N more" (`import-drop-more`).
pub const MAX_ROWS: usize = 5;

/// The formats that "Add books" reads.
fn accepted() -> &'static str {
    text!("import-drop-accepted")
}

/// One dragged file in the overlay (`.frow`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropRow {
    pub name: String,
    /// The format in the number style, or "Skipped" (`.fk`).
    pub kind: String,
    /// The file is in `ink-2` (`.frow.skip`).
    pub skipped: bool,
}

/// What the overlay says (`.dcard`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropView {
    /// A drop does nothing. The overlay is neutral.
    pub refused: bool,
    pub title: String,
    pub note: Option<String>,
    pub rows: Vec<DropRow>,
    /// "and 7 more".
    pub more: Option<String>,
}

/// What the overlay says about `checks`. The overlay refuses the drop, and says why, if the
/// edit sheet has unsaved changes (`unsaved_edit`), if no library is open, or if no file is
/// a book that "Add books" reads. A refused drop does nothing.
pub fn drop_view(checks: &[FileCheck], library: Option<&str>, unsaved_edit: bool) -> DropView {
    let refusal = |title: &str, note: Option<&str>| DropView {
        refused: true,
        title: title.into(),
        note: note.map(Into::into),
        rows: Vec::new(),
        more: None,
    };
    if unsaved_edit {
        return refusal(text!("import-drop-unsaved"), None);
    }
    let Some(library) = library else {
        return refusal(
            text!("import-drop-no-library"),
            Some(text!("import-drop-no-library-note")),
        );
    };
    let books = checks.iter().filter(|c| c.format.is_some()).count();
    let skipped = checks.len() - books;
    let (title, note) = if books == 0 {
        (
            text!("import-drop-cant-add").to_owned(),
            accepted().to_owned(),
        )
    } else if skipped > 0 {
        let count = text!("import-drop-skipped", count = skipped);
        (
            add_title(books, library),
            ryn_text::join_sentences([count.as_str(), accepted()]),
        )
    } else {
        (add_title(books, library), details_note(checks))
    };
    let rows = checks
        .iter()
        .take(MAX_ROWS)
        .map(|check| DropRow {
            name: check.path.file_name().map_or_else(
                || check.path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            ),
            kind: match (check.format, books) {
                (Some(format), _) => kind(check, format),
                (None, 0) => skipped_kind(check),
                (None, _) => text!("import-drop-row-skipped").to_owned(),
            },
            skipped: check.format.is_none(),
        })
        .collect();
    DropView {
        refused: books == 0,
        title,
        note: Some(note),
        rows,
        more: (checks.len() > MAX_ROWS)
            .then(|| text!("import-drop-more", count = checks.len() - MAX_ROWS)),
    }
}

fn add_title(books: usize, library: &str) -> String {
    text!("import-drop-add", count = books, library = library)
}

fn details_note(checks: &[FileCheck]) -> String {
    let files = checks.len();
    let mut converted: Vec<String> = Vec::new();
    for check in checks {
        if let Some(format) = check.format.filter(|f| f.converts_on_add()) {
            let kind = kind(check, format);
            if !converted.contains(&kind) {
                converted.push(kind);
            }
        }
    }
    let formats = match converted.split_last() {
        None => return text!("import-drop-details", files = files),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => text!(
            "import-drop-list-and",
            rest = ryn_text::join_list(rest),
            last = last.as_str()
        ),
    };
    text!(
        "import-drop-details-converts",
        files = files,
        formats = formats
    )
}

/// The kind of a file that "Add books" reads: its extension if the extension names the
/// format (AZW3 is a MOBI container), else the format.
fn kind(check: &FileCheck, format: Format) -> String {
    let extension = check.path.extension().and_then(|e| e.to_str());
    match extension {
        Some(e) if format != Format::Oeb && Format::from_extension(e) == Some(format) => {
            e.to_ascii_uppercase()
        }
        _ => format.to_string(),
    }
}

fn skipped_kind(check: &FileCheck) -> String {
    if check.folder {
        return text!("import-drop-folder").to_owned();
    }
    match check.path.extension().and_then(|e| e.to_str()) {
        Some(e) if !e.is_empty() => e.to_ascii_uppercase(),
        _ => text!("import-drop-file").to_owned(),
    }
}

pub fn addable(checks: &[FileCheck]) -> Vec<PathBuf> {
    checks
        .iter()
        .filter(|c| c.format.is_some())
        .map(|c| c.path.clone())
        .collect()
}

/// What a drop adds: the files that "Add books" reads, and the count of the other files.
pub fn addable_and_skipped(checks: &[FileCheck]) -> (Vec<PathBuf>, usize) {
    let files = addable(checks);
    let skipped = checks.len() - files.len();
    (files, skipped)
}

pub fn first_dropped(shown: &[BookId], report: &AddReport) -> Option<BookId> {
    let first = |books: &[BookId]| shown.iter().copied().find(|b| books.contains(b));
    if report.added.is_empty() {
        let duplicates: Vec<BookId> = report.duplicates.iter().map(|(_, b)| *b).collect();
        first(&duplicates)
    } else {
        first(&report.added)
    }
}

/// One pulse: the ring grows 8 px out from the cover and fades.
const PULSE: Duration = Duration::from_millis(1200);
const PULSES: u32 = 3;
const PULSE_OUT: f32 = 8.;
/// With "Reduce motion": a still ring 4 px out, then a fade.
const STILL: Duration = Duration::from_millis(2000);
const STILL_FADE: Duration = Duration::from_millis(300);
const STILL_OUT: f32 = 4.;

/// The ring of a dropped book at `elapsed` after the books came in:
/// how far it is out from the cover, in px, and its opacity. `None` once it is gone.
pub fn pulse_ring(elapsed: Duration, reduce_motion: bool) -> Option<(f32, f32)> {
    if reduce_motion {
        if elapsed < STILL {
            return Some((STILL_OUT, 1.));
        }
        let fade = (elapsed - STILL).as_secs_f32() / STILL_FADE.as_secs_f32();
        return (fade < 1.).then_some((STILL_OUT, 1. - fade));
    }
    if elapsed >= PULSE * PULSES {
        return None;
    }
    let pulse = PULSE.as_secs_f32();
    let progress = (elapsed.as_secs_f32() % pulse) / pulse;
    // About the `ease-out` of CSS: fast at first, slow at the end.
    let eased = 1. - (1. - progress) * (1. - progress);
    Some((PULSE_OUT * eased, 1. - eased))
}

#[cfg(test)]
#[path = "drop_tests.rs"]
mod tests;
