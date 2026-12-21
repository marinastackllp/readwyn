//! The materials of the 3D library as a download (`docs/library/3d.md`, "Assets"): the
//! question (`Library3dDownload.dc.html`) and the progress (`Library3dDownloading.dc.html`).

use super::*;
use ryn_view::library3d::materials::{self as m, MaterialsStep, MaterialsView};

/// The time between two reads of the progress of a download.
const POLL: std::time::Duration = std::time::Duration::from_millis(500);

impl Library3dView {
    /// Does what the view state asks after a change of the materials.
    pub(super) fn materials_step(&mut self, step: MaterialsStep, cx: &mut Context<Self>) {
        let Some(tier) = self.screen.tier else {
            return;
        };
        if step.download {
            background::send(&self.backend, cx, move |backend| {
                if let Err(e) = ryn_view::library3d::actions::download_materials(backend, tier) {
                    eprintln!("3D library: the materials: {}", e.message);
                }
            });
        }
        if step.rebuild {
            self.use_materials(cx);
        }
        if step.poll {
            let backend = self.backend.clone();
            let task = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(POLL).await;
                let read = cx
                    .background_executor()
                    .spawn(async move {
                        ryn_view::library3d::actions::materials(backend.as_ref(), tier)
                    })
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
                    view.materials_step(step, cx);
                    cx.notify();
                });
            });
            self._tasks.push(task);
        }
        cx.notify();
    }

    /// The files of the tier came: the scene builds again with them, in the light of now.
    fn use_materials(&mut self, cx: &mut Context<Self>) {
        self.rebuild_scene();
        cx.notify();
    }

    fn accept_materials(&mut self, cx: &mut Context<Self>) {
        let step = self.screen.accept_materials();
        // The settings of the visit now hold the yes. Settings › 3D library takes them, so
        // its next save keeps the yes too.
        cx.emit(Library3dEvent::Settings(self.screen.settings.clone()));
        self.materials_step(step, cx);
    }

    fn decline_materials(&mut self, cx: &mut Context<Self>) {
        self.screen.decline_materials();
        cx.notify();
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

    /// The question, while the view state asks it.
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

    /// The progress at the foot of the window, while a download goes on or failed.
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
                        // The bar says what goes on, as the line beside it does.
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
