//! The view state of Library health (`HealthDuplicates.dc.html`, `HealthChecks.dc.html`,
//! `HealthMerge.dc.html`, `HealthFixCase.dc.html`, `HealthOneName.dc.html`) and of the
//! review of "Add books" (`ImportDuplicates.dc.html`). It holds what the backend gave and
//! what the user chose; the texts of the screens come from here.

pub mod actions;
pub mod fetch;
mod panel;

pub use panel::{AddReviewStep, fix_label, spelling_count};

use std::collections::BTreeSet;

use ryn_api::health::{
    AddAction, AddChoice, AddMatch, BookMerge, Check, CheckFix, CheckGroup, DetailField,
    DuplicateBook, DuplicateGroup, Findings, FixChange, FixPreview, FixRequest, LibraryHealth,
    MergePlan, ReadingData,
};
use ryn_api::{AddReport, ApiError, BookId, CoverImage, CoverOrigin, Format, LibraryId};

use crate::asks::Asks;
use crate::state::{Screen, ViewState, day_month_year};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HealthTab {
    #[default]
    Duplicates,
    Checks,
}

#[derive(Debug, Clone, Default)]
pub struct HealthState {
    pub tab: HealthTab,
    pub health: Option<LibraryHealth>,
    pub check: Option<Check>,
    pub findings: Option<Findings>,
    pub sheet: Option<HealthSheet>,
    /// A merge or a fix runs: no sheet sends another one before its reply.
    pub sending: bool,
    pub checking_files: bool,
    /// The review of matching files that shows.
    pub review: Option<AddReview>,
    /// The reviews of later adds that ended while a review showed, in the order of their
    /// ends. The first shows when the review that shows ends.
    pub waiting_reviews: Vec<AddReview>,
    /// The loads of the panel ([`HealthRequest::seq`]).
    pub asked: Asks,
    /// The loads of the findings of a check ([`FindingsRequest::seq`]).
    pub(crate) findings_asked: Asks,
    /// "Show N ignored" opened the ignored findings of the check that shows
    /// (`HealthChecksIgnored.dc.html`). Another check starts closed.
    pub show_ignored: bool,
    /// The Undo that the toast after "Not duplicates" offers.
    pub undo: Option<PendingNotDuplicates>,
}

/// The Undo of "Not duplicates" that a toast offers (`HealthNotDuplicatesUndo.dc.html`).
#[derive(Debug, Clone, PartialEq)]
pub struct PendingNotDuplicates {
    /// The library and the books of the mark. Undo acts on this library, also after a
    /// switch of the library.
    pub request: NotDuplicatesRequest,
    /// The number of the toast that offers the Undo. A later toast hides it.
    pub message: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HealthSheet {
    Merge(MergeSheet),
    Fix(FixSheet),
}

#[derive(Debug, Clone, PartialEq)]
pub struct MergeSheet {
    pub group: DuplicateGroup,
    pub keep: BookId,
    pub plan: Option<MergePlan>,
    /// The file that the user chose for each format that two books have.
    pub files: Vec<(Format, BookId)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FixSheet {
    pub request: FixRequest,
    pub preview: Option<FixPreview>,
    /// The changes that the user unticked, by index in the preview.
    pub unticked: BTreeSet<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AddReview {
    pub matches: Vec<AddMatch>,
    /// The choice for each match, in the same order.
    pub actions: Vec<AddAction>,
    /// The files of the same "Add books" that came in.
    pub added: usize,
    /// The library of the add. The book IDs of the matches belong to it, so the choices go
    /// to it, whatever library the window shows.
    pub library: LibraryId,
    /// True for the review of the add of the file that a reader shows: that review ends
    /// when the reader closes, because the file goes.
    pub file: bool,
}

/// What [`actions::load_health`] needs. `seq` numbers the load: the reply of an earlier
/// load is stale, and so is the reply of a load before a switch of the library. Book IDs
/// belong to one library, so the slow reply of a large library must not fill the panel of
/// the next library, where "Combine copies…" would merge other books with the same IDs.
#[derive(Debug, Clone, PartialEq)]
pub struct HealthRequest {
    pub library: LibraryId,
    pub seq: u64,
}

/// What [`actions::load_findings`] needs. `seq` numbers the load: the apply method takes
/// only the reply of the last load, of the library and the check that show. So "Fetch a
/// cover", "Edit details", and "Ignore" of a finding never act on a book of another library.
#[derive(Debug, Clone, PartialEq)]
pub struct FindingsRequest {
    pub library: LibraryId,
    pub check: Check,
    pub seq: u64,
}

/// What [`actions::mark_not_duplicates`] needs.
#[derive(Debug, Clone, PartialEq)]
pub struct NotDuplicatesRequest {
    pub library: LibraryId,
    pub books: Vec<BookId>,
}

/// What [`actions::load_merge_plan`] needs. The apply method compares `library` and `keep`.
#[derive(Debug, Clone, PartialEq)]
pub struct MergePlanRequest {
    pub library: LibraryId,
    pub keep: BookId,
    pub others: Vec<BookId>,
}

/// What [`actions::apply_merge`] needs, and the title that its toast names.
#[derive(Debug, Clone, PartialEq)]
pub struct DuplicateMergeRequest {
    pub library: LibraryId,
    pub merge: BookMerge,
    pub title: String,
}

/// What [`actions::load_fix_preview`] needs. The apply method compares `library` and
/// `request`.
#[derive(Debug, Clone, PartialEq)]
pub struct FixPreviewRequest {
    pub library: LibraryId,
    pub request: FixRequest,
}

/// What [`actions::apply_fix`] needs.
#[derive(Debug, Clone, PartialEq)]
pub struct ApplyFixRequest {
    pub library: LibraryId,
    pub changes: Vec<FixChange>,
}

/// What the front end does after a merge or a fix of the panel changed books, in the order
/// of the fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HealthChanged {
    pub load_health: bool,
    pub refresh: bool,
}

/// What the front end does after the save of a review of a bulk fetch ("Fetch missing
/// details", "Find better covers"), in the order of the fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewSaved {
    pub toast: String,
    pub refresh: bool,
    pub load_health: bool,
}

impl ReviewSaved {
    pub fn new(toast: String) -> ReviewSaved {
        ReviewSaved {
            toast,
            refresh: true,
            load_health: true,
        }
    }
}

/// What the front end does after [`ViewState::apply_add_review`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddReviewApplied {
    /// The search ended: the search field empties.
    pub clear_search: bool,
    /// The library loads again.
    pub refresh: bool,
}

