use super::fonts;
use crate::shared::{Change, publish};
use crate::window::prelude::*;
use ryn_api::Script;
use ryn_view::languages::actions;
use ryn_view::reader::place::setting_not_saved;
use ryn_view::reader::place::setting_not_saved_text;

impl LibraryWindow {
    pub(crate) fn load_languages(&mut self, cx: &mut Context<Self>) {
        let counter = self.state.languages.load();
        self.call(
            None,
            |reason| ryn_text::text!("languages-not-loaded", reason = reason),
            cx,
            fonts::load,
            move |view, loaded, cx| {
                let backend = view.backend.clone();
                fonts::apply_load(&mut view.state.languages, counter, loaded, backend, cx);
                if view.state.languages.any_download() {
                    view.watches._languages_poll = cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(fonts::POLL).await;
                        let _ = this.update(cx, |view, cx| view.load_languages(cx));
                    });
                }
                cx.notify();
            },
        );
    }

    pub(crate) fn download_script_font(&mut self, script: Script, cx: &mut Context<Self>) {
        self.start_job(
            Step::quiet("script-font", Place::App, script),
            |reason| ryn_text::text!("shared-download-not-started", reason = reason),
            cx,
            move |backend| actions::download(backend, script),
            |_, (), cx| publish(Change::Languages, cx),
        );
    }

    pub(crate) fn close_language_offer(&mut self, language: String, cx: &mut Context<Self>) {
        self.state.languages.close_offer(&language);
        cx.notify();
        self.store_change(
            Step::quiet("language-offer", Place::App, &language),
            setting_not_saved_text,
            cx,
            Touched::default(),
            move |backend| actions::close_offer(backend, &language).map_err(setting_not_saved),
            |_, (), cx| publish(Change::Languages, cx),
        );
    }

    pub(crate) fn render_language_offer(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        use ryn_view::languages::OfferStep;
        let offer = self
            .state
            .languages
            .offer(ryn_text::language(), ryn_text::wanted_language())?;
        let colors = &t.colors;
        let warn = matches!(offer.step, OfferStep::Failed(_));
        let script = offer.script;
        let language = offer.language.clone();
        let mut text = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(6.))
            .min_w_0()
            .font_weight(FontWeight(500.))
            .child(offer.text.clone());
        if let OfferStep::Downloading(share) = offer.step {
            text = text.child(div().w(px(240.)).child(ui::meter(
                t,
                share * 100.,
                4.,
                offer.text.clone(),
            )));
        }
        let not_now = offer.not_now.map(|label| {
            let language = language.clone();
            ui::button("language-offer-not-now", Kind::Normal)
                .label(label.to_owned())
                .build(t)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.close_language_offer(language.clone(), cx)
                }))
        });
        let main = offer.main.map(|label| {
            let ready = offer.step == OfferStep::Ready;
            ui::button("language-offer-main", Kind::Primary)
                .label(label.to_owned())
                .build(t)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if ready {
                        crate::restart(cx);
                    } else {
                        this.download_script_font(script, cx);
                    }
                }))
        });
        Some(
            div()
                .debug_selector(|| "language-offer".into())
                .a11y(
                    gpui::A11y::labeled(gpui::Role::Status, offer.text.clone())
                        .live(gpui::Live::Polite),
                )
                .flex()
                .items_center()
                .gap(px(14.))
                .py(px(12.))
                .pl(px(16.))
                .pr(px(12.))
                .rounded(px(12.))
                .bg(c(if warn {
                    colors.warn_wash
                } else {
                    colors.accent_wash
                }))
                .child(
                    div()
                        .size(px(36.))
                        .flex_none()
                        .rounded(px(10.))
                        .when(!warn, |d| d.bg(c(colors.accent)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(
                            if warn { Icon::Alert } else { Icon::Language },
                            18.,
                            c(if warn { colors.warn } else { colors.on_accent }),
                        )),
                )
                .child(text)
                .children(not_now)
                .children(main),
        )
    }
}
