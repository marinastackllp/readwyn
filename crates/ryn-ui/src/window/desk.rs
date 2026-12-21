//! The state of the library window, grouped by what it serves: the state that only the
//! desktop needs, the input fields, the focus handles, the running tasks, the lists, and
//! what one run of the window remembers.

use gpui::AppContext as _;
use gpui::{Context, Entity, FocusHandle, ListState, ScrollHandle, Subscription, Task};
use ryn_api::BookId;

use super::LibraryWindow;
use crate::import::file_drop::{FileDrag, Pulse};
use crate::input::TextInput;
use crate::library::grid::BooksListKey;
use crate::library3d::window::{Places, PreparedReader};
use crate::series::page::SeriesListKey;

/// A menu that floats over the screen. One is open at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Libraries,
    /// The menu of the arrow of "Add books" (`LibraryAddMenu.dc.html`).
    AddBooks,
    Filter,
    Sort,
    Status,
    More,
    Shelves,
    NotebookExport,
    Cover,
    Spine,
    Language,
    Voice,
    Section,
    AddIdentifier,
    SelectionStatus,
    SelectionShelves,
    SelectionMore,
    SmartMatch,
    /// The field of a rule of the sheet of a smart shelf, by the place of the rule.
    SmartField(usize),
    SmartCondition(usize),
    SmartValue(usize),
    MergeCover,
    /// The menu of the device card of the sidebar: Sync and Eject device
    /// (`LibraryDeviceMenu.dc.html`).
    Device,
    /// The colour menu of the highlight row of this index on the Highlights tab of a book
    /// (`BookHighlightsColour.dc.html`).
    HighlightColour(usize),
    /// A menu that a right click on a book opens over the library or the page of a series,
    /// at its place (`LibraryBookMenu.dc.html`, `crate::library::book_menu`).
    Library(LibraryMenu, MenuSpot),
}

/// Where an eject started, so that the focus goes to its place when the eject ends
/// (`LibraryWindow::ejected`).
#[derive(Debug, Clone)]
pub(crate) enum EjectFrom {
    /// The eject button of the head of the device card: the card becomes the card without a
    /// device, and the focus goes to Sync of the sidebar.
    Card,
    /// "Eject device" of the toast after a send, after the alert of a write: the focus goes
    /// back where it was before the toast took it (More actions of the page of the book).
    /// Without the alert, it goes back as the eject starts (`LibraryWindow::eject_from_toast`).
    Toast(Option<FocusHandle>),
}

/// The menus that a right click on a book opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryMenu {
    /// The menu of one book (`ryn_view::library::book_menu`).
    Book,
    /// "Add to shelf…" of the menu of one book: the shelves menu of the book takes its
    /// place.
    Shelves,
    /// The "…" menu of the selection bar: the right click was on a selected book.
    Selection,
}

/// Where a menu of [`Menu::Library`] opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuSpot {
    /// At the pointer: a point of the window, in whole pixels.
    Pointer(i32, i32),
    /// At the tile or the row of a book: the key of the menu on the book under the
    /// keyboard cursor.
    Book(BookId),
}