/// What the front end does after [`ViewState::apply_taller_cover`].
#[derive(Debug, Clone, PartialEq)]
pub enum TallerCover {
    /// Edit details opens with `image`, and its note names `from`.
    Edit {
        image: CoverImage,
        from: Option<String>,
    },
    /// No source had a taller cover: the toast says so, and the panel loads again.
    LoadHealth,
    /// The window shows another library now: nothing happens.
    Stale,
}

/// The head of the findings of a check (`HealthChecks.dc.html`).
#[derive(Debug, Clone, PartialEq)]
pub struct FindingsHead {
    /// The line of the findings once they loaded, else the description of the check.
    pub subtitle: String,
    /// The label and the request of the button that fixes every finding.
    pub fix_all: Option<(&'static str, FixRequest)>,
    /// The button of the bulk fetch of the check shows, if the check has one.
    pub bulk: bool,
}

impl HealthState {
    pub fn total(&self) -> Option<u32> {
        self.health
            .as_ref()
            .map(LibraryHealth::total)
            .filter(|n| *n > 0)
    }

    pub fn shown_check(&self) -> Check {
        self.check.unwrap_or_else(|| {
            self.health
                .as_ref()
                .and_then(|h| h.checks.iter().find(|c| c.count > 0))
                .map_or(Check::ALL[0], |c| c.check)
        })
    }

    /// Empties the panel. Every load that was asked before is stale.
    pub fn clear(&mut self) {
        let tab = self.tab;
        let (mut asked, mut findings_asked) = (self.asked, self.findings_asked);
        asked.end_all();
        findings_asked.end_all();
        *self = HealthState::default();
        self.tab = tab;
        self.asked = asked;
        self.findings_asked = findings_asked;
    }

    pub fn group(&self, index: usize) -> Option<DuplicateGroup> {
        self.health
            .as_ref()
            .and_then(|h| h.duplicates.get(index))
            // A merge keeps the first book of the group: a group of a paired server with
            // fewer than 2 books has nothing to merge.
            .filter(|group| group.books.len() >= 2)
            .cloned()
    }

    /// Selects `check`. True if the check changed: its findings then load.
    pub fn select_check(&mut self, check: Check) -> bool {
        if self.shown_check() == check {
            return false;
        }
        self.check = Some(check);
        self.findings = None;
        self.show_ignored = false;
        true
    }

    /// "Show N ignored" and "Hide ignored": opens or closes the ignored findings of the
    /// check that shows.
    pub fn toggle_ignored(&mut self) {
        self.show_ignored = !self.show_ignored;
    }

    /// The toast `message` offers the Undo of the mark `request`.
    pub fn offer_undo(&mut self, request: NotDuplicatesRequest, message: u64) {
        self.undo = Some(PendingNotDuplicates { request, message });
    }

    /// The press of Undo: takes the mark to undo. It is offered once.
    pub fn take_undo(&mut self) -> Option<NotDuplicatesRequest> {
        self.undo.take().map(|pending| pending.request)
    }

    /// Opens the merge sheet of the group at `index`. True if the group exists: its plan
    /// then loads.
    pub fn open_duplicate_merge(&mut self, index: usize) -> bool {
        let Some(group) = self.group(index) else {
            return false;
        };
        self.sheet = Some(HealthSheet::Merge(MergeSheet::new(group)));
        true
    }

    /// Opens the preview of a fix. Its changes then load.
    pub fn open_fix(&mut self, request: FixRequest) {
        self.sheet = Some(HealthSheet::Fix(FixSheet::new(request)));
    }

    /// Chooses the book to keep in the merge sheet. True if the book changed: the choices
    /// of files go, and the plan loads again.
    pub fn choose_keep(&mut self, book: BookId) -> bool {
        if let Some(HealthSheet::Merge(sheet)) = &mut self.sheet
            && sheet.keep != book
        {
            sheet.keep = book;
            sheet.plan = None;
            sheet.files.clear();
            return true;
        }
        false
    }

    /// Chooses the file of `format` in the merge sheet. True if the merge sheet shows.
    pub fn choose_merge_file(&mut self, format: Format, book: BookId) -> bool {
        if let Some(HealthSheet::Merge(sheet)) = &mut self.sheet {
            sheet.choose(format, book);
            return true;
        }
        false
    }

