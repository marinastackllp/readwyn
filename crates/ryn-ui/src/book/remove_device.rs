use ryn_api::DeviceFile;
use ryn_text::text;

use crate::sheet::SyncFirstAnswer;
use crate::window::prelude::*;

impl LibraryWindow {
    pub fn ask_remove_from_device(
        &mut self,
        file: DeviceFile,
        in_place: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.book.alert_in_place = in_place;
        self.state.book.ask_device_removal(file);
        window.focus(&self.book.alert_focus);
        cx.notify();
    }

    pub(crate) fn render_remove_device_alert(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (title, text) = self.state.book_remove_device_alert()?;
        Some(
            sheet::sync_first_alert(
                t,
                sheet::SyncFirstAlert {
                    scrim: "remove-device-scrim",
                    id: "remove-device-alert",
                    title: &title,
                    text: &text,
                    sync_first: Some((
                        "alert-remove-device-sync-first",
                        text!("book-remove-device-sync-first"),
                    )),
                    now: (
                        "alert-remove-from-device",
                        Kind::Danger,
                        text!("book-remove-device-now"),
                    ),
                    cancel: ("alert-cancel", text!("book-cancel")),
                },
                &self.book.alert_focus,
                window,
                cx,
                |this, answer, window, cx| match answer {
                    SyncFirstAnswer::SyncFirst => this.confirm_remove_from_device(true, window, cx),
                    SyncFirstAnswer::Now => this.confirm_remove_from_device(false, window, cx),
                    SyncFirstAnswer::Cancel => this.cancel_remove_from_device(window, cx),
                },
            )
            .into_any_element(),
        )
    }

    fn confirm_remove_from_device(
        &mut self,
        sync_first: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(file) = self.state.book.take_device_removal() else {
            return;
        };
        window.focus(&self.focus.main);
        if std::mem::take(&mut self.book.alert_in_place) {
            self.focus_book_of_menu(true, cx);
        }
        if let Some(request) = self.state.device_removal_request(&file, sync_first) {
            self.remove_from_device(request, cx);
        }
        cx.notify();
    }

    fn cancel_remove_from_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.book.cancel_device_removal();
        window.focus(&self.focus.main);
        if std::mem::take(&mut self.book.alert_in_place) {
            self.focus_book_of_menu(true, cx);
        }
        cx.notify();
    }

    pub(crate) fn remove_from_device(
        &mut self,
        request: ryn_view::book::sync_first::DeviceCopyRequest,
        cx: &mut Context<Self>,
    ) {
        let book = request.copy.target.book;
        let device = request.copy.device_name.clone();
        let synced = request.sync_first;
        let busy = if synced {
            text!("book-syncing-from-device")
        } else {
            text!("book-removing-from-device")
        };
        let step = Step::quiet(
            "remove-from-device",
            self.state.place_of(&request.copy.target.library),
            (request.copy.target.book, request.copy.identity()),
        )
        .with_line(busy);
        let work = long_tasks(cx).during(
            LongTask::RemoveFromDevice,
            self.state.server.computer(),
            move |backend| ryn_view::book::sync_first::remove_copy(backend, &request),
        );
        self.call(
            Some(step),
            |reason| ryn_text::text!("book-not-removed-from-device", reason = reason),
            cx,
            work,
            move |view, (), cx| {
                let loads = view.state.apply_removed_from_device(&device, book);
                if view.state.screen == Screen::Book && view.state.book.selected == Some(book) {
                    view.book.focus_tabs = true;
                }
                if synced {
                    view.refresh(cx);
                }
                if loads.device_contents {
                    view.load_device_contents(cx);
                }
                if let Some(book) = loads.device_files {
                    view.load_device_files(book, cx);
                }
            },
        );
    }
}
