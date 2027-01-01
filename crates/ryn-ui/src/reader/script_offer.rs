use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, prelude::*, px};
use ryn_api::Script;
use ryn_view::languages::actions;
use ryn_view::reader::place::setting_not_saved_text;

use super::{ReaderView, Touched, color};
use crate::languages::fonts;
use crate::shared::{Change, publish};
use crate::theme;
use crate::ui;

impl ReaderView {
    pub(crate) fn load_script_fonts(&mut self, cx: &mut Context<Self>) {
        let counter = self.languages.load();
        self.call(
            |reason| ryn_text::text!("languages-not-loaded", reason = reason),
            cx,
            fonts::load,
            move |view, loaded, cx| {
                let backend = view.backend.clone();
                fonts::apply_load(&mut view.languages, counter, loaded, backend, cx);
                view.tasks.script_poll = view.languages.any_download().then(|| {
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(fonts::POLL).await;
                        let _ = this.update(cx, |view, cx| view.load_script_fonts(cx));
                    })
                });
                cx.notify();
            },
        );
    }

    pub(super) fn render_script_offer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.model.listen.open {
            return None;
        }
        let offer = self
            .languages
            .reader_offer(self.model.doc.book.language.as_deref(), false)?;
        let t = self.theme;
        let script = offer.script;
        let lead = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(32.))
            .rounded_full()
            .bg(color(t.colors.accent_wash))
            .text_color(color(t.colors.accent_ink))
            .font_family(theme::BOOK_FACE)
            .text_size(px(15.))
            .font_weight(gpui::FontWeight(500.))
            // Not UI text: the sample of the letters of a font, the same in every language.
            .child("Aa");
        let text = div()
            .flex_1()
            .min_w_0()
            .pr(px(8.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(offer.text.clone())
            .children(offer.failed.as_ref().map(|reason| {
                ui::sm(t)
                    .debug_selector(|| "reader-script-offer-failed".into())
                    .text_color(color(t.colors.negative))
                    .child(reason.clone())
            }))
            .children(
                offer
                    .progress
                    .map(|share| ui::meter(t, share * 100., 4., offer.text.clone())),
            );
        let spoken = ryn_text::join_sentences(
            std::iter::once(offer.text.as_str()).chain(offer.failed.as_deref()),
        );
        let mut panel = div()
            .id("reader-script-offer")
            .debug_selector(|| "reader-script-offer".into())
            .key_context(super::BAR_CONTEXT)
            .occlude()
            .a11y(gpui::A11y::labeled(gpui::Role::Dialog, spoken).live(gpui::Live::Polite))
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(8.))
            .pl(px(10.))
            .pr(px(8.))
            .max_w(px(760.))
            .rounded(px(14.))
            .bg(color(t.colors.panel))
            .shadow(theme::shadows(t.shadow.pop))
            .text_color(color(t.colors.ink))
            .text_size(px(13.5))
            .line_height(px(20.))
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|view, _, _, cx| {
                    cx.stop_propagation();
                    view.leave_cards(cx);
                }),
            )
            .child(lead)
            .child(text);
        if offer.progress.is_none() {
            panel = panel
                .child(
                    ui::button("script-offer-later", ui::Kind::Ghost)
                        .label(ryn_text::text!("languages-reader-not-now"))
                        .build(t)
                        .on_click(
                            cx.listener(move |view, _, _, cx| view.close_script_offer(script, cx)),
                        ),
                )
                .child(
                    ui::button("script-offer-download", ui::Kind::Primary)
                        .label(if offer.failed.is_some() {
                            ryn_text::text!("languages-reader-retry")
                        } else {
                            ryn_text::text!("languages-reader-download")
                        })
                        .build(t)
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.store(
                                |reason| {
                                    ryn_text::text!("shared-download-not-started", reason = reason)
                                },
                                cx,
                                Touched::default(),
                                move |backend| actions::download(backend, script),
                                |_, (), cx| publish(Change::Languages, cx),
                            );
                        })),
                );
        }
        Some(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(self.player_bottom()))
                .flex()
                .justify_center()
                .items_end()
                .px(px(72.))
                .child(panel)
                .into_any_element(),
        )
    }

    fn close_script_offer(&mut self, script: Script, cx: &mut Context<Self>) {
        let language = self.languages.close_reader_offer(script);
        cx.notify();
        self.store(
            setting_not_saved_text,
            cx,
            Touched::default(),
            move |backend| actions::close_offer(backend, &language),
            |_, (), cx| publish(Change::Languages, cx),
        );
    }
}
