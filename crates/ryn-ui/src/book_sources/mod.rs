//! The page of a source of books ("Readwyn Classics"): its grid, the page of one of its books, and
//! the notice of the downloads. The state is `ryn_view::book_sources`.

mod actions;
mod bar;
mod book;
mod menu;
mod notice;
mod screen;
mod tile;

use gpui::{App, FocusHandle, ListAlignment, ListState, ScrollHandle, Task, px};

pub(crate) use notice::notice_look;
pub(crate) use screen::ListKey;

/// What takes the focus in the next frame. If it does not show, the books take it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SourceFocus {
    Books,
    /// The first button of the notice.
    Notice,
    Genre,
    Download,
    /// The large button on the page of a book.
    PageAction,
}

pub(crate) struct SourceHandles {
    pub back: FocusHandle,
    pub notice: FocusHandle,
    pub genre: FocusHandle,
    pub download: FocusHandle,
    pub page_action: FocusHandle,
    pub question: FocusHandle,
}

pub(crate) struct SourcesDesk {
    /// The first item is the head of the page. Each other item is a line of the grid.
    pub list: ListState,
    pub list_key: Option<ListKey>,
    /// Each new list of books has another number.
    pub version: u64,
    pub cursor: Option<String>,
    pub cursor_shown: Option<String>,
    pub columns: usize,
    /// The book with the focus, and whether it was selected when the focus came to it.
    pub said_selected: Option<(String, bool)>,
    pub hovered: Option<String>,
    pub menu_book: Option<String>,
    pub focus: Option<SourceFocus>,
    /// "Back" has the focus until the first list comes.
    pub waits_for_books: bool,
    pub handles: SourceHandles,
    /// The status that says the page waits for the list and for the books of the library.
    pub opening: bool,
    pub said: Option<(u64, String)>,
    pub question: bool,
    pub description_open: bool,
    pub book_scroll: ScrollHandle,
    pub skeleton: bool,
    pub skeleton_timer: Task<()>,
    /// The books of the drawn tiles, whose covers load.
    pub drawn: Vec<String>,
    pub cover_timer: Task<()>,
    /// The requests to the queue on their way: an earlier look must not hide their result.
    pub sending: usize,
    /// Books came into the library of the window, and it did not load again since then.
    pub arrived: bool,
    pub fault_toast: Option<String>,
    /// The toast of a download that ended with a fault.
    pub end_toast: Option<String>,
    /// The window has the rail, so the user sees no section of the sidebar.
    pub rail: bool,
}

impl SourcesDesk {
    pub fn new(cx: &App) -> SourcesDesk {
        SourcesDesk {
            list: ListState::new(0, ListAlignment::Top, px(crate::library::grid::OVERDRAW)),
            list_key: None,
            version: 0,
            cursor: None,
            cursor_shown: None,
            columns: 1,
            said_selected: None,
            hovered: None,
            menu_book: None,
            focus: None,
            waits_for_books: false,
            handles: SourceHandles {
                back: cx.focus_handle().tab_stop(true),
                notice: cx.focus_handle().tab_stop(true),
                genre: cx.focus_handle().tab_stop(true),
                download: cx.focus_handle().tab_stop(true),
                page_action: cx.focus_handle().tab_stop(true),
                question: cx.focus_handle(),
            },
            opening: false,
            said: None,
            question: false,
            description_open: false,
            book_scroll: ScrollHandle::new(),
            skeleton: false,
            skeleton_timer: Task::ready(()),
            drawn: Vec::new(),
            cover_timer: Task::ready(()),
            sending: 0,
            arrived: false,
            fault_toast: None,
            end_toast: None,
            rail: false,
        }
    }
}
