use super::*;
use ryn_view::library3d::state::Failure;

impl Library3dView {
    pub(super) fn follow_renderer(&mut self) {
        let error = self.gpu.borrow_mut().error.take();
        let Some(error) = error else {
            return;
        };
        // Not UI text: a line of the log.
        eprintln!("3D library: the renderer failed: {error}");
        if self.screen.apply_renderer_error() {
            self.stop_scene();
        }
    }

    pub(super) fn load_failed(&mut self, error: &str) {
        // Not UI text: a line of the log.
        eprintln!("3D library: {error}");
        self.screen.apply_load_failed();
        self.stop_scene();
    }

    pub fn fail_renderer(&mut self, error: &str, cx: &mut Context<Self>) {
        self.gpu.borrow_mut().error = Some(error.to_owned());
        self.follow_renderer();
        cx.notify();
    }

    pub fn failed(&self) -> Option<Failure> {
        self.screen.failed
    }

    fn stop_scene(&mut self) {
        {
            let mut gpu = self.gpu.borrow_mut();
            gpu.scene = None;
            gpu.texts = None;
            gpu.renderer = None;
            gpu.pending = None;
        }
        self.pointer.unlock();
        self.keys = Input::default();
        self.moving = None;
        self.take = None;
        self.focus_failed = true;
    }

    pub(super) fn render_failed(&self, t: &Theme, failure: Failure, cx: &mut Context<Self>) -> Div {
        let back = ui::button("library3d-failed-back", Kind::Primary)
            .label(state::failed_back())
            .full_width()
            .build(t)
            .debug_selector(|| "library3d-failed-back".into())
            .track_focus(&self.failed_focus)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.leave(cx)));
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                ui::spoken_alert(
                    t,
                    "library3d-failed",
                    state::failed_title(),
                    state::failed_text(failure),
                    vec![back.into_any_element()],
                )
                .debug_selector(|| "library3d-failed".into()),
            )
    }
}
