//! The review of a sync with a reading service (`SyncServiceReview.dc.html`,
//! `SyncServiceReviewFrom.dc.html`, `SyncServiceReviewFetching.dc.html`,
//! `SyncServiceReviewNone.dc.html`, `SyncServiceReviewNoneLeftOut.dc.html`): the changes
//! of each book in the two directions, a tick for each change, a tick for each book that
//! ticks all its changes, the books that the sync leaves out, and the books whose progress
//! the sync does not send. Nothing goes to the service until "Sync".
//!
//! - While the preview runs, the sheet says "Reading your Goodreads shelves…". Goodreads
//!   takes one request a second (`ryn_sync::GOODREADS_PACE`), so a large library takes some
//!   time. Cancel closes the sheet, and the
//!   preview that comes later changes nothing.
//! - The parts of the sheet: the tabs ([`ServiceReview::tab_title`]), the changes of a
//!   book ([`rows`], [`ServiceReview::book_tick`], [`ServiceReview::toggle_book`]), the
//!   foot ([`ServiceReview::ticked_summary`], [`ServiceReview::sync_label`]), the note on
//!   the date of a review ([`ServiceReview::review_date_note`]), the group "Progress"
//!   ([`ServiceReview::progress_tail`], [`ServiceReview::progress_line`]), and "Left out"
//!   ([`ServiceReview::left_out`]). The tab that the sheet opens on is the rule of
//!   `ServiceReview::show`, and the counts of the open tab are the rule of
//!   [`ServiceReview::ticked_counts`].
//! - If no book has a change, the sheet says "Nothing to sync" with Done. A book that the
//!   review left out (its ISBN search met a fault, for example a lost connection) shows
//!   under that message in the group "Left out", with the message of the fault
//!   (`SyncServiceReviewNoneLeftOut.dc.html`): a fault never looks like nothing to sync.
//!   The note under the message then speaks only of the other books ("The other books are
//!   the same in Readwyn and on Goodreads."), because the review did not compare the
//!   left-out book (`ServiceReview::nothing_note`).
//! - When the sync ends, the sheet shows its summary (`SyncServiceDone.dc.html`). The line
//!   under the title counts the books of the direction of the sync
//!   ([`ServiceSummary::counts_line`]). "Sent to Goodreads" or "Received from Goodreads"
//!   shows each book with the changes that went (`ServiceSyncReport::done`), and "Left out"
//!   shows each book of the synced tab whose changes stayed out, the reason, and those
//!   changes: not ticked, changed after the review, changed while the sync ran, or the
//!   error of the service (`ServiceSyncReport::failed`, in red). A book can be in both
//!   parts: its shelf went, and its rating stayed out. Done closes the sheet. If a switch
//!   of the library closed the sheet while the sync ran, a notice gives the counts instead.
//!   If the whole sync fails (for example, Goodreads refuses the access), the sheet goes
//!   back to the review with its ticks, and the error shows.
//!
//! The same sheet imports a library export of Goodreads (`ImportGoodreads.dc.html`,
//! `ImportGoodreadsReview.dc.html`, `ImportGoodreadsNothing.dc.html`,
//! `ImportGoodreadsDone.dc.html`): the changes come from the export, in one direction, and
//! nothing changes until "Import" (`docs/library/sync-services.md`, "The library export").

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::{
    BookId, BookRow, ChangeKind, GoodreadsImportPreview, ImportFoundBy, ImportLeftReason,
    ImportNotImported, LibraryId, ServiceBookState, ServiceChange, ServiceDirection, ServiceField,
    ServiceLeftOut, ServiceLeftReason, ServiceProgressNote, ServiceSyncPreview, ServiceSyncReport,
    Timestamp, same_review_on_service,
};

use super::RowContent;
use crate::format::{date_of_day, day_and_month, short_date};

/// A tab of the review: what goes to the service, or what comes from it.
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

/// The tick of a book in a tab: all its changes ticked, none, or some.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookTick {
    All,
    None,
    Some,
}

/// One change of the review: its book, its direction, and its field.
type ChangeKey = (BookId, ServiceDirection, ServiceField);

