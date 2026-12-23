//! The state of the book screen, and the requests and the apply methods of its actions.

use ryn_api::{
    Annotation, BookDetail, BookId, DeviceFile, FacetKind, HighlightChange, HighlightColor,
    LibraryId, SendReport,
};

use std::collections::HashMap;

use crate::asks::Asks;
use crate::state::{BookTab, NotebookView, Screen, ViewState, device_label};

#[derive(Debug, Clone, Default)]
pub struct BookState {
    pub selected: Option<BookId>,
    /// The book of the menu of a book in the library or on the page of a series
    /// (`crate::library::book_menu`): the actions of the menu act on it, and their sheets and
    /// alerts show over that screen ([`ViewState::acts_on_book`]). A move to another place
    /// ends it.
    pub picked: Option<BookId>,
    pub detail: Option<BookDetail>,
    pub book_tab: BookTab,
    pub editing_review: bool,
    pub confirm_remove: bool,
    /// True while the alert of "Remove…" of the audiobook shows.
    pub confirm_audiobook_removal: bool,
    /// The alert of "Send progress to …", while it shows.
    pub send_progress: Option<super::send_progress::SendProgressAsk>,
    /// The copy on a device that the alert of "Remove from device" asks about, while the
    /// alert shows.
    pub confirm_device_removal: Option<DeviceFile>,
    /// The copy on a device that the alert of "Send to device again" asks about, while the
    /// alert shows (`super::sync_first`).
    pub confirm_send_again: Option<super::sync_first::DeviceCopy>,
    pub private_reading: bool,
    /// The files of a book on the devices, and the book that they belong to.
    pub device_files: (Option<BookId>, Vec<DeviceFile>),
    /// The accessibility metadata of a book file, and the book that it belongs to
    /// (the tab Accessibility). Book 1 of one library is not book 1 of another, so the
    /// library is part of the key.
    pub accessibility: Option<(BookTarget, ryn_api::BookAccessibility)>,
    /// The pages that the reader kept for a book in an earlier session, and the book that
    /// they belong to (`ReaderCalls::reader_page_starts`): the Highlights tab gives the
    /// page of a highlight from them.
    pub page_starts: Option<(BookTarget, ryn_api::PageStarts)>,
    /// The audiobook of a book on this computer, and the book that it belongs to.
    pub audiobook: (Option<BookId>, Option<ryn_api::AudiobookState>),
    /// The voice that the sheet "Create audiobook" has picked, while the sheet is open
    /// (`BookAudiobookVoice.dc.html`).
    pub audiobook_voice: Option<String>,
    /// The Undos of the deleted highlights that can come back, oldest first. Only the last
    /// one can be in the toast that shows; the others wait for the end of that toast.
    pub pending_undos: Vec<PendingUndo>,
    /// The highlights dialog, while it is open.
    pub highlights: Option<super::dialog::HighlightsDialog>,
    /// The review that the Review tab edits.
    pub review: super::ReviewDraft,
    /// The number of the last request of [`super::actions::load_detail`].
    pub(crate) details_asked: u64,
    /// The number of the last request of [`super::actions::load_detail`] for each book
    /// whose reply has not come. An older reply for the same book changes nothing.
    pub(crate) detail_loads: HashMap<BookId, u64>,
    /// The first load of the details that read the book after the last save of the review
    /// answered. An earlier load can hold the review from before the save: its detail
    /// takes the saved review ([`ViewState::apply_book_detail`]).
    pub(crate) review_fresh_from: u64,
    /// For each book whose highlights changed, the first load of the details that read
    /// the book after the change. An earlier load can hold a note from before the change:
    /// its highlights are not taken ([`ViewState::apply_book_detail`]).
    pub(crate) highlights_fresh_from: HashMap<BookId, u64>,
    /// The requests of [`super::actions::reload_annotations`].
    pub(crate) reloads_asked: Asks,
    /// The book of the "More actions" menu that the Menu key opened over the library or
    /// Stats, and its library ([`ViewState::hold_book_menu`]). A new list keeps the book
    /// selected for it, as for the page of a book ([`ViewState::apply_refresh`]).
    pub(crate) held_menu: Option<BookTarget>,
    /// The fields of books whose changes show before their replies (`super::pending`).
    pub(crate) unconfirmed: super::pending::UnconfirmedFields,
}

