use gpui::KeyDownEvent;
use ryn_text::text;

use crate::many::bar;
use crate::many::sheet::ClearSelection;
use crate::window::prelude::*;

impl LibraryWindow {
    pub(super) fn render_source_bar(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let shown = self.state.source_selection_bar()?;
        let downloads = shown.download.is_some();
        let download = shown.download.map(|label| {
            ui::button("source-bar-download", Kind::Primary)
                .size(Size::Small)
                .icon(Icon::Download)
                .icon_px(14.)
                .label(label)
                .build(t)
                .debug_selector(|| "source-bar-download".into())
                .track_focus(&self.many.bar_focus)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.download_selected(cx)))
        });
        let bar = bar::shell(t, shown.count, shown.words)
            .on_action(
                cx.listener(|this, _: &ClearSelection, _, cx| this.clear_source_selection(cx)),
            )
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let last = &this.many.clear_focus;
                let first = if downloads {
                    &this.many.bar_focus
                } else {
                    last
                };
                if bar::bar_key(event, first, last, window) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .children(download)
            .child(self.many.bar.clear(
                t,
                bar::clear_button(t, &self.many.clear_focus).on_click(
                    cx.listener(|this, _: &ClickEvent, _, cx| this.clear_source_selection(cx)),
                ),
            ));
        Some(bar::over_books(bar.child(self.many.bar.keeper())))
    }

    pub(crate) fn render_source_question(
        &mut self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.sources.question {
            return None;
        }
        let question = self
            .state
            .download_question()
            .filter(|_| self.state.screen == Screen::BookSources);
        let Some(question) = question else {
            self.sources.question = false;
            self.sources.focus = Some(super::SourceFocus::Books);
            return None;
        };
        let cancel = text!("book-sources-ask-cancel");
        let width = ui::alert_width(window, t, &[&question.download, cancel]);
        let download = sheet::alert_button(
            t,
            "source-ask-download",
            Kind::Primary,
            question.download.clone(),
        )
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.download_shown(cx)));
        let cancel = sheet::alert_button(t, "source-ask-cancel", Kind::Normal, cancel)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cancel_download_question(cx)));
        Some(
            sheet::focused_alert_of_width(
                t,
                sheet::AlertText {
                    scrim: "source-ask-scrim",
                    id: "source-ask",
                    title: &question.title,
                    text: &question.line,
                    buttons: vec![download.into_any_element(), cancel.into_any_element()],
                },
                &self.sources.handles.question,
                width,
            )
            .on_action(
                cx.listener(|this, _: &CloseDialog, _, cx| this.cancel_download_question(cx)),
            )
            .into_any_element(),
        )
    }
}
