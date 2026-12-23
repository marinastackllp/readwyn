use super::toast::not_live;
use crate::window::desk::HeldEntry;
use crate::window::prelude::*;

pub(crate) const HELD_FOR: Duration = Duration::from_secs(5);
pub(crate) const TOAST_GAP: f32 = 8.;

impl LibraryWindow {
    /// `done` runs after `run`, also if `run` failed. When the window closes or the app quits,
    /// `run` runs at once on the UI thread, and `done` does not run.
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

    pub fn hover_held_toasts(&mut self) {
        for entry in &mut self.desk.held {
            entry.hovered = true;
        }
    }

    pub(super) fn run_held_now(&mut self) {
        let entries = std::mem::take(&mut self.desk.held);
        for entry in entries {
            self.state.notices.held.release(entry.id);
            let _ = (entry.run)(self.backend.as_ref());
        }
    }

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

    fn take_held(&mut self, id: u64) -> Option<HeldEntry> {
        self.state.notices.held.release(id);
        let at = self.desk.held.iter().position(|e| e.id == id)?;
        let entry = self.desk.held.remove(at);
        if entry.focused.get() {
            self.focus.focus_window = true;
        }
        Some(entry)
    }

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

    fn held_has_focus(&self, id: u64, window: &Window, cx: &App) -> bool {
        self.desk
            .held
            .iter()
            .find(|e| e.id == id)
            .is_some_and(|e| e.focus.contains_focused(window, cx))
    }

    fn focus_back_from_held(&mut self, back: bool, window: &mut Window) {
        if back || std::mem::take(&mut self.focus.focus_window) {
            self.focus.focus_window = false;
            window.focus(&self.focus.main);
        }
    }

    fn undo_held(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(entry) = self.take_held(id) else {
            return;
        };
        (entry.undo)(self, cx);
        cx.notify();
    }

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

    fn render_held_toast(
        &self,
        t: &Theme,
        window: &Window,
        index: usize,
        toast: &ryn_view::toasts::HeldToast,
        focus: &FocusHandle,
        cx: &mut Context<Self>,
    ) -> AnyElement {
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
