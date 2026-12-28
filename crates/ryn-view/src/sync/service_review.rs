use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::{
    BookId, BookRow, ChangeKind, GoodreadsImportPreview, ImportFoundBy, ImportLeftReason,
    ImportNotImported, LibraryId, ServiceBookState, ServiceChange, ServiceDirection,
    ServiceEdition, ServiceField, ServiceLeftOut, ServiceLeftReason, ServiceProgressNote,
    ServiceSyncPreview, ServiceSyncReport, Timestamp, same_review_on_service,
};

use super::RowContent;
use crate::format::{date_of_day, day_and_month, short_date};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceTab {
    ToService,
    FromService,
}

impl ServiceTab {
    pub fn direction(self) -> ServiceDirection {
        match self {
            ServiceTab::ToService => ServiceDirection::ToService,
            ServiceTab::FromService => ServiceDirection::FromService,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookTick {
    All,
    None,
    Some,
}

type ChangeKey = (BookId, ServiceDirection, ServiceField);

#[derive(Debug, Clone, PartialEq)]
pub struct ServiceReview {
    pub library: LibraryId,
    pub service: String,
    pub name: String,
    pub seq: u64,
    pub preview: Option<ServiceSyncPreview>,
    pub tab: ServiceTab,
    unticked: HashSet<ChangeKey>,
    pub covers: HashMap<BookId, PathBuf>,
    pub phase: ServicePhase,
    pub import: Option<GoodreadsImport>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct GoodreadsImport {
    pub library_name: String,
    pub file_name: Option<String>,
    pub(crate) export: Option<Arc<str>>,
    pub error: Option<String>,
    pub found_by: HashMap<BookId, ImportFoundBy>,
    pub not_imported: Vec<ImportNotImported>,
    pub same: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ServicePhase {
    Choosing,
    Reviewing,
    Syncing,
    Done(ServiceSummary),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ServiceSummary {
    pub sent: Vec<ServiceChange>,
    pub received: Vec<ServiceChange>,
    pub left_out: Vec<SummaryLeftOut>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryLeftOut {
    pub title: String,
    pub reason: String,
    pub failed: bool,
    pub change: Option<ServiceChange>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServicePreviewRequest {
    pub library: LibraryId,
    pub service: String,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ServicePreviewReply {
    pub seq: u64,
    pub outcome: Result<(ServiceSyncPreview, Vec<BookRow>), String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceSyncRequest {
    pub library: LibraryId,
    pub service: String,
    pub changes: Vec<ServiceChange>,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoodreadsPreviewRequest {
    pub library: LibraryId,
    pub path: PathBuf,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GoodreadsPreviewReply {
    pub seq: u64,
    pub outcome: Result<(Arc<str>, GoodreadsImportPreview, Vec<BookRow>), String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GoodreadsImportRequest {
    pub library: LibraryId,
    pub export: Arc<str>,
    pub changes: Vec<ServiceChange>,
    pub seq: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkPlace {
    Alone,
    First,
    Next,
    Last,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceChangeRow {
    pub key: ServiceField,
    pub kind: ChangeKind,
    pub field: &'static str,
    pub content: RowContent,
    pub link: LinkPlace,
    pub warning: Option<String>,
}

impl ServiceReview {
    pub(crate) fn new(library: LibraryId, service: String, name: String, seq: u64) -> Self {
        ServiceReview {
            library,
            service,
            name,
            seq,
            preview: None,
            tab: ServiceTab::ToService,
            unticked: HashSet::new(),
            covers: HashMap::new(),
            phase: ServicePhase::Reviewing,
            import: None,
        }
    }

    pub(crate) fn new_import(library: LibraryId, library_name: String, seq: u64) -> Self {
        ServiceReview {
            // Not UI text: the id of a service.
            service: "goodreads".to_owned(),
            // Not UI text: the name of a service.
            name: "Goodreads".to_owned(),
            tab: ServiceTab::FromService,
            phase: ServicePhase::Choosing,
            import: Some(GoodreadsImport {
                library_name,
                ..GoodreadsImport::default()
            }),
            ..ServiceReview::new(library, String::new(), String::new(), seq)
        }
    }

    pub fn is_import(&self) -> bool {
        self.import.is_some()
    }

    pub(crate) fn read_file(&mut self, file_name: String, seq: u64) {
        self.seq = seq;
        self.preview = None;
        self.phase = ServicePhase::Reviewing;
        if let Some(import) = &mut self.import {
            import.file_name = Some(file_name);
            import.error = None;
        }
    }

    pub(crate) fn refuse_file(&mut self, error: String) {
        self.preview = None;
        self.phase = ServicePhase::Choosing;
        if let Some(import) = &mut self.import {
            import.file_name = None;
            import.export = None;
            import.error = Some(error);
        }
    }

    pub(crate) fn show_import(
        &mut self,
        export: Arc<str>,
        preview: GoodreadsImportPreview,
        rows: Vec<BookRow>,
    ) {
        let GoodreadsImportPreview {
            changes,
            found_by,
            not_imported,
            same,
        } = preview;
        if let Some(import) = &mut self.import {
            import.export = Some(export);
            import.found_by = found_by.into_iter().collect();
            import.not_imported = not_imported;
            import.same = same;
        }
        self.show(
            ServiceSyncPreview {
                changes,
                ..ServiceSyncPreview::default()
            },
            rows,
        );
        self.tab = ServiceTab::FromService;
    }

    pub(crate) fn show(&mut self, preview: ServiceSyncPreview, rows: Vec<BookRow>) {
        let books: HashSet<BookId> = preview
            .changes
            .iter()
            .map(|c| c.book)
            .chain(preview.progress.iter().map(|p| p.book))
            .collect();
        self.covers = rows
            .into_iter()
            .filter(|r| books.contains(&r.id))
            .filter_map(|r| r.thumb_path.map(|p| (r.id, p)))
            .collect();
        self.unticked = preview
            .changes
            .iter()
            .flat_map(|c| c.unpicked.iter().map(|(d, f)| (c.book, *d, f.clone())))
            .collect();
        let picked = |tab: ServiceTab| {
            let direction = tab.direction();
            preview.changes.iter().any(|c| {
                c.fields(direction)
                    .iter()
                    .any(|f| c.is_picked(direction, f))
            })
        };
        let only_from = count(&preview, ServiceTab::ToService) == 0
            && count(&preview, ServiceTab::FromService) > 0;
        self.tab =
            if !picked(ServiceTab::ToService) && (picked(ServiceTab::FromService) || only_from) {
                ServiceTab::FromService
            } else {
                ServiceTab::ToService
            };
        self.preview = Some(preview);
    }

    pub fn is_fetching(&self) -> bool {
        self.preview.is_none()
    }

    pub fn has_nothing(&self) -> bool {
        self.preview.as_ref().is_some_and(|p| p.changes.is_empty())
    }

    pub fn tab_changes(&self) -> Vec<&ServiceChange> {
        let direction = self.tab.direction();
        self.changes()
            .filter(|c| c.direction(direction).is_some())
            .collect()
    }

    pub fn tab_count(&self, tab: ServiceTab) -> usize {
        self.preview.as_ref().map_or(0, |p| count(p, tab))
    }

    pub fn left_out(&self) -> &[ServiceLeftOut] {
        self.preview.as_ref().map_or(&[], |p| p.left_out.as_slice())
    }

    pub fn progress(&self) -> &[ServiceProgressNote] {
        self.preview.as_ref().map_or(&[], |p| p.progress.as_slice())
    }

    pub fn unmatched_line(&self) -> Option<String> {
        let count = self.preview.as_ref().map_or(0, |p| p.unmatched);
        (count > 0).then(|| {
            ryn_text::text!(
                "sync-service-review-no-match",
                count = count,
                service = self.name.as_str()
            )
        })
    }

    fn changes(&self) -> impl Iterator<Item = &ServiceChange> + Clone {
        self.preview.iter().flat_map(|p| p.changes.iter())
    }

    pub fn is_change_ticked(
        &self,
        book: BookId,
        direction: ServiceDirection,
        field: &ServiceField,
    ) -> bool {
        !self.unticked.contains(&(book, direction, field.clone()))
    }

    pub fn book_tick(&self, book: BookId) -> BookTick {
        let direction = self.tab.direction();
        let fields = self
            .changes()
            .find(|c| c.book == book)
            .map(|c| c.fields(direction))
            .unwrap_or_default();
        let on = fields
            .iter()
            .filter(|f| self.is_change_ticked(book, direction, f))
            .count();
        match on {
            0 => BookTick::None,
            n if n == fields.len() => BookTick::All,
            _ => BookTick::Some,
        }
    }

    pub fn toggle_change(&mut self, book: BookId, field: &ServiceField) {
        if self.phase != ServicePhase::Reviewing {
            return;
        }
        let direction = self.tab.direction();
        let Some(change) = self.changes().find(|c| c.book == book) else {
            return;
        };
        let link = change.linked(direction, field);
        let on = !self.is_change_ticked(book, direction, field);
        for f in link {
            self.set_tick(book, direction, f, on);
        }
    }

    pub fn toggle_book(&mut self, book: BookId) {
        if self.phase != ServicePhase::Reviewing {
            return;
        }
        let direction = self.tab.direction();
        let on = self.book_tick(book) != BookTick::All;
        let fields = self
            .changes()
            .find(|c| c.book == book)
            .map(|c| c.fields(direction))
            .unwrap_or_default();
        for f in fields {
            self.set_tick(book, direction, f, on);
        }
    }

    fn set_tick(
        &mut self,
        book: BookId,
        direction: ServiceDirection,
        field: ServiceField,
        on: bool,
    ) {
        if on {
            self.unticked.remove(&(book, direction, field));
        } else {
            self.unticked.insert((book, direction, field));
        }
    }

    fn ticked_fields(
        &self,
        change: &ServiceChange,
        direction: ServiceDirection,
    ) -> Vec<ServiceField> {
        change
            .fields(direction)
            .into_iter()
            .filter(|f| self.is_change_ticked(change.book, direction, f))
            .collect()
    }

    fn unticked_fields(
        &self,
        change: &ServiceChange,
        direction: ServiceDirection,
    ) -> Vec<ServiceField> {
        change
            .fields(direction)
            .into_iter()
            .filter(|f| !self.is_change_ticked(change.book, direction, f))
            .collect()
    }

    pub fn ticked_counts(&self) -> (usize, usize) {
        let direction = self.tab.direction();
        let mut on = 0;
        let mut all = 0;
        for change in self.changes() {
            all += change.fields(direction).len();
            on += self.ticked_fields(change, direction).len();
        }
        (on, all)
    }

    /// The open tab only: each change stands in both tabs, and one sync goes one way.
    pub fn ticked(&self) -> Vec<ServiceChange> {
        let (to, from) = (ServiceDirection::ToService, ServiceDirection::FromService);
        let open = self.tab.direction();
        let of = |c: &ServiceChange, d: ServiceDirection| {
            if d == open {
                self.ticked_fields(c, d)
            } else {
                Vec::new()
            }
        };
        self.changes()
            .filter_map(|c| c.only(&of(c, to), &of(c, from)))
            .collect()
    }

    /// The service dates a review with the day that it gets it: the API has no field for the date.
    pub fn sends_a_review(&self) -> bool {
        self.ticked().iter().any(|c| {
            c.to_service.as_ref().is_some_and(|d| {
                d.after.review.is_some()
                    && d.before.as_ref().map(|b| &b.review) != Some(&d.after.review)
            })
        })
    }

    pub fn group_summary(&self, change: &ServiceChange, now: Timestamp) -> String {
        let mut parts = Vec::new();
        let rows = rows(change, self.tab);
        if change.removed {
            parts.push(ryn_text::text!(
                "sync-service-review-removed-on-service",
                service = self.name.as_str()
            ));
        } else if self.tab == ServiceTab::ToService
            && change
                .to_service
                .as_ref()
                .is_some_and(|d| d.before.is_none())
        {
            parts.push(ryn_text::text!(
                "sync-service-review-not-on-service",
                service = self.name.as_str()
            ));
        } else if change
            .direction(self.tab.direction())
            .is_some_and(|d| d.after.edition.is_some())
        {
            parts.push(ryn_text::text!(
                "sync-service-review-other-edition",
                service = self.name.as_str()
            ));
        }
        parts.push(super::changes_text(rows.len() as u32));
        if self.tab == ServiceTab::FromService
            && let Some(at) = change.remote_updated
        {
            parts.push(ryn_text::text!(
                "sync-service-review-changed-on",
                service = self.name.as_str(),
                date = short_date(Some(at), now)
            ));
        }
        match self.book_tick(change.book) {
            BookTick::All => {}
            BookTick::None => parts.push(ryn_text::text!("sync-rules-not-ticked").to_owned()),
            BookTick::Some => {
                let direction = self.tab.direction();
                parts.push(ryn_text::text!(
                    "sync-ticked",
                    on = self.ticked_fields(change, direction).len()
                ));
            }
        }
        if let Some(by) = self
            .import
            .as_ref()
            .and_then(|i| i.found_by.get(&change.book))
        {
            parts.push(found_by_text(*by).to_owned());
        }
        parts.join(" · ")
    }

    pub fn subtitle(&self) -> String {
        if let Some(import) = &self.import {
            let file = import.file_name.as_deref().unwrap_or_default();
            return if self.is_fetching() || self.has_nothing() {
                file.to_owned()
            } else {
                ryn_text::text!("import-goodreads-review-subtitle", file = file)
            };
        }
        ryn_text::text!(
            "sync-service-review-subtitle-changes",
            service = self.name.as_str()
        )
    }

    pub fn tab_title(&self, tab: ServiceTab) -> String {
        match tab {
            ServiceTab::ToService => {
                ryn_text::text!("sync-service-review-to", service = self.name.as_str())
            }
            ServiceTab::FromService => {
                ryn_text::text!("sync-service-review-from", service = self.name.as_str())
            }
        }
    }

    pub fn ticked_summary(&self) -> String {
        let (on, all) = self.ticked_counts();
        ryn_text::text!("sync-service-review-ticked-changes", on = on, all = all)
    }

    pub fn sync_label(&self) -> String {
        let (on, _) = self.ticked_counts();
        if self.is_import() {
            return ryn_text::text!("import-goodreads-import-changes", count = on);
        }
        ryn_text::text!("sync-service-review-sync-changes", count = on)
    }

    pub fn ticked_count(&self) -> usize {
        self.ticked_counts().0
    }

    pub fn review_date_note(&self) -> Option<String> {
        self.sends_a_review().then(|| {
            ryn_text::text!(
                "sync-service-review-review-date",
                service = self.name.as_str()
            )
        })
    }

    pub fn link_note(&self) -> String {
        if self.is_import() {
            return ryn_text::text!("import-goodreads-linked").to_owned();
        }
        ryn_text::text!("sync-service-review-linked", service = self.name.as_str())
    }

    pub fn progress_tail(&self) -> &'static str {
        ryn_text::text!("sync-service-review-progress-tail")
    }

    pub fn progress_note(&self) -> String {
        ryn_text::text!(
            "sync-service-review-progress-note",
            service = self.name.as_str()
        )
    }

    pub fn progress_line(&self, note: &ServiceProgressNote, now: Timestamp) -> String {
        match note.last_sent {
            Some(sent) => ryn_text::text!(
                "sync-service-review-progress-line",
                percent = note.percent,
                last = sent.percent,
                date = day_and_month(sent.at, now)
            ),
            None => ryn_text::text!("sync-service-review-progress-never", percent = note.percent),
        }
    }

    pub fn is_syncing(&self) -> bool {
        self.phase == ServicePhase::Syncing
    }

    pub fn nothing_note(&self) -> String {
        if let Some(import) = &self.import {
            let library = import.library_name.as_str();
            return match (import.same, import.not_imported.is_empty()) {
                (0, _)
                    if import
                        .not_imported
                        .iter()
                        .any(|left| left.reason != ImportLeftReason::NotInLibrary) =>
                {
                    ryn_text::text!("import-goodreads-nothing-reasons", library = library)
                }
                (0, _) => ryn_text::text!("import-goodreads-nothing-none", library = library),
                (same, true) => ryn_text::text!(
                    "import-goodreads-nothing-all-same",
                    count = same,
                    library = library
                ),
                (same, false) => ryn_text::text!(
                    "import-goodreads-nothing-other-same",
                    count = same,
                    library = library
                ),
            };
        }
        let unmatched = self.unmatched_line();
        if unmatched.is_none() && self.left_out().is_empty() {
            return ryn_text::text!(
                "sync-service-review-nothing-note",
                service = self.name.as_str()
            );
        }
        let others = ryn_text::text!(
            "sync-service-review-nothing-left-out-note",
            service = self.name.as_str()
        );
        ryn_text::join_sentences(unmatched.into_iter().chain([others]))
    }

    pub fn title(&self) -> String {
        if self.is_import() {
            return match self.phase {
                ServicePhase::Done(_) => ryn_text::text!("import-goodreads-done-title"),
                _ => ryn_text::text!("import-goodreads-title"),
            }
            .to_owned();
        }
        match self.phase {
            ServicePhase::Choosing | ServicePhase::Reviewing => {
                ryn_text::text!("sync-review-review-the-sync").to_owned()
            }
            ServicePhase::Syncing => {
                ryn_text::text!("sync-service-syncing-title", service = self.name.as_str())
            }
            ServicePhase::Done(_) => {
                ryn_text::text!("sync-service-done-title", service = self.name.as_str())
            }
        }
    }

    pub fn head_line(&self) -> String {
        if let Some(import) = &self.import {
            return match &self.phase {
                ServicePhase::Choosing => ryn_text::text!("import-goodreads-subtitle").to_owned(),
                ServicePhase::Done(summary) => match summary.received.len() {
                    0 => ryn_text::text!(
                        "import-goodreads-done-nothing",
                        library = import.library_name.as_str()
                    ),
                    count => ryn_text::text!(
                        "import-goodreads-done-changed",
                        count = count,
                        library = import.library_name.as_str()
                    ),
                },
                ServicePhase::Reviewing | ServicePhase::Syncing => self.subtitle(),
            };
        }
        match &self.phase {
            ServicePhase::Choosing | ServicePhase::Reviewing => self.subtitle(),
            ServicePhase::Syncing => ryn_text::text!(
                "sync-service-syncing-changes",
                count = self.ticked_counts().0
            ),
            ServicePhase::Done(summary) => summary.counts_line(),
        }
    }

    pub fn syncing_line(&self) -> String {
        let ticked = self.ticked();
        let sent = ticked.iter().filter(|c| c.to_service.is_some()).count();
        let taken = ticked.iter().filter(|c| c.from_service.is_some()).count();
        match (sent, taken) {
            (_, 0) => ryn_text::text!("sync-service-syncing-send", sent = sent),
            (0, _) => ryn_text::text!("sync-service-syncing-take", taken = taken),
            _ => ryn_text::text!("sync-service-syncing-send-take", sent = sent, taken = taken),
        }
    }

    pub fn syncing_note(&self) -> String {
        ryn_text::text!("sync-service-syncing-note", service = self.name.as_str())
    }

    pub fn summary_heading(&self, tab: ServiceTab) -> String {
        match tab {
            ServiceTab::ToService => {
                ryn_text::text!("sync-service-done-sent", service = self.name.as_str())
            }
            ServiceTab::FromService => {
                ryn_text::text!("sync-service-done-received", service = self.name.as_str())
            }
        }
    }

    pub fn summary_group_line(&self, change: &ServiceChange, tab: ServiceTab) -> String {
        let mut parts = Vec::new();
        if tab == ServiceTab::ToService
            && change
                .to_service
                .as_ref()
                .is_some_and(|d| d.before.is_none())
        {
            parts.push(ryn_text::text!(
                "sync-service-done-added",
                service = self.name.as_str()
            ));
        }
        parts.push(super::changes_text(rows(change, tab).len() as u32));
        parts.join(" · ")
    }

    pub(crate) fn summary(&self, report: &ServiceSyncReport) -> ServiceSummary {
        let sent = report
            .done
            .iter()
            .filter(|c| c.to_service.is_some())
            .cloned()
            .collect();
        let received = report
            .done
            .iter()
            .filter(|c| c.from_service.is_some())
            .cloned()
            .collect();
        let mut left_out = Vec::new();
        let open = self.tab.direction();
        for change in self.changes() {
            let unticked_of = |d: ServiceDirection| {
                if d == open {
                    self.unticked_fields(change, d)
                } else {
                    Vec::new()
                }
            };
            let unticked = change.only(
                &unticked_of(ServiceDirection::ToService),
                &unticked_of(ServiceDirection::FromService),
            );
            if let Some(unticked) = unticked {
                left_out.push(SummaryLeftOut {
                    title: change.title.clone(),
                    reason: if self.is_import() {
                        ryn_text::text!("import-goodreads-left-unticked")
                    } else {
                        ryn_text::text!("sync-service-left-unticked")
                    }
                    .to_owned(),
                    failed: false,
                    change: Some(unticked),
                });
            }
            for left in report
                .left_out
                .iter()
                .filter(|l| l.change.book == change.book)
            {
                let (reason, failed) = match &left.reason {
                    ServiceLeftReason::Changed => (
                        ryn_text::text!("sync-service-left-changed").to_owned(),
                        false,
                    ),
                    ServiceLeftReason::WhileSyncing => (
                        ryn_text::text!("sync-service-left-while-syncing").to_owned(),
                        false,
                    ),
                    ServiceLeftReason::Failed(reason) => (reason.clone(), true),
                };
                left_out.push(SummaryLeftOut {
                    title: change.title.clone(),
                    reason,
                    failed,
                    change: Some(left.change.clone()),
                });
            }
        }
        for failed in &report.failed {
            if !self.changes().any(|c| c.book == failed.book) {
                left_out.push(SummaryLeftOut {
                    title: failed.title.clone(),
                    reason: failed.reason.clone(),
                    failed: true,
                    change: None,
                });
            }
        }
        ServiceSummary {
            sent,
            received,
            left_out,
        }
    }

    pub fn change_rows(
        &self,
        change: &ServiceChange,
        tab: ServiceTab,
        note: bool,
    ) -> Vec<ServiceChangeRow> {
        let mut rows = rows(change, tab);
        let Some(import) = &self.import else {
            if note
                && change.cuts_review
                && tab == ServiceTab::ToService
                && let Some(row) = rows.iter_mut().find(|r| r.key == ServiceField::Review)
            {
                row.warning = Some(ryn_text::text!(
                    "sync-service-review-long-review",
                    service = self.name.as_str()
                ));
            }
            if note
                && change.leaves_reads
                && let Some(row) = rows.iter_mut().find(|r| r.key == ServiceField::Edition)
            {
                row.warning = Some(ryn_text::text!(
                    "sync-service-review-leaves-reads",
                    service = self.name.as_str()
                ));
            }
            return rows;
        };
        for row in &mut rows {
            if let RowContent::Review {
                old: Some(old),
                new: Some(new),
            } = &row.content
                && change.is_picked(ServiceDirection::FromService, &ServiceField::Review)
                && same_review_on_service(Some(new), Some(old))
            {
                let new = new.clone();
                row.content = if note {
                    RowContent::WholeReview {
                        note: ryn_text::text!(
                            "import-goodreads-whole-review",
                            length = new.chars().count(),
                            start = old.chars().count(),
                            library = import.library_name.as_str()
                        ),
                        text: new,
                    }
                } else {
                    RowContent::Review {
                        old: None,
                        new: Some(new),
                    }
                };
            }
        }
        rows
    }

    pub fn not_imported(&self) -> Vec<(String, String, String)> {
        let Some(import) = &self.import else {
            return Vec::new();
        };
        let library = import.library_name.as_str();
        import
            .not_imported
            .iter()
            .map(|n| {
                let reason = match n.reason {
                    ImportLeftReason::NotInLibrary => {
                        ryn_text::text!("import-goodreads-not-in-library", library = library)
                    }
                    ImportLeftReason::SeveralBooks(count) => ryn_text::text!(
                        "import-goodreads-several-books",
                        count = count,
                        library = library
                    ),
                    ImportLeftReason::AnotherEdition => {
                        ryn_text::text!("import-goodreads-another-edition").to_owned()
                    }
                };
                (n.title.clone(), n.author.clone(), reason)
            })
            .collect()
    }

    pub fn not_imported_tail(&self) -> String {
        let count = self.import.as_ref().map_or(0, |i| i.not_imported.len());
        ryn_text::text!("import-goodreads-not-imported-tail", count = count)
    }

    pub fn same_line(&self) -> Option<String> {
        let import = self.import.as_ref()?;
        (import.same > 0).then(|| {
            ryn_text::text!(
                "import-goodreads-same",
                count = import.same,
                library = import.library_name.as_str()
            )
        })
    }

    pub(crate) fn export(&self) -> Option<Arc<str>> {
        self.import.as_ref()?.export.clone()
    }
}

fn found_by_text(by: ImportFoundBy) -> &'static str {
    match by {
        ImportFoundBy::GoodreadsId => ryn_text::text!("import-goodreads-found-by-id"),
        ImportFoundBy::Isbn => ryn_text::text!("import-goodreads-found-by-isbn"),
        ImportFoundBy::TitleAndAuthor => ryn_text::text!("import-goodreads-found-by-title"),
    }
}

impl ServiceSummary {
    pub fn counts_line(&self) -> String {
        match (self.sent.len(), self.received.len()) {
            (0, 0) => ryn_text::text!("sync-service-done-nothing").to_owned(),
            (sent, 0) => ryn_text::text!("sync-service-done-sent-books", sent = sent),
            (0, received) => {
                ryn_text::text!("sync-service-done-received-books", received = received)
            }
            (sent, received) => {
                ryn_text::text!("sync-service-done-counts", sent = sent, received = received)
            }
        }
    }
}

fn count(preview: &ServiceSyncPreview, tab: ServiceTab) -> usize {
    preview
        .changes
        .iter()
        .filter(|c| c.direction(tab.direction()).is_some())
        .count()
}

pub fn rows(change: &ServiceChange, tab: ServiceTab) -> Vec<ServiceChangeRow> {
    let direction = tab.direction();
    let Some(d) = change.direction(direction) else {
        return Vec::new();
    };
    let empty = ServiceBookState::default();
    let before = d.before.as_ref().unwrap_or(&empty);
    let after = &d.after;
    let mut out: Vec<ServiceChangeRow> = Vec::new();
    for field in d.fields() {
        if out.iter().any(|r| r.key == field) {
            continue;
        }
        let link = change.linked(direction, &field);
        let last = link.len().saturating_sub(1);
        for (n, member) in link.iter().enumerate() {
            let place = match (link.len(), n) {
                (1, _) => LinkPlace::Alone,
                (_, 0) => LinkPlace::First,
                (_, n) if n == last => LinkPlace::Last,
                _ => LinkPlace::Next,
            };
            if let Some(row) = row(member, before, after, place) {
                out.push(row);
            }
        }
    }
    out
}

fn row(
    field: &ServiceField,
    before: &ServiceBookState,
    after: &ServiceBookState,
    link: LinkPlace,
) -> Option<ServiceChangeRow> {
    let status = |s: ryn_api::ReadingStatus| s.label().to_owned();
    let (kind, name, content) = match field {
        ServiceField::Edition => {
            let (old, new) = edition_names(before.edition.as_ref()?, after.edition.as_ref()?);
            value_change(
                ryn_text::text!("sync-service-field-edition"),
                Some(old),
                Some(new),
                false,
            )?
        }
        ServiceField::Status => value_change(
            ryn_text::text!("sync-service-field-status"),
            before.status.map(status),
            after.status.map(status),
            false,
        )?,
        ServiceField::Shelf(shelf) => {
            let on = after.has_shelf(shelf);
            (
                if on {
                    ChangeKind::Add
                } else {
                    ChangeKind::Delete
                },
                ryn_text::text!("sync-service-field-shelf"),
                RowContent::Value {
                    text: shelf.clone(),
                    stars: false,
                    struck: !on,
                },
            )
        }
        ServiceField::Rating => value_change(
            ryn_text::text!("sync-service-field-rating"),
            before.rating.map(stars_of),
            after.rating.map(stars_of),
            true,
        )?,
        ServiceField::Review => {
            let kind = match (&before.review, &after.review) {
                (None, _) => ChangeKind::Add,
                (_, None) => ChangeKind::Delete,
                _ => ChangeKind::Update,
            };
            (
                kind,
                ryn_text::text!("sync-service-field-review"),
                RowContent::Review {
                    old: before.review.clone(),
                    new: after.review.clone(),
                },
            )
        }
        ServiceField::Spoilers => {
            let flag = |on: bool| {
                if on {
                    ryn_text::text!("sync-service-spoilers-yes").to_owned()
                } else {
                    ryn_text::text!("sync-service-spoilers-no").to_owned()
                }
            };
            value_change(
                ryn_text::text!("sync-service-field-spoilers"),
                before
                    .review
                    .is_some()
                    .then(|| flag(before.review_spoilers)),
                Some(flag(after.review_spoilers)),
                false,
            )?
        }
        ServiceField::DateRead => value_change(
            ryn_text::text!("sync-service-field-date-read"),
            before.read_at.map(date_of_day),
            after.read_at.map(date_of_day),
            false,
        )?,
    };
    Some(ServiceChangeRow {
        key: field.clone(),
        kind,
        field: name,
        content,
        link,
        warning: None,
    })
}

fn edition_names(old: &ServiceEdition, new: &ServiceEdition) -> (String, String) {
    if old.title != new.title {
        return (old.title.clone(), new.title.clone());
    }
    let name = |edition: &ServiceEdition| match &edition.isbn {
        Some(isbn) if old.isbn != new.isbn => ryn_text::text!(
            "sync-service-edition-isbn",
            title = edition.title.as_str(),
            isbn = isbn.as_str()
        ),
        _ => ryn_text::text!(
            "sync-service-edition-id",
            title = edition.title.as_str(),
            id = edition.id.as_str()
        ),
    };
    (name(old), name(new))
}

fn value_change(
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
    stars: bool,
) -> Option<(ChangeKind, &'static str, RowContent)> {
    let (kind, content) = match (before, after) {
        (None, Some(text)) => (
            ChangeKind::Add,
            RowContent::Value {
                text,
                stars,
                struck: false,
            },
        ),
        (Some(text), None) => (
            ChangeKind::Delete,
            RowContent::Value {
                text,
                stars,
                struck: true,
            },
        ),
        (Some(old), Some(new)) if old != new => {
            (ChangeKind::Update, RowContent::Values { old, new, stars })
        }
        _ => return None,
    };
    Some((kind, field, content))
}

fn stars_of(rating: u8) -> String {
    let (full, part) = ryn_api::rating::split(rating.min(ryn_api::rating::MAX));
    let full = usize::from(full);
    let shown = full + usize::from(!part.sign().is_empty());
    format!(
        "{}{}{}",
        "★".repeat(full),
        part.sign(),
        "☆".repeat(5 - shown)
    )
}

#[cfg(test)]
#[path = "service_review_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "service_review_import_tests.rs"]
mod import_tests;