    /// Chooses the spelling of "Use one name". True if the sheet shows that fix: its
    /// preview then loads again. The preview of the spelling before goes, so "Save" has
    /// nothing to send until the preview of the chosen spelling comes.
    pub fn choose_spelling(&mut self, name: String) -> bool {
        if let Some(HealthSheet::Fix(sheet)) = &mut self.sheet
            && let FixRequest::OneName { book, .. } = sheet.request
        {
            sheet.request = FixRequest::OneName {
                book,
                keep: Some(name),
            };
            sheet.preview = None;
            sheet.unticked.clear();
            return true;
        }
        false
    }

    /// Ticks or unticks a change of the preview. True if the preview of a fix shows.
    pub fn toggle_fix_change(&mut self, index: usize) -> bool {
        if let Some(HealthSheet::Fix(sheet)) = &mut self.sheet {
            sheet.toggle(index);
            return true;
        }
        false
    }

    /// The fields that count after a click on the chip of `field`, if the panel has loaded.
    pub fn toggled_fields(&self, field: DetailField) -> Option<Vec<DetailField>> {
        let health = self.health.as_ref()?;
        Some(toggle_field(&health.fields, field))
    }

    /// Marks the reading of the files as running. A failed read leaves the mark.
    pub fn begin_check_files(&mut self) {
        self.checking_files = true;
    }

    /// The loaded findings of `check`. `None` while they load: the findings of another
    /// check can still be there.
    pub fn findings_of(&self, check: Check) -> Option<&Findings> {
        self.findings.as_ref().filter(|f| f.check == check)
    }

    /// Opens the review of the matches of `report`, the reply of an add to `library`.
    /// `file` marks the review of the add of the file that a reader shows. If a review
    /// shows, the new review waits after it: a review never takes the place of another,
    /// because the choices of each go to the library of its own add. True if the review
    /// shows now.
    pub fn open_add_review(&mut self, report: &AddReport, library: LibraryId, file: bool) -> bool {
        if report.review.is_empty() {
            return false;
        }
        let review = AddReview::new(report.review.clone(), report.added.len(), library, file);
        if self.review.is_some() {
            self.waiting_reviews.push(review);
            return false;
        }
        self.review = Some(review);
        true
    }

    /// Ends the review that shows and returns it. The first waiting review shows next.
    pub(crate) fn end_review(&mut self) -> Option<AddReview> {
        let ended = self.review.take();
        if !self.waiting_reviews.is_empty() {
            self.review = Some(self.waiting_reviews.remove(0));
        }
        ended
    }

    /// Ends every review of the file of a reader, shown or waiting: the reader closed, and
    /// its file goes.
    pub fn end_file_reviews(&mut self) {
        self.waiting_reviews.retain(|r| !r.file);
        if self.review.as_ref().is_some_and(|r| r.file) {
            self.end_review();
        }
    }

    /// Sets the choice of the file at `index` of the review. True if the review shows
    /// that file.
    pub fn choose_add_action(&mut self, index: usize, action: AddAction) -> bool {
        if let Some(review) = &mut self.review
            && let Some(slot) = review.actions.get_mut(index)
        {
            *slot = action;
            return true;
        }
        false
    }
}

impl ViewState {
    /// A new load of the panel of the current library. Every earlier load is stale. It is
    /// `None` if the Mac cannot save.
    pub fn health_load_request(&mut self) -> Option<HealthRequest> {
        let library = self.library.current.clone()?;
        if !self.can_save() {
            return None;
        }
        Some(HealthRequest {
            library,
            seq: self.health.asked.ask(),
        })
    }

    /// Takes the reply of [`actions::load_health`] to `asked`. `None` if the reply is stale:
    /// a later load was asked, or the user switched the library. Else true if the files must
    /// be read. The files are read only while the panel shows: a large library takes
    /// minutes the first time.
    pub fn apply_health(&mut self, asked: &HealthRequest, health: LibraryHealth) -> Option<bool> {
        if !self.health.asked.is_latest(asked.seq)
            || self.library.current.as_ref() != Some(&asked.library)
        {
            return None;
        }
        let unchecked = health.unchecked;
        self.health.health = Some(health);
        let may_read = self.screen == Screen::Health
            && self.is_admin()
            && !self.server.connection.shows_another_mac()
            && !self.health.checking_files;
        Some(unchecked > 0 && may_read)
    }

    /// Takes the reply of [`actions::check_files`] of `asked`. True if the panel loads
    /// again. The reply of a library before a switch changes nothing: the panel of the
    /// library that shows can read its own files meanwhile. The `read` files leave the
    /// count of the files that are not read at once, so that the note of
    /// [`ViewState::files_note`] does not show the old count until the panel loads again.
    pub fn apply_check_files(&mut self, asked: &LibraryId, read: u32) -> bool {
        if !self.shows_library(asked) {
            return false;
        }
        self.health.checking_files = false;
        if let Some(health) = self.health.health.as_mut() {
            health.unchecked = health.unchecked.saturating_sub(read);
        }
        read > 0 && self.screen == Screen::Health
    }

    /// True if the window shows `library`. A reply of the panel for another library is
    /// stale: book IDs belong to one library.
    fn shows_library(&self, library: &LibraryId) -> bool {
        self.library.current.as_ref() == Some(library)
    }

    /// A new load of the findings of the check that shows. Every earlier load is stale.
    pub fn findings_request(&mut self) -> Option<FindingsRequest> {
        let library = self.library.current.clone()?;
        Some(FindingsRequest {
            library,
            check: self.health.shown_check(),
            seq: self.health.findings_asked.ask(),
        })
    }

