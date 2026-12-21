//! The toast stack: held toasts over the message toast (`docs/ui/components.md`, "The toast
//! stack"). A held toast holds a change for the backend that has not run yet. Undo drops
//! the change; the end of the toast, Dismiss, Escape, a fourth held toast, the close of the
//! window, and the end of the app send it.
//!
//! The library window shows two kinds of toast in one column (`LibraryToastStack.dc.html`,
//! `LibraryWindow::render_toast_over`): the message toast (`Notices::info`,
//! `Notices::error`, `ViewState::checked`, or the busy line of a call), and the held
//! toasts, whose texts and ids `ryn_view::toasts::HeldToasts` keeps and whose closures,
//! timer, focus handle, and hover `LibraryDesk::held` keeps. While "Add books" runs, the
//! busy toast shows the line and the meter of `ViewState::busy_progress` in place of its
//! busy text (`crates/ryn-ui/src/import/progress.rs`).

use super::toast::not_live;
use crate::window::desk::HeldEntry;
use crate::window::prelude::*;

/// How long a held toast shows while the pointer and the focus are elsewhere.
pub(crate) const HELD_FOR: Duration = Duration::from_secs(5);
/// The gap between two toasts of the stack.
pub(crate) const TOAST_GAP: f32 = 8.;

impl LibraryWindow {
    /// Shows a held toast with `text`, "Undo", and "Dismiss", and returns its id. Exactly
    /// one of these happens, once:
    ///
    /// - Undo: the toast goes, and `undo` runs. `run` never runs, and `done` never runs.
    /// - The toast ends: `run` goes to the backend off the UI thread, then `done` runs with
    ///   true if the change worked and false if it failed. A failure shows its error toast,
    ///   as every call does. `done` runs in both cases, so that a caller can undo what it
    ///   showed at once (for example a book that it hid).
    ///
    /// A held toast ends 5 seconds after it shows (later while the pointer or the focus is
    /// on it), on its Dismiss or Escape, when a fourth held toast pushes it out, and when
    /// the window closes or the app quits. At a close or a quit, `run` runs at once on the
    /// UI thread, and `done` does not run.
    pub fn hold_change(
        &mut self,
        text: String,
        run: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
        done: impl FnOnce(&mut Self, bool, &mut Context<Self>) + 'static,
        undo: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> u64 {
        let (id, out) = self.state.notices.held.hold(text);
        self.desk.held.push(HeldEntry {
            id,
            run: Box::new(run),
            done: Box::new(done),
            undo: Box::new(undo),
            focus: cx.focus_handle(),
            hovered: false,
            focused: std::cell::Cell::new(false),
            _timer: Task::ready(()),
        });
        if let Some(out) = out {
            self.end_held(out, cx);
        }
        self.end_held_later(id, cx);
        cx.notify();
        id
    }

    /// Marks every held toast as under the pointer, so that none ends by its time. The
    /// captures keep their held toasts this way, as `LibraryDesk::toast_hovered` keeps the
    /// message toast.
    pub fn hover_held_toasts(&mut self) {
        for entry in &mut self.desk.held {
            entry.hovered = true;
        }
    }

    /// Sends the changes of the held toasts when the window closes or the app quits. No
    /// call can wait for its reply then: each change runs at once.
    pub(crate) fn end_held_on_close(&mut self, cx: &mut Context<Self>) {
        let release = cx.on_release(|this, _| this.run_held_now());
        let quit = cx.on_app_quit(|this, _| {
            this.run_held_now();
            async {}
        });
        self.watches._subscriptions.push(release);
        self.watches._subscriptions.push(quit);
    }

    /// Runs the change of each held toast on this thread. Each entry leaves the desk
    /// before its change runs, so a second close runs nothing. No window is left to show
    /// an error.
    fn run_held_now(&mut self) {
        let entries = std::mem::take(&mut self.desk.held);
        for entry in entries {
            self.state.notices.held.release(entry.id);
            let _ = (entry.run)(self.backend.as_ref());
        }
    }

    /// Ends the held toast `id` after [`HELD_FOR`], or later while the pointer or the
    /// focus is on it.
    fn end_held_later(&mut self, id: u64, cx: &mut Context<Self>) {
        let timer = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HELD_FOR).await;
            let _ = this.update(cx, |view, cx| {
                let stays = match view.desk.held.iter().find(|e| e.id == id) {
                    Some(entry) => entry.hovered || entry.focused.get(),
                    None => return,
                };
                if stays {
                    view.end_held_later(id, cx);
                } else {
                    view.end_held(id, cx);
                }
            });
        });
        if let Some(entry) = self.desk.held.iter_mut().find(|e| e.id == id) {
            entry._timer = timer;
        }
    }

    /// Takes the held toast `id` out of the stack. If the focus was in it, the window
    /// takes the focus at the next frame, so that the focus does not fall to nothing.
    fn take_held(&mut self, id: u64) -> Option<HeldEntry> {
        self.state.notices.held.release(id);
        let at = self.desk.held.iter().position(|e| e.id == id)?;
        let entry = self.desk.held.remove(at);
        if entry.focused.get() {
            self.focus.focus_window = true;
        }
        Some(entry)
    }

    /// The end of the held toast `id`: its change goes to the backend, then its `done`
    /// runs with the outcome. An error shows as the error toast of every call.
    fn end_held(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(HeldEntry { run, done, .. }) = self.take_held(id) else {
            return;
        };
        self.call(
            None,
            cx,
            move |backend| Ok(run(backend)),
            move |view, result: ApiResult<()>, cx| {
                let worked = match result {
                    Ok(()) => true,
                    Err(error) => {
                        view.state.notices.error(error.message);
                        false
                    }
                };
                done(view, worked, cx);
            },
        );
        cx.notify();
    }

    /// True while the focus is in the held toast `id`.
    fn held_has_focus(&self, id: u64, window: &Window, cx: &App) -> bool {
        self.desk
            .held
            .iter()
            .find(|e| e.id == id)
            .is_some_and(|e| e.focus.contains_focused(window, cx))
    }

    /// After Undo, Dismiss, or Escape of a held toast that had the focus (`back`): the
    /// window takes the focus in this frame.
    fn focus_back_from_held(&mut self, back: bool, window: &mut Window) {
        if back || std::mem::take(&mut self.focus.focus_window) {
            self.focus.focus_window = false;
            window.focus(&self.focus.main);
        }
    }

    /// Undo of the held toast `id`: its change never goes.
    fn undo_held(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(entry) = self.take_held(id) else {
            return;
        };
        (entry.undo)(self, cx);
        cx.notify();
    }

    /// The held toasts, oldest first (`LibraryToastStack.dc.html`).
    pub(crate) fn render_held_toasts(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        self.state
            .notices
            .held
            .toasts()
            .iter()
            .enumerate()
            .filter_map(|(index, toast)| {
                let entry = self.desk.held.iter().find(|e| e.id == toast.id)?;
                entry.focused.set(entry.focus.contains_focused(window, cx));
                Some(self.render_held_toast(t, window, index, toast, &entry.focus, cx))
            })
            .collect()
    }

    /// One held toast: the look of the message toast, with its text, Undo, and Dismiss.
    ///
    /// For a screen reader it is a polite live status. Its name is its text and that it can
    /// be undone: "Removed “Middlemarch”. Undo is in the toast." Its parts are not live.
    /// Undo and Dismiss are tab stops. Escape while the focus is in a held toast ends it, as
    /// Dismiss does. If a held toast goes (Undo, Dismiss, Escape, or its end) while the focus
    /// is in it, the focus goes to the window (`focus_back_from_held`), so that it does not
    /// fall to nothing.
    fn render_held_toast(
        &self,
        t: &Theme,
        window: &Window,
        index: usize,
        toast: &ryn_view::toasts::HeldToast,
        focus: &FocusHandle,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // `.toast`, as `render_toast_over` draws it: 8 px in, 14 px on the left, 12 px
        // between its parts, at most 640 px wide.
        const WIDTH: f32 = 640.;
        const PAD_LEFT: f32 = 14.;
        const PAD: f32 = 8.;
        const GAP: f32 = 12.;
        const UNDO: f32 = 60.;
        const DISMISS: f32 = 68.;
        let id = toast.id;
        let body = &t.text.body;
        let edge = t.sheet_edge.map_or(0., |e| e.width);
        let parts = GAP + UNDO + GAP + DISMISS;
        let long = !ui::fits(
            window,
            &toast.text,
            body.family,
            body.size,
            body.weight,
            WIDTH - PAD_LEFT - PAD - 2. * edge - parts,
        );
        // A screen reader hears the text and that Undo is in the toast, once: the parts
        // are not live.
        let spoken = gpui::A11y::new(gpui::Role::Status)
            .label(ryn_text::text!(
                "window-toast-held-spoken",
                text = toast.text.as_str()
            ))
            .live(gpui::Live::Polite);
        let undo = ui::button(("held-toast-undo", id), Kind::Normal)
            .size(Size::Small)
            .label(ryn_text::text!("window-toast-undo"))
            .build(t)
            .debug_selector(move || format!("held-toast-undo {index}"))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                cx.stop_propagation();
                let back = this.held_has_focus(id, window, cx);
                this.undo_held(id, cx);
                this.focus_back_from_held(back, window);
            }));
        let dismiss = ui::button(("held-toast-dismiss", id), Kind::Ghost)
            .size(Size::Small)
            .label(ryn_text::text!("window-toast-dismiss"))
            .build(t)
            .debug_selector(move || format!("held-toast-dismiss {index}"))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                cx.stop_propagation();
                let back = this.held_has_focus(id, window, cx);
                this.end_held(id, cx);
                this.focus_back_from_held(back, window);
            }));
        ui::menu_list(t, ("held-toast", id))
            .debug_selector(move || format!("held-toast {index}"))
            .track_focus(focus)
            .no_tab()
            .on_hover(cx.listener(move |this, hovered: &bool, _, _| {
                if let Some(entry) = this.desk.held.iter_mut().find(|e| e.id == id) {
                    entry.hovered = *hovered;
                }
            }))
            .a11y(spoken)
            .flex_row()
            .items_center()
            .gap(px(GAP))
            .min_w_0()
            .max_w(px(WIDTH))
            .when(long, |d| d.w(px(WIDTH)))
            .rounded(px(12.))
            .pl(px(PAD_LEFT))
            .pr(px(PAD))
            .py(px(PAD))
            .child(
                div()
                    .a11y(not_live())
                    .debug_selector(move || format!("held-toast-text {index}"))
                    .flex_1()
                    .min_w_0()
                    .child(toast.text.clone()),
            )
            .child(div().flex_none().a11y(not_live()).child(undo))
            .child(div().flex_none().a11y(not_live()).child(dismiss))
            // Escape in a held toast ends it, as Dismiss does.
            .key_context(crate::ui::MENU_CONTEXT)
            .on_action(
                cx.listener(move |this, _: &crate::ui::CloseMenu, window, cx| {
                    let back = this.held_has_focus(id, window, cx);
                    this.end_held(id, cx);
                    this.focus_back_from_held(back, window);
                }),
            )
            .into_any_element()
    }
}
