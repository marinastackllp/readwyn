//! The state "failed" of the 3D library (`docs/library/3d.md`, "When the 3D library cannot
//! open"; `Library3dFailed.dc.html`): the renderer gave an error, or the books of the visit
//! did not load. An alert with one button, "Back to the library", stands in place of the
//! scene and of "Opening your library…".
//!
//! - The alert stands in the middle of the window, over the plain ground of the 3D library.
//!   The top bar, the crosshair, the cards, the search, the panel, and "Opening your
//!   library…" do not show. On Linux the window controls stay in their panel at the top
//!   right.
//! - The view stops the scene (`Library3dView::stop_scene`): a change of the
//!   scheme makes no new scene.
//! - A screen reader speaks the alert at once, as an error toast: its role is Alert, its
//!   name is the title, its description is the text, and it is assertive. Its drawn words
//!   are hidden, so they are not said twice. The button takes the focus, so Return and
//!   Space press it.
//! - "Back to the library" and Escape leave the 3D library, as "‹ Library" does. The
//!   library shows in its layout: the grid, unless the user chose the list. The next entry
//!   makes a new view and tries the renderer again.
//! - A recorded run that meets the state "failed" ends with the line `3D run: the 3D
//!   library could not open`, and the app quits unless `READWYN_3D_RUN_STAY` is set.

use super::*;
use ryn_view::library3d::state::Failure;

impl Library3dView {
    /// Reads the error of the renderer (`Gpu::error`). The error goes to the log, not to
    /// the user. The first error gives the state "failed": the view stops asking the GPU
    /// for frames.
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

    /// The books of the visit did not load: the state "failed".
    pub(super) fn load_failed(&mut self, error: &str) {
        // Not UI text: a line of the log.
        eprintln!("3D library: {error}");
        self.screen.apply_load_failed();
        self.stop_scene();
    }

    /// Gives the renderer `error`, as if the renderer had failed. The capture of the state
    /// "failed" (`library-3d-failed` of `crates/ryn-ui/tests/capture.rs`) and the layout
    /// tests use it: their computers can draw the scene, or never try.
    pub fn fail_renderer(&mut self, error: &str, cx: &mut Context<Self>) {
        self.gpu.borrow_mut().error = Some(error.to_owned());
        self.follow_renderer();
        cx.notify();
    }

    pub fn failed(&self) -> Option<Failure> {
        self.screen.failed
    }

    /// The scene goes: the renderer and the frames that wait for it, the pointer lock, the
    /// keys, a glide, and a book in the hand. The button of the alert takes the focus.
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

    /// The alert of the state "failed" in the middle of the window (`.alert`). A screen
    /// reader speaks it at once, as an alert (`ui::spoken_alert`).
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
