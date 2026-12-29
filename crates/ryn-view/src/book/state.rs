use ryn_api::{
    Annotation, BookDetail, BookId, DeviceFile, FacetKind, HighlightChange, HighlightColor,
    LibraryId, SendReport, WaitingNote,
};

use std::collections::HashMap;

use crate::asks::Asks;
use crate::state::{BookTab, NotebookView, Screen, ViewState, device_label};

#[derive(Debug, Clone, Default)]
pub struct BookState {
    pub selected: Option<BookId>,
    /// The book of a menu in the library or on the page of a series: the actions of the menu act on
    /// it.
    pub picked: Option<BookId>,
    pub detail: Option<BookDetail>,
    pub book_tab: BookTab,
    pub editing_review: bool,
    pub confirm_remove: bool,
    pub confirm_audiobook_removal: bool,
    pub send_progress: Option<super::send_progress::SendProgressAsk>,
    pub confirm_device_removal: Option<DeviceFile>,
    pub confirm_send_again: Option<super::sync_first::DeviceCopy>,
    pub private_reading: bool,
    pub opens: crate::reader::open::ReaderOpens,
    pub device_files: (Option<BookId>, Vec<DeviceFile>),
    pub accessibility: Option<(AccessibilityRequest, ryn_api::BookAccessibility)>,
    pub page_starts: Option<(BookTarget, ryn_api::PageStarts)>,
    pub audiobook: (Option<BookId>, Option<ryn_api::AudiobookState>),
    pub audiobook_voice: Option<String>,
    pub voice_names: HashMap<String, String>,
    /// Oldest first. Only the last one can be in the toast that shows.
    pub pending_undos: Vec<PendingUndo>,
    pub highlights: Option<super::dialog::HighlightsDialog>,
    pub review: super::ReviewDraft,
    pub(crate) progress_given: Option<(Option<LibraryId>, BookId, String)>,
    pub(crate) details_asked: u64,
    pub(crate) detail_loads: HashMap<BookId, u64>,
    /// The first load that read the book after the last save of the review: an earlier load can
    /// hold the old review.
    pub(crate) review_fresh_from: u64,
    /// The first load that read the book after a change of its highlights: an earlier load can hold
    /// an old note.
    pub(crate) highlights_fresh_from: HashMap<BookId, u64>,
    pub detail_writes: crate::edit::writes::DetailWrites,
    /// When the load of `detail` began, in the time of `detail_writes`.
    pub(crate) detail_loaded: u64,
    pub(crate) details_read: HashMap<(LibraryId, BookId), u64>,
    pub(crate) reloads_asked: Asks,
    pub(crate) held_menu: Option<BookTarget>,
    pub(crate) unconfirmed: super::pending::UnconfirmedFields,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceNameRequest {
    pub voice: String,
    pub language: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UndoDelete {
    pub target: BookTarget,
    pub annotation: Annotation,
}

pub fn deleted_highlight_text(deleted: Option<&Annotation>) -> &'static str {
    if deleted.is_some_and(|annotation| annotation.note.is_some()) {
        ryn_text::text!("book-highlight-and-note-deleted")
    } else {
        ryn_text::text!("book-highlight-deleted")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PendingUndo {
    pub undo: UndoDelete,
    pub error: Option<String>,
    /// `None` while the Undo waits: it shows again after the later toast that took its place.
    pub message: Option<u64>,
    pub after_failure: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailLoaded {
    Ignored,
    BackToLibrary,
    Stored { highlights: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudiobookApplied {
    Ignored,
    Stored,
    Creating,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemovedFromDevice {
    pub device_contents: bool,
    pub device_files: Option<BookId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookTarget {
    pub library: LibraryId,
    pub book: BookId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailRequest {
    pub target: BookTarget,
    pub seq: u64,
    /// In the time of `BookState::detail_writes`.
    pub began: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessibilityRequest {
    pub target: BookTarget,
    pub epub_hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceFilesRequest {
    pub target: BookTarget,
    pub remote: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewSave {
    pub target: BookTarget,
    /// The number of the [`super::ReviewDraft`].
    pub draft: u64,
    /// The text that the library had. `None`: only an earlier save of the book knows it.
    pub saved: Option<String>,
    pub text: String,
    pub review: Option<String>,
    /// The waiting reviews that the field showed: the user wrote this text over them.
    pub over: Vec<WaitingNote>,
    /// Not empty: the user took back a text whose save can have reached the library, and this save
    /// gives the library its own review again. The user did not decide about these typed reviews. The
    /// save of that text can have taken them off the disk, so the quit writes them there again.
    pub beside: Vec<WaitingNote>,
}

impl ReviewSave {
    pub(crate) fn new(target: BookTarget, draft: u64, saved: Option<String>, text: String) -> Self {
        let review = (!text.trim().is_empty()).then(|| text.clone());
        Self {
            target,
            draft,
            saved,
            text,
            review,
            over: Vec::new(),
            beside: Vec::new(),
        }
    }
}

/// The front end does these in the order of the fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailFields {
    pub flush: bool,
    pub save: Option<ReviewSave>,
    pub review: Option<ReviewField>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewField {
    /// The same book: the caret stays where it was.
    Sync(String),
    Set(String),
}

/// It names only the changed field: the view can hold an older note or colour than the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteEdit {
    pub id: String,
    pub change: HighlightChange,
}

impl NoteEdit {
    pub fn note(id: String, text: String) -> Self {
        Self {
            id,
            change: HighlightChange::note(ryn_api::notebook::clean_note(Some(text))),
        }
    }

    pub fn color(id: String, color: HighlightColor) -> Self {
        Self {
            id,
            change: HighlightChange::color(color),
        }
    }
}

impl BookState {
    pub fn is_selected(&self, book: BookId) -> bool {
        self.selected == Some(book)
    }

    pub fn confirm_removal(&mut self) -> bool {
        if !self.confirm_remove {
            self.confirm_remove = true;
            return false;
        }
        self.confirm_remove = false;
        true
    }

    pub fn ask_removal(&mut self) {
        self.confirm_remove = true;
    }

    pub fn cancel_removal(&mut self) {
        self.confirm_remove = false;
    }

    pub fn ask_device_removal(&mut self, file: DeviceFile) {
        self.confirm_device_removal = Some(file);
    }

    pub(crate) fn close_alerts(&mut self) {
        self.confirm_remove = false;
        self.confirm_device_removal = None;
        self.confirm_send_again = None;
        self.send_progress = None;
        self.confirm_audiobook_removal = false;
        self.audiobook_voice = None;
    }

    pub fn cancel_device_removal(&mut self) {
        self.confirm_device_removal = None;
    }

    pub fn take_device_removal(&mut self) -> Option<DeviceFile> {
        self.confirm_device_removal.take()
    }

    fn ask_detail(&mut self, book: BookId) -> u64 {
        self.details_asked += 1;
        self.detail_loads.insert(book, self.details_asked);
        self.details_asked
    }

    pub fn detail_loads(&self, book: BookId) -> bool {
        self.detail_loads.contains_key(&book)
    }

    pub(crate) fn highlights_changed(&mut self, book: BookId) {
        self.highlights_fresh_from
            .insert(book, self.details_asked + 1);
    }

    fn highlights_current(&self, asked: &DetailRequest) -> bool {
        self.highlights_fresh_from
            .get(&asked.target.book)
            .is_none_or(|first| asked.seq >= *first)
    }

    fn detail_answered(&mut self, asked: &DetailRequest) -> bool {
        let book = asked.target.book;
        if self.detail_loads.get(&book) == Some(&asked.seq) {
            self.detail_loads.remove(&book);
            return true;
        }
        false
    }

    pub fn voice_name_request(&self, detail: &BookDetail) -> Option<VoiceNameRequest> {
        let voice = detail.voice.chosen.clone()?;
        if !ryn_api::listen::is_voice_id(&voice) || self.voice_names.contains_key(&voice) {
            return None;
        }
        Some(VoiceNameRequest {
            voice,
            language: detail.row.languages.first()?.clone(),
        })
    }

    pub fn apply_detail(&mut self, detail: BookDetail) {
        self.detail = Some(detail);
    }

    pub fn apply_review_saved(
        &mut self,
        target: &BookTarget,
        text: &str,
        current: &str,
    ) -> super::ReviewSaved {
        self.library_has_review(target, text);
        self.review.saved(target, text, current)
    }

    pub fn apply_other_review(
        &mut self,
        target: &BookTarget,
        sent: &str,
        review: Option<String>,
        waiting: Vec<WaitingNote>,
        current: &str,
    ) -> super::OtherReview {
        self.library_has_review(target, review.as_deref().unwrap_or_default());
        (self.review).other_review(target, sent, review, waiting, current)
    }

    fn library_has_review(&mut self, target: &BookTarget, review: &str) {
        if !self.review.is_for(Some(&target.library), target.book) {
            return;
        }
        self.review_fresh_from = self.details_asked + 1;
        if let Some(detail) = (self.detail.as_mut()).filter(|d| d.row.id == target.book) {
            detail.review = Some(review.to_owned());
        }
    }

    /// Call it before `apply_detail_fields`, with the reviews that wait beside the loaded book.
    pub fn apply_waiting_reviews(&mut self, asked: &DetailRequest, waiting: Vec<WaitingNote>) {
        let is_old = asked.seq < self.review_fresh_from
            && (self.review).is_for(Some(&asked.target.library), asked.target.book);
        // The save after such a load can have changed them.
        self.review.waiting = if is_old {
            self.review.waiting_in_field()
        } else {
            waiting
        };
    }

    pub fn apply_detail_fields(
        &mut self,
        library: Option<LibraryId>,
        detail: &BookDetail,
        field: &str,
    ) -> DetailFields {
        let book = detail.row.id;
        let flush = self.review.flushes_before(library.as_ref(), book);
        let save = if flush {
            self.review.leave(field)
        } else {
            None
        };
        let stored = detail.review.clone().unwrap_or_default();
        let same_book = self.review.is_for(library.as_ref(), book);
        let review = self.review.load(library, book, &stored).map(|text| {
            if same_book {
                ReviewField::Sync(text)
            } else {
                ReviewField::Set(text)
            }
        });
        DetailFields {
            flush,
            save,
            review,
        }
    }

    /// `None`: the field holds a typed text that is not set.
    pub fn progress_field(
        &mut self,
        library: Option<LibraryId>,
        row: &ryn_api::BookRow,
        field: &str,
    ) -> Option<String> {
        let typed = self
            .progress_given
            .as_ref()
            .is_some_and(|(l, book, given)| *l == library && *book == row.id && given != field);
        if typed {
            return None;
        }
        let text = super::progress_text(row.percent_read);
        self.progress_given = Some((library, row.id, text.clone()));
        Some(text)
    }

    pub fn progress_field_set(&mut self, field: String) {
        if let Some((_, _, given)) = &mut self.progress_given {
            *given = field;
        }
    }

    pub fn device_files_of(&self, book: BookId) -> &[DeviceFile] {
        match &self.device_files {
            (Some(shown), files) if *shown == book => files,
            _ => &[],
        }
    }

    pub fn page_starts_of(&self, target: &BookTarget) -> Option<&ryn_api::PageStarts> {
        match &self.page_starts {
            Some((shown, starts)) if shown == target => Some(starts),
            _ => None,
        }
    }

    pub fn audiobook_of(&self, book: BookId) -> Option<&ryn_api::AudiobookState> {
        match &self.audiobook {
            (Some(shown), Some(state)) if *shown == book => Some(state),
            _ => None,
        }
    }

    pub fn ask_audiobook_voice(&mut self, book: BookId) -> bool {
        let Some(
            ryn_api::AudiobookState::None {
                voice: Some(voice),
                voices,
                ..
            }
            | ryn_api::AudiobookState::Failed {
                voice: Some(voice),
                voices,
                ..
            },
        ) = self.audiobook_of(book)
        else {
            return false;
        };
        if voices.len() < 2 {
            return false;
        }
        self.audiobook_voice = Some(voice.id.clone());
        true
    }

    pub fn pick_audiobook_voice(&mut self, voice: &str) {
        if self.audiobook_voice.is_some() {
            self.audiobook_voice = Some(voice.to_owned());
        }
    }

    pub fn close_audiobook_voice(&mut self) {
        self.audiobook_voice = None;
    }

    /// The outer `None`: the sheet was not open. The inner `None`: the book uses the picked voice
    /// already.
    pub fn take_audiobook_voice(&mut self, book: BookId) -> Option<Option<String>> {
        let picked = self.audiobook_voice.take()?;
        let current = match self.audiobook_of(book) {
            Some(
                ryn_api::AudiobookState::None { voice, .. }
                | ryn_api::AudiobookState::Failed { voice, .. },
            ) => voice.as_ref().map(|v| v.id.as_str()),
            _ => None,
        };
        let writes =
            current != Some(picked.as_str()) || self.voice_that_narration_hides(book).is_some();
        Some(writes.then_some(picked))
    }

    fn voice_that_narration_hides(&self, book: BookId) -> Option<&str> {
        let detail = self.detail.as_ref().filter(|d| d.row.id == book)?;
        crate::listen::model::voice_that_narration_hides(detail, self.audiobook_of(book)?)
    }

    pub fn audiobook_voice_over_narration(&self, book: BookId) -> Option<String> {
        self.detail
            .as_ref()
            .filter(|detail| detail.row.id == book && detail.narrated)?;
        match self.audiobook_of(book)? {
            ryn_api::AudiobookState::Ready {
                voice_id,
                automatic: true,
                ..
            } => Some(voice_id.clone()),
            _ => None,
        }
    }

    pub fn close_highlights(&mut self) {
        if self.book_tab == BookTab::Highlights {
            self.book_tab = BookTab::Overview;
        }
    }

    pub fn offer_undo(&mut self, undo: UndoDelete, message: u64) {
        self.pending_undos.push(PendingUndo {
            undo,
            error: None,
            message: Some(message),
            after_failure: false,
        });
    }

    pub fn offer_undo_again(&mut self, undo: UndoDelete, error: Option<String>, message: u64) {
        self.pending_undos.push(PendingUndo {
            undo,
            error,
            message: Some(message),
            after_failure: true,
        });
    }

    pub fn keep_undo(&mut self, undo: UndoDelete, error: Option<String>) {
        let shown = self.pending_undos.pop_if(|last| last.message.is_some());
        self.pending_undos.push(PendingUndo {
            undo,
            error,
            message: None,
            after_failure: true,
        });
        self.pending_undos.extend(shown);
    }

    pub fn take_undo(&mut self) -> Option<UndoDelete> {
        self.pending_undos
            .pop_if(|pending| pending.message.is_some())
            .map(|pending| pending.undo)
    }

    /// A failure never destroys data, so the Undo waits under the toast of an error.
    pub fn undo_toast_replaced(&mut self, by_error: bool) {
        if by_error || self.pending_undos.last().is_some_and(|l| l.error.is_some()) {
            self.undo_waits();
        }
        self.undo_toast_ended();
    }

    fn undo_waits(&mut self) {
        if let Some(last) = self.pending_undos.last_mut() {
            last.message = None;
        }
    }

    pub fn hold_undo(&mut self) -> bool {
        let holds = self
            .pending_undos
            .last()
            .is_some_and(|last| last.message.is_some() && last.after_failure);
        if holds {
            self.undo_waits();
        }
        holds
    }

    pub fn undo_toast_ended(&mut self) {
        self.take_undo();
    }
}

impl ViewState {
    pub fn book_target(&self) -> Option<BookTarget> {
        Some(BookTarget {
            library: self.library.current.clone()?,
            book: self.book.selected?,
        })
    }

    pub fn detail_request(&mut self, book: BookId) -> Option<DetailRequest> {
        let library = self.library.current.clone()?;
        Some(DetailRequest {
            target: BookTarget { library, book },
            seq: self.book.ask_detail(book),
            began: self.book.detail_writes.now(),
        })
    }

    pub fn page_starts_request(&self, book: BookId) -> Option<BookTarget> {
        Some(BookTarget {
            library: self.library.current.clone()?,
            book,
        })
    }

    pub fn apply_page_starts(&mut self, asked: BookTarget, starts: Option<ryn_api::PageStarts>) {
        if self.shows_book(&asked) {
            self.book.page_starts = starts.map(|starts| (asked, starts));
        }
    }

    fn accessibility_shown(&self) -> Option<AccessibilityRequest> {
        let target = self.book_target()?;
        let detail = self.book.detail.as_ref();
        let epub_hash = detail
            .filter(|detail| detail.row.id == target.book)
            .and_then(BookDetail::publisher_epub)
            .map(|file| file.content_hash.clone());
        Some(AccessibilityRequest { target, epub_hash })
    }

    pub fn accessibility_request(&self) -> Option<AccessibilityRequest> {
        let shown = self.accessibility_shown()?;
        self.accessibility().is_none().then_some(shown)
    }

    pub fn accessibility(&self) -> Option<&ryn_api::BookAccessibility> {
        let shown = self.accessibility_shown()?;
        match &self.book.accessibility {
            Some((asked, a)) if *asked == shown => Some(a),
            _ => None,
        }
    }

    /// Book IDs belong to one library.
    fn shows_book(&self, target: &BookTarget) -> bool {
        self.library.current.as_ref() == Some(&target.library) && self.book.is_selected(target.book)
    }

    pub fn apply_accessibility(
        &mut self,
        asked: AccessibilityRequest,
        a: ryn_api::BookAccessibility,
    ) {
        if self.accessibility_shown().as_ref() == Some(&asked) {
            self.book.accessibility = Some((asked, a));
        }
    }

    pub fn apply_device_files(&mut self, asked: &DeviceFilesRequest, files: Vec<DeviceFile>) {
        if self.shows_book(&asked.target) {
            self.book.device_files = (Some(asked.target.book), files);
        }
    }

    pub fn voice_to_write_for_audiobook(&self, book: BookId) -> Option<String> {
        self.book
            .voice_that_narration_hides(book)
            .filter(|_| self.is_admin())
            .map(str::to_owned)
    }

    /// The page says the end of an audiobook only while it shows, so the toast says it on each
    /// other screen.
    pub fn apply_audiobook(
        &mut self,
        target: &BookTarget,
        state: ryn_api::AudiobookState,
    ) -> AudiobookApplied {
        if !self.shows_book(target) {
            return AudiobookApplied::Ignored;
        }
        let creating = matches!(state, ryn_api::AudiobookState::Creating { .. });
        let was_creating = matches!(
            self.book.audiobook_of(target.book),
            Some(ryn_api::AudiobookState::Creating { .. })
        );
        if was_creating
            && !creating
            && self.screen != Screen::Book
            && let Some(words) = crate::listen::model::spoken_audiobook(&state)
        {
            self.notices.info(words);
        }
        self.book.audiobook = (Some(target.book), Some(state));
        if creating {
            AudiobookApplied::Creating
        } else {
            AudiobookApplied::Stored
        }
    }

    pub fn device_files_request(&self, book: BookId) -> Option<DeviceFilesRequest> {
        Some(DeviceFilesRequest {
            target: BookTarget {
                library: self.library.current.clone()?,
                book,
            },
            remote: self.server.connection.shows_another_mac(),
        })
    }

    pub fn progress_request(&mut self, text: &str) -> Option<f32> {
        match ryn_api::details::parse_progress(text) {
            Ok(percent) => Some(percent),
            Err(message) => {
                self.notices.error(message);
                None
            }
        }
    }

    pub fn apply_book_change(&mut self, message: String) {
        if !message.is_empty() {
            self.notices.info(message);
        }
    }

    pub fn apply_book_gone(&mut self, book: BookId) -> bool {
        if !self.book.is_selected(book) {
            return false;
        }
        self.book.selected = None;
        self.book.detail = None;
        self.book.close_alerts();
        self.screen == Screen::Book
    }

    pub fn shows_highlights_tab(&self) -> bool {
        self.screen == Screen::Book && self.book.book_tab == BookTab::Highlights
    }

    pub fn failed_load_left_no_detail(&mut self, asked: &DetailRequest) -> bool {
        self.book.detail_answered(asked)
            && self.shows_book(&asked.target)
            && self.held_menu_detail(asked.target.book).is_none()
    }

    pub fn apply_book_detail(
        &mut self,
        asked: &DetailRequest,
        detail: Option<BookDetail>,
    ) -> DetailLoaded {
        if !self.book.detail_answered(asked)
            || self.library.current.as_ref() != Some(&asked.target.library)
        {
            return DetailLoaded::Ignored;
        }
        let book = asked.target.book;
        let Some(detail) = detail else {
            return if self.apply_book_gone(book) {
                DetailLoaded::BackToLibrary
            } else {
                DetailLoaded::Ignored
            };
        };
        if !self.book.is_selected(book) {
            return DetailLoaded::Ignored;
        }
        let mut detail = detail;
        self.book
            .unconfirmed
            .show_in_detail(&asked.target.library, &mut detail);
        let current = self.book.highlights_current(asked);
        if !current && let Some(stored) = self.book.detail.as_ref().filter(|d| d.row.id == book) {
            detail.annotations.clone_from(&stored.annotations);
        }
        let dialog = self.book.highlights_book();
        let notebook = self.notebook.book == Some(book);
        let shows = self.shows_highlights_tab() || (self.screen == Screen::Notebook && notebook);
        let highlights = current && shows && dialog.is_none_or(|d| d == book);
        if notebook && current {
            self.notebook.detail = Some(detail.clone());
        }
        if let Some(open) = self.book.highlights.as_mut().filter(|d| d.book == book) {
            open.take_row(&detail);
        }
        self.book.apply_detail(detail);
        if asked.seq < self.book.review_fresh_from
            && self.book.review.is_for(Some(&asked.target.library), book)
            && let Some(detail) = self.book.detail.as_mut()
        {
            detail.review = Some(self.book.review.of_library().to_owned());
        }
        DetailLoaded::Stored { highlights }
    }

    pub fn apply_annotations(&mut self, detail: BookDetail, book: BookId) -> bool {
        if self.book.is_selected(book) {
            self.book.detail = Some(detail.clone());
        }
        if self.notebook.book == Some(book) {
            self.notebook.detail = Some(detail);
            return true;
        }
        false
    }

    pub fn apply_send_to_device(&mut self, report: SendReport) {
        if let Some((_, reason)) = report.skipped.first() {
            let reason = reason.trim_end();
            self.notices
                .info(if crate::reader::find::ends_sentence(reason) {
                    ryn_text::text!("book-send-not-copied-ended", reason = reason)
                } else {
                    ryn_text::text!("book-send-not-copied", reason = reason)
                });
        } else if report.copied.is_empty() {
            self.notices.info(ryn_text::text!("book-send-already"));
        } else {
            self.checked(ryn_text::text!("book-send-copied").to_owned());
        }
    }

    pub fn apply_removed_from_device(
        &mut self,
        device_name: &str,
        book: BookId,
    ) -> RemovedFromDevice {
        self.notices.info(ryn_text::text!(
            "book-removed-from-device",
            device = device_name
        ));
        RemovedFromDevice {
            device_contents: true,
            device_files: Some(book),
        }
    }

    pub fn screen_after_removal(&self) -> Screen {
        let books_left = self.series.page.as_ref().is_none_or(|page| page.books > 0);
        if self.screen == Screen::Series && books_left {
            Screen::Series
        } else {
            Screen::Library
        }
    }

    pub fn apply_available_offline(&mut self, target: &BookTarget, books: Vec<BookId>) {
        if self.library.current.as_ref() == Some(&target.library) {
            self.library.offline = books.into_iter().collect();
        }
    }

    pub fn shown_book_tab(&self) -> BookTab {
        let comic = self.book.detail.as_ref().is_some_and(super::is_comic);
        match self.book.book_tab {
            BookTab::Highlights | BookTab::Review if !self.can_save() => BookTab::Overview,
            BookTab::Highlights if comic => BookTab::Overview,
            tab => tab,
        }
    }

    pub fn book_more_actions(&self, detail: &BookDetail) -> Vec<super::MoreAction> {
        super::more_actions(
            detail,
            super::MoreFacts {
                admin: self.is_admin(),
                remote: self.server.connection.shows_another_mac(),
                device: self.sync.device().is_some(),
                can_save: self.can_save(),
                on_device: self.can_save() && self.book_device_file(detail.row.id).is_some(),
                progress: self.sync.services.iter().any(|s| s.connected),
            },
        )
    }

    pub fn book_device_file(&self, book: BookId) -> Option<&DeviceFile> {
        let mount = &self.sync.device()?.mount_point;
        self.book
            .device_files_of(book)
            .iter()
            .find(|f| &f.mount == mount)
    }

    pub fn hold_book_menu(&mut self, book: BookId) {
        if !self.book.is_selected(book) {
            self.book.close_alerts();
        }
        self.book.selected = Some(book);
        if self.book.detail.as_ref().is_some_and(|d| d.row.id != book) {
            self.book.detail = None;
        }
        self.book.held_menu = self
            .library
            .current
            .clone()
            .map(|library| BookTarget { library, book });
    }

    /// A new list can leave out the book of the open menu (its filters, its first page): the menu
    /// keeps its book.
    pub(crate) fn holds_menu_book(&self) -> bool {
        match (
            &self.book.held_menu,
            self.book.selected,
            &self.library.current,
        ) {
            (Some(held), Some(selected), Some(library)) => {
                held.book == selected && held.library == *library
            }
            _ => false,
        }
    }

    pub fn held_menu_detail(&self, book: BookId) -> Option<&BookDetail> {
        self.book
            .detail
            .as_ref()
            .filter(|d| d.row.id == book && self.book.is_selected(book))
    }

    pub fn book_device_label(&self, book: BookId) -> Option<String> {
        self.sync
            .on_device(book)
            .then(|| device_label(self.sync.device()))
    }

    /// A classic Kindle takes the progress only for a book that it opened, which the book page does
    /// not know.
    pub fn book_progress_note(&self, detail: &BookDetail) -> String {
        let takes_progress = self.sync.device().is_some_and(|d| {
            d.kind != ryn_api::DeviceKind::Kindle
                && !d.unavailable.iter().any(|u| {
                    matches!(
                        u.feature,
                        ryn_api::DeviceFeature::ProgressToDevice | ryn_api::DeviceFeature::Progress
                    )
                })
        });
        let device = self
            .book_device_label(detail.row.id)
            .filter(|_| takes_progress);
        super::progress_note(super::is_comic(detail), device.as_deref())
    }

    pub fn book_remove_alert(&self) -> Option<(String, String)> {
        let detail = self.book.detail.as_ref()?;
        let library = self.library.current_library().map_or_else(
            || ryn_text::text!("book-the-library").to_owned(),
            |l| l.name.clone(),
        );
        let device = self.book_device_label(detail.row.id);
        Some(super::remove_alert(detail, &library, device.as_deref()))
    }

    pub fn book_shelf_choices(&self, detail: &BookDetail) -> Vec<(String, bool)> {
        let row = &detail.row;
        let mut names: Vec<String> = self
            .library
            .facets
            .shelves
            .iter()
            .map(|f| f.value.clone())
            .collect();
        for shelf in &row.shelves {
            if !names.contains(shelf) {
                names.push(shelf.clone());
            }
        }
        names
            .into_iter()
            .map(|name| {
                let on = row.shelves.contains(&name);
                (name, on)
            })
            .collect()
    }

    pub fn show_in_library(&mut self, kind: FacetKind, value: &str) {
        self.library.clear_filters();
        self.sync.only_on_device = false;
        if !self.library.facet_active(kind, value) {
            self.library.toggle_facet(kind, value);
        }
    }

    pub fn show_highlights_of(&mut self, shown: Option<BookId>, book: BookId) {
        if shown.is_none_or(|b| b != book) {
            self.notebook.color = None;
        }
    }

    pub fn open_in_notebook(&mut self, book: BookId) {
        self.notebook.search.end();
        self.notebook.view = NotebookView::Highlights;
        self.notebook.book = Some(book);
    }

    pub fn apply_delete_annotation(
        &mut self,
        target: BookTarget,
        annotation: Annotation,
    ) -> UndoDelete {
        self.notices.info(deleted_highlight_text(Some(&annotation)));
        UndoDelete { target, annotation }
    }

    pub fn undo_offered(&self, message: u64) -> bool {
        self.book
            .pending_undos
            .last()
            .is_some_and(|pending| pending.message == Some(message))
            && self.notices.message.is_some()
    }

    pub fn take_waiting_undo(&mut self) -> Option<PendingUndo> {
        if self.notices.message.is_some() {
            return None;
        }
        let waiting = self
            .book
            .pending_undos
            .pop_if(|pending| pending.message.is_none())?;
        self.say_undo(&waiting.undo, waiting.error.as_deref());
        Some(waiting)
    }

    pub fn say_undo(&mut self, undo: &UndoDelete, error: Option<&str>) {
        match error {
            Some(error) => self.notices.error(error),
            None => self
                .notices
                .info(deleted_highlight_text(Some(&undo.annotation))),
        }
    }
}

#[cfg(test)]
#[path = "state_held_menu_tests.rs"]
mod held_menu_tests;
#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
