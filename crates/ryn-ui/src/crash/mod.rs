//! The card of the last time that Readwyn closed unexpectedly
//! (`LibraryClosedUnexpectedly.dc.html`): a card in the sidebar above the device card, with
//! "Show report" and "Dismiss". It shows once the window opens, if the app or the background
//! server wrote a report that the user did not dismiss (`ryn_platform::crash::pending`).
//! "Show report" shows the report file in Finder, or in the file manager of the system
//! (`reveal_path`).

use crate::window::prelude::*;

impl LibraryWindow {
    pub(crate) fn load_crash_report(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            cx,
            ryn_view::crash::actions::load_crash_report,
            |view, report, cx| {
                view.state.crash.apply_report(report);
                cx.notify();
            },
        );
    }

    /// "Dismiss": the card and its report do not show again.
    pub fn dismiss_crash_report(&mut self, cx: &mut Context<Self>) {
        let Some(report) = self.state.crash.dismiss() else {
            return;
        };
        self.call(
            None,
            cx,
            move |backend| ryn_view::crash::actions::dismiss_crash_report(backend, &report),
            |_, (), _| {},
        );
        cx.notify();
    }

    /// The card (`.card` in the sidebar of `LibraryClosedUnexpectedly.dc.html`).
    pub(crate) fn render_crash_card(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let colors = &t.colors;
        let path = self.state.crash.report()?.path.clone();
        Some(
            div()
                .debug_selector(|| "crash-card".into())
                .a11y(gpui::A11y::new(gpui::Role::Alert).live(gpui::Live::Polite))
                .mb(px(8.))
                .p(px(12.))
                .flex()
                .flex_col()
                .gap(px(10.))
                .rounded(px(12.))
                .overflow_hidden()
                .bg(c(colors.win))
                .border_1()
                .border_color(c(colors.line))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .font_weight(FontWeight(600.))
                                .child(ryn_text::text!("crash-title")),
                        )
                        .child(ui::sm(t).child(ryn_text::text!("crash-saved"))),
                )
                // The two buttons share the row. If their labels do not fit side by side
                // (a translation), each takes a row of its own.
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.))
                        .child(
                            ui::button("crash-show", Kind::Primary)
                                .size(Size::Small)
                                .label(ryn_text::text!("crash-show-report"))
                                .full_width()
                                .build(t)
                                .flex_1()
                                .debug_selector(|| "crash-show".into())
                                .on_click(move |_, _, cx| cx.reveal_path(&path)),
                        )
                        .child(
                            ui::button("crash-dismiss", Kind::Normal)
                                .size(Size::Small)
                                .label(ryn_text::text!("crash-dismiss"))
                                .full_width()
                                .build(t)
                                .flex_1()
                                .debug_selector(|| "crash-dismiss".into())
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.dismiss_crash_report(cx)
                                })),
                        ),
                ),
        )
    }
}
