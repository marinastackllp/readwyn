use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    DispatchPhase, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Subscription, Task,
    canvas,
};

use super::desk::Menu;
use super::prelude::*;
use crate::book::submenus::MoreSub;
use crate::edit::sheet::EditWait;
use crate::input::{field_acts, is_in_a_field};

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
    field_acts: u64,
    focus_by_user: Option<u64>,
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

/// Longer than the time between two keys of one act, for example ↓ and Return in the list.
const QUIET_AFTER: Duration = Duration::from_secs(1);

#[derive(Default)]
pub(crate) struct LastAct {
    at: Option<Instant>,
    /// A screen reader moves the focus without a key.
    focus_by_user: Option<u64>,
    wait: Option<Task<()>>,
}

#[derive(Debug, Clone, Copy)]
enum ButtonChange {
    Down(MouseButton),
    Up(MouseButton),
    NoneIsDown,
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
            field_acts: field_acts(window, cx),
            focus_by_user: window.focus_by_user(),
        }
    }

    /// The request that the user makes last wins.
    pub(crate) fn ask_late_edit(&mut self, window: &Window, cx: &App) -> Rc<AskedAt> {
        self.drop_late_edits();
        let at = Rc::new(self.asked_at(window, cx));
        self.desk.late_edit = Some(LateEdit {
            at: at.clone(),
            open: None,
        });
        at
    }

    pub(crate) fn wait_for_edit(&mut self, wait: EditWait) {
        self.drop_late_edits();
        self.book.edit_waiting = Some(wait);
    }

    pub(crate) fn drop_late_edits(&mut self) {
        self.book.edit_waiting = None;
        self.desk.late_edit = None;
    }

    pub(crate) fn waits_for_late_edit(&self, at: &Rc<AskedAt>) -> bool {
        let edit = self.desk.late_edit.as_ref();
        edit.is_some_and(|edit| Rc::ptr_eq(&edit.at, at))
    }

    /// Call it with the reply. A request that ended opens nothing.
    pub(crate) fn open_late_edit(
        &mut self,
        at: &Rc<AskedAt>,
        open: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.waits_for_late_edit(at) {
            self.desk.late_edit = Some(LateEdit {
                at: at.clone(),
                open: Some(Box::new(open)),
            });
            cx.notify();
        }
    }

    pub(crate) fn watch_the_keys(window: &Window, cx: &mut Context<Self>) -> Subscription {
        let view = cx.entity().downgrade();
        let handle = window.window_handle();
        cx.intercept_keystrokes(move |_, window, cx| {
            if window.window_handle() == handle {
                let now = cx.background_executor().now();
                let _ = view.update(cx, |view, _| view.desk.last_act.at = Some(now));
            }
        })
    }

    /// For a sheet that the user did not ask for just now: it would take the next key or click of
    /// an act. If it returns false, a frame comes after the pause.
    pub(crate) fn user_is_quiet(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        // The app itself puts the focus into the empty search of the library.
        let focus = window.focus_by_user();
        let in_a_field = focus.is_some() && is_in_a_field(window, cx);
        if in_a_field || !self.desk.mouse_down.is_empty() {
            return false;
        }
        let now = cx.background_executor().now();
        let act = &mut self.desk.last_act;
        if is_new(&focus, &act.focus_by_user) {
            act.focus_by_user = focus;
            act.at = Some(now);
        }
        let quiet_at = act.at.map_or(now, |at| at + QUIET_AFTER);
        if quiet_at <= now {
            act.wait = None;
            return true;
        }
        act.wait = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(quiet_at - now).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        }));
        false
    }

    /// `then` runs at once if no write of this app to one of the books runs.
    pub(crate) fn after_the_writes(
        &mut self,
        books: Vec<BookId>,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let writes = self.state.book.detail_writes.clone();
        let Some(written) = books.iter().copied().find(|book| writes.runs(*book)) else {
            return then(self, window, cx);
        };
        cx.spawn_in(window, async move |this, cx| {
            writes.ended(written).await;
            let _ = this.update_in(cx, |view, window, cx| {
                view.after_the_writes(books, window, cx, then)
            });
        })
        .detach();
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
        // Not a comparison of the focus or of the text: the app changes both too.
        let went_to_a_field = now.field_acts != asked.field_acts
            || (is_new(&now.focus_by_user, &asked.focus_by_user) && is_in_a_field(window, cx));
        let went_on = now.library != asked.library
            || now.screen != asked.screen
            || (of_a_book && now.menu != asked.menu)
            || went_to_a_field
            || self.an_edit_sheet_is_open();
        let covered = covered
            || is_new(&now.menu, &asked.menu)
            || (now.menu.is_some() && is_new(&now.submenu, &asked.submenu))
            || (now.sidebar_over && !asked.sidebar_over);
        if went_on || (ready && covered) {
            Late::Ends
        } else if !ready || !self.desk.mouse_down.is_empty() {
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

    pub(super) fn watch_the_mouse_buttons(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity().downgrade();
        let set = move |change: ButtonChange, phase: DispatchPhase, cx: &mut App| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let now = cx.background_executor().now();
            let _ = view.update(cx, |view, cx| {
                let down = &mut view.desk.mouse_down;
                let was_down = !down.is_empty();
                if was_down || matches!(change, ButtonChange::Down(_)) {
                    view.desk.last_act.at = Some(now);
                }
                match change {
                    ButtonChange::Down(button) if !down.contains(&button) => down.push(button),
                    ButtonChange::Down(_) => {}
                    ButtonChange::Up(button) => down.retain(|b| *b != button),
                    ButtonChange::NoneIsDown => down.clear(),
                }
                if was_down && down.is_empty() {
                    cx.notify();
                }
            });
        };
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let (down, up) = (set.clone(), set.clone());
                window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                    down(ButtonChange::Down(event.button), phase, cx)
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    up(ButtonChange::Up(event.button), phase, cx)
                });
                // The window manager keeps the release at the end of a move of the window.
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if event.pressed_button.is_none() {
                        set(ButtonChange::NoneIsDown, phase, cx)
                    }
                });
            },
        )
        .into_any_element()
    }
}
