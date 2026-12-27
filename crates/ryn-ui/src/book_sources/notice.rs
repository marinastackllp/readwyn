use ryn_api::Timestamp;
use ryn_text::text;
use ryn_view::book_sources::{ListPlace, Notice, NoticeAction, NoticeKind};

use crate::window::prelude::*;

/// With less room for the text, the buttons go under it.
const TEXT_WIDTH: f32 = 260.;
const METER_WIDTH: f32 = 520.;

/// The look of the notice, and its icon. The section of the sidebar has the same icon.
pub(crate) fn notice_look(kind: NoticeKind) -> (ui::NoticeKind, Icon) {
    match kind {
        NoticeKind::Running => (ui::NoticeKind::Info, Icon::Download),
        NoticeKind::Stopped => (ui::NoticeKind::Plain, Icon::Download),
        NoticeKind::Fault | NoticeKind::Failed => (ui::NoticeKind::Warn, Icon::Alert),
        NoticeKind::Unreachable => (ui::NoticeKind::Warn, Icon::Unreachable),
        NoticeKind::Offline => (ui::NoticeKind::Warn, Icon::Unreachable),
        NoticeKind::OldList => (ui::NoticeKind::Warn, Icon::Alert),
    }
}

impl LibraryWindow {
    /// A button has the focus handle of the notice now: the first one, or "Try again" of a page
    /// without a list.
    pub(super) fn source_notice_has_button(&self) -> bool {
        matches!(self.state.book_sources.place(), ListPlace::Missing { .. })
            || self.state.source_notice(Timestamp::now()).is_some()
    }

    pub(super) fn render_source_notice(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let notice = self.state.source_notice(Timestamp::now())?;
        let (look, glyph) = notice_look(notice.kind);
        let words = notice_words(t, &notice);
        // The status of the window says a change of the queue. A notice about the list says
        // itself.
        let words = if notice.of_queue() {
            words
        } else {
            words.a11y(gpui::A11y::new(gpui::Role::Status).live(gpui::Live::Polite))
        };
        // A page without a list has "Try again" with this focus.
        let missing = matches!(self.state.book_sources.place(), ListPlace::Missing { .. });
        let buttons = notice.buttons.iter().enumerate().map(|(n, button)| {
            let action = button.action;
            let kind = if n > 0 { Kind::Ghost } else { Kind::Normal };
            let mut shown = ui::button(("source-notice-button", n), kind)
                .size(Size::Small)
                .label(button.label);
            if let Some(spoken) = &button.spoken {
                shown = shown.spoken(spoken.clone());
            }
            shown
                .build(t)
                .debug_selector(move || format!("source-notice-button {n}"))
                .when(n == 0 && !missing, |d| {
                    d.track_focus(&self.sources.handles.notice)
                })
                .on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.notice_action(action, cx)),
                )
        });
        let buttons: Vec<Stateful<Div>> = buttons.collect();
        let dismiss = notice.dismiss.then(|| {
            ui::button("source-notice-dismiss", Kind::Ghost)
                .size(Size::Small)
                .icon(Icon::Close)
                .icon_px(14.)
                .icon_ink(t.colors.icon)
                .tooltip(text!("ui-job-dismiss"))
                .build(t)
                .debug_selector(|| "source-notice-dismiss".into())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.dismiss_failed_books(cx)))
        });
        let group = gpui::A11y::labeled(gpui::Role::Group, notice.title.clone());
        Some(
            ui::notice_shell(t, look, glyph)
                .debug_selector(|| "source-notice".into())
                .a11y(group)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_wrap()
                        .items_start()
                        .gap_x(px(16.))
                        .gap_y(px(10.))
                        .child(words)
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(8.))
                                .children(buttons)
                                .children(dismiss),
                        ),
                ),
        )
    }

    pub(super) fn try_source_list_again(&mut self, cx: &mut Context<Self>) {
        self.notice_action(NoticeAction::TryAgainList, cx);
    }
}

fn notice_words(t: &Theme, notice: &Notice) -> Div {
    let runs = notice.share.is_some();
    let (text, title) = job_notice::running_line(&notice.title, notice.now.as_deref());
    let now = title.end..text.len();
    let title_style = gpui::HighlightStyle {
        font_weight: Some(FontWeight(600.)),
        ..Default::default()
    };
    let now_style = gpui::HighlightStyle {
        color: Some(c(t.colors.ink_2)),
        ..Default::default()
    };
    let title =
        gpui::StyledText::new(text).with_highlights([(title, title_style), (now, now_style)]);
    let bar = notice
        .share
        .map(|share| ui::meter(t, share * 100., 4., notice.title.clone()).max_w(px(METER_WIDTH)));
    div()
        .flex_grow()
        .flex_shrink()
        .flex_basis(px(TEXT_WIDTH))
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(if runs { 8. } else { 2. }))
        .child(div().child(title))
        .children(bar)
        .child(
            ui::sm(t)
                .debug_selector(|| "source-notice-line".into())
                .tnum()
                .text_color(c(t.colors.ink_2))
                .child(notice.line.clone()),
        )
}
