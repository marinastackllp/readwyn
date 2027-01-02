use ryn_view::sync::DeviceIdentity;
use ryn_view::sync::{ServiceRequest, SyncPreviewRequest};

use crate::window::prelude::*;

impl LibraryWindow {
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

    pub(crate) fn check_devices_now(&mut self, cx: &mut Context<Self>) {
        background::run(
            &self.backend,
            cx,
            ryn_view::sync::actions::detect_devices,
            |view, found, cx| view.apply_found_devices(found, false, cx),
        )
        .detach();
    }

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
        let request = self.state.sync.device_contents_request(library);
        if self.state.device_filter_ended() {
            self.refresh(cx);
        }
        let Some(request) = request else {
            return;
        };
        let library = request.library.clone();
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
        if let Some(request) =
            self.state
                .sync
                .preview_request(self.library(), device, direction, None)
        {
            self.open_preview(request, window, cx);
        }
    }

    /// The focus stays on "Review changes" while the device is read. With the focus on "Eject
    /// device" in between, a screen reader says that button before and after the review, and a
    /// second Return ejects the device.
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
            books_to_add: self.state.sync.device_books_to_add(),
            shares_no_book: self.state.sync.shares_no_book(),
            placed_highlights: self.state.sync.placed_highlights_of(&mount),
            count_failed: self.state.sync.count_failed_of(&mount),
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

    /// Do not move the focus here: the sheet is not drawn yet, and it would later give the focus
    /// back to its own handle, so to nothing. The trap of the sheet (`sheet::panel`) takes the
    /// focus from the button that asked and gives it back.
    pub(crate) fn open_preview(
        &mut self,
        request: SyncPreviewRequest,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let asked = request.clone();
        self.desk.menu = None;
        self.call_result(
            Some(Step::of(
                ryn_text::text!("sync-ui-actions-reading-the-device"),
                self.state.place_of(&request.library),
                (
                    DeviceIdentity::of(request.key.as_deref(), &request.device),
                    request.direction,
                ),
            )),
            cx,
            move |backend| ryn_view::sync::actions::preview_sync_with(backend, &request),
            move |view, reply, _| view.state.apply_sync_preview_reply(&asked, reply),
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

    /// The card of the direction takes the focus while the sync runs, and its button only when it
    /// shows the result.
    /// A button that takes the focus as the sheet closes says its count from before the sync, and
    /// Orca 46 does not say the panel. On "Eject device", a second Return would eject the device.
    pub fn apply_sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let library = self.library();
        let Some((request, summary)) = self.state.sync.apply_sync_request(library) else {
            return;
        };
        let direction = summary.direction;
        self.focus_applied_card(direction, window);
        cx.notify();
        let library = request.library.clone();
        let device = summary.device.as_deref();
        let device = device.map(|mount| self.state.sync.identity_at(mount));
        let work = long_tasks(cx).during(
            LongTask::SyncDevice,
            self.state.server.computer(),
            move |backend| ryn_view::sync::actions::apply_sync(backend, &request),
        );
        self.call_in(
            Some(Step::of(
                ryn_text::text!("sync-ui-actions-syncing"),
                self.state.place_of(&library),
                (direction, device),
            )),
            |reason| ryn_text::text!("sync-not-complete", reason = reason),
            window,
            cx,
            work,
            move |view, report, window, cx| {
                let follow = view.state.apply_sync(&library, report, summary);
                if view.focus.sync_card(direction).is_focused(window) {
                    view.focus.sync_result = Some(direction);
                }
                if follow.refresh {
                    view.refresh(cx);
                }
                if view.state.screen == Screen::Notebook {
                    view.load_notebook_books(cx);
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
            ServiceRequest::Sync { library, service } => {
                self.open_service_review(library, service, window, cx);
            }
            ServiceRequest::FinishConnect { service } => {
                let asked = service.clone();
                let touched = Touched::service(&service);
                let store = open_stores(cx).begin_change(touched, move |backend| {
                    ryn_view::sync::actions::finish_connect(backend, &service)
                });
                self.store_result_before_quit(
                    Step::of(
                        ryn_text::text!("sync-ui-actions-connecting"),
                        self.state.place_of_computer(),
                        &asked,
                    ),
                    cx,
                    store,
                    move |view, result: ApiResult<()>, cx| {
                        if let Err(error) = result {
                            view.state.apply_connect_failed(&asked, error);
                            return;
                        }
                        if view.state.apply_connect_finished().reload_libraries {
                            view.reload_libraries(cx);
                        }
                        crate::shared::publish(crate::shared::Change::Services, cx);
                    },
                )
            }
            ServiceRequest::BeginConnect { service } => self.call(
                None,
                |reason| ryn_text::text!("sync-service-not-connected", reason = reason),
                cx,
                move |backend| ryn_view::sync::actions::begin_connect(backend, &service),
                |view, (service, start), cx| {
                    view.state.apply_connect_begun(service);
                    cx.open_url(&start.url);
                },
            ),
            ServiceRequest::AddKey => {
                self.open_settings_at(Some(ryn_view::settings::state::Tab::Services), cx);
            }
        }
    }
}
