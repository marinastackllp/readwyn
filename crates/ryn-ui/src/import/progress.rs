use crate::window::prelude::*;

const ADD_POLL: Duration = Duration::from_millis(250);

pub(crate) const ADD_METER_WIDTH: f32 = 120.;

const ADD_METER_HEIGHT: f32 = 4.;

impl LibraryWindow {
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

    pub(crate) fn add_progress_parts(
        &self,
        t: &Theme,
        busy: bool,
        text: String,
    ) -> (String, Option<AnyElement>) {
        let counts = busy && self.state.add_line_shows();
        let Some(progress) = counts.then(|| self.state.busy_progress()).flatten() else {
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