/// The state of the window that only the desktop needs: the open menu, the hover, the drag
/// of files, and the count of the messages.
#[derive(Default)]
pub struct LibraryDesk {
    pub menu: Option<Menu>,
    /// The whole sidebar shows over the window, from "Show sidebar" of the rail
    /// (`LibraryLarger200.dc.html`, right).
    pub sidebar_open: bool,
    pub hovered_highlight: Option<usize>,
    /// The highlight whose row has the keyboard focus: its actions show, as under the
    /// pointer.
    pub focused_highlight: Option<usize>,
    pub hovered_word: Option<usize>,
    /// The group of saved words whose row has the keyboard focus.
    pub focused_word: Option<usize>,
    /// The file of the last export of the Notebook, with the number of its message: that
    /// toast shows "Show in Finder" (`NotebookExported.dc.html`).
    pub exported: Option<(u64, std::path::PathBuf)>,
    pub(crate) drag: Option<FileDrag>,
    pub(crate) pulse: Option<Pulse>,
    /// Counts the messages, so a timer hides only the message it was set for.
    pub message_seq: u64,
    /// The pointer is on the toast, or the focus is in it: the toast stays.
    pub toast_hovered: bool,
    pub toast_focused: std::cell::Cell<bool>,
    /// The book that the keyboard cursor of the grid and the list moved to.
    pub book_cursor: Option<ryn_api::BookId>,
    /// The book under the cursor at the last frame, and the columns of the grid.
    pub cursor_shown: Option<ryn_api::BookId>,
    pub book_columns: usize,
    /// What a live status says until the window is active again: "Opening the file
    /// chooser…" while the system opens its chooser (`LibraryWindow::say_chooser_opens`).
    pub(crate) announcement: Option<&'static str>,
    /// The pause after a letter of the search: while it runs, the status of the results
    /// says nothing (`LibraryWindow::search_typed`). Otherwise the status says a result
    /// after each letter, and the results of the letters before in the middle of the typing
    /// (`docs/ui/accessibility.md`, "The robots").
    pub(crate) search_pause: Option<Task<()>>,
    /// Stats opened from the sidebar: its first control, the range tabs, takes the focus
    /// at the next render of Stats, which holds their focus handle
    /// (`LibraryWindow::render_stats`).
    pub(crate) focus_stats: bool,
    /// The clock, the press, and the music of the story of year in review.
    pub(crate) story: crate::stats::story::StoryDesk,
    /// The search takes the focus at the next frame: the story of the year that the card
    /// of the library opened closed, and the card went with it
    /// (`LibraryWindow::close_story`).
    pub(crate) focus_search: bool,
    /// The device that the live status of the window says, by its number
    /// (`ryn_view::sync::SyncState::device_seq`), and the words, which stay as they were
    /// when the status appeared (`LibraryWindow::follow_device_status`).
    pub(crate) device_said: Option<(u64, String)>,
    /// The count of F1 in the library window: each press is a new live status that says
    /// the keys of the window (`LibraryWindow::say_window_keys`).
    pub(crate) keys_said: u64,
    /// The words of the last F1: the keys of what showed at the press. They stay as they
    /// were, so that a later change of the screen does not change the status.
    pub(crate) keys_words: String,
    /// The title of the window that the platform has: the window of another computer
    /// names it (`LibraryWindow::follow_window_title`).
    pub(crate) window_title: Option<String>,
    /// The live status of the libraries of another computer, by its number, and its words
    /// (`LibraryWindow::follow_window_title`).
    pub(crate) remote_said: Option<(u64, String)>,
    /// The live status of the last request to pair, by its number, and its words
    /// (`LibraryWindow::follow_pair_requests`).
    pub(crate) request_said: Option<(u64, String)>,
    /// The ids of the requests to pair that a live status already said.
    pub(crate) requests_heard: Vec<String>,
    /// Numbers the live statuses of the remote libraries and of the requests: each new
    /// one is a new node, which a screen reader says.
    pub(crate) status_seq: u64,
    /// The eject that runs, if it started from the device card or from the toast.
    pub(crate) eject_from: Option<EjectFrom>,
    /// "Eject device" of the toast takes the focus at the next frame
    /// (`LibraryWindow::sent_to_device`).
    pub(crate) focus_offer: bool,
    /// The control that had the focus before "Eject device" of the toast took it: Dismiss,
    /// Escape, and the end of the eject give the focus back to it.
    pub(crate) offer_back: Option<FocusHandle>,
    /// "Open" of Settings › Libraries: the library that the window now shows, and the
    /// version of the rows as it opened. A live status says it once the window is active
    /// and its books came (`LibraryWindow::follow_opened_library`).
    pub(crate) opened_pending: Option<(ryn_api::LibraryId, u64)>,
    /// The live status of the library that "Open" of Settings › Libraries showed, by its
    /// number ([`Self::status_seq`]): the library and the words. It goes when the window
    /// shows another library.
    pub(crate) opened_said: Option<(u64, ryn_api::LibraryId, String)>,
    /// The book of the grid or the list under the pointer, and the book whose tile or row
    /// has the keyboard focus: each shows the send button of a book that is not on the device
    /// (`LibraryOnDevice.dc.html`).
    pub hovered_book: Option<ryn_api::BookId>,
    pub focused_book: Option<ryn_api::BookId>,
    /// The widths of the columns of the list, as they were measured for its rows.
    pub(crate) table: Option<crate::library::grid::TableColumns>,
    /// The folder of the files of the last "Add books": the next chooser of "Add books"
    /// opens there (`crate::start_folder`).
    pub(crate) books_folder: Option<std::path::PathBuf>,
    /// The folder of the last image of a cover or a spine that the chooser gave.
    pub(crate) images_folder: Option<std::path::PathBuf>,
    /// The folder of the last Goodreads export that the chooser gave.
    pub(crate) goodreads_folder: Option<std::path::PathBuf>,
    /// The room of the search field of the library in the last frame: "Add books" drops
    /// its label when the field has no room for its placeholder (`crate::library::toolbar`).
    pub(crate) search_room: crate::library::toolbar::SearchRooms,
    /// The changes of the held toasts, oldest first, by the id of
    /// `ryn_view::toasts::HeldToast` (`docs/ui/components.md`, "The toast stack").
    pub(crate) held: Vec<HeldEntry>,
}

