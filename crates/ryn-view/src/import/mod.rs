//! The import of books: what a drop of files on the window adds.

pub mod actions;
pub mod adding;
pub mod device;
pub mod drop;
pub mod quit;
pub mod state;

use ryn_api::AddReport;
use ryn_text::text;

pub use adding::{AddPoll, Adding, BusyProgress};
pub use device::{
    AllTicked, DeviceImportForm, DeviceImportItem, DeviceImportRequest, DeviceImportRow,
    DeviceListRequest, ImportSource,
};
pub use quit::{QuitQuestion, QuitStep};
pub use state::{
    AddApplied, AddThen, CompareRequest, DropAdd, ImportForm, ImportRequest, ImportRow,
    JobsApplied, JobsFound, JobsRequest, RevealDropped, ScanApplied, free_library_name,
    jobs_refresh_at, jobs_wait,
};

/// The toast after "Add books" or a drop (`LibraryAdded.dc.html`), and whether it is an
/// error: "Added 2 books to Home library. 1 file skipped." `library` is the name of the
/// library, and `skipped` counts the dropped files that "Add books" does not read. A
/// file that was in the library already and a failed file add their own sentences.
pub fn add_message(report: &AddReport, library: Option<&str>, skipped: usize) -> (String, bool) {
    let added = report.added.len();
    let mut message = match library {
        Some(library) => text!("import-added-to", count = added, library = library),
        None => text!("import-added", count = added),
    };
    let mut add = |sentence: String| {
        message = ryn_text::join_sentences([message.as_str(), sentence.as_str()]);
    };
    if skipped > 0 {
        add(text!("import-files-skipped", count = skipped));
    }
    if !report.duplicates.is_empty() {
        add(text!("import-already", count = report.duplicates.len()));
    }
    let name = |path: &std::path::Path| {
        path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        )
    };
    // A comic archive without a page image is skipped, not an error
    // (`ComicImportError.dc.html`).
    for (path, reason) in &report.skipped {
        match reason {
            ryn_api::SkipReason::NoPages => add(text!("import-no-pages", name = name(path))),
        }
    }
    let failed = &report.failed;
    if let Some((path, reason)) = failed.first() {
        add(text!(
            "import-failed",
            name = name(path),
            reason = reason.as_str()
        ));
        if failed.len() > 1 {
            add(text!("import-more-failed", count = failed.len() - 1));
        }
    }
    (message, !failed.is_empty())
}

/// What comes over from calibre, for a screen reader, as one line with its items apart:
/// "What comes over: Book files and covers, Book IDs and identifiers". Otherwise Orca reads
/// the items as one run without a pause when the sheet opens (`docs/ui/accessibility.md`, "The
/// robots").
pub fn keeps_spoken(items: &[&str]) -> String {
    let Some((first, rest)) = items.split_first() else {
        return text!("import-field-keeps").to_owned();
    };
    let all = rest.iter().fold((*first).to_owned(), |all, item| {
        text!("import-keeps-and", all = all, item = *item)
    });
    text!("import-keeps-spoken", items = all)
}