/// What the Undo of the toast after a delete of a highlight restores.
#[derive(Debug, Clone, PartialEq)]
pub struct UndoDelete {
    pub target: BookTarget,
    pub annotation: Annotation,
}

/// What the toast says after a delete of a highlight. A highlight with a note says that the
/// note went too. `deleted` is `None` if the library did not list the highlight.
pub fn deleted_highlight_text(deleted: Option<&Annotation>) -> &'static str {
    if deleted.is_some_and(|annotation| annotation.note.is_some()) {
        ryn_text::text!("book-highlight-and-note-deleted")
    } else {
        ryn_text::text!("book-highlight-deleted")
    }
}

/// An Undo of a delete of a highlight: in the toast that shows, or waiting.
#[derive(Debug, Clone, PartialEq)]
pub struct PendingUndo {
    pub undo: UndoDelete,
    /// The error of the last try, if this Undo failed. The toast then says the error, and
    /// stays until the user closes it.
    pub error: Option<String>,
    /// The number of the toast that offers the Undo. `None` while the Undo waits: a later
    /// toast took the place of its toast, and the Undo shows again after that toast
    /// ([`BookState::undo_toast_replaced`]).
    pub message: Option<u64>,
    /// A failure touched this Undo: it failed itself, or the toast of an error covered it. Only
    /// such an Undo outlasts the time of its toast under a reader ([`BookState::hold_undo`]).
    pub after_failure: bool,
}

/// What the front end does after [`ViewState::apply_book_detail`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailLoaded {
    /// The reply is for a book that is not selected now: nothing changes.
    Ignored,
    /// The book is gone, and the book screen showed it: the front end goes to the library.
    BackToLibrary,
    /// The detail is stored. The front end gives the review and the progress fields the
    /// values of the book. With `highlights`, it then builds the highlights of the book
    /// again.
    Stored { highlights: bool },
}

/// What the front end does after [`ViewState::apply_audiobook`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudiobookApplied {
    /// The reply is for a book that is not shown now (another book, or a book of the
    /// library before a switch): nothing changes, and the screen keeps asking for the
    /// shown book if it asked.
    Ignored,
    /// The state is stored: the screen stops asking.
    Stored,
    /// The state is stored, and the audiobook is being created: the screen asks again.
    Creating,
}

/// What the front end loads after [`ViewState::apply_removed_from_device`], in the order
/// of the fields.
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

/// What [`super::actions::load_detail`] needs. `seq` numbers the request: a reply to an
/// older request for the same book is stale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailRequest {
    pub target: BookTarget,
    pub seq: u64,
}

/// What [`super::actions::load_device_files`] needs. With `remote`, the app shows the
/// libraries of another Mac.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceFilesRequest {
    pub target: BookTarget,
    pub remote: bool,
}

/// The save of a review. `text` is the text of the field. `review` is what the backend
/// stores: a blank text stores no review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewSave {
    pub target: BookTarget,
    pub text: String,
    pub review: Option<String>,
}

impl ReviewSave {
    pub(crate) fn new(target: BookTarget, text: String) -> Self {
        let review = (!text.trim().is_empty()).then(|| text.clone());
        Self {
            target,
            text,
            review,
        }
    }
}

/// What the front end does with the fields of a loaded book, after
/// [`BookState::apply_detail_fields`], in the order of the fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailFields {
    /// The review of another book waited for its save: the front end stops the wait,
    /// then sends `save`, if any.
    pub flush: bool,
    pub save: Option<ReviewSave>,
    /// The new text of the review field, or `None` if the field keeps its text.
    pub review: Option<ReviewField>,
    /// The text of the progress field.
    pub progress: String,
}

/// How the review field takes the stored review of a loaded book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewField {
    /// A new text of the same book (from another Mac): the caret stays where it was.
    Sync(String),
    /// The review of another book: the caret starts at the end.
    Set(String),
}

/// The edit of one highlight. It names only the field that the user changed: the view can
/// hold an older note or colour than the server (`HighlightChange`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteEdit {
    pub id: String,
    pub change: HighlightChange,
}

impl NoteEdit {
    /// The note `text` of highlight `id`. An empty text removes the note.
    pub fn note(id: String, text: String) -> Self {
        Self {
            id,
            change: HighlightChange::note(ryn_api::notebook::clean_note(Some(text))),
        }
    }

