use gpui::ClipboardItem;
use ryn_view::server::refused_notes::RefusedNotesShown;

use super::toast::{TOAST_WIDTH, not_live, toast_button};
use crate::window::prelude::*;

const TEXT_LINES: usize = 3;
/// A lower window comes from Larger text. There, the note and the longest failure have no more room.
const LINES_BESIDE_A_FAILURE: usize = 1;

impl LibraryWindow {
    /// Escape or a click beside its buttons must not end it: the text would be lost.
    pub(crate) fn render_refused_notes(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let RefusedNotesShown {
            message,
            texts,
            copy,
            ids,
        } = self.state.server.refused_notes.shown()?;
        let marked = crate::a11y::shapes(cx);
        let words = ryn_text::join_sentences(
            std::iter::once(message.as_str()).chain(texts.iter().map(String::as_str)),
        );
        let is_low = window.viewport_size().height < crate::LEAST_WINDOW.height;
        let lines = if is_low && self.state.toast().is_some_and(|toast| toast.error) {
            LINES_BESIDE_A_FAILURE
        } else {
            TEXT_LINES
        };
        let lines_of_each = if texts.len() == 1 { lines } else { 1 };
        let spoken = gpui::A11y::new(gpui::Role::Alert)
            .label(if marked {
                format!("{} {words}", ryn_text::text!("window-toast-error"))
            } else {
                words
            })
            .live(gpui::Live::Assertive);
        let copied = ids.clone();
        let copy_button = ui::button("refused-note-copy", Kind::Normal)
            .size(Size::Small)
            .label(ryn_text::text!("server-note-refused-copy"))
            .build(t)
            .debug_selector(|| "refused-note-copy".into())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                this.end_refused_notes(copied.clone(), cx);
                if this
                    .state
                    .notices
                    .info_after(ryn_text::text!("book-copied"))
                {
                    this.message_shown(cx);
                }
            }));
        let dismiss = ui::button("refused-note-dismiss", Kind::Ghost)
            .size(Size::Small)
            .label(ryn_text::text!("window-toast-dismiss"))
            .build(t)
            .debug_selector(|| "refused-note-dismiss".into())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.end_refused_notes(ids.clone(), cx);
            }));
        Some(
            ui::menu_list(t, "refused-note")
                .debug_selector(|| "refused-note".into())
                .track_focus(&self.focus.refused_note)
                .on_any_mouse_down(|_, window, _| window.prevent_default())
                .no_tab()
                .a11y(spoken)
                .flex_row()
                .items_center()
                .gap(px(12.))
                .min_w_0()
                .w(px(TOAST_WIDTH))
                .max_w_full()
                .rounded(px(12.))
                .pl(px(14.))
                .pr(px(8.))
                .py(px(8.))
                .when(marked, |d| {
                    d.child(
                        icon(Icon::Error, 16., c(t.colors.negative))
                            .debug_selector(|| "refused-note-mark".into()),
                    )
                })
                .child(
                    div()
                        .a11y(not_live())
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .debug_selector(|| "refused-note-message".into())
                                .text_color(c(t.colors.negative))
                                .child(message),
                        )
                        .child(
                            div()
                                .debug_selector(|| "refused-note-text".into())
                                .min_w_0()
                                .children(
                                    texts
                                        .into_iter()
                                        .take(lines)
                                        .map(|text| crate::fit::fit_text(text, lines_of_each)),
                                ),
                        ),
                )
                .child(toast_button(&self.focus.refused_note_copy, copy_button))
                .child(toast_button(&self.focus.refused_note_dismiss, dismiss))
                .into_any_element(),
        )
    }

    fn end_refused_notes(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        self.state.server.refused_notes.begin_end(&ids);
        cx.notify();
        let ended = ids.clone();
        let store = open_stores(cx)
            .begin_change_without_limit(Touched::default(), move |backend: &dyn Backend| {
                backend.end_refused_notes(&ended)
            });
        self.store_result(None, cx, store, move |view, result: ApiResult<()>, cx| {
            if let Err(error) = result {
                log::warn!("a refused note stays on the disk: {}", error.message);
                view.state.server.refused_notes.end_failed(&ids);
                cx.notify();
            }
        });
    }
}
