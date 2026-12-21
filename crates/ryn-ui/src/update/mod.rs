//! The notice of a new version on Linux (`LinuxLibrary.dc.html`): a card in the sidebar
//! above the device card, with "Download" and "Later". The backend checks readwyn.com at
//! most once a day and has no notice on macOS (`docs/platforms/linux.md`, "Updates").

use crate::window::prelude::*;

/// The time between two asks for the notices while the window is open. The backend
/// answers from its last check within the day.
pub const UPDATE_CHECK: Duration = Duration::from_secs(60 * 60);

impl LibraryWindow {
    pub(crate) fn watch_updates(&self, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                if this.update(cx, |view, cx| view.load_updates(cx)).is_err() {
                    break;
                }
                cx.background_executor().timer(UPDATE_CHECK).await;
            }
        })
    }

    fn load_updates(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            cx,
            ryn_view::update::actions::load_updates,
            |view, notices, cx| {
                view.state.apply_updates(notices);
                cx.notify();
            },
        );
    }

    /// "Later": hides the notice of the card until the next version.
    pub fn later_update(&mut self, cx: &mut Context<Self>) {
        let Some(notice) = self.state.take_update_notice() else {
            return;
        };
        self.call(
            None,
            cx,
            move |backend| ryn_view::update::actions::later_update(backend, &notice),
            |_, (), _| {},
        );
        cx.notify();
    }

    /// The card of the notice (`.card` in the sidebar of `LinuxLibrary.dc.html`).
    pub(crate) fn render_update_card(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        let colors = &t.colors;
        let notice = self.state.update_notice()?.clone();
        let download = notice.download.clone();
        Some(
            div()
                .debug_selector(|| "update-card".into())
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
                        .child(div().font_weight(FontWeight(600.)).child(notice.title()))
                        .child(ui::sm(t).child(notice.line())),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(
                            ui::button("update-download", Kind::Primary)
                                .size(Size::Small)
                                .label(ryn_text::text!("update-download"))
                                .full_width()
                                .build(t)
                                .flex_1()
                                .debug_selector(|| "update-download".into())
                                .on_click(move |_, _, cx| cx.open_url(&download)),
                        )
                        .child(
                            ui::button("update-later", Kind::Normal)
                                .size(Size::Small)
                                .label(ryn_text::text!("update-later"))
                                .full_width()
                                .build(t)
                                .flex_1()
                                .debug_selector(|| "update-later".into())
                                .on_click(
                                    cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.later_update(cx)
                                    }),
                                ),
                        ),
                ),
        )
    }
}