    /// The colour of highlight `id`.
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

    /// The first press of "Remove" asks, and returns false. The second press returns true:
    /// the removal goes ahead.
    pub fn confirm_removal(&mut self) -> bool {
        if !self.confirm_remove {
            self.confirm_remove = true;
            return false;
        }
        self.confirm_remove = false;
        true
    }

    /// "Remove from library…" opens the alert that asks.
    pub fn ask_removal(&mut self) {
        self.confirm_remove = true;
    }

    /// "Cancel" of the alert of "Remove from library…": the alert closes.
    pub fn cancel_removal(&mut self) {
        self.confirm_remove = false;
    }

    /// "Remove from device" opens the alert that asks about `file`. Nothing goes from the
    /// device yet.
    pub fn ask_device_removal(&mut self, file: DeviceFile) {
        self.confirm_device_removal = Some(file);
    }

    /// "Cancel" of the alert of "Remove from device": the alert closes, and the copy stays.
    pub fn cancel_device_removal(&mut self) {
        self.confirm_device_removal = None;
    }

    /// "Remove from device" of the alert: the alert closes, and gives the copy that goes.
    /// A second press gives nothing.
    pub fn take_device_removal(&mut self) -> Option<DeviceFile> {
        self.confirm_device_removal.take()
    }

    /// Numbers a new load of the details of `book`.
    fn ask_detail(&mut self, book: BookId) -> u64 {
        self.details_asked += 1;
        self.detail_loads.insert(book, self.details_asked);
        self.details_asked
    }

    /// The highlights of `book` changed: the loads of its details that were asked before
    /// hold old highlights.
    pub(crate) fn highlights_changed(&mut self, book: BookId) {
        self.highlights_fresh_from
            .insert(book, self.details_asked + 1);
    }

    /// True if the load `asked` read the book after the last change of its highlights.
    fn highlights_current(&self, asked: &DetailRequest) -> bool {
        self.highlights_fresh_from
            .get(&asked.target.book)
            .is_none_or(|first| asked.seq >= *first)
    }

    /// True if `asked` is the last load of the details of its book. It is then answered:
    /// a second reply to it is stale too.
    fn detail_answered(&mut self, asked: &DetailRequest) -> bool {
        let book = asked.target.book;
        if self.detail_loads.get(&book) == Some(&asked.seq) {
            self.detail_loads.remove(&book);
            return true;
        }
        false
    }

    pub fn apply_detail(&mut self, detail: BookDetail) {
        self.detail = Some(detail);
    }

    /// Takes the reply of [`super::actions::flush_review`]: `text` is the saved text, and
    /// `current` is the text of the review field now. The draft and the detail take the
    /// text only if they still hold the book `target` of its library.
    pub fn apply_review_saved(&mut self, target: &BookTarget, text: &str, current: &str) {
        let shown = self.review.is_for(Some(&target.library), target.book);
        self.review.saved(target, text, current);
        if shown {
            self.review_fresh_from = self.details_asked + 1;
        }
        if let Some(detail) = self
            .detail
            .as_mut()
            .filter(|d| shown && d.row.id == target.book)
        {
            detail.review = Some(text.to_owned());
        }
    }

