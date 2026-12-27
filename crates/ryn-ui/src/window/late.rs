use std::rc::Rc;

use gpui::{DispatchPhase, MouseDownEvent, MouseMoveEvent, MouseUpEvent, canvas};

use super::desk::Menu;
use super::prelude::*;
use crate::book::submenus::MoreSub;
use crate::input::{FocusedField, focused_field};

/// If the sheet opened at the moment when the user leaves a field or closes a layer, it would take
/// the click or the key of that act. So neither act opens it.
#[derive(Debug, Clone)]
pub(crate) struct AskedAt {
    library: Option<LibraryId>,
    screen: Screen,
    menu: Option<Menu>,
    /// A submenu that opened only because the pointer is above its item does not count.
    submenu: Option<MoreSub>,
    sidebar_over: bool,
    field: Option<FocusedField>,
    search: FocusedField,
    searches_asked: u64,
}

type OpenLate = Box<dyn FnOnce(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>)>;

pub(crate) struct LateEdit {
    pub(crate) at: Rc<AskedAt>,
    /// `None` until the reply.
    pub(crate) open: Option<OpenLate>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Late {
    Opens,
    /// For the details, or for the release of the mouse button, whose click can end the request.
    Waits,
    Ends,
}

fn is_new<T: PartialEq>(new: &Option<T>, asked: &Option<T>) -> bool {
    new.is_some() && new != asked
}

impl LibraryWindow {
    pub(crate) fn asked_at(&self, window: &Window, cx: &App) -> AskedAt {
        let submenus = &self.book.more_sub;
        AskedAt {
            library: self.library(),
            screen: self.state.screen,
            menu: self.desk.menu,
            submenu: submenus.open().filter(|_| submenus.focused()),
            sidebar_over: self.desk.sidebar_open,
            field: focused_field(window, cx),
            search: self.inputs.search.read(cx).into(),
            searches_asked: self.desk.searches_asked.get(),
        }
    }

    /// Each frame of the wait calls it: a field that the user left again leaves no trace. `ready`:
    /// the details are here. `covered`: this frame shows a sheet or an alert.
    pub(crate) fn late(
        &self,
        asked: &AskedAt,
        ready: bool,
        covered: bool,
        window: &Window,
        cx: &App,
    ) -> Late {
        let now = self.asked_at(window, cx);
        let of_a_book = matches!(asked.menu, Some(Menu::More | Menu::Library(..)));
        let in_free_search =
            now.searches_asked == asked.searches_asked && now.field.as_ref() == Some(&asked.search);
        let went_on = now.library != asked.library
            || now.screen != asked.screen
            || (of_a_book && now.menu != asked.menu)
            || (!in_free_search && is_new(&now.field, &asked.field));
        let covered = covered
            || is_new(&now.menu, &asked.menu)
            || (now.menu.is_some() && is_new(&now.submenu, &asked.submenu))
            || (now.sidebar_over && !asked.sidebar_over);
        if went_on || (ready && covered) {
            Late::Ends
        } else if !ready || self.desk.mouse_is_down {
            Late::Waits
        } else {
            Late::Opens
        }
    }

    pub(super) fn open_late_edits(
        &mut self,
        covered: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_waiting_edit(covered, window, cx);
        let Some(edit) = &mut self.desk.late_edit else {
            return;
        };
        let at = edit.at.clone();
        let open = edit.open.take();
        match self.late(&at, open.is_some(), covered, window, cx) {
            Late::Opens => {
                if let Some(open) = open {
                    open(self, window, cx)
                }
            }
            Late::Waits => self.desk.late_edit = Some(LateEdit { at, open }),
            Late::Ends => self.desk.late_edit = None,
        }
    }

    pub(super) fn watch_the_mouse_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity().downgrade();
        let set = move |is_down: bool, phase: DispatchPhase, cx: &mut App| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let _ = view.update(cx, |view, cx| {
                if view.desk.mouse_is_down != is_down {
                    view.desk.mouse_is_down = is_down;
                    cx.notify();
                }
            });
        };
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let (down, up) = (set.clone(), set.clone());
                window
                    .on_mouse_event(move |_: &MouseDownEvent, phase, _, cx| down(true, phase, cx));
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| up(false, phase, cx));
                // The window manager keeps the release at the end of a move of the window.
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if event.pressed_button.is_none() {
                        set(false, phase, cx)
                    }
                });
            },
        )
        .into_any_element()
    }
}
