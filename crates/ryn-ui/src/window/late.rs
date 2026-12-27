use super::desk::Menu;
use super::prelude::*;
use crate::book::submenus::MoreSub;
use crate::input::{FocusedField, focused_field};

/// The sheet covers no layer and no text that came after the request.
#[derive(Debug, Clone)]
pub(crate) struct AskedAt {
    library: Option<LibraryId>,
    screen: Screen,
    menu: Option<Menu>,
    submenu: Option<MoreSub>,
    sidebar_over: bool,
    field: Option<FocusedField>,
    search: FocusedField,
    searches_asked: u64,
}

type OpenLate = Box<dyn FnOnce(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>)>;

pub(crate) struct LateEdit {
    pub(crate) at: AskedAt,
    pub(crate) open: OpenLate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Late {
    Opens,
    /// Until the user closes the other layer or leaves the text field.
    Waits,
    Ends,
}

/// `new` opened after the request.
fn covers<T: PartialEq>(new: Option<T>, asked: Option<T>) -> bool {
    new.is_some() && new != asked
}

impl LibraryWindow {
    pub(crate) fn asked_at(&self, window: &Window, cx: &App) -> AskedAt {
        AskedAt {
            library: self.library(),
            screen: self.state.screen,
            menu: self.desk.menu,
            submenu: self.book.more_sub.open(),
            sidebar_over: self.desk.sidebar_open,
            field: focused_field(window, cx),
            search: self.inputs.search.read(cx).into(),
            searches_asked: self.desk.searches_asked.get(),
        }
    }

    /// `covered`: this frame shows a sheet or an alert.
    pub(crate) fn late(&self, asked: &AskedAt, covered: bool, window: &Window, cx: &App) -> Late {
        let now = self.asked_at(window, cx);
        let of_a_book = matches!(asked.menu, Some(Menu::More | Menu::Library(..)));
        if now.library != asked.library
            || now.screen != asked.screen
            || self.an_edit_sheet_is_open()
            || (of_a_book && now.menu != asked.menu)
        {
            return Late::Ends;
        }
        let in_free_search =
            now.searches_asked == asked.searches_asked && now.field.as_ref() == Some(&asked.search);
        let covered = covered
            || covers(now.menu, asked.menu)
            || (now.menu.is_some() && covers(now.submenu, asked.submenu))
            || (now.sidebar_over && !asked.sidebar_over)
            || (!in_free_search && covers(now.field, asked.field.clone()));
        if covered { Late::Waits } else { Late::Opens }
    }

    pub(super) fn open_late_edits(
        &mut self,
        covered: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_waiting_edit(covered, window, cx);
        let Some(late) = self.desk.late_edit.take() else {
            return;
        };
        match self.late(&late.at, covered, window, cx) {
            Late::Opens => (late.open)(self, window, cx),
            Late::Waits => self.desk.late_edit = Some(late),
            Late::Ends => {}
        }
    }
}