    /// Gives the review and the progress fields the values of a loaded book. A review
    /// that waits for its save keeps its text; the review of another book is saved
    /// first, and its text stays until a save succeeds. `field` is the text of the review
    /// field now.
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
            progress: super::progress_text(detail.row.percent_read),
        }
    }

    /// Shows the flag "Contains spoilers" before the call stores it.
    pub fn apply_review_spoilers(&mut self, book: BookId, on: bool) {
        if let Some(detail) = self.detail.as_mut().filter(|d| d.row.id == book) {
            detail.review_spoilers = on;
        }
    }

    /// The files of `book` on the devices. Files of another book give none.
    pub fn device_files_of(&self, book: BookId) -> &[DeviceFile] {
        match &self.device_files {
            (Some(shown), files) if *shown == book => files,
            _ => &[],
        }
    }

    /// The accessibility metadata of `target`, once it is loaded.
    pub fn accessibility_of(&self, target: &BookTarget) -> Option<&ryn_api::BookAccessibility> {
        match &self.accessibility {
            Some((shown, a)) if shown == target => Some(a),
            _ => None,
        }
    }

    /// The pages that the reader kept for `target`, once they are loaded.
    pub fn page_starts_of(&self, target: &BookTarget) -> Option<&ryn_api::PageStarts> {
        match &self.page_starts {
            Some((shown, starts)) if shown == target => Some(starts),
            _ => None,
        }
    }

    /// The audiobook of `book`, if it is the book that the state holds.
    pub fn audiobook_of(&self, book: BookId) -> Option<&ryn_api::AudiobookState> {
        match &self.audiobook {
            (Some(shown), Some(state)) if *shown == book => Some(state),
            _ => None,
        }
    }

    /// "Create audiobook…": opens the sheet of the voice on the voice that the book
    /// uses now, if the book's language has more than one ready voice. Returns false
    /// without a choice: the audiobook starts at once.
    pub fn ask_audiobook_voice(&mut self, book: BookId) -> bool {
        let Some(ryn_api::AudiobookState::None {
            voice: Some(voice),
            voices,
            ..
        }) = self.audiobook_of(book)
        else {
            return false;
        };
        if voices.len() < 2 {
            return false;
        }
        self.audiobook_voice = Some(voice.id.clone());
        true
    }

    /// A click on a voice of the sheet.
    pub fn pick_audiobook_voice(&mut self, voice: &str) {
        if self.audiobook_voice.is_some() {
            self.audiobook_voice = Some(voice.to_owned());
        }
    }

    /// Cancel of the sheet.
    pub fn close_audiobook_voice(&mut self) {
        self.audiobook_voice = None;
    }

    /// "Create audiobook" of the sheet: closes it. Returns `None` if the sheet was not
    /// open, else the voice to write as the voice of the book: the picked one, or `None`
    /// if it is the voice that the book uses now.
    pub fn take_audiobook_voice(&mut self, book: BookId) -> Option<Option<String>> {
        let picked = self.audiobook_voice.take()?;
        let current = match self.audiobook_of(book) {
            Some(ryn_api::AudiobookState::None { voice, .. }) => {
                voice.as_ref().map(|v| v.id.as_str())
            }
            _ => None,
        };
        Some((current != Some(picked.as_str())).then_some(picked))
    }

    /// The highlights close: the Highlights tab goes back to Overview.
    pub fn close_highlights(&mut self) {
        if self.book_tab == BookTab::Highlights {
            self.book_tab = BookTab::Overview;
        }
    }

    /// The toast `message` offers the Undo of `undo`.
    pub fn offer_undo(&mut self, undo: UndoDelete, message: u64) {
        self.pending_undos.push(PendingUndo {
            undo,
            error: None,
            message: Some(message),
            after_failure: false,
        });
    }

    /// The toast `message` offers the Undo of `undo` again: after the Undo failed with
    /// `error`, or after it waited ([`ViewState::take_waiting_undo`]).
    pub fn offer_undo_again(&mut self, undo: UndoDelete, error: Option<String>, message: u64) {
        self.pending_undos.push(PendingUndo {
            undo,
            error,
            message: Some(message),
            after_failure: true,
        });
    }

    /// An Undo of a reader that goes, which a failure touched, waits under the toast that
    /// shows, if one does. `error` is the error of its last try.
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

    /// The press of Undo: takes what the Undo of the toast restores. If the Undo fails, the
    /// front end offers it again with the toast of the error ([`Self::offer_undo_again`]).
    pub fn take_undo(&mut self) -> Option<UndoDelete> {
        self.pending_undos
            .pop_if(|pending| pending.message.is_some())
            .map(|pending| pending.undo)
    }

    /// A new toast takes the place of the toast that shows. A failure never destroys data
    /// (`docs/process.md`, "The data of the user"), so the Undo of the old toast waits if the
    /// new toast is an error (`by_error`), or if the Undo itself failed before. Else the Undo
    /// ends with its toast.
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

    /// A reader covers the toast that shows: its Undo waits if a failure touched it. Returns
    /// false if it does not wait: its toast then ends by its time.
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

    /// The toast that shows ended by its time, or the user closed it: its Undo ends too. An
    /// Undo that waits stays.
    pub fn undo_toast_ended(&mut self) {
        self.take_undo();
    }
}