/// The review sheet of a sync with a reading service.
#[derive(Debug, Clone, PartialEq)]
pub struct ServiceReview {
    pub library: LibraryId,
    /// The id of the service, for example "goodreads".
    pub service: String,
    /// The name of the service, for example "Goodreads".
    pub name: String,
    /// The number of the preview that the sheet waits for.
    pub(crate) seq: u64,
    /// `None` while the backend reads the shelves of the account.
    pub preview: Option<ServiceSyncPreview>,
    pub tab: ServiceTab,
    /// The changes that the user did not tick. Each other change is ticked.
    unticked: HashSet<ChangeKey>,
    pub covers: HashMap<BookId, PathBuf>,
    /// What the sheet shows after the preview: the review, the sync that runs, or the
    /// summary of the sync.
    pub phase: ServicePhase,
    /// `Some` if the sheet imports a library export of Goodreads, not a sync.
    pub import: Option<GoodreadsImport>,
}

/// The import of a library export of Goodreads in the sheet: the file, the books that the
/// export found, and the rows that found none.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GoodreadsImport {
    /// The name of the library, for the texts: "Not in Home library".
    pub library_name: String,
    /// The name of the chosen file. `None` before a file.
    pub file_name: Option<String>,
    /// The text of the export: "Import" sends it again with the ticked changes, and the
    /// backend plans each book again.
    pub(crate) export: Option<Arc<str>>,
    /// Why the chosen file does not import (`ImportGoodreadsNotExport.dc.html`).
    pub error: Option<String>,
    /// How the export found each book of a change.
    pub found_by: HashMap<BookId, ImportFoundBy>,
    pub not_imported: Vec<ImportNotImported>,
    /// The number of books of the export that have each value of the export.
    pub same: u32,
}

/// The step of the sheet after the preview came.
#[derive(Debug, Clone, PartialEq)]
pub enum ServicePhase {
    /// The import of a Goodreads export before a file: how to get the export, and
    /// "Choose file…" (`ImportGoodreads.dc.html`).
    Choosing,
    /// The changes with their ticks (`SyncServiceReview.dc.html`).
    Reviewing,
    /// The sync runs (`SyncServiceSyncing.dc.html`). Escape and a click outside the sheet
    /// do nothing: the backend sends the changes in one call.
    Syncing,
    /// What the sync did (`SyncServiceDone.dc.html`).
    Done(ServiceSummary),
}

/// The summary of a sync with a reading service: the books that it sent and took, with
/// the changes that went, and the changes that it left out, with the reason.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ServiceSummary {
    pub sent: Vec<ServiceChange>,
    pub received: Vec<ServiceChange>,
    pub left_out: Vec<SummaryLeftOut>,
}

/// Changes of a book that the sync left out: its title, the reason, whether the sync failed
/// for it, and the changes. A book whose search failed has no changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryLeftOut {
    pub title: String,
    pub reason: String,
    pub failed: bool,
    pub change: Option<ServiceChange>,
}

/// What `actions::preview_service_sync` needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServicePreviewRequest {
    pub library: LibraryId,
    pub service: String,
    pub seq: u64,
}

/// What `actions::preview_service_sync` gives: the preview and the books of the library
/// for the covers, or the message of the error. The sheet closes on an error.
#[derive(Debug, Clone, PartialEq)]
pub struct ServicePreviewReply {
    pub seq: u64,
    pub outcome: Result<(ServiceSyncPreview, Vec<BookRow>), String>,
}

/// What `actions::sync_service` needs: the ticked changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceSyncRequest {
    pub library: LibraryId,
    pub service: String,
    pub changes: Vec<ServiceChange>,
}

/// What `actions::preview_goodreads_import` needs: the chosen file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoodreadsPreviewRequest {
    pub library: LibraryId,
    pub path: PathBuf,
    pub seq: u64,
}

/// What `actions::preview_goodreads_import` gives: the text of the export, its plan, and
/// the books of the library for the covers, or why the file does not import.
#[derive(Debug, Clone, PartialEq)]
pub struct GoodreadsPreviewReply {
    pub seq: u64,
    pub outcome: Result<(Arc<str>, GoodreadsImportPreview, Vec<BookRow>), String>,
}

/// What `actions::import_goodreads` needs: the export and the ticked changes.
#[derive(Debug, Clone, PartialEq)]
pub struct GoodreadsImportRequest {
    pub library: LibraryId,
    pub export: Arc<str>,
    pub changes: Vec<ServiceChange>,
}

