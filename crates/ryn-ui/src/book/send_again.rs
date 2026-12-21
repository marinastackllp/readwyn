//! The alert of "Send to device again" (`BookSendAgain.dc.html`): the item of the "…" menu
//! of a book on the device asks first. The alert tells what the device can lose, and its
//! default button syncs Device → Readwyn first. Only a button of the alert sends the book.
//! The state is in `ryn_view::book::sync_first`.

use ryn_text::text;
use ryn_view::book::sync_first::DeviceCopyRequest;

use crate::sheet::SyncFirstAnswer;
use crate::window::prelude::*;

impl LibraryWindow {
    /// Opens the alert that asks before the new copy replaces the copy on the device.
    /// Nothing goes yet. `in_place`: the menu over the library or Stats opened it, and the
    /// alert shows over that screen (`BookScreen::alert_in_place`).
    pub fn ask_send_again(&mut self, in_place: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.ask_send_again() {
            self.book.alert_in_place = in_place;
            window.focus(&self.book.alert_focus);
        }
        cx.notify();
    }

    /// The alert of "Send to device again" over the window: the tag "Experimental" over the
    /// default button "Sync first, then send", "Send without syncing", and Cancel. Cancel
    /// and Escape close it, and the copy on the device stays as it is.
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

    /// A button of the alert that sends: the new copy goes to the device, after the sync
    /// Device → Readwyn of the book if `sync_first`. The focus goes where Cancel sends it.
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

    /// Cancel or Escape: the alert closes, and the copy on the device stays as it is. The
    /// focus goes where Cancel of the alert of "Remove from library…" sends it.
    fn cancel_send_again(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.cancel_send_again();
        window.focus(&self.focus.main);
        if std::mem::take(&mut self.book.alert_in_place) {
            self.focus_book_of_menu(true, cx);
        }
        cx.notify();
    }

    /// Sends the book of `request` to the device again, after the sync Device → Readwyn of
    /// the book if the request says so. An error of that sync stops the send. The toast
    /// tells the result of the send, as after "Send to device".
    fn send_again(&mut self, request: DeviceCopyRequest, cx: &mut Context<Self>) {
        let busy = if request.sync_first {
            text!("book-syncing-from-device")
        } else {
            text!("book-copying-to-device")
        };
        self.call(
            Some(busy),
            cx,
            move |backend| ryn_view::book::sync_first::send_again(backend, &request),
            |view, report, cx| {
                view.sent_to_device(report);
                view.refresh(cx);
                view.load_device_contents(cx);
            },
        );
    }
}