// These methods span the book component and another component.
impl ViewState {
    /// The current library and the selected book.
    pub fn book_target(&self) -> Option<BookTarget> {
        Some(BookTarget {
            library: self.library.current.clone()?,
            book: self.book.selected?,
        })
    }

    /// The request of [`super::actions::load_detail`] for `book`. `None` if no library is
    /// open.
    pub fn detail_request(&mut self, book: BookId) -> Option<DetailRequest> {
        let library = self.library.current.clone()?;
        Some(DetailRequest {
            target: BookTarget { library, book },
            seq: self.book.ask_detail(book),
        })
    }

    /// The request of [`super::actions::load_page_starts`] for `book` of the current
    /// library. `None` if no library is open.
    pub fn page_starts_request(&self, book: BookId) -> Option<BookTarget> {
        Some(BookTarget {
            library: self.library.current.clone()?,
            book,
        })
    }

    /// Stores the pages that the reader kept for `asked`, if it is still the selected book
    /// of the current library.
    pub fn apply_page_starts(&mut self, asked: BookTarget, starts: Option<ryn_api::PageStarts>) {
        if self.shows_book(&asked) {
            self.book.page_starts = starts.map(|starts| (asked, starts));
        }
    }

    /// The request of [`super::actions::load_accessibility`] for the selected book. `None`
    /// if no library is open, no book is selected, or its metadata is loaded.
    pub fn accessibility_request(&self) -> Option<BookTarget> {
        let target = self.book_target()?;
        self.book
            .accessibility_of(&target)
            .is_none()
            .then_some(target)
    }

    /// The accessibility metadata of the selected book of the current library, once it is
    /// loaded.
    pub fn accessibility(&self) -> Option<&ryn_api::BookAccessibility> {
        self.book.accessibility_of(&self.book_target()?)
    }

    /// True if `target` is the selected book of the current library. A reply for another
    /// target is stale: book IDs belong to one library.
    fn shows_book(&self, target: &BookTarget) -> bool {
        self.library.current.as_ref() == Some(&target.library) && self.book.is_selected(target.book)
    }

    /// Stores the loaded accessibility metadata of `target`, if it is still the selected
    /// book of the current library.
    pub fn apply_accessibility(&mut self, target: BookTarget, a: ryn_api::BookAccessibility) {
        if self.shows_book(&target) {
            self.book.accessibility = Some((target, a));
        }
    }

    /// Takes the reply of [`super::actions::load_device_files`]: the files of the book of
    /// `asked` on the devices, if it is still the selected book of the current library.
    pub fn apply_device_files(&mut self, asked: &DeviceFilesRequest, files: Vec<DeviceFile>) {
        if self.shows_book(&asked.target) {
            self.book.device_files = (Some(asked.target.book), files);
        }
    }

    /// Takes the audiobook state of `target`, if it is still the selected book of the
    /// current library. The end of an audiobook that was being created goes to the toast
    /// while the page of the book does not show: the page says it only as it shows, and an
    /// audiobook that the menu of a book of the library started would end without a word
    /// (`docs/ui/accessibility.md`, "The robots").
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

    /// The request of [`super::actions::load_device_files`] for `book`. `None` if no
    /// library is open.
    pub fn device_files_request(&self, book: BookId) -> Option<DeviceFilesRequest> {
        Some(DeviceFilesRequest {
            target: BookTarget {
                library: self.library.current.clone()?,
                book,
            },
            remote: self.server.connection.shows_another_mac(),
        })
    }

    /// The percent of the progress field. A text that is not a percent goes to the toast,
    /// and gives `None`.
    pub fn progress_request(&mut self, text: &str) -> Option<f32> {
        match ryn_api::details::parse_progress(text) {
            Ok(percent) => Some(percent),
            Err(message) => {
                self.notices.error(message);
                None
            }
        }
    }

    /// The toast of the action. The front end then reloads the list.
    pub fn apply_book_change(&mut self, message: String) {
        if !message.is_empty() {
            self.notices.info(message);
        }
    }

    /// The load of `book` found no book. If the book is selected, nothing selects it now.
    /// Returns true if the book screen shows the gone book: the front end goes to the
    /// library.
    pub fn apply_book_gone(&mut self, book: BookId) -> bool {
        if !self.book.is_selected(book) {
            return false;
        }
        self.book.selected = None;
        self.book.detail = None;
        self.screen == Screen::Book
    }

