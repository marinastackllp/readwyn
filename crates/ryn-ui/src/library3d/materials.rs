use super::*;
use ryn_view::library3d::materials::{self as m, MaterialsStep, MaterialsView};

const POLL: std::time::Duration = std::time::Duration::from_millis(500);

impl Library3dView {
    /// `chosen`: the user asked for the download in this step.
    pub(super) fn materials_step(
        &mut self,
        step: MaterialsStep,
        chosen: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(tier) = self.screen.tier else {
            return;
        };
        if step.rebuild {
            self.use_materials(cx);
        }
        if step.download {
            self.download_materials(tier, chosen, cx);
        } else if step.poll {
            self.poll_materials(tier, cx);
        }
        cx.notify();
    }

    fn download_materials(&mut self, tier: Tier, chosen: bool, cx: &mut Context<Self>) {
        let store = crate::shared::open_stores(cx)
            .begin_change(Touched::materials(), move |backend| {
                ryn_view::library3d::actions::download_materials(backend, tier)
            });
        if let Some(window) = crate::library_window(cx).filter(|_| chosen) {
            let asked_by = cx.entity().downgrade();
            // The choice comes from an update of this window.
            cx.defer(move |cx| {
                let _ = window.update(cx, |view, _, cx| {
                    view.store_materials_choice(asked_by, tier, store, cx)
                });
            });
            return;
        }
        background::run(
            &self.backend,
            cx,
            move |backend| store.store(backend),
            move |view, started, cx| {
                view.download_answered(tier, started, cx);
            },
        )
        .detach();
    }

    /// True if the view now has the reason why the download did not start.
    pub(super) fn download_answered(
        &mut self,
        tier: Tier,
        started: ryn_api::ApiResult<()>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Err(error) = started else {
            self.poll_materials(tier, cx);
            return false;
        };
        self.screen.materials_not_started(error.message);
        cx.notify();
        matches!(self.screen.materials, MaterialsView::Failed { .. })
    }

    fn poll_materials(&mut self, tier: Tier, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        let task = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(POLL).await;
            let read = cx
                .background_executor()
                .spawn(
                    async move { ryn_view::library3d::actions::materials(backend.as_ref(), tier) },
                )
                .await;
            let Ok(read) = read else { return };
            let _ = this.update(cx, |view, cx| {
                if matches!(view.screen.materials, MaterialsView::Declined) {
                    return;
                }
                let step = view.screen.apply_materials(&read);
                if step.rebuild {
                    ryn_scene3d::assets::use_folder(
                        m::scene_folder(&read).map(std::path::PathBuf::from),
                    );
                }
                view.materials_step(step, false, cx);
                cx.notify();
            });
        });
        self._tasks.push(task);
    }

    fn use_materials(&mut self, cx: &mut Context<Self>) {
        self.rebuild_scene();
        cx.notify();
    }

    fn accept_materials(&mut self, cx: &mut Context<Self>) {
        let asked = self.screen.asks_for_materials();
        let step = self.screen.accept_materials();
        if asked {
            self.say_waiting_card();
        }
        self.share_settings(cx);
        self.materials_step(step, true, cx);
    }

    pub(super) fn decline_materials(&mut self, cx: &mut Context<Self>) {
        self.screen.decline_materials();
        self.say_waiting_card();
        cx.notify();
    }

    fn say_waiting_card(&mut self) {
        if self.card().is_some() {
            self.say_card_closed();
        }
    }

    fn stop_materials(&mut self, cx: &mut Context<Self>) {
        self.screen.stop_materials();
        background::send(
            &self.backend,
            cx,
            ryn_view::library3d::actions::stop_materials,
        );
        cx.notify();
    }

    pub(super) fn render_materials_question(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let (MaterialsView::Ask { bytes }, Some(tier)) = (&self.screen.materials, self.screen.tier)
        else {
            return None;
        };
        let (small, text) = m::ask_text(tier, *bytes);
        let not_now = ui::button("library3d-materials-not-now", Kind::Normal)
            .label(ryn_text::text!("library3d-materials-not-now"))
            .build(t)
            .debug_selector(|| "library3d-materials-not-now".into())
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.decline_materials(cx)));
        let download = ui::button("library3d-materials-download", Kind::Primary)
            .label(ryn_text::text!("library3d-materials-download"))
            .build(t)
            .debug_selector(|| "library3d-materials-download".into())
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_materials(cx)));
        let card = Self::card_frame(t, "library3d-materials", 420.)
            .gap(px(10.))
            .child(ui::sm(t).child(small))
            .child(div().text_size(px(15.)).line_height(px(23.)).child(text))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .pt(px(6.))
                    .child(not_now)
                    .child(download),
            );
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(card),
        )
    }

    pub(super) fn render_materials_progress(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let (share, line) = m::progress_line(&self.screen.materials)?;
        let failed = matches!(self.screen.materials, MaterialsView::Failed { .. });
        let button = if failed {
            ui::button("library3d-materials-retry", Kind::Normal)
                .label(ryn_text::text!("library3d-materials-retry"))
                .size(ui::Size::Small)
                .build(t)
                .debug_selector(|| "library3d-materials-retry".into())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_materials(cx)))
        } else {
            ui::button("library3d-materials-stop", Kind::Normal)
                .label(ryn_text::text!("library3d-materials-stop"))
                .size(ui::Size::Small)
                .build(t)
                .debug_selector(|| "library3d-materials-stop".into())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.stop_materials(cx)))
        };
        let strip = div()
            .id("library3d-materials-progress")
            .debug_selector(|| "library3d-materials-progress".into())
            .occlude()
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(10.))
            .pl(px(16.))
            .pr(px(10.))
            .rounded(px(12.))
            .bg(c(t.colors.panel))
            .shadow(shadows(t.shadow.pop))
            .when(!failed, |d| {
                d.child(
                    div()
                        .w(px(140.))
                        .child(ui::meter(t, share * 100., 4., line.clone())),
                )
            })
            .child(
                ui::sm(t)
                    .text_color(c(if failed {
                        t.colors.negative
                    } else {
                        t.colors.ink
                    }))
                    .whitespace_nowrap()
                    .child(line),
            )
            .child(button);
        Some(
            div()
                .absolute()
                .left_0()
                .bottom(px(24.))
                .w_full()
                .flex()
                .justify_center()
                .child(strip),
        )
    }
}

#[cfg(test)]
#[path = "materials_start_tests.rs"]
mod start_tests;