    /// Takes the reply of [`actions::load_findings`] to `asked`. True if the findings show:
    /// `asked` is the last load, of the library and the check that show. Else the late
    /// findings of a large library would fill the panel of the next library, and the
    /// buttons of a finding would act on the book with the same ID there.
    pub fn apply_findings(&mut self, asked: &FindingsRequest, findings: Findings) -> bool {
        if !self.health.findings_asked.is_latest(asked.seq)
            || !self.shows_library(&asked.library)
            || self.health.shown_check() != asked.check
        {
            return false;
        }
        self.health.findings = Some(findings);
        true
    }

    /// Takes the reply of [`actions::load_merge_plan`] to `asked`. True if the sheet still
    /// keeps the book of `asked`, in the library of `asked`.
    pub fn apply_merge_plan(&mut self, asked: &MergePlanRequest, plan: MergePlan) -> bool {
        if !self.shows_library(&asked.library) {
            return false;
        }
        if let Some(HealthSheet::Merge(sheet)) = &mut self.health.sheet
            && sheet.keep == asked.keep
        {
            sheet.plan = Some(plan);
            return true;
        }
        false
    }

    /// Takes the reply of [`actions::load_fix_preview`] to `asked`. True if the sheet still
    /// shows the fix of `asked`, in the library of `asked`.
    pub fn apply_fix_preview(&mut self, asked: &FixPreviewRequest, preview: FixPreview) -> bool {
        if !self.shows_library(&asked.library) {
            return false;
        }
        if let Some(HealthSheet::Fix(sheet)) = &mut self.health.sheet
            && sheet.request == asked.request
        {
            sheet.preview = Some(preview);
            sheet.unticked.clear();
            return true;
        }
        false
    }

    pub fn not_duplicates_request(&self, index: usize) -> Option<NotDuplicatesRequest> {
        let library = self.library.current.clone()?;
        let group = self.health.group(index)?;
        Some(NotDuplicatesRequest {
            library,
            books: group.books.iter().map(|b| b.row.id).collect(),
        })
    }

    /// Takes the reply of [`actions::mark_not_duplicates`]: the toast says so. The front
    /// end then offers its Undo ([`HealthState::offer_undo`]).
    pub fn apply_marked_not_duplicates(&mut self) {
        self.notices
            .info(ryn_text::text!("health-rules-marked-not-duplicates"));
    }

    /// True if the toast offers the Undo of "Not duplicates": the toast `message` offered
    /// it, and it still shows.
    pub fn health_undo_offered(&self, message: u64) -> bool {
        self.health
            .undo
            .as_ref()
            .is_some_and(|pending| pending.message == message)
            && self.notices.message.is_some()
    }

    /// The label of the button under the findings of `check` that opens or closes its
    /// ignored findings: "Show 2 ignored" or "Hide ignored". `None` while the findings
    /// load, and for a check without ignored findings.
    pub fn ignored_toggle(&self, check: Check) -> Option<String> {
        let findings = self.health.findings_of(check)?;
        if findings.ignored_findings.is_empty() {
            return None;
        }
        Some(if self.health.show_ignored {
            ryn_text::text!("health-rules-hide-ignored").to_owned()
        } else {
            ryn_text::text!(
                "health-rules-show-ignored",
                shown = crate::state::grouped(u64::from(findings.ignored))
            )
        })
    }

    /// The ignored findings of `check` that show under "Show N ignored": none while the
    /// list is closed.
    pub fn shown_ignored(&self, check: Check) -> &[ryn_api::health::Finding] {
        match self.health.findings_of(check) {
            Some(findings) if self.health.show_ignored => findings.ignored_findings.as_slice(),
            _ => &[],
        }
    }

    pub fn merge_plan_request(&self) -> Option<MergePlanRequest> {
        let library = self.library.current.clone()?;
        let Some(HealthSheet::Merge(sheet)) = &self.health.sheet else {
            return None;
        };
        Some(MergePlanRequest {
            library,
            keep: sheet.keep,
            others: sheet.others(),
        })
    }

    /// The request of "Combine". `None` while a merge or a fix runs.
    pub fn duplicate_merge_request(&mut self) -> Option<DuplicateMergeRequest> {
        let library = self.library.current.clone()?;
        let Some(HealthSheet::Merge(sheet)) = &self.health.sheet else {
            return None;
        };
        if self.health.sending {
            return None;
        }
        self.health.sending = true;
        Some(DuplicateMergeRequest {
            library,
            merge: sheet.merge(),
            title: sheet.group.books[0].row.title.clone(),
        })
    }

    /// Takes the error of [`actions::apply_merge`] or [`actions::apply_fix`] in `asked`: the
    /// toast gives it, and the sheet stays, so that the user can try again.
    pub fn apply_change_failed(&mut self, asked: &LibraryId, error: ApiError) {
        if self.shows_library(asked) {
            self.health.sending = false;
        }
        self.notices.error(error.message);
    }

    /// Takes the reply of [`actions::apply_merge`] in `asked`: the sheet closes, and the
    /// toast names the book. After a switch of the library, the sheet of the library that
    /// shows stays.
    pub fn apply_duplicates_merged(&mut self, asked: &LibraryId, title: &str) -> HealthChanged {
        if self.shows_library(asked) {
            self.health.sending = false;
            self.health.sheet = None;
        }
        self.notices
            .info(ryn_text::text!("health-rules-merged", title = title));
        HealthChanged {
            load_health: true,
            refresh: true,
        }
    }