    pub fn shows_highlights_tab(&self) -> bool {
        self.screen == Screen::Book && self.book.book_tab == BookTab::Highlights
    }

    /// Takes the reply of [`super::actions::load_detail`]: `None` if the book is gone. A
    /// reply to an older request for the same book, or of the library before a switch,
    /// changes nothing. The highlights are
    /// built again on the Highlights tab and on the Notebook that shows the book, only if
    /// the dialog shows no other book: a note that the reader changed shows there after the
    /// reader closes. An open dialog of the book takes its new title and authors.
    pub fn apply_book_detail(
        &mut self,
        asked: &DetailRequest,
        detail: Option<BookDetail>,
    ) -> DetailLoaded {
        // A reply of the library before a switch is stale: book IDs belong to one library.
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
        // A load that read the book before a change stored it holds the value from before.
        self.book
            .unconfirmed
            .show_in(&asked.target.library, &mut detail.row);
        // A load that read the book before the last change of its highlights keeps the
        // highlights of the stored detail: they are newer.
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
        // A load that read the book before the last save of the review gives the review of
        // the save: the review field keeps the text that the user typed.
        if asked.seq < self.book.review_fresh_from
            && self.book.review.is_for(Some(&asked.target.library), book)
            && let Some(detail) = self.book.detail.as_mut()
        {
            detail.review = Some(self.book.review.saved.clone());
        }
        DetailLoaded::Stored { highlights }
    }

    /// Stores the reloaded detail of `book` after a change of its highlights. Returns true
    /// if the notebook shows the book: the front end reloads the books of the notebook.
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

