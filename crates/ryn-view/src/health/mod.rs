pub mod actions;
pub mod fetch;
mod fields;
mod panel;

pub use fields::{FieldsSaved, SaveFieldsRequest};
pub use panel::{AddReviewStep, fix_label, spelling_count};

use std::collections::BTreeSet;
use std::mem::take;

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
    pub sending: bool,
    pub checking_files: bool,
    pub review: Option<AddReview>,
    pub waiting_reviews: Vec<AddReview>,
    pub asked: Asks,
    pub(crate) findings_asked: Asks,
    pub show_ignored: bool,
    fields_save: Option<fields::FieldsSave>,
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
    pub files: Vec<(Format, BookId)>,
    pub progress: Option<BookId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FixSheet {
    pub request: FixRequest,
    pub preview: Option<FixPreview>,
    pub unticked: BTreeSet<usize>,
}

impl FixSheet {
    /// Without the choices of the user in the sheet.
    fn target(&self) -> FixRequest {
        match self.request {
            FixRequest::OneName { book, .. } => FixRequest::OneName { book, keep: None },
            ref request => request.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AddReview {
    pub matches: Vec<AddMatch>,
    pub actions: Vec<AddAction>,
    pub added: usize,
    /// The library of the add, which can differ from the library that the window shows. The book
    /// IDs of the matches belong to it.
    pub library: LibraryId,
    /// The review is for the file that a reader shows. It ends when the reader closes, because the
    /// file goes.
    pub file: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HealthRequest {
    pub library: LibraryId,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FindingsRequest {
    pub library: LibraryId,
    pub check: Check,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NotDuplicatesRequest {
    pub library: LibraryId,
    pub books: Vec<BookId>,
}

impl NotDuplicatesRequest {
    pub fn sorted_books(&self) -> BTreeSet<BookId> {
        self.books.iter().copied().collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MergePlanRequest {
    pub library: LibraryId,
    pub keep: BookId,
    pub others: Vec<BookId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DuplicateMergeRequest {
    pub library: LibraryId,
    pub merge: BookMerge,
    pub title: String,
}

impl DuplicateMergeRequest {
    /// Also if the user chose another one to keep.
    pub fn books(&self) -> BTreeSet<BookId> {
        let others = self.merge.others.iter().copied();
        others.chain([self.merge.keep]).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FixPreviewRequest {
    pub library: LibraryId,
    pub request: FixRequest,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ApplyFixRequest {
    pub library: LibraryId,
    pub target: FixRequest,
    pub changes: Vec<FixChange>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HealthChanged {
    pub load_health: bool,
    pub refresh: bool,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddReviewApplied {
    pub clear_search: bool,
    pub refresh: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TallerCover {
    Edit {
        image: CoverImage,
        from: Option<String>,
    },
    LoadHealth,
    Stale,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FindingsHead {
    pub subtitle: String,
    pub fix_all: Option<(&'static str, FixRequest)>,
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

    pub fn clear(&mut self) {
        let tab = self.tab;
        let (mut asked, mut findings_asked) = (self.asked, self.findings_asked);
        asked.end_all();
        findings_asked.end_all();
        let fields_save = self.fields_save.take();
        let (review, waiting_reviews) = (self.review.take(), take(&mut self.waiting_reviews));
        *self = HealthState::default();
        self.review = review;
        self.waiting_reviews = waiting_reviews;
        self.tab = tab;
        self.fields_save = fields_save;
        self.asked = asked;
        self.findings_asked = findings_asked;
    }

    pub fn group(&self, index: usize) -> Option<DuplicateGroup> {
        self.health
            .as_ref()
            .and_then(|h| h.duplicates.get(index))
            // A paired server can give a group with fewer than 2 books. It has nothing to merge.
            .filter(|group| group.books.len() >= 2)
            .cloned()
    }

    pub fn select_check(&mut self, check: Check) -> bool {
        if self.shown_check() == check {
            return false;
        }
        self.check = Some(check);
        self.findings = None;
        self.show_ignored = false;
        true
    }

    pub fn toggle_ignored(&mut self) {
        self.show_ignored = !self.show_ignored;
    }

    pub fn open_duplicate_merge(&mut self, index: usize) -> bool {
        let Some(group) = self.group(index) else {
            return false;
        };
        self.sheet = Some(HealthSheet::Merge(MergeSheet::new(group)));
        true
    }

    pub fn open_fix(&mut self, request: FixRequest) {
        self.sheet = Some(HealthSheet::Fix(FixSheet::new(request)));
    }

    pub fn choose_keep(&mut self, book: BookId) -> bool {
        if let Some(HealthSheet::Merge(sheet)) = &mut self.sheet
            && sheet.keep != book
        {
            sheet.keep = book;
            sheet.plan = None;
            sheet.files.clear();
            sheet.progress = None;
            return true;
        }
        false
    }

    pub fn choose_merge_progress(&mut self, book: BookId) -> bool {
        if let Some(HealthSheet::Merge(sheet)) = &mut self.sheet {
            sheet.progress = Some(book);
            return true;
        }
        false
    }

    pub fn choose_merge_file(&mut self, format: Format, book: BookId) -> bool {
        if let Some(HealthSheet::Merge(sheet)) = &mut self.sheet {
            sheet.choose(format, book);
            return true;
        }
        false
    }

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

    pub fn toggle_fix_change(&mut self, index: usize) -> bool {
        if let Some(HealthSheet::Fix(sheet)) = &mut self.sheet {
            sheet.toggle(index);
            return true;
        }
        false
    }

    pub fn begin_check_files(&mut self) {
        self.checking_files = true;
    }

    pub fn findings_of(&self, check: Check) -> Option<&Findings> {
        self.findings.as_ref().filter(|f| f.check == check)
    }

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

    pub(crate) fn end_review(&mut self) -> Option<AddReview> {
        let ended = self.review.take();
        if !self.waiting_reviews.is_empty() {
            self.review = Some(self.waiting_reviews.remove(0));
        }
        ended
    }

    pub fn end_file_reviews(&mut self) {
        self.waiting_reviews.retain(|r| !r.file);
        if self.review.as_ref().is_some_and(|r| r.file) {
            self.end_review();
        }
    }

    pub(crate) fn end_reviews_of(&mut self, gone: impl Fn(&LibraryId) -> bool) {
        self.waiting_reviews.retain(|r| !gone(&r.library));
        if self.review.as_ref().is_some_and(|r| gone(&r.library)) {
            self.end_review();
        }
    }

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

    /// True if the files must be read. They are read only while the panel shows: a large library
    /// takes minutes the first time.
    pub fn apply_health(&mut self, asked: &HealthRequest, health: LibraryHealth) -> Option<bool> {
        if !self.health.asked.is_latest(asked.seq)
            || self.library.current.as_ref() != Some(&asked.library)
            || self.saves_health_fields()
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

    pub fn apply_check_files_failed(&mut self, asked: &LibraryId, error: ApiError) {
        if self.shows_library(asked) {
            self.health.checking_files = false;
        }
        self.notices.failure(error, |reason| {
            ryn_text::text!("health-files-not-checked", reason = reason)
        });
    }

    /// A reply for another library is stale: book IDs belong to one library, so its buttons would
    /// act on other books.
    fn shows_library(&self, library: &LibraryId) -> bool {
        self.library.current.as_ref() == Some(library)
    }

    pub fn findings_request(&mut self) -> Option<FindingsRequest> {
        let library = self.library.current.clone()?;
        Some(FindingsRequest {
            library,
            check: self.health.shown_check(),
            seq: self.health.findings_asked.ask(),
        })
    }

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

    pub fn apply_marked_not_duplicates(&mut self) {
        self.notices
            .info(ryn_text::text!("health-rules-marked-not-duplicates"));
    }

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

    pub fn apply_change_failed(&mut self, asked: &LibraryId, error: ApiError) {
        if self.shows_library(asked) {
            self.health.sending = false;
        }
        self.notices.error(error.message);
    }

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
            target: sheet.target(),
            changes: sheet.ticked(),
        })
    }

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

    pub fn apply_no_taller_cover(&mut self) {
        self.notices.info(no_taller_cover());
    }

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

    pub fn apply_edit_for(&self, asked: &LibraryId, edit_open: bool) -> bool {
        self.screen == Screen::Health && !edit_open && self.library.current.as_ref() == Some(asked)
    }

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

    pub fn add_review_line(&self, review: &AddReview) -> String {
        let other = Some(&review.library).filter(|library| self.is_other_library(library));
        let name = other.and_then(|library| self.name_of_library(library));
        let library = name.map(|name| {
            ryn_text::text!(
                "health-rules-review-library",
                count = review.matches.len(),
                library = name
            )
        });
        ryn_text::join_sentences(library.into_iter().chain([review.line()]))
    }

    pub fn apply_add_review(
        &mut self,
        report: &AddReport,
        library: &LibraryId,
    ) -> AddReviewApplied {
        let elsewhere = !self.shows_library(library);
        let name = self.name_of_library(library).filter(|_| elsewhere);
        let message = add_review_message(report, name.as_deref());
        let failed = report.added.is_empty() && !report.failed.is_empty();
        let clear_search = !elsewhere && !report.added.is_empty();
        if failed {
            self.notices.error(message);
        } else if clear_search {
            self.library.extras.search_open = false;
            self.show_added(report.added.clone(), message);
        } else if !message.is_empty() {
            self.notices.info(message);
        }
        AddReviewApplied {
            clear_search,
            refresh: true,
        }
    }
}

fn add_review_message(report: &AddReport, library: Option<&str>) -> String {
    let (books, files) = (report.added.len(), report.added_to.len());
    let came_in = match (books, files, library) {
        (0, 0, _) => Vec::new(),
        (_, 0, None) => vec![ryn_text::text!("health-rules-added-books", books = books)],
        (0, _, None) => vec![ryn_text::text!("health-rules-added-files", files = files)],
        (_, _, None) => vec![ryn_text::text!(
            "health-rules-added-books-and-files",
            books = books,
            files = files
        )],
        (0, _, Some(library)) => vec![ryn_text::text!(
            "health-rules-added-files-to",
            files = files,
            library = library
        )],
        (_, _, Some(library)) => {
            let to = ryn_text::text!("import-added-to", count = books, library = library);
            let joined =
                (files > 0).then(|| ryn_text::text!("health-rules-added-files", files = files));
            std::iter::once(to).chain(joined).collect()
        }
    };
    let not_added = crate::import::not_added_sentences(report);
    ryn_text::join_sentences(came_in.into_iter().chain(not_added))
}

pub fn taller_cover_source(image: &CoverImage) -> Option<String> {
    match &image.origin {
        CoverOrigin::Fetched(id) => Some(ryn_api::edit_form::identifier_label(id)),
        _ => None,
    }
}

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
            progress: None,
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

    /// None if the sheet has no choice of the progress.
    pub fn chosen_progress(&self) -> Option<BookId> {
        let choice = self.plan.as_ref()?.progress.as_ref()?;
        Some(self.progress.unwrap_or(choice.likely))
    }

    pub fn merge(&self) -> BookMerge {
        BookMerge {
            keep: self.keep,
            others: self.others(),
            files: self.files.clone(),
            progress: self.chosen_progress(),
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

pub fn plan_rows(plan: &MergePlan, progress: Option<BookId>) -> Vec<(&'static str, String)> {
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
    let own_progress_stays = progress == Some(plan.keep);
    let gets = |kind: &ReadingData| !(own_progress_stays && *kind == ReadingData::Progress);
    let mut kinds = plan.reading.iter().copied().filter(gets).peekable();
    if kinds.peek().is_some() {
        let kinds = kinds.map(reading_data_label);
        rows.push((
            ryn_text::text!("health-rules-reading-data"),
            ryn_text::join_list(kinds),
        ));
    }
    rows
}

pub fn stay_line(plan: &MergePlan, progress: Option<BookId>) -> &'static str {
    if progress.is_some_and(|book| book != plan.keep) {
        ryn_text::text!("health-rules-status-rating-review-kept")
    } else {
        ryn_text::text!("health-screen-status-progress-rating-review-kept")
    }
}

pub fn progress_name(percent: f32) -> String {
    let percent = crate::format::whole_percent(Some(percent));
    ryn_text::text!("health-rules-progress-of-a-book", percent = percent)
}

pub fn progress_line(own: f32) -> String {
    let percent = crate::format::whole_percent(Some(own));
    ryn_text::text!("health-rules-choose-progress", percent = percent)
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

pub fn authors_text(authors: &[String]) -> String {
    ryn_text::join_list(authors)
}

pub fn match_title(m: &AddMatch) -> String {
    ryn_text::text!("many-quoted-title", title = m.title.as_str())
}

/// A full-width closing mark ("》", "」") sits at the left of its cell. The blank right half of the
/// cell is the space before "· EPUB", so the line adds no gap.
pub fn match_title_ends_with_its_space(m: &AddMatch) -> bool {
    use ryn_text::line_break::{breaks_between_characters, may_not_start_line};
    match_title(m)
        .chars()
        .last()
        .is_some_and(|c| may_not_start_line(c) && breaks_between_characters(c))
}

pub fn match_format(m: &AddMatch) -> String {
    ryn_text::text!("health-rules-match-format", format = m.format.to_string())
}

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
#[path = "mod_add_review_after_switch_tests.rs"]
mod add_review_after_switch_tests;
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
