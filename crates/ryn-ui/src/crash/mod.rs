use crate::window::prelude::*;
use ryn_view::reader::place::setting_not_saved_text;

impl LibraryWindow {
    pub(crate) fn load_crash_report(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            |reason| ryn_text::text!("crash-not-loaded", reason = reason),
            cx,
            ryn_view::crash::actions::load_crash_report,
            |view, report, cx| {
                view.state.crash.apply_report(report);
                cx.notify();
            },
        );
    }

    pub fn dismiss_crash_report(&mut self, cx: &mut Context<Self>) {
        let Some(report) = self.state.crash.dismiss() else {
            return;
        };
        self.store_change(
            Step::quiet("crash-report-dismissed", Place::App, &report),
            setting_not_saved_text,
            cx,
            Touched::default(),
            move |backend| ryn_view::crash::actions::dismiss_crash_report(backend, &report),
            |_, (), _| {},
        );
        cx.notify();
    }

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