/// The change of a held toast, for the backend.
pub(crate) type HeldRun = Box<dyn FnOnce(&dyn ryn_api::Backend) -> ryn_api::ApiResult<()> + Send>;
/// What runs after the change of a held toast, with true if the change worked.
pub(crate) type HeldDone = Box<dyn FnOnce(&mut LibraryWindow, bool, &mut Context<LibraryWindow>)>;
/// What Undo of a held toast runs in place of its change.
pub(crate) type HeldUndo = Box<dyn FnOnce(&mut LibraryWindow, &mut Context<LibraryWindow>)>;

/// A change that a held toast holds: what goes to the backend when the toast ends, what
/// runs after it, and what Undo runs in its place (`LibraryWindow::hold_change`).
pub(crate) struct HeldEntry {
    /// The id of the toast in `ryn_view::state::Notices::held`.
    pub(crate) id: u64,
    pub(crate) run: HeldRun,
    pub(crate) done: HeldDone,
    pub(crate) undo: HeldUndo,
    /// The toast, to know whether the focus is in it.
    pub(crate) focus: FocusHandle,
    /// The pointer is on the toast, or the focus is in it: the toast stays.
    pub(crate) hovered: bool,
    pub(crate) focused: std::cell::Cell<bool>,
    /// The end of the toast, 5 seconds after it shows.
    pub(crate) _timer: Task<()>,
}

impl LibraryDesk {
    /// Opens `menu`, or closes it if it is open. One menu is open at a time.
    pub fn toggle(&mut self, menu: Menu) {
        self.menu = if self.menu == Some(menu) {
            None
        } else {
            Some(menu)
        };
    }

    /// True if no letter of the search came in the last `SEARCH_PAUSE`.
    pub fn search_settled(&self) -> bool {
        self.search_pause.is_none()
    }
}

/// The input fields of the library window.
pub(crate) struct WindowInputs {
    pub(crate) search: Entity<TextInput>,
    pub(crate) shelf_name: Entity<TextInput>,
    pub(crate) author_find: Entity<TextInput>,
    pub(crate) tag_find: Entity<TextInput>,
    pub(crate) review: Entity<TextInput>,
    pub(crate) progress: Entity<TextInput>,
    /// The name of the device on the Sync screen (`SyncRename.dc.html`).
    pub(crate) device_name: Entity<TextInput>,
}