    pub fn fix_preview_request(&self) -> Option<FixPreviewRequest> {
        let library = self.library.current.clone()?;
        let Some(HealthSheet::Fix(sheet)) = &self.health.sheet else {
            return None;
        };
        Some(FixPreviewRequest {
            library,
            request: sheet.request.clone(),
        })
    }

    /// The request of "Save" of the shown fix: the ticked changes. `None` while the
    /// preview loads, and while a merge or a fix runs.
    pub fn apply_fix_request(&mut self) -> Option<ApplyFixRequest> {
        let library = self.library.current.clone()?;
        let Some(HealthSheet::Fix(sheet)) = &self.health.sheet else {
            return None;
        };
        sheet.preview.as_ref()?;
        if self.health.sending {
            return None;
        }
        self.health.sending = true;
        Some(ApplyFixRequest {
            library,
            changes: sheet.ticked(),
        })
    }

    /// Takes the reply of [`actions::apply_fix`] in `asked`: the sheet closes, and the
    /// toast counts the changes. After a switch of the library, the sheet of the library
    /// that shows stays.
    pub fn apply_fixed(&mut self, asked: &LibraryId, count: usize) -> HealthChanged {
        if self.shows_library(asked) {
            self.health.sending = false;
            self.health.sheet = None;
        }
        self.notices
            .info(ryn_text::text!("health-rules-saved-changes", count = count));
        HealthChanged {
            load_health: true,
            refresh: true,
        }
    }

    /// No source had a taller cover: the toast says so.
    pub fn apply_no_taller_cover(&mut self) {
        self.notices.info(no_taller_cover());
    }

    /// Takes the reply of [`actions::fetch_taller_cover`] for a book of `asked`. Stale if
    /// the window shows another library now: the book number names another book there.
    pub fn apply_taller_cover(
        &mut self,
        asked: &LibraryId,
        image: Option<CoverImage>,
    ) -> TallerCover {
        if self.library.current.as_ref() != Some(asked) {
            return TallerCover::Stale;
        }
        match image {
            Some(image) => {
                let from = taller_cover_source(&image);
                TallerCover::Edit { image, from }
            }
            None => {
                self.apply_no_taller_cover();
                TallerCover::LoadHealth
            }
        }
    }

    /// Takes the reply of [`actions::open_edit_for`] for a book of `asked`. True if Edit
    /// details opens: the user did not leave the panel, switch the library, or open another
    /// sheet meanwhile. `edit_open` is true while Edit details shows.
    pub fn apply_edit_for(&self, asked: &LibraryId, edit_open: bool) -> bool {
        self.screen == Screen::Health && !edit_open && self.library.current.as_ref() == Some(asked)
    }

    /// The head of the findings of `check`.
    pub fn findings_head(&self, check: Check) -> FindingsHead {
        let shown = self.health.findings_of(check);
        let subtitle = match shown {
            Some(f) => findings_line(check, f, self.health.unchecked()),
            None => check.description().to_owned(),
        };
        let actions = self.is_admin() && shown.is_some_and(|f| f.total > 0);
        let fix_all = match (fix_all_label(check), FixRequest::of(check, None)) {
            (Some(label), Some(request)) if actions => Some((label, request)),
            _ => None,
        };
        FindingsHead {
            subtitle,
            fix_all,
            bulk: actions,
        }
    }

