//! The desktop adapters of the device sync and the sync services: `impl LibraryWindow`
//! methods.

use ryn_view::sync::{ServiceRequest, SyncPreviewRequest};

use crate::window::prelude::*;

impl LibraryWindow {
    /// Asks the backend for a mounted device now and every two seconds after, so the
    /// indicator follows a device that is plugged in or ejected. The check is not a
    /// backend call that the status bar shows as busy. While the app is hidden, the check
    /// waits; when the app shows again, it runs at once (`crate::presence`).
    pub(crate) fn watch_device(&self, cx: &mut Context<Self>) -> Task<()> {
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let mut first = true;
            loop {
                crate::presence::shown(cx).await;
                let backend = backend.clone();
                let found = cx
                    .background_executor()
                    .spawn(async move { ryn_view::sync::actions::detect_devices(backend.as_ref()) })
                    .await;
                let alive = this.update(cx, |view, cx| {
                    view.apply_found_devices(found, first, cx);
                    first = false;
                });
                if alive.is_err() {
                    break;
                }
                cx.background_executor().timer(Duration::from_secs(2)).await;
            }
        })
    }

    /// Takes the devices of a check: `first` for the first check of the window.
    fn apply_found_devices(
        &mut self,
        found: Vec<ryn_api::DeviceInfo>,
        first: bool,
        cx: &mut Context<Self>,
    ) {
        let applied = self.state.sync.apply_detected_devices(found, first);
        if applied.alert_closed {
            cx.notify();
        }
        if applied.changed {
            self.devices_changed(cx);
            if applied.connected {
                self.device_connected(cx);
            }
            cx.notify();
        }
    }

    /// "Try again" of a device that Readwyn cannot read now: one check for devices at once,
    /// beside the check every two seconds. The backend opens the device again.
    pub(crate) fn check_devices_now(&mut self, cx: &mut Context<Self>) {
        background::run(
            &self.backend,
            cx,
            ryn_view::sync::actions::detect_devices,
            |view, found, cx| view.apply_found_devices(found, false, cx),
        )
        .detach();
    }

    /// The list of connected devices changed (a check for devices, an eject, an access):
    /// the other windows hear of it (Settings › E-readers marks its e-readers "Connected"),
    /// the Sync screen loads what is on the device, and the page of a book loads its files
    /// on the devices again: "On Kindle" goes when the Kindle goes, also after a send that
    /// stopped because the device left.
    pub(crate) fn devices_changed(&mut self, cx: &mut Context<Self>) {
        crate::shared::publish(
            crate::shared::Change::Devices(self.state.sync.devices.clone()),
            cx,
        );
        self.load_device_contents(cx);
        if let (Some(book), _) = self.state.book.device_files {
            self.load_device_files(book, cx);
        }
    }

    pub fn load_device_contents(&mut self, cx: &mut Context<Self>) {
        self.load_sync(cx);
        let library = self.library();
        let Some(request) = self.state.sync.device_contents_request(library) else {
            return;
        };
        let library = request.library.clone();
        // An eject during the load is no error (`ViewState::apply_device_contents_reply`).
        self.call_result(
            None,
            cx,
            move |backend| ryn_view::sync::actions::load_device_contents(backend, &library),
            move |view, result, _| view.state.apply_device_contents_reply(&request, result),
        );
    }

    pub fn preview_sync(
        &mut self,
        device: PathBuf,
        direction: SyncDirection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A preview from the Sync screen takes the options of the device.
        if let Some(request) =
            self.state
                .sync
                .preview_request(self.library(), device, direction, None)
        {
            self.open_preview(request, window, cx);
        }
    }

    /// "Review changes" of the device card of the sidebar: the Sync screen, and the review
    /// of the first direction with changes (`view::direction_to_review`). A button that
    /// names a review and opens only the screen, with the focus still on it, makes a screen
    /// reader say "Sync" and nothing of the screen (`docs/ui/accessibility.md`, "The robots").
    /// The focus stays on "Review changes" while the device is read; the sheet takes the
    /// focus as it opens, and gives it back to "Review changes" when Cancel or Escape
    /// closes it. Apply gives it to the direction that says the result
    /// (`Self::apply_sync`). With the focus on "Eject device" in between, the reader hears
    /// "Eject device" and the long line of the device before the review and after it, and a
    /// second Return ejects the device. If both directions are up to date, the Sync screen
    /// shows alone, with the focus on "Eject device", its first control. On the Sync screen
    /// the click opens the review too, so it does something visible there (the strangers).
    pub fn review_device_changes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.go(Screen::Sync, cx);
        if self.state.screen != Screen::Sync {
            return;
        }
        let Some(device) = self.state.sync.device().filter(|d| d.readable()) else {
            self.focus_sync_screen(window);
            return;
        };
        let mount = device.mount_point.clone();
        let maker = ryn_view::sync::maker_of(device);
        let lacks: Vec<ryn_api::DeviceFeature> =
            device.unavailable.iter().map(|u| u.feature).collect();
        let library = self.state.sync_library_name();
        let facts = ryn_view::sync::CardFacts {
            maker: &maker,
            known_maker: ryn_view::sync::named_maker(device).is_some(),
            kind: device.kind,
            lacks: &lacks,
            library: &library,
            adding: self.state.sync.device_adding_books(),
            shares_no_book: self.state.sync.shares_no_book(),
        };
        let cards = ryn_view::sync::direction_cards(
            self.state.sync.counts_of(&mount),
            self.state.applied_sync(&mount),
            &facts,
            ryn_api::Timestamp::now(),
        );
        match ryn_view::sync::direction_to_review(&cards) {
            Some(direction) => self.preview_sync(mount, direction, window, cx),
            None => self.focus_sync_screen(window),
        }
    }

    /// Opens the preview of a sync. While the device is read, the focus stays on the button
    /// that asked for it. The sheet that opens is a trap (`sheet::panel`): it gives the
    /// focus to its chosen direction, the first focus handle of the app in it, and gives it
    /// back to that button when it closes. A focus moved at once goes to the handle of a
    /// sheet that is not drawn yet, and the sheet gives the focus back to it: to nothing,
    /// the window (`docs/ui/accessibility.md`, "The robots"). A sheet that is open keeps the
    /// focus where it is: on the direction that the arrow keys chose, or on "Keep finished
    /// books".
    pub(crate) fn open_preview(
        &mut self,
        request: SyncPreviewRequest,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let asked = request.clone();
        self.desk.menu = None;
        self.call(
            Some(ryn_text::text!("sync-ui-actions-reading-the-device")),
            cx,
            move |backend| ryn_view::sync::actions::preview_sync_with(backend, &request),
            move |view, reply, _| view.state.apply_sync_preview(&asked, reply),
        );
    }

    pub fn toggle_sync_row(&mut self, row: u32, cx: &mut Context<Self>) {
        if let Some(dialog) = &mut self.state.sync.dialog {
            dialog.toggle_row(row);
            cx.notify();
        }
    }

    pub fn toggle_sync_merge(&mut self, cx: &mut Context<Self>) {
        if let Some(dialog) = &mut self.state.sync.dialog {
            dialog.toggle_merge();
            cx.notify();
        }
    }

    /// "Apply". The sheet closes, and the card of the applied direction on the Sync screen
    /// takes the focus, whatever opened the review: a screen reader says "Device → Readwyn
    /// panel" while the sync runs. When the card shows the result, its button takes the
    /// focus from the card and says it once: "Review again", "Up to date. Applied 245
    /// changes just now." A button that takes the focus as the sheet closes says its count
    /// from before the sync, then its new name and the result as changes of the focus, and
    /// the panel of its direction not at all: Orca 46 says no panel among the ancestors of
    /// a focus whose control before is gone with its sheet (`docs/ui/accessibility.md`, "The
    /// robots"). "Review changes" of the sidebar would say the count from before the sync;
    /// "Eject device" would say the long line of the device and no result, and a second
    /// Return would eject the device. A focus that the app moves out of the sheet to a tab
    /// stop as it closes stays (`Window::settle_traps` of GPUI).
    pub fn apply_sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let library = self.library();
        let Some((request, summary)) = self.state.sync.apply_sync_request(library) else {
            return;
        };
        let direction = summary.direction;
        self.focus_applied_card(direction, window);
        cx.notify();
        let library = request.library.clone();
        self.call_in(
            Some(ryn_text::text!("sync-ui-actions-syncing")),
            window,
            cx,
            move |backend| ryn_view::sync::actions::apply_sync(backend, &request),
            move |view, report, window, cx| {
                let follow = view.state.apply_sync(&library, report, summary);
                // The card shows the result in the next frame, and its button takes the
                // focus after that frame (`Self::render_sync`). A user who moved the focus
                // while the sync ran keeps it.
                if view.focus.sync_card(direction).is_focused(window) {
                    view.focus.sync_result = Some(direction);
                }
                if follow.refresh {
                    view.refresh(cx);
                }
                if follow.load_device_contents {
                    view.load_device_contents(cx);
                }
                if follow.load_words {
                    view.load_words(cx);
                }
            },
        );
    }

    /// The card of `direction` on the Sync screen takes the focus, if the screen shows its
    /// direction cards and no sheet or alert is open. The card is a tab stop only while it
    /// has the focus (`Self::direction_card`).
    fn focus_applied_card(&self, direction: SyncDirection, window: &mut Window) {
        let sync = &self.state.sync;
        if self.state.screen == Screen::Sync
            && sync.dialog.is_none()
            && !sync.eject_alert
            && sync.device().is_some_and(|d| d.readable())
        {
            window.focus(self.focus.sync_card(direction));
        }
    }

    /// The card of `direction` shows the result of the sync: its button takes the focus from
    /// the card, with its new name and the result as its description. A focus that left the
    /// card while the sync ran stays where it is.
    pub(crate) fn focus_applied_button(
        &mut self,
        direction: SyncDirection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.focus.sync_card(direction).is_focused(window) {
            window.focus(self.focus.sync_direction(direction));
            cx.notify();
        }
    }

    /// "Cancel" and Escape. The trap of the sheet gives the focus back to the button that
    /// opened it: a direction of the Sync screen, or "Review changes" of the sidebar.
    pub fn close_sync(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if self.state.sync.close_review().is_some() {
            cx.notify();
        }
    }

    pub fn toggle_skip_finished(&mut self, cx: &mut Context<Self>) {
        self.toggle_device_option(ryn_view::sync::DeviceOption::KeepFinished, cx);
    }

    pub fn service_action(&mut self, service: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(request) = self.state.sync.service_request(service, self.library()) else {
            return;
        };
        match request {
            // The review of the sync opens first: nothing goes to the service until "Sync"
            // (`SyncServiceReview.dc.html`).
            ServiceRequest::Sync { library, service } => {
                self.open_service_review(library, service, window, cx);
            }
            ServiceRequest::FinishConnect { service } => self.call(
                Some(ryn_text::text!("sync-ui-actions-connecting")),
                cx,
                move |backend| ryn_view::sync::actions::finish_connect(backend, &service),
                |view, (), cx| {
                    if view.state.apply_connect_finished().reload_libraries {
                        view.reload_libraries(cx);
                    }
                    crate::shared::publish(crate::shared::Change::Services, cx);
                },
            ),
            ServiceRequest::BeginConnect { service } => self.call(
                None,
                cx,
                move |backend| ryn_view::sync::actions::begin_connect(backend, &service),
                |view, (service, start), cx| {
                    view.state.apply_connect_begun(service);
                    cx.open_url(&start.url);
                },
            ),
            // Settings › Reading services takes the developer key (`SyncServiceNoKey.dc.html`).
            ServiceRequest::AddKey => {
                self.open_settings_at(Some(ryn_view::settings::state::Tab::Services), cx);
            }
        }
    }
}