impl WindowInputs {
    /// Makes the input fields of the window.
    pub(crate) fn new(cx: &mut Context<LibraryWindow>) -> WindowInputs {
        // The window opens on the search, and the search says that F1 says the keys of the
        // window (`docs/ui/accessibility.md`, "The robots").
        let search = cx.new(|cx| {
            TextInput::new(ryn_text::text!("window-search-placeholder"), cx)
                .bare()
                .passes_arrows()
                .a11y_label(ryn_text::text!("window-search-spoken"))
                .a11y_description(ryn_text::text!("window-search-description"))
        });
        let shelf_name =
            cx.new(|cx| TextInput::new(ryn_text::text!("window-shelf-name-placeholder"), cx));
        let author_find = cx
            .new(|cx| TextInput::new(ryn_text::text!("window-find-author-placeholder"), cx).bare());
        let tag_find =
            cx.new(|cx| TextInput::new(ryn_text::text!("window-find-tag-placeholder"), cx).bare());
        let review = cx.new(|cx| {
            TextInput::multiline(ryn_text::text!("window-review-placeholder"), cx)
                .bare()
                .min_height(156.)
        });
        // The 64 px field of Progress shows its number at its right edge (`BookDetails.dc.html`).
        let progress = cx.new(|cx| TextInput::new("0", cx).bare().align_right());
        let device_name = cx.new(|cx| {
            TextInput::new("", cx)
                .bare()
                .a11y_label(ryn_text::text!("sync-screen-device-name"))
        });
        WindowInputs {
            search,
            shelf_name,
            author_find,
            tag_find,
            review,
            progress,
            device_name,
        }
    }
}

/// The focus handles of the library window, and the requests to move the focus at the next
/// frame.
pub(crate) struct WindowFocus {
    pub(crate) main: FocusHandle,
    /// True until the reader that just opened has the keyboard focus.
    pub(crate) focus_reader: bool,
    /// The window takes the keyboard focus at the next frame: the focused field of a
    /// sheet went away without a window to give the focus back (a save with Return).
    pub(crate) focus_window: bool,
    /// The story of year in review takes the keyboard focus at the next frame.
    pub(crate) focus_story: bool,
    pub(crate) story_focus: FocusHandle,
    pub(crate) sync_focus: FocusHandle,
    /// The lines of the review of a sync: one tab stop, on the line under the cursor.
    pub(crate) sync_lines: FocusHandle,
    /// "Eject device", the first control of the Sync screen: the focus of the screen when
    /// it opens from the sidebar.
    pub(crate) sync_eject: FocusHandle,
    /// "Rename…" of the device box of the Sync screen: the focus goes back to it when the
    /// edit of the name ends.
    pub(crate) sync_rename: FocusHandle,
    /// Sync of the sidebar: the focus goes to it after "Eject device" of the menu of the
    /// device card.
    pub(crate) nav_sync: FocusHandle,
    /// The "…" button of the device card: Escape in its menu gives the focus back to it.
    pub(crate) device_more: FocusHandle,
    /// "Eject device" of the toast after a send.
    pub(crate) toast_eject: FocusHandle,
    /// The buttons of the direction cards of the Sync screen, Device → Readwyn then
    /// Readwyn → Device: the button of the applied direction takes the focus from its
    /// card when the card shows the result (`LibraryWindow::apply_sync`).
    pub(crate) sync_directions: [FocusHandle; 2],
    /// The direction cards of the Sync screen, in the same order: the card of the applied
    /// direction holds the focus while the sync runs (`LibraryWindow::apply_sync`).
    pub(crate) sync_cards: [FocusHandle; 2],
    /// The card of this direction shows the result of the sync in the frame that is drawn
    /// now: its button takes the focus after that frame (`LibraryWindow::render_sync`).
    pub(crate) sync_result: Option<ryn_api::SyncDirection>,
    /// The window takes the keyboard focus back in the next frame: the sheet of a smart
    /// shelf closed after a save.
    pub(crate) smart_focus_back: bool,
    pub(crate) find_covers_focus: FocusHandle,
    pub(crate) fetch_details_focus: FocusHandle,
    /// The toast, to know whether the focus is in it.
    pub(crate) toast: FocusHandle,
    /// The books of the grid and the list: one tab stop, on the tile of the cursor.
    pub(crate) books: FocusHandle,
    /// "Add books" of the welcome: the home of the focus while the welcome shows
    /// (`LibraryWindow::set_focus_home`).
    pub(crate) welcome: FocusHandle,
    /// The status tabs of the library (All, Reading, …): one tab stop, on the chosen tab.
    pub(crate) status_tabs: FocusHandle,
    /// Grid and List: one tab stop, on the chosen layout.
    pub(crate) layout_tabs: FocusHandle,
    /// The first control of the Filter panel: "New smart shelf", else the first shelf. The
    /// panel opens on its shelves, not on "Find a tag" (`docs/ui/accessibility.md`, "The
    /// robots").
    pub(crate) filter_first: FocusHandle,
    /// The alert of a quit while an import from calibre runs (`crate::window::quit`).
    pub(crate) quit_alert: FocusHandle,
}

