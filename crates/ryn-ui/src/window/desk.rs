use gpui::AppContext as _;
use gpui::{Context, Entity, FocusHandle, ListState, ScrollHandle, Subscription, Task};
use ryn_api::{BookId, LibraryId};

use ryn_view::failure::Step;
use ryn_view::open_stores::Touched;

use super::LibraryWindow;
use crate::import::file_drop::{FileDrag, Pulse};
use crate::input::TextInput;
use crate::library::grid::BooksListKey;
use crate::library3d::window::{Places, PreparedReader};
use crate::series::page::SeriesListKey;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Libraries,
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
    SmartField(usize),
    SmartCondition(usize),
    SmartValue(usize),
    MergeCover,
    Device,
    HighlightColour(usize),
    Library(LibraryMenu, MenuSpot),
    SourceGenre,
    /// The book is `SourcesDesk::menu_book`.
    SourceBook(SourceMenuSpot),
}

#[derive(Debug, Clone)]
pub(crate) enum EjectFrom {
    Card,
    Toast(Option<FocusHandle>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryMenu {
    Book,
    Shelves,
    Selection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuSpot {
    Pointer(i32, i32),
    Book(BookId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceMenuSpot {
    Pointer(i32, i32),
    Tile,
}

#[derive(Default)]
pub struct LibraryDesk {
    pub menu: Option<Menu>,
    pub sidebar_open: bool,
    pub hovered_highlight: Option<usize>,
    pub focused_highlight: Option<usize>,
    pub hovered_word: Option<usize>,
    pub focused_word: Option<usize>,
    pub exported: Option<(u64, std::path::PathBuf)>,
    pub(crate) drag: Option<FileDrag>,
    pub(crate) pulse: Option<Pulse>,
    pub message_seq: u64,
    pub toast_hovered: std::cell::Cell<bool>,
    pub toast_focused: std::cell::Cell<bool>,
    pub(crate) toast_left: Option<ToastLeft>,
    pub(crate) held_left: bool,
    pub book_cursor: Option<ryn_api::BookId>,
    pub cursor_shown: Option<ryn_api::BookId>,
    pub book_columns: usize,
    pub(crate) announcement: Option<&'static str>,
    /// Without the pause, the status says a result after each letter, in the middle of the typing.
    pub(crate) search_pause: Option<Task<()>>,
    pub(crate) focus_stats: bool,
    pub(crate) story: crate::stats::story::StoryDesk,
    pub(crate) focus_search: bool,
    pub(crate) device_said: Option<(u64, String)>,
    pub(crate) keys_said: u64,
    /// Kept from the press, so that a later change of the screen does not change the status.
    pub(crate) keys_words: String,
    pub(crate) window_title: Option<String>,
    pub(crate) remote_said: Option<(u64, String)>,
    pub(crate) request_said: Option<(u64, String)>,
    pub(crate) requests_heard: Vec<String>,
    /// Each new status is a new node, which a screen reader says.
    pub(crate) status_seq: u64,
    pub(crate) eject_from: Option<EjectFrom>,
    pub(crate) focus_offer: bool,
    pub(crate) focus_when_offer_waited: Option<Option<FocusHandle>>,
    pub(crate) offer_back: Option<FocusHandle>,
    pub(crate) opened_pending: Option<(ryn_api::LibraryId, u64)>,
    pub(crate) opened_said: Option<(u64, ryn_api::LibraryId, String)>,
    pub hovered_book: Option<ryn_api::BookId>,
    pub(crate) table: Option<crate::library::grid::TableColumns>,
    pub(crate) books_folder: Option<std::path::PathBuf>,
    pub(crate) images_folder: Option<std::path::PathBuf>,
    pub(crate) goodreads_folder: Option<std::path::PathBuf>,
    pub(crate) search_room: crate::library::toolbar::SearchRooms,
    pub(crate) held: Vec<HeldEntry>,
    pub(crate) late_edit: Option<super::late::LateEdit>,
    pub(crate) mouse_down: Vec<gpui::MouseButton>,
    pub(crate) last_act: super::late::LastAct,
    pub(crate) options_again: Option<Task<()>>,
}

pub(crate) struct ToastLeft {
    pub(crate) message: u64,
    pub(crate) place: FocusHandle,
    pub(crate) surface: FocusHandle,
    pub(crate) went_to: Option<FocusHandle>,
    pub(crate) field_acts: u64,
}

pub(crate) type HeldRun = Box<dyn FnOnce(&dyn ryn_api::Backend) -> ryn_api::ApiResult<()> + Send>;
pub(crate) type HeldDone = Box<dyn FnOnce(&mut LibraryWindow, bool, &mut Context<LibraryWindow>)>;
pub(crate) type HeldUndo = Box<dyn FnOnce(&mut LibraryWindow, &mut Context<LibraryWindow>)>;

pub(crate) struct HeldEntry {
    pub(crate) id: u64,
    pub(crate) step: Step,
    pub(crate) removes_from: Option<LibraryId>,
    pub(crate) touched: Touched,
    pub(crate) run: HeldRun,
    pub(crate) done: HeldDone,
    pub(crate) undo: HeldUndo,
    pub(crate) focus: FocusHandle,
    pub(crate) hovered: bool,
    pub(crate) focused: std::cell::Cell<bool>,
    pub(crate) _timer: Task<()>,
}

impl LibraryDesk {
    pub fn toggle(&mut self, menu: Menu) {
        self.menu = if self.menu == Some(menu) {
            None
        } else {
            Some(menu)
        };
    }

    pub fn search_settled(&self) -> bool {
        self.search_pause.is_none()
    }
}

pub(crate) struct WindowInputs {
    pub(crate) search: Entity<TextInput>,
    pub(crate) shelf_name: Entity<TextInput>,
    pub(crate) author_find: Entity<TextInput>,
    pub(crate) tag_find: Entity<TextInput>,
    pub(crate) review: Entity<TextInput>,
    pub(crate) progress: Entity<TextInput>,
    pub(crate) device_name: Entity<TextInput>,
}

impl WindowInputs {
    pub(crate) fn new(cx: &mut Context<LibraryWindow>) -> WindowInputs {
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

pub(crate) struct WindowFocus {
    pub(crate) main: FocusHandle,
    pub(crate) focus_reader: bool,
    pub(crate) focus_window: bool,
    pub(crate) focus_story: bool,
    pub(crate) story_focus: FocusHandle,
    pub(crate) sync_focus: FocusHandle,
    pub(crate) sync_lines: FocusHandle,
    pub(crate) sync_eject: FocusHandle,
    pub(crate) sync_rename: FocusHandle,
    pub(crate) nav_sync: FocusHandle,
    pub(crate) device_more: FocusHandle,
    pub(crate) toast_eject: FocusHandle,
    pub(crate) toast_undo: FocusHandle,
    pub(crate) toast_reveal: FocusHandle,
    pub(crate) toast_dismiss: FocusHandle,
    pub(crate) refused_note: FocusHandle,
    pub(crate) refused_note_copy: FocusHandle,
    pub(crate) refused_note_dismiss: FocusHandle,
    pub(crate) sync_directions: [FocusHandle; 2],
    pub(crate) sync_cards: [FocusHandle; 2],
    pub(crate) sync_result: Option<ryn_api::SyncDirection>,
    pub(crate) smart_focus_back: bool,
    pub(crate) find_covers_focus: FocusHandle,
    pub(crate) fetch_details_focus: FocusHandle,
    pub(crate) replace_found: FocusHandle,
    pub(crate) toast: FocusHandle,
    pub(crate) books: FocusHandle,
    pub(crate) welcome: FocusHandle,
    pub(crate) status_tabs: FocusHandle,
    pub(crate) layout_tabs: FocusHandle,
    pub(crate) filter_first: FocusHandle,
    pub(crate) quit_alert: FocusHandle,
}

impl WindowFocus {
    pub(crate) fn sync_direction(&self, direction: ryn_api::SyncDirection) -> &FocusHandle {
        match direction {
            ryn_api::SyncDirection::FromDevice => &self.sync_directions[0],
            ryn_api::SyncDirection::ToDevice => &self.sync_directions[1],
        }
    }

    pub(crate) fn sync_card(&self, direction: ryn_api::SyncDirection) -> &FocusHandle {
        match direction {
            ryn_api::SyncDirection::FromDevice => &self.sync_cards[0],
            ryn_api::SyncDirection::ToDevice => &self.sync_cards[1],
        }
    }
}

pub(crate) struct WindowWatches {
    pub(crate) _subscriptions: Vec<Subscription>,
    pub(crate) _device_watch: Task<()>,
    pub(crate) _review_card_watch: Task<()>,
    pub(crate) _update_watch: Task<()>,
    pub(crate) _server_watch: Task<()>,
    pub(crate) _jobs_watch: Task<()>,
    pub(crate) _book_queue_watch: Task<()>,
    pub(crate) _message_timer: Task<()>,
    pub(crate) _reader_subscription: Option<Subscription>,
    pub(crate) _comic_subscription: Option<Subscription>,
    pub(crate) _languages_poll: Task<()>,
    pub(crate) _add_poll: Task<()>,
}

pub(crate) struct WindowLists {
    pub(crate) books_list: ListState,
    pub(crate) books_list_key: Option<BooksListKey>,
    pub(crate) series_list: ListState,
    pub(crate) series_list_key: Option<SeriesListKey>,
    pub(crate) series_version: u64,
    pub(crate) reveal: Option<BookId>,
    pub(crate) book_scroll: ScrollHandle,
    pub(crate) stats_scroll: ScrollHandle,
    pub(crate) sync_scroll: ScrollHandle,
    pub(crate) review_scroll: ScrollHandle,
    pub(crate) health_scroll: ScrollHandle,
    pub(crate) first_ignored: crate::ui::Drawn,
}

pub(crate) struct WindowSession {
    pub(crate) after_open: Option<String>,
    pub(crate) started: ryn_api::Timestamp,
    pub(crate) run_entered: bool,
    pub(crate) run_wait: Option<String>,
}

pub(crate) struct Library3dHost {
    pub(crate) _subscription: Option<Subscription>,
    pub(crate) places: Places,
    pub(crate) encoder: bool,
    pub(crate) prepared: Option<PreparedReader>,
}

#[cfg(test)]
#[path = "desk_tests.rs"]
mod tests;
