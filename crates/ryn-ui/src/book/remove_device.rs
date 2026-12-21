//! The alert of "Remove from device" (`BookRemoveFromDevice.dc.html`): the item of the "…"
//! menu and the button of the row "On the device" of the Details tab ask first. The alert
//! tells what the device loses, and its default button syncs Device → Readwyn first. Only
//! a button of the alert removes the copy. The state is in `ryn_view::book::sync_first`.

use ryn_api::DeviceFile;
use ryn_text::text;

use crate::sheet::SyncFirstAnswer;
use crate::window::prelude::*;

impl LibraryWindow {
    /// Opens the alert that asks before the copy `file` goes from its device. Nothing goes
    /// yet. `in_place`: the menu over the library or Stats opened it, and the alert shows
    /// over that screen (`BookScreen::alert_in_place`).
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

    /// The alert of "Remove from device" over the window: the tag "Experimental" over the
    /// default button "Sync first, then remove", the danger button "Remove without syncing",
    /// and Cancel. Cancel and Escape close it, and the copy stays.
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

    /// A button of the alert that removes: the copy goes (`remove_from_device`), after the
    /// sync Device → Readwyn of the book if `sync_first`. The book stays, so the focus goes
    /// where Cancel sends it. Over the library or Stats, the book of the menu takes it. On
    /// the page, the shown tab takes it once the button of the row "On the device" is gone
    /// (`BookScreen::focus_tabs`).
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

    /// Cancel or Escape: the alert closes, and the copy stays. The
    /// focus goes where Cancel of the alert of "Remove from library…" sends it.
    fn cancel_remove_from_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.book.cancel_device_removal();
        window.focus(&self.focus.main);
        if std::mem::take(&mut self.book.alert_in_place) {
            self.focus_book_of_menu(true, cx);
        }
        cx.notify();
    }

    /// Removes the copy of `request` from its device, after the sync Device → Readwyn of the
    /// book if the request says so. An error of that sync stops the removal. The alert of
    /// "Remove from device" asks first (`crate::book::remove_device`).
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
        self.call(
            Some(busy),
            cx,
            move |backend| ryn_view::book::sync_first::remove_copy(backend, &request),
            move |view, (), cx| {
                let loads = view.state.apply_removed_from_device(&device, book);
                // The button goes with its row: the shown tab takes the focus, as the page
                // of this book still shows (`BookScreen::focus_tabs`).
                if view.state.screen == Screen::Book && view.state.book.selected == Some(book) {
                    view.book.focus_tabs = true;
                }
                // The sync first changed the book in the library. The load of the device
                // contents counts the changes of the Sync screen again.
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
