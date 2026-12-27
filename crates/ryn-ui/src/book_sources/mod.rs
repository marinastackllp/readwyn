mod actions;
mod bar;
mod book;
mod menu;
mod notice;
mod screen;
mod tile;

use std::cell::Cell;
use std::rc::Rc;

use gpui::{App, FocusHandle, ListAlignment, ListState, ScrollHandle, Task, px};

pub(crate) use notice::notice_look;
pub(crate) use screen::ListKey;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SourceFocus {
    Books,
    Notice,
    Genre,
    Download,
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
    pub version: u64,
    pub cursor: Option<String>,
    pub cursor_shown: Option<String>,
    pub columns: usize,
    pub said_selected: Option<(String, bool)>,
    pub hovered: Option<String>,
    pub menu_book: Option<String>,
    pub focus: Option<SourceFocus>,
    pub waits_for_books: bool,
    pub handles: SourceHandles,
    /// In the last frame, the buttons of the head were under its words, at the left edge.
    pub controls_under: Rc<Cell<bool>>,
    pub opening: bool,
    pub said: Option<(u64, String)>,
    pub question: bool,
    pub description_open: bool,
    pub book_scroll: ScrollHandle,
    pub skeleton: bool,
    pub skeleton_timer: Task<()>,
    pub drawn: Vec<String>,
    pub cover_timer: Task<()>,
    /// The requests to the queue on their way: an earlier look must not hide their result.
    pub sending: usize,
    pub arrived: bool,
    pub fault_toast: Option<String>,
    pub end_toast: Option<String>,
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
            controls_under: Rc::default(),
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