    /// The toast of "Send to device". The front end then reloads the list and the device.
    /// A send that copied every book is done: its toast has the check
    /// (`BookSentEject.dc.html`).
    pub fn apply_send_to_device(&mut self, report: SendReport) {
        if let Some((_, reason)) = report.skipped.first() {
            // The reason of a write that failed is often the message of its fault: sentences
            // with their full stop. The message puts its own full stop after a reason that
            // does not end a sentence.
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

    /// The place that the window shows after "Remove book" of the alert.
    pub fn screen_after_removal(&self) -> Screen {
        // The menu of a book on the page of a series removes it there: the page stays,
        // unless the removal took its last book (`crate::library::removing`).
        let books_left = self.series.page.as_ref().is_none_or(|page| page.books > 0);
        if self.screen == Screen::Series && books_left {
            Screen::Series
        } else {
            Screen::Library
        }
    }

    /// Takes the books that are "Available offline" after a change of `target`. A reply of
    /// the library before a switch changes nothing: book IDs belong to one library.
    pub fn apply_available_offline(&mut self, target: &BookTarget, books: Vec<BookId>) {
        if self.library.current.as_ref() == Some(&target.library) {
            self.library.offline = books.into_iter().collect();
        }
    }

    /// The tab that the book screen shows. Highlights and Review need a Mac that saves
    /// reading data, and a comic has no Highlights tab: they show Overview.
    pub fn shown_book_tab(&self) -> BookTab {
        let comic = self.book.detail.as_ref().is_some_and(super::is_comic);
        match self.book.book_tab {
            BookTab::Highlights | BookTab::Review if !self.can_save() => BookTab::Overview,
            BookTab::Highlights if comic => BookTab::Overview,
            tab => tab,
        }
    }

    /// The lines of the "More actions" menu of the shown book. While the book is on the
    /// connected device and this Mac saves reading data, "Remove from device" follows
    /// "Send to device again", as on the Details tab.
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

    /// The file of `book` on the connected device, for "Remove from device" of the menu.
    /// `None` without a connected device, or before the files of the book load.
    pub fn book_device_file(&self, book: BookId) -> Option<&DeviceFile> {
        let mount = &self.sync.device()?.mount_point;
        self.book
            .device_files_of(book)
            .iter()
            .find(|f| &f.mount == mount)
    }

    /// The Menu key on a book of the library or of Stats: the book is the book of the "More
    /// actions" menu, which opens over the screen that shows. The screen stays: no page of
    /// the book opens. The detail of another book goes, so that the menu waits for the
    /// detail of this one.
    pub fn hold_book_menu(&mut self, book: BookId) {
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

    /// True if the selected book is the book of a menu over the library or Stats of the
    /// library that shows ([`Self::hold_book_menu`]): a new list that does not list it
    /// keeps it. The Menu key on a finished book of another library on Stats switches the
    /// library, then holds the book; the first list of that library did not list the book
    /// (its filters, or its first page, left it out), and the menu lost its book and its
    /// detail: it stayed open with nothing in it. A switch of the library closes the menu,
    /// and its book belongs to the library before.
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

    /// The detail of the book of a menu that opened over the library or Stats
    /// ([`Self::hold_book_menu`]), once it is loaded.
    pub fn held_menu_detail(&self, book: BookId) -> Option<&BookDetail> {
        self.book
            .detail
            .as_ref()
            .filter(|d| d.row.id == book && self.book.is_selected(book))
    }

    /// The label of the device that holds `book` ("Kobo"), or `None` if no connected
    /// device holds it.
    pub fn book_device_label(&self, book: BookId) -> Option<String> {
        self.sync
            .on_device(book)
            .then(|| device_label(self.sync.device()))
    }

    /// The note under the progress field. It names the device that holds the book only if
    /// the next Readwyn → Device sync surely takes the progress to it: not a device that
    /// lacks progress to the device, and not a Kindle. A classic Kindle takes it only for a
    /// book that it opened, which the book page does not know (`docs/devices/kindle.md`).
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

    /// The title and the text of the alert of "Remove from library…" for the shown
    /// book, or `None` if no detail is loaded.
    pub fn book_remove_alert(&self) -> Option<(String, String)> {
        let detail = self.book.detail.as_ref()?;
        let library = self.library.current_library().map_or_else(
            || ryn_text::text!("book-the-library").to_owned(),
            |l| l.name.clone(),
        );
        let device = self.book_device_label(detail.row.id);
        Some(super::remove_alert(detail, &library, device.as_deref()))
    }

    /// The choices of the Shelves menu of `detail`: each shelf of the library, then the
    /// other shelves of the book. True marks a shelf that holds the book.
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

    /// A click on an author or a shelf of the book: the library shows the books of that
    /// author or shelf alone. The other filters go, and its filter turns on. The button
    /// says that it shows the books of its shelf: added to the filters that were on, the
    /// shelf would make the library show the books of two shelves (`docs/ui/accessibility.md`,
    /// "The robots"). The search stays. The front end then goes to the library, and reloads
    /// the list.
    pub fn show_in_library(&mut self, kind: FacetKind, value: &str) {
        self.library.clear_filters();
        if !self.library.facet_active(kind, value) {
            self.library.toggle_facet(kind, value);
        }
    }

    /// The highlights of `book` open. If the open list showed another book (`shown`), or
    /// no book, the colour filter clears: the new book shows all its colours.
    pub fn show_highlights_of(&mut self, shown: Option<BookId>, book: BookId) {
        if shown.is_none_or(|b| b != book) {
            self.notebook.color = None;
        }
    }

    /// "Open in Notebook": the Notebook shows the highlights of `book`. The front end then
    /// goes to the Notebook, and selects the book there.
    pub fn open_in_notebook(&mut self, book: BookId) {
        self.notebook.view = NotebookView::Highlights;
        self.notebook.book = Some(book);
    }

    /// A highlight was deleted: the toast says so, and offers the Undo. Returns what the
    /// Undo restores.
    pub fn apply_delete_annotation(
        &mut self,
        target: BookTarget,
        annotation: Annotation,
    ) -> UndoDelete {
        self.notices.info(deleted_highlight_text(Some(&annotation)));
        UndoDelete { target, annotation }
    }

    /// True if the toast offers the Undo of a delete: the toast `message` offered it, and
    /// it still shows.
    pub fn undo_offered(&self, message: u64) -> bool {
        self.book
            .pending_undos
            .last()
            .is_some_and(|pending| pending.message == Some(message))
            && self.notices.message.is_some()
    }

    /// If no message shows, takes the newest Undo that waits and gives the notices its
    /// message: the error of its last try, else the message of the delete. The front end
    /// shows the toast and offers the Undo in it ([`BookState::offer_undo_again`]).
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

    /// Gives the notices the message of a toast that offers `undo`: the error of its last try,
    /// else the message of the delete.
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
