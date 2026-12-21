//! The count and the meter of the busy toast of "Add books" (`LibraryAddProgress.dc.html`):
//! the poll of the progress while a run goes on, and the line and the meter of the toast.
//! The state is in `ryn_view::import::adding`.

use crate::window::prelude::*;

/// How often the window asks for the progress of "Add books" while a run goes on.
const ADD_POLL: Duration = Duration::from_millis(250);

/// The width of the meter of the busy toast (`.bar` of `LibraryAddProgress.dc.html`).
pub(crate) const ADD_METER_WIDTH: f32 = 120.;

/// The height of the meter of the busy toast.
const ADD_METER_HEIGHT: f32 = 4.;

impl LibraryWindow {
    /// Asks for the progress of "Add books" each [`ADD_POLL`] while a run goes on, for the
    /// count and the meter of the busy toast. The loop ends when no run goes on, or with
    /// the window. A new loop replaces the loop of the field: only one loop asks.
    pub(crate) fn follow_add(&mut self, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        self.watches._add_poll = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(ADD_POLL).await;
                let Ok(Some(asked)) = this.update(cx, |view, _| view.state.add_poll()) else {
                    return;
                };
                let backend = backend.clone();
                let (asked, reply) = cx
                    .background_executor()
                    .spawn(async move {
                        let reply =
                            ryn_view::import::actions::poll_add_progress(backend.as_ref(), &asked);
                        (asked, reply)
                    })
                    .await;
                let applied = this.update(cx, |view, cx| {
                    if let Ok(progress) = reply {
                        view.state.apply_add_progress(&asked, progress);
                        cx.notify();
                    }
                });
                if applied.is_err() {
                    return;
                }
            }
        });
    }

    /// The text and the meter of the toast. While the toast is `busy` and a run of "Add
    /// books" reports its progress, the text is the line of the run ("Adding book 3 of
    /// 12"), and the meter follows it: 120 x 4 px, with the line as its name. Else the
    /// text stays `text`, and there is no meter.
    pub(crate) fn add_progress_parts(
        &self,
        t: &Theme,
        busy: bool,
        text: String,
    ) -> (String, Option<AnyElement>) {
        let Some(progress) = busy.then(|| self.state.busy_progress()).flatten() else {
            return (text, None);
        };
        let meter = div()
            .debug_selector(|| "toast-meter".into())
            .flex_none()
            .w(px(ADD_METER_WIDTH))
            .child(ui::meter(t, progress.percent, ADD_METER_HEIGHT, progress.line.clone()).w_full())
            .into_any_element();
        (progress.line, Some(meter))
    }
}
