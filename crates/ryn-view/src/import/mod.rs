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

pub fn add_message(report: &AddReport, library: Option<&str>, skipped: usize) -> (String, bool) {
    let added = report.added.len();
    let mut sentences = vec![match library {
        Some(library) => text!("import-added-to", count = added, library = library),
        None => text!("import-added", count = added),
    }];
    if skipped > 0 {
        sentences.push(text!("import-files-skipped", count = skipped));
    }
    sentences.extend(not_added_sentences(report));
    (
        ryn_text::join_sentences(sentences),
        added == 0 && !report.failed.is_empty(),
    )
}

pub(crate) fn not_added_sentences(report: &AddReport) -> Vec<String> {
    let mut sentences = Vec::new();
    if !report.duplicates.is_empty() {
        sentences.push(text!("import-already", count = report.duplicates.len()));
    }
    let name = |path: &std::path::Path| {
        path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        )
    };
    for (path, reason) in &report.skipped {
        match reason {
            ryn_api::SkipReason::NoPages => {
                sentences.push(text!("import-no-pages", name = name(path)))
            }
        }
    }
    let failed = &report.failed;
    if let Some((path, error)) = failed.first() {
        sentences.push(text!(
            "import-failed",
            name = name(path),
            reason = error.message.as_str()
        ));
        if failed.len() > 1 {
            sentences.push(text!("import-more-failed", count = failed.len() - 1));
        }
    }
    sentences
}

pub(crate) fn not_reviewed_sentence(report: &AddReport) -> Option<String> {
    let files = report.review.len();
    (files > 0).then(|| text!("import-not-reviewed", count = files))
}

/// Without this line, Orca reads the items as one run without a pause when the sheet opens.
pub fn keeps_spoken(items: &[&str]) -> String {
    let Some((first, rest)) = items.split_first() else {
        return text!("import-field-keeps").to_owned();
    };
    let all = rest.iter().fold((*first).to_owned(), |all, item| {
        text!("import-keeps-and", all = all, item = *item)
    });
    text!("import-keeps-spoken", items = all)
}