    /// Takes the reply of [`actions::apply_add_review`]: the toast says what came in. The
    /// first file that failed is the error.
    pub fn apply_add_review(&mut self, report: &AddReport) -> AddReviewApplied {
        let joined = report.added_to.len();
        let added = report.added.len();
        let message = match (added, joined) {
            (0, 0) => None,
            (books, 0) => Some(ryn_text::text!("health-rules-added-books", books = books)),
            (0, files) => Some(ryn_text::text!("health-rules-added-files", files = files)),
            (books, files) => Some(ryn_text::text!(
                "health-rules-added-books-and-files",
                books = books,
                files = files
            )),
        };
        let clear_search = !report.added.is_empty();
        if let Some(message) = message {
            if !clear_search {
                self.notices.info(message);
            } else {
                self.library.extras.search_open = false;
                self.show_added(report.added.clone(), message);
            }
        }
        if let Some((path, reason)) = report.failed.first() {
            let name = path.file_name().map_or_else(
                || path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            );
            self.notices.error(ryn_text::text!(
                "import-failed",
                name = name,
                reason = reason.as_str()
            ));
        }
        AddReviewApplied {
            clear_search,
            refresh: true,
        }
    }
}

/// The name of the source of a taller cover, for the note of Edit details.
pub fn taller_cover_source(image: &CoverImage) -> Option<String> {
    match &image.origin {
        CoverOrigin::Fetched(id) => Some(ryn_api::edit_form::identifier_label(id)),
        _ => None,
    }
}

/// True if the review of "Add books" adds nothing.
pub fn only_skips(choices: &[AddChoice]) -> bool {
    choices.iter().all(|c| c.action == AddAction::Skip)
}

pub fn check_groups() -> Vec<(CheckGroup, Vec<Check>)> {
    let mut groups: Vec<(CheckGroup, Vec<Check>)> = Vec::new();
    for check in Check::ALL {
        match groups.last_mut() {
            Some((group, checks)) if *group == check.group() => checks.push(check),
            _ => groups.push((check.group(), vec![check])),
        }
    }
    groups
}

/// The facts of a book of a duplicate group (`.facts`).
pub fn book_facts(book: &DuplicateBook) -> Vec<(&'static str, String)> {
    let row = &book.row;
    let formats = ryn_text::join_list(row.formats.iter().map(Format::to_string));
    let status = match (row.status, row.percent_read) {
        (Some(ryn_api::ReadingStatus::CurrentlyReading), Some(p)) if p > 0.0 => {
            ryn_text::text!("health-rules-reading-percent", percent = p.round() as u32)
        }
        (Some(status), _) => status.label().to_owned(),
        (None, _) => "—".to_owned(),
    };
    let shelves = if row.shelves.is_empty() {
        "—".to_owned()
    } else {
        ryn_text::join_list(&row.shelves)
    };
    vec![
        (
            ryn_text::text!("health-rules-formats"),
            if formats.is_empty() {
                "—".to_owned()
            } else {
                formats
            },
        ),
        (
            ryn_text::text!("health-rules-size"),
            crate::book::size_text(book.size),
        ),
        (
            ryn_text::text!("health-rules-added"),
            day_month_year(row.date_added),
        ),
        (ryn_text::text!("health-rules-status"), status),
        (
            ryn_text::text!("health-rules-highlights"),
            row.highlights.to_string(),
        ),
        (ryn_text::text!("health-rules-shelves"), shelves),
    ]
}

pub fn duplicates_intro(health: &LibraryHealth) -> String {
    match health.duplicate_count {
        0 => ryn_text::text!("health-rules-no-books-look-like-same").to_owned(),
        n if (n as usize) > health.duplicates.len() => ryn_text::text!(
            "health-rules-duplicates-first",
            shown = health.duplicates.len(),
            total = crate::state::grouped(u64::from(n))
        ),
        _ => ryn_text::text!("health-rules-these-books-look-like-same").to_owned(),
    }
}

/// The line under the name of a check once its findings loaded. `unchecked` is the number
/// of files that are not read yet ([`LibraryHealth::unchecked`]): while it is more than 0, a
/// check that reads the files ([`Check::reads_files`]) with no finding says "Nothing found
/// in the files read so far." instead of "Nothing to fix.". A check that reads no files, for
/// example Did not convert, says "Nothing to fix.". The line counts the ignored findings,
/// then the books that a search for a taller cover settled.
pub fn findings_line(check: Check, findings: &Findings, unchecked: u32) -> String {
    let count = |n: u32| crate::state::grouped(u64::from(n));
    let mut line = match (findings.total, check) {
        (0, check) if check.reads_files() && unchecked > 0 => {
            ryn_text::text!("health-rules-nothing-found-so-far").to_owned()
        }
        (0, _) => ryn_text::text!("health-rules-nothing-to-fix").to_owned(),
        (n, Check::MissingDetails) => {
            ryn_text::text!("health-rules-books-no-value", count = n, shown = count(n))
        }
        (n, _) => ryn_text::text!("health-rules-findings", count = n, shown = count(n)),
    };
    // Each sentence after the first follows the separator of the language: a space in
    // English, none in Japanese.
    let mut add = |sentence: String| {
        line.push_str(ryn_text::sentence_separator());
        line.push_str(&sentence);
    };
    if findings.ignored > 0 {
        add(ryn_text::text!(
            "health-rules-ignored",
            shown = count(findings.ignored)
        ));
    }
    if findings.settled > 0 {
        add(ryn_text::text!(
            "health-rules-no-taller-covers",
            count = findings.settled,
            shown = count(findings.settled)
        ));
    }
    if (findings.findings.len() as u32) < findings.total {
        add(ryn_text::text!(
            "health-rules-first-show",
            shown = count(findings.findings.len() as u32)
        ));
    }
    line
}

pub fn no_taller_cover() -> &'static str {
    ryn_text::text!("health-rules-no-taller-cover-open-library")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditFrom {
    Plain,
    FetchMetadata,
    FetchCover,
}

pub fn finding_edits(check: Check) -> Vec<(EditFrom, &'static str)> {
    if check.fix() != Some(CheckFix::EditDetails) {
        return Vec::new();
    }
    let mut edits = match check {
        Check::MissingDetails => vec![(
            EditFrom::FetchMetadata,
            ryn_text::text!("health-rules-fetch-metadata"),
        )],
        Check::SmallCover => vec![(
            EditFrom::FetchCover,
            ryn_text::text!("health-rules-fetch-a-cover"),
        )],
        _ => Vec::new(),
    };
    edits.push((
        EditFrom::Plain,
        ryn_text::text!("health-rules-edit-details"),
    ));
    edits
}

pub fn fix_all_label(check: Check) -> Option<&'static str> {
    match check.fix()? {
        CheckFix::FixCase => Some(ryn_text::text!("health-rules-fix-case")),
        CheckFix::MoveToSeries => Some(ryn_text::text!("health-rules-move-to-series")),
        CheckFix::OneName | CheckFix::EditDetails => None,
    }
}

pub fn fix_heading(request: &FixRequest) -> (&'static str, &'static str) {
    match request {
        FixRequest::Case { .. } => (
            ryn_text::text!("health-rules-fix-case-2"),
            ryn_text::text!("health-rules-each-title-author-capitals-lower"),
        ),
        FixRequest::OneName { .. } => (
            ryn_text::text!("health-rules-use-one-name"),
            ryn_text::text!("health-rules-these-are-two-spellings-one"),
        ),
        FixRequest::MoveToSeries { .. } => (
            ryn_text::text!("health-rules-move-to-series-2"),
            ryn_text::text!("health-rules-series-information-moves-from-title"),
        ),
    }
}