impl WindowFocus {
    /// The focus handle of the button of the direction card of `direction`.
    pub(crate) fn sync_direction(&self, direction: ryn_api::SyncDirection) -> &FocusHandle {
        match direction {
            ryn_api::SyncDirection::FromDevice => &self.sync_directions[0],
            ryn_api::SyncDirection::ToDevice => &self.sync_directions[1],
        }
    }

    /// The focus handle of the direction card of `direction`.
    pub(crate) fn sync_card(&self, direction: ryn_api::SyncDirection) -> &FocusHandle {
        match direction {
            ryn_api::SyncDirection::FromDevice => &self.sync_cards[0],
            ryn_api::SyncDirection::ToDevice => &self.sync_cards[1],
        }
    }
}

/// The subscriptions and the tasks that the window keeps alive.
pub(crate) struct WindowWatches {
    pub(crate) _subscriptions: Vec<Subscription>,
    pub(crate) _device_watch: Task<()>,
    pub(crate) _review_card_watch: Task<()>,
    pub(crate) _update_watch: Task<()>,
    pub(crate) _server_watch: Task<()>,
    pub(crate) _jobs_watch: Task<()>,
    pub(crate) _message_timer: Task<()>,
    pub(crate) _reader_subscription: Option<Subscription>,
    pub(crate) _comic_subscription: Option<Subscription>,
    /// The next load of the languages while a font of a script downloads.
    pub(crate) _languages_poll: Task<()>,
    /// The poll of the progress of "Add books" while a run goes on (`import/progress.rs`).
    pub(crate) _add_poll: Task<()>,
}

/// The lists and the scroll positions of the library window.
pub(crate) struct WindowLists {
    pub(crate) books_list: ListState,
    pub(crate) books_list_key: Option<BooksListKey>,
    pub(crate) series_list: ListState,
    pub(crate) series_list_key: Option<SeriesListKey>,
    /// Counts the pages of a series that came in, so the lines measure again.
    pub(crate) series_version: u64,
    /// The dropped book that the books list scrolls to once it has its lines.
    pub(crate) reveal: Option<BookId>,
    pub(crate) book_scroll: ScrollHandle,
    pub(crate) stats_scroll: ScrollHandle,
    pub(crate) sync_scroll: ScrollHandle,
    pub(crate) review_scroll: ScrollHandle,
    /// The findings of Clean up, and where they draw their first ignored finding
    /// (`LibraryWindow::reveal_ignored_findings`).
    pub(crate) health_scroll: ScrollHandle,
    pub(crate) first_ignored: crate::ui::Drawn,
}

/// What one run of the library window remembers.
pub(crate) struct WindowSession {
    pub(crate) after_open: Option<String>,
    /// True if the reader starts listening once it shows: "Listen in the reader" of an
    /// audiobook.
    pub(crate) listen_after_open: bool,
    pub(crate) started: ryn_api::Timestamp,
    pub(crate) run_entered: bool,
    pub(crate) run_wait: Option<String>,
}

/// What the window keeps for the 3D library.
pub(crate) struct Library3dHost {
    pub(crate) _subscription: Option<Subscription>,
    pub(crate) places: Places,
    /// True while the window may have the frame encoder of a 3D library.
    pub(crate) encoder: bool,
    pub(crate) prepared: Option<PreparedReader>,
}

#[cfg(test)]
#[path = "desk_tests.rs"]
mod tests;
