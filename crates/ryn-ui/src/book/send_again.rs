use ryn_text::text;
use ryn_view::book::sync_first::DeviceCopyRequest;

use crate::book::actions::copy_step;
use crate::sheet::SyncFirstAnswer;
use crate::window::prelude::*;

impl LibraryWindow {
    pub fn ask_send_again(&mut self, in_place: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.ask_send_again() {
            self.book.alert_in_place = in_place;
            window.focus(&self.book.alert_focus);
        }
        cx.notify();
    }

    pub(crate) fn render_send_again_alert(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (title, text) = self.state.book_send_again_alert()?;
        Some(
            sheet::sync_first_alert(
                t,
                sheet::SyncFirstAlert {
                    scrim: "send-again-scrim",
                    id: "send-again-alert",
                    title: &title,
                    text: &text,
                    sync_first: Some((
                        "alert-send-again-sync-first",
                        text!("book-send-again-sync-first"),
                    )),
                    now: (
                        "alert-send-again-now",
                        Kind::Normal,
                        text!("book-send-again-now"),
                    ),
                    cancel: ("alert-cancel", text!("book-cancel")),
                },
                &self.book.alert_focus,
                window,
                cx,
                |this, answer, window, cx| match answer {
                    SyncFirstAnswer::SyncFirst => this.confirm_send_again(true, window, cx),
                    SyncFirstAnswer::Now => this.confirm_send_again(false, window, cx),
                    SyncFirstAnswer::Cancel => this.cancel_send_again(window, cx),
                },
            )
            .into_any_element(),
        )
    }

    fn confirm_send_again(
        &mut self,
        sync_first: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(request) = self.state.take_send_again(sync_first) else {
            return;
        };
        window.focus(&self.focus.main);
        if std::mem::take(&mut self.book.alert_in_place) {
            self.focus_book_of_menu(true, cx);
        }
        self.send_again(request, cx);
        cx.notify();
    }

    fn cancel_send_again(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.cancel_send_again();
        window.focus(&self.focus.main);
        if std::mem::take(&mut self.book.alert_in_place) {
            self.focus_book_of_menu(true, cx);
        }
        cx.notify();
    }

    fn send_again(&mut self, request: DeviceCopyRequest, cx: &mut Context<Self>) {
        let busy = if request.sync_first {
            text!("book-syncing-from-device")
        } else {
            text!("book-copying-to-device")
        };
        let step = copy_step(
            busy,
            self.state.place_of(&request.copy.target.library),
            request.copy.target.book,
            Some(request.copy.identity()),
        );
        let work = long_tasks(cx).during(
            LongTask::SendToDevice,
            self.state.server.computer(),
            move |backend| ryn_view::book::sync_first::send_again(backend, &request),
        );
        self.call(
            Some(step),
            |reason| ryn_text::text!("book-not-copied-to-device", reason = reason),
            cx,
            work,
            |view, report, cx| {
                view.sent_to_device(report);
                view.refresh(cx);
                view.load_device_contents(cx);
            },
        );
    }
}