/// Where a row stands in a link of changes that tick together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkPlace {
    /// The row ticks alone.
    Alone,
    /// The first row of a link: it holds the tick of the link.
    First,
    /// A row after the first of a link: the tick of the first row ticks it.
    Next,
    /// The last row of a link: the note of the link goes under it.
    Last,
}

/// One change of a book in the review (`.chg`): its field, its kind, the name of its field,
/// its content, and its place in a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceChangeRow {
    pub key: ServiceField,
    pub kind: ChangeKind,
    pub field: &'static str,
    pub content: RowContent,
    pub link: LinkPlace,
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

    /// The sheet "Import from Goodreads" of `library`, before a file.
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

    /// True if the sheet imports a Goodreads export.
    pub fn is_import(&self) -> bool {
        self.import.is_some()
    }

    /// A file was chosen: the sheet reads it. The texts of the sheet name it.
    pub(crate) fn read_file(&mut self, file_name: String, seq: u64) {
        self.seq = seq;
        self.preview = None;
        self.phase = ServicePhase::Reviewing;
        if let Some(import) = &mut self.import {
            import.file_name = Some(file_name);
            import.error = None;
        }
    }

    /// The chosen file does not import: the sheet goes back to its start with the reason.
    pub(crate) fn refuse_file(&mut self, error: String) {
        self.preview = None;
        self.phase = ServicePhase::Choosing;
        if let Some(import) = &mut self.import {
            import.file_name = None;
            import.export = None;
            import.error = Some(error);
        }
    }

    /// The plan of the export came. Each change goes in one direction: from the export.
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

    /// The preview came. Each change of the preview stands in both tabs, and only the
    /// direction that the sync picked starts with a tick. The first tab is "Readwyn →
    /// service", or "service → Readwyn" if only that one has a ticked change, or if no tab
    /// has a ticked change and only that one has changes.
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

    /// True if the preview came and has no change.
    pub fn has_nothing(&self) -> bool {
        self.preview.as_ref().is_some_and(|p| p.changes.is_empty())
    }

    /// The changes of the open tab, in the order of the preview.
    pub fn tab_changes(&self) -> Vec<&ServiceChange> {
        let direction = self.tab.direction();
        self.changes()
            .filter(|c| c.direction(direction).is_some())
            .collect()
    }

    /// The number of books with a change in `tab`.
    pub fn tab_count(&self, tab: ServiceTab) -> usize {
        self.preview.as_ref().map_or(0, |p| count(p, tab))
    }

    /// The books that the review left out: the group "Left out" names the books whose ISBN
    /// search failed, with the message of the fault.
    pub fn left_out(&self) -> &[ServiceLeftOut] {
        self.preview.as_ref().map_or(&[], |p| p.left_out.as_slice())
    }

    /// The books whose progress differs from the last progress sent. The sync does not send
    /// it: the action "Send progress" of each book does (`docs/library/sync-services.md`, "Progress").
    pub fn progress(&self) -> &[ServiceProgressNote] {
        self.preview.as_ref().map_or(&[], |p| p.progress.as_slice())
    }

    fn changes(&self) -> impl Iterator<Item = &ServiceChange> + Clone {
        self.preview.iter().flat_map(|p| p.changes.iter())
    }

    /// True if the change of `field` of `book` in `direction` is ticked.
    pub fn is_change_ticked(
        &self,
        book: BookId,
        direction: ServiceDirection,
        field: &ServiceField,
    ) -> bool {
        !self.unticked.contains(&(book, direction, field.clone()))
    }

    /// The tick of `book` in the open tab: all its changes of the tab ticked, none, or some.
    /// The line of the book says it, for example "2 changes · 1 ticked".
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

    /// Ticks or unticks one change of the open tab, with each change of its link.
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

    /// The tick of a book in the open tab: if each of its changes is ticked, it unticks
    /// them all; else it ticks them all.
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

    /// The ticked fields of `change` in `direction`.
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

    /// The fields of `change` in `direction` that the user did not tick.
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

    /// The number of changes of the open tab, and the number of them that are ticked. Sync
    /// sends only the open tab: each change stands in both tabs, and one sync goes one way.
    /// The foot, Sync, the line while the sync runs, and the changes "not ticked" of the
    /// summary count the open tab only. A sync of one tab leaves the changes of the other
    /// tab as they are: the next review shows the books that still differ.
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

    /// The ticked changes of the open tab, for the sync: each book with only its ticked
    /// changes.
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

    /// True if a ticked change of the tab "Readwyn → service" sends a new or changed
    /// review: the service dates it with the day that it gets it, because the API has no
    /// field for the date of a review. The sheet then shows [`Self::review_date_note`].
    pub fn sends_a_review(&self) -> bool {
        self.ticked().iter().any(|c| {
            c.to_service.as_ref().is_some_and(|d| {
                d.after.review.is_some()
                    && d.before.as_ref().map(|b| &b.review) != Some(&d.after.review)
            })
        })
    }

    /// The line next to the title of a book: "Not on Goodreads yet · 2 changes ·
    /// changed on Goodreads on 20 Nov · 1 of 2 ticked".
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

    /// The line under the title: "Goodreads · tick the changes to sync. Nothing is sent
    /// until you sync."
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

    /// The title of a tab: "Readwyn → Goodreads", "Goodreads → Readwyn". The sheet shows
    /// each tab with the number of its books ([`Self::tab_count`]).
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

    /// The foot of the sheet: the ticked changes of the open tab, "3 of 4 changes ticked".
    pub fn ticked_summary(&self) -> String {
        let (on, all) = self.ticked_counts();
        ryn_text::text!("sync-service-review-ticked-changes", on = on, all = all)
    }

    /// "Sync 3 changes": the button that sends the ticked changes of the open tab.
    pub fn sync_label(&self) -> String {
        let (on, _) = self.ticked_counts();
        if self.is_import() {
            return ryn_text::text!("import-goodreads-import-changes", count = on);
        }
        ryn_text::text!("sync-service-review-sync-changes", count = on)
    }

    /// The number of ticked changes: "Sync" does nothing without one.
    pub fn ticked_count(&self) -> usize {
        self.ticked_counts().0
    }

    /// "Goodreads dates a new or changed review with the day that it gets the review."
    pub fn review_date_note(&self) -> Option<String> {
        self.sends_a_review().then(|| {
            ryn_text::text!(
                "sync-service-review-review-date",
                service = self.name.as_str()
            )
        })
    }

    /// The note under the changes of a link: "Goodreads changes these together." The
    /// changes of a link stand together under one tick ([`Self::toggle_change`]).
    pub fn link_note(&self) -> String {
        if self.is_import() {
            return ryn_text::text!("import-goodreads-linked").to_owned();
        }
        ryn_text::text!("sync-service-review-linked", service = self.name.as_str())
    }

    /// The words after the heading "Progress" of the review: " · not part of the sync".
    /// The tab "Readwyn → Goodreads" ends with this group: each book of
    /// [`Self::progress`] with its line ([`Self::progress_line`]), and the note
    /// ([`Self::progress_note`]) (`SyncServiceReview.dc.html`,
    /// `SyncServiceReviewNoneProgress.dc.html`).
    pub fn progress_tail(&self) -> &'static str {
        ryn_text::text!("sync-service-review-progress-tail")
    }

    /// The note of the group "Progress": the sync does not send progress; the menu of a
    /// book does.
    pub fn progress_note(&self) -> String {
        ryn_text::text!(
            "sync-service-review-progress-note",
            service = self.name.as_str()
        )
    }

    /// The line of a book of the group "Progress": "43% · last sent 30% on 28 Nov", or
    /// "43% · never sent".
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

    /// True while the sync runs: the sheet does not close.
    pub fn is_syncing(&self) -> bool {
        self.phase == ServicePhase::Syncing
    }

    /// The note under "Nothing to sync". A book that the review left out (its ISBN search
    /// met a fault) was not compared, so the note then speaks only of the other books
    /// (`SyncServiceReviewNoneLeftOut.dc.html`).
    pub fn nothing_note(&self) -> String {
        if let Some(import) = &self.import {
            let library = import.library_name.as_str();
            return match (import.same, import.not_imported.is_empty()) {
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
        if self.left_out().is_empty() {
            ryn_text::text!(
                "sync-service-review-nothing-note",
                service = self.name.as_str()
            )
        } else {
            ryn_text::text!(
                "sync-service-review-nothing-left-out-note",
                service = self.name.as_str()
            )
        }
    }

    /// The title of the sheet: "Review the sync", "Syncing with Goodreads…", or "Synced
    /// with Goodreads".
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

    /// The line under the title of the sheet.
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
                // While the import runs, the review stays as it was.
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

    /// While the sync runs: "Sending 2 books and taking 1 book".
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

    /// While the sync runs: why it takes some time.
    pub fn syncing_note(&self) -> String {
        ryn_text::text!("sync-service-syncing-note", service = self.name.as_str())
    }

    /// A heading of the summary: "Sent to Goodreads", "Received from Goodreads".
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

    /// The line next to the title of a book of the summary: "Added to Goodreads · 2
    /// changes".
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

    /// The summary of the sync of the ticked changes, from the report of the backend.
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
            // The changes of the synced tab that the user did not tick. The other tab was
            // no part of the sync.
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
            // The ticked changes that the sync left out.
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
        // A book that failed outside the review: a search of its ISBN that failed now.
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

    /// The changes of a book in `tab`, as [`rows`] gives them. In an import, a review of
    /// which the library has only the start shows only the whole review: with `note`, the
    /// note says why it comes in (`ImportGoodreadsReview.dc.html`).
    pub fn change_rows(
        &self,
        change: &ServiceChange,
        tab: ServiceTab,
        note: bool,
    ) -> Vec<ServiceChangeRow> {
        let mut rows = rows(change, tab);
        let Some(import) = &self.import else {
            return rows;
        };
        for row in &mut rows {
            if let RowContent::Review {
                old: Some(old),
                new: Some(new),
            } = &row.content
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

    /// The rows of the export that found no book, each with its title, its first author,
    /// and the reason (`.miss`).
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

    /// The words after the heading "Not imported": " · 3 books of the export".
    pub fn not_imported_tail(&self) -> String {
        let count = self.import.as_ref().map_or(0, |i| i.not_imported.len());
        ryn_text::text!("import-goodreads-not-imported-tail", count = count)
    }

    /// The line under the changes of an import: "204 other books of the export are the
    /// same in Home library." `None` if no book is the same.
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

    /// The text of the import for "Import": `None` before the plan of a file came.
    pub(crate) fn export(&self) -> Option<Arc<str>> {
        self.import.as_ref()?.export.clone()
    }
}

/// The words after the summary of a book: "found by ISBN".
fn found_by_text(by: ImportFoundBy) -> &'static str {
    match by {
        ImportFoundBy::GoodreadsId => ryn_text::text!("import-goodreads-found-by-id"),
        ImportFoundBy::Isbn => ryn_text::text!("import-goodreads-found-by-isbn"),
        ImportFoundBy::TitleAndAuthor => ryn_text::text!("import-goodreads-found-by-title"),
    }
}

impl ServiceSummary {
    /// "Sent 3 books", "Received 1 book", or "Nothing was sent or received." One sync goes
    /// one way (`SyncServiceDone.dc.html`); a sync that went both ways says both counts.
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

/// The changes of a book in `tab`, field by field: the status, the shelves, the rating, the
/// review and its spoiler flag, and the date read. Each change has its tick and a line such
/// as "Add · Rating", "Update · Status", or "Delete · Shelf". The changes of a link stand
/// together, at the place of the first of them.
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

/// The row of the change of `field`, or `None` if its value does not change.
fn row(
    field: &ServiceField,
    before: &ServiceBookState,
    after: &ServiceBookState,
    link: LinkPlace,
) -> Option<ServiceChangeRow> {
    let status = |s: ryn_api::ReadingStatus| s.label().to_owned();
    let (kind, name, content) = match field {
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
        // The spoiler flag goes with the review: a new review has no flag before.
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
    })
}

/// A change of one value: "Add" with the new value, "Delete" with the old value struck
/// through, or "Update" with both. `None` if the values are the same.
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

/// A rating in quarter stars (1 to 20) as five stars: "★★★★☆", and "★★★¾☆" for 15.
/// Goodreads keeps quarter stars, so the review shows them.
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