pub fn change_kind(request: &FixRequest, change: &FixChange) -> String {
    match request {
        FixRequest::OneName { .. } => change.title.clone(),
        _ => change.field.label().to_owned(),
    }
}

pub fn save_label(count: usize) -> String {
    match count {
        0 => ryn_text::text!("health-rules-save").to_owned(),
        n => ryn_text::text!("health-rules-save-changes", count = n),
    }
}

impl FixSheet {
    pub fn new(request: FixRequest) -> FixSheet {
        FixSheet {
            request,
            preview: None,
            unticked: BTreeSet::new(),
        }
    }

    pub fn ticked(&self) -> Vec<FixChange> {
        self.preview
            .as_ref()
            .map(|p| {
                p.changes
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !self.unticked.contains(i))
                    .map(|(_, c)| c.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn count(&self) -> usize {
        self.preview.as_ref().map_or(0, |p| p.changes.len())
    }

    pub fn toggle(&mut self, index: usize) {
        if !self.unticked.remove(&index) {
            self.unticked.insert(index);
        }
    }
}

impl MergeSheet {
    pub fn new(group: DuplicateGroup) -> MergeSheet {
        let keep = group.books[0].row.id;
        MergeSheet {
            group,
            keep,
            plan: None,
            files: Vec::new(),
        }
    }

    pub fn others(&self) -> Vec<BookId> {
        self.group
            .books
            .iter()
            .map(|b| b.row.id)
            .filter(|b| *b != self.keep)
            .collect()
    }

    pub fn chosen(&self, format: Format) -> Option<BookId> {
        self.files
            .iter()
            .find(|(f, _)| *f == format)
            .map(|(_, b)| *b)
            .or_else(|| {
                let plan = self.plan.as_ref()?;
                let files = &plan.formats.iter().find(|f| f.format == format)?.files;
                files.first().map(|f| f.book)
            })
    }

    pub fn choose(&mut self, format: Format, book: BookId) {
        self.files.retain(|(f, _)| *f != format);
        self.files.push((format, book));
    }

    pub fn merge(&self) -> BookMerge {
        BookMerge {
            keep: self.keep,
            others: self.others(),
            files: self.files.clone(),
        }
    }

    pub fn title(&self) -> String {
        ryn_text::text!("health-rules-merge-title", count = self.group.books.len())
    }

    pub fn line(&self) -> String {
        let title = &self.group.books[0].row.title;
        ryn_text::text!(
            "health-rules-merge-line",
            title = title.as_str(),
            strength = self.group.strength.label(),
            others = self.group.books.len() - 1
        )
    }
}

pub fn keep_facts(book: &DuplicateBook) -> Vec<(&'static str, String)> {
    book_facts(book)
        .into_iter()
        .filter(|(label, _)| {
            [
                ryn_text::text!("health-rules-formats"),
                ryn_text::text!("health-rules-added"),
                ryn_text::text!("health-rules-highlights"),
            ]
            .contains(label)
        })
        .collect()
}

pub fn plan_rows(plan: &MergePlan) -> Vec<(&'static str, String)> {
    let mut rows = Vec::new();
    if !plan.shelves.is_empty() {
        rows.push((
            ryn_text::text!("health-rules-shelves"),
            ryn_text::join_list(&plan.shelves),
        ));
    }
    if plan.reads > 0 {
        rows.push((
            ryn_text::text!("health-rules-reads"),
            ryn_text::text!("health-rules-reads-count", count = plan.reads),
        ));
    }
    if plan.highlights > 0 {
        rows.push((
            ryn_text::text!("health-rules-highlights"),
            ryn_text::text!("health-rules-highlights-count", count = plan.highlights),
        ));
    }
    if !plan.identifiers.is_empty() {
        let names: Vec<String> = plan
            .identifiers
            .iter()
            .map(|s| identifier_name(s))
            .collect();
        rows.push((
            ryn_text::text!("health-rules-identifiers"),
            ryn_text::join_list(&names),
        ));
    }
    if !plan.reading.is_empty() {
        let kinds = plan.reading.iter().copied().map(reading_data_label);
        rows.push((
            ryn_text::text!("health-rules-reading-data"),
            ryn_text::join_list(kinds),
        ));
    }
    rows
}

fn reading_data_label(kind: ReadingData) -> &'static str {
    match kind {
        ReadingData::Status => ryn_text::text!("health-rules-data-status"),
        ReadingData::Progress => ryn_text::text!("health-rules-data-progress"),
        ReadingData::Rating => ryn_text::text!("health-rules-data-rating"),
        ReadingData::Review => ryn_text::text!("health-rules-data-review"),
        ReadingData::Bookmarks => ryn_text::text!("health-rules-data-bookmarks"),
        ReadingData::TimeRead => ryn_text::text!("health-rules-data-time-read"),
    }
}

fn identifier_name(scheme: &str) -> String {
    match scheme {
        "isbn" => "ISBN".to_owned(),
        "goodreads" => ryn_text::text!("health-rules-goodreads").to_owned(),
        "openlibrary" => ryn_text::text!("health-rules-open-library").to_owned(),
        "google" => ryn_text::text!("health-rules-google-books").to_owned(),
        other => other.to_owned(),
    }
}

pub fn file_line(size: u64, added: Option<ryn_api::Timestamp>) -> String {
    match added {
        Some(at) => ryn_text::text!(
            "health-rules-file-added",
            size = crate::book::size_text(size),
            date = day_month_year(at)
        ),
        None => crate::book::size_text(size),
    }
}

impl AddReview {
    pub fn new(matches: Vec<AddMatch>, added: usize, library: LibraryId, file: bool) -> AddReview {
        let actions = matches.iter().map(AddMatch::first_action).collect();
        AddReview {
            matches,
            actions,
            added,
            library,
            file,
        }
    }

    pub fn choices(&self) -> Vec<AddChoice> {
        self.matches
            .iter()
            .zip(&self.actions)
            .map(|(m, a)| AddChoice {
                path: m.path.clone(),
                action: *a,
            })
            .collect()
    }

    fn adds(&self) -> usize {
        self.actions
            .iter()
            .filter(|a| **a != AddAction::Skip)
            .count()
    }

    pub fn title(&self) -> String {
        ryn_text::text!("health-rules-review-title", count = self.matches.len())
    }

    pub fn line(&self) -> String {
        let each = if self.matches.len() == 1 {
            ryn_text::text!("health-rules-choose-what-do-file")
        } else {
            ryn_text::text!("health-rules-choose-what-do-each-these")
        };
        match self.added {
            0 => each.to_owned(),
            n => ryn_text::text!("health-rules-others-in", count = n, each = each),
        }
    }

    pub fn summary(&self) -> String {
        let adds = self.adds();
        ryn_text::text!(
            "health-rules-review-summary",
            adds = adds,
            skips = self.actions.len() - adds
        )
    }

    pub fn apply_label(&self) -> String {
        match self.adds() {
            0 => ryn_text::text!("health-rules-done").to_owned(),
            n => ryn_text::text!("health-rules-add-files", count = n),
        }
    }
}

/// The authors of a book of the panel and of its sheets: "Jane Austen, Ann Radcliffe".
pub fn authors_text(authors: &[String]) -> String {
    ryn_text::join_list(authors)
}

/// The title that a file of the review gives, in the title marks of the language
/// (`many-quoted-title`): "“Persuasion”", "„Persuasion“", "《Persuasion》".
pub fn match_title(m: &AddMatch) -> String {
    ryn_text::text!("many-quoted-title", title = m.title.as_str())
}

/// True if the title of a file of the review ends with a full-width closing mark of
/// Japanese or Chinese ("《Persuasion》", "「Persuasion」"). The mark sits at the left of its
/// cell, and the blank right half of the cell is the space before "· EPUB": the line adds
/// no gap after it.
pub fn match_title_ends_with_its_space(m: &AddMatch) -> bool {
    use ryn_text::line_break::{breaks_between_characters, may_not_start_line};
    match_title(m)
        .chars()
        .last()
        .is_some_and(|c| may_not_start_line(c) && breaks_between_characters(c))
}

/// The line after the title of a file of the review: "· EPUB · looks like a book you
/// have:".
pub fn match_format(m: &AddMatch) -> String {
    ryn_text::text!("health-rules-match-format", format = m.format.to_string())
}

/// The authors of the book that a file of the review matches: "by Jane Austen".
pub fn match_authors(m: &AddMatch) -> String {
    ryn_text::text!(
        "health-rules-match-authors",
        authors = authors_text(&m.book.authors)
    )
}

pub fn match_line(m: &AddMatch) -> String {
    let formats = ryn_text::join_list(m.book.formats.iter().map(Format::to_string));
    ryn_text::text!(
        "health-rules-match-line",
        formats = formats,
        date = day_month_year(m.book.date_added)
    )
}

/// The choices of a file, in the order of the board: "Add to that book" only if the book
/// has no file of the format.
pub fn add_actions(m: &AddMatch) -> Vec<(AddAction, &'static str)> {
    let mut actions = Vec::new();
    if m.can_add_to {
        actions.push((
            AddAction::AddTo { book: m.book.id },
            ryn_text::text!("health-rules-add-to-that-book"),
        ));
    }
    actions.push((
        AddAction::NewBook,
        ryn_text::text!("health-rules-add-as-new-book"),
    ));
    actions.push((AddAction::Skip, ryn_text::text!("health-rules-skip")));
    actions
}

pub fn add_note(m: &AddMatch) -> Option<String> {
    (!m.can_add_to).then(|| ryn_text::text!("health-rules-add-note", format = m.format.to_string()))
}

pub fn field_label(field: DetailField) -> &'static str {
    field.label()
}

pub fn toggle_field(fields: &[DetailField], field: DetailField) -> Vec<DetailField> {
    let mut out: Vec<DetailField> = fields.iter().copied().filter(|f| *f != field).collect();
    if out.len() == fields.len() {
        out.push(field);
    }
    out.sort();
    out
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mod_actions_tests.rs"]
mod actions_tests;
#[cfg(test)]
#[path = "mod_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "mod_stale_reply_tests.rs"]
mod stale_reply_tests;

#[cfg(test)]
#[path = "mod_chosen_spelling_tests.rs"]
mod chosen_spelling_tests;
#[cfg(test)]
#[path = "mod_fetch_cover_after_switch_tests.rs"]
mod fetch_cover_after_switch_tests;
#[cfg(test)]
#[path = "mod_findings_after_switch_tests.rs"]
mod findings_after_switch_tests;
#[cfg(test)]
#[path = "mod_ignored_tests.rs"]
mod ignored_tests;
