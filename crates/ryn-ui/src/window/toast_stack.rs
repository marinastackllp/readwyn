use futures::channel::oneshot;

use super::toast::{TOAST_WIDTH, not_live};
use crate::window::desk::{HeldDone, HeldEntry};
use crate::window::prelude::*;

pub(crate) const HELD_FOR: Duration = Duration::from_secs(5);
pub(crate) const TOAST_GAP: f32 = 8.;

#[derive(Default)]
pub(crate) struct HeldBeforeCall {
    runs: Vec<StoreAtEnd>,
    /// Gets true if the server is the same after the call.
    ended: Option<oneshot::Sender<bool>>,
}

impl HeldBeforeCall {
    pub(crate) fn run_then<T>(
        self,
        backend: &dyn Backend,
        call: impl FnOnce(&dyn Backend) -> T,
    ) -> T {
        let Some(ended) = self.ended else {
            return call(backend);
        };
        let before = backend.connection();
        for run in &self.runs {
            run.run_with_older(backend);
        }
        let answer = call(backend);
        let same_server = matches!(
            (before, backend.connection()),
            (Ok(before), Ok(now)) if !now.is_other_server_than(&before)
        );
        let _ = ended.send(same_server);
        answer
    }
}

impl LibraryWindow {
    /// `done` runs after `run`, also if `run` failed. When the window closes or the app quits,
    /// `run` runs at once, and `done` does not run.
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
            step: Step::quiet("held", Place::App, id),
            removes_from: None,
            touched: Touched::default(),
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

    pub(super) fn end_oldest_held(&mut self, cx: &mut Context<Self>) -> bool {
        let oldest = self.desk.held.first().map(|entry| entry.id);
        if let Some(id) = oldest {
            self.end_held(id, cx);
        }
        oldest.is_some()
    }

    pub(super) fn begin_held_at_end(&mut self, stores: &OpenStores) {
        for entry in std::mem::take(&mut self.desk.held) {
            self.state.notices.held.release(entry.id);
            drop(stores.begin_last(entry.touched, entry.run));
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
            self.desk.held_left = true;
        }
        Some(entry)
    }

    fn end_held(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(entry) = self.take_held(id) else {
            return;
        };
        let store = open_stores(cx).begin_change_without_limit(entry.touched, entry.run);
        let done = entry.done;
        self.store_result_before_quit(entry.step, cx, store, move |view, result, cx| {
            view.held_ended(done, result, cx);
            view.refresh(cx);
        });
        cx.notify();
    }

    fn held_ended(&mut self, done: HeldDone, result: ApiResult<()>, cx: &mut Context<Self>) {
        let worked = match result {
            Ok(()) => true,
            Err(error) => {
                self.state.notices.error(error.message);
                false
            }
        };
        done(self, worked, cx);
    }

    /// Another server does not have the books of the held changes.
    pub(crate) fn held_before_switch(&mut self, cx: &mut Context<Self>) -> HeldBeforeCall {
        self.held_first(|_| true, cx)
    }

    /// The library still has the book of a held removal, so an add of its file would find it there,
    /// and the removal would then take it away.
    pub(crate) fn held_before_add(
        &mut self,
        library: &LibraryId,
        cx: &mut Context<Self>,
    ) -> HeldBeforeCall {
        self.held_first(|entry| entry.removes_from.as_ref() == Some(library), cx)
    }

    fn held_first(
        &mut self,
        goes: impl Fn(&HeldEntry) -> bool,
        cx: &mut Context<Self>,
    ) -> HeldBeforeCall {
        let going = self.desk.held.iter().filter(|entry| goes(entry));
        let ids: Vec<u64> = going.map(|entry| entry.id).collect();
        if ids.is_empty() {
            return HeldBeforeCall::default();
        }
        let stores = open_stores(cx);
        let mut runs = Vec::new();
        for id in ids {
            let Some(HeldEntry {
                step,
                touched,
                run,
                done,
                ..
            }) = self.take_held(id)
            else {
                continue;
            };
            let store = stores.begin_change_without_limit(touched, run);
            runs.push(
                self.quit_waits_for(store, Some(step), move |view, result, cx| {
                    view.held_ended(done, result, cx)
                }),
            );
        }
        let (ended, same_server) = oneshot::channel();
        let stored = runs.clone();
        cx.spawn(async move |this, cx| {
            let Ok(same_server) = same_server.await else {
                return;
            };
            let _ = this.update(cx, |view, cx| {
                view.take_reply(cx, |view, cx| {
                    for store in &stored {
                        view.awaited_store_ended(store, cx);
                    }
                    // Another server does not have the library that the window still shows.
                    if same_server {
                        view.refresh(cx);
                    }
                })
            });
        })
        .detach();
        cx.notify();
        HeldBeforeCall {
            runs,
            ended: Some(ended),
        }
    }

    fn held_has_focus(&self, id: u64, window: &Window, cx: &App) -> bool {
        self.desk
            .held
            .iter()
            .find(|e| e.id == id)
            .is_some_and(|e| e.focus.contains_focused(window, cx))
    }

    pub(super) fn focus_back_from_held(&mut self, back: bool, window: &mut Window, cx: &App) {
        if std::mem::take(&mut self.desk.held_left) || back {
            self.focus_under_toast(None, window, cx);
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
            TOAST_WIDTH - PAD_LEFT - PAD - 2. * edge - parts,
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
                this.focus_back_from_held(back, window, cx);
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
                this.focus_back_from_held(back, window, cx);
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
            .max_w(px(TOAST_WIDTH))
            .when(long, |d| d.w(px(TOAST_WIDTH)))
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
                    this.focus_back_from_held(back, window, cx);
                }),
            )
            .into_any_element()
    }
}
