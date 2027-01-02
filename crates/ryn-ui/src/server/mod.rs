use ryn_api::{Computer, Connection};
pub use ryn_view::server::ServerState;
use ryn_view::server::{ConnectionFollowUp, QueuedFiles, VersionStep};
use ryn_view::settings::state::{Tab, tray_hidden};
use ryn_view::sync::DeviceOptionsRequest;

use crate::window::prelude::*;

const TICK_SECONDS: u64 = 2;
use crate::settings;
use crate::shared::{self, Change};

impl LibraryWindow {
    pub fn load_server(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            |reason| ryn_text::text!("server-not-loaded", reason = reason),
            cx,
            ryn_view::server::actions::load_server,
            |view, load, cx| {
                let connection = view.state.server.apply_load(load);
                view.set_connection(connection, cx);
            },
        );
    }

    pub(crate) fn ask_for_next_level(&mut self, cx: &mut Context<Self>) {
        let Some(level) = self.state.server.ask_for_next_level_request() else {
            return;
        };
        self.store_change(
            Step::quiet("access-request", self.state.place_of_computer(), level),
            |reason| ryn_text::text!("server-request-not-sent", reason = reason),
            cx,
            Touched::default(),
            move |backend| ryn_view::server::actions::ask_for_next_level(backend, level),
            |view, connection, cx| view.set_connection(connection, cx),
        );
    }

    pub(crate) fn set_connection(&mut self, connection: Connection, cx: &mut Context<Self>) {
        if self.state.connection_reads_again() {
            self.reload_libraries(cx);
            return;
        }
        let next = connection.clone();
        let follow_up =
            self.take_connection(&next, cx, |state| state.apply_new_connection(connection));
        if let Some(follow_up) = follow_up {
            self.after_connection(follow_up, cx);
        }
    }

    /// The only place where the state takes another connection: an open note field must close before.
    pub(crate) fn take_connection<T>(
        &mut self,
        next: &Connection,
        cx: &mut Context<Self>,
        take: impl FnOnce(&mut ViewState) -> T,
    ) -> T {
        if Computer::from(next) != self.state.server.computer() {
            self.leave_note_fields(cx);
        }
        take(&mut self.state)
    }

    fn after_connection(&mut self, follow_up: ConnectionFollowUp, cx: &mut Context<Self>) {
        if follow_up.other_server {
            self.clear_many_books();
        }
        let shows_another = self.state.server.connection.shows_another_mac();
        shared::long_tasks(cx).show_another_computer(shows_another);
        if follow_up.load_libraries {
            self.reload_libraries(cx);
        } else if follow_up.load_list {
            self.refresh(cx);
        }
        shared::publish(Change::Connection(self.state.server.connection.clone()), cx);
        if follow_up.open_pairing {
            self.open_settings_at(Some(Tab::Devices), cx);
        }
        cx.notify();
    }

    pub(crate) fn on_shared_change(&mut self, change: &Change, cx: &mut Context<Self>) {
        match change {
            Change::Appearance(appearance) => {
                self.state.apply_appearance(*appearance);
                cx.notify();
            }
            Change::Libraries => {
                self.state.apply_libraries_changed();
                self.reload_libraries(cx);
            }
            Change::Connection(connection) => self.set_connection(connection.clone(), cx),
            Change::Reader(settings) => {
                self.set_intro_reader(*settings, cx);
                if let Some(comic) = &self.comic {
                    let settings = *settings;
                    comic.update(cx, |comic, cx| {
                        if comic.state.settings != settings {
                            comic.set_settings(settings, cx);
                        }
                    });
                }
                for reader in self.reader.iter().chain(self.prepared_reader()) {
                    let settings = *settings;
                    reader.update(cx, |reader, cx| {
                        if reader.model.doc.settings != settings {
                            reader.use_settings(settings, cx);
                        }
                    });
                }
            }
            Change::Ereaders => {
                let request = self.state.ereaders_changed_request();
                let asked = request.clone();
                let read = self.begin_options_read(request.load.key.as_deref(), cx);
                self.call(
                    None,
                    |reason| ryn_text::text!("sync-not-loaded", reason = reason),
                    cx,
                    move |backend| {
                        Ok(ryn_view::server::actions::load_ereaders_changed(
                            backend, &request,
                        ))
                    },
                    move |view, mut reply, cx| {
                        if view.missed_a_choice(&asked.load, &read, cx) {
                            reply.options = None;
                        }
                        view.state.apply_ereaders_changed(&asked, reply);
                    },
                );
            }
            Change::EreaderOptions => self.load_options(cx),
            Change::DefaultOptions(options) => {
                let (key, options) = (None, *options);
                let chosen = DeviceOptionsRequest { key, options };
                self.state.sync.show_choice(&chosen);
                // The window that stores it can fail to store it.
                self.load_options_again(cx);
                cx.notify();
            }
            // The library window made this change: it shows its devices already.
            Change::Devices(_) => {}
            Change::HighlightDeleted(deleted) => self.delete_ended_after_close(deleted, cx),
            Change::HighlightUndone { undo, error } => {
                self.undo_ended_after_close(undo.clone(), error.as_deref(), cx)
            }
            Change::HighlightStoredAfterClose(target) => {
                self.highlight_stored_after_close(target, cx)
            }
            Change::Server => self.load_server(cx),
            Change::Services => self.load_services(cx),
            Change::ServiceKey(service) => {
                self.state.sync.apply_service_key_changed(service);
                self.load_services(cx);
            }
            Change::CurrentLibrary(_) => {}
            Change::NoteNotStored(why)
            | Change::HighlightNotStored(why)
            | Change::BookmarkNotStored(why)
            | Change::WordNotStored(why)
            | Change::SettingNotStored(why)
            | Change::PlaceNotStored(why) => self.say(why.clone(), true, cx),
            Change::VoiceOfSettingsNotStored(_, why) => {
                if crate::settings::window(cx).is_none() {
                    self.say(why.clone(), true, cx);
                }
            }
            Change::Languages => {
                self.load_languages(cx);
                if let Some(reader) = &self.reader {
                    reader.update(cx, |reader, cx| reader.load_script_fonts(cx));
                }
            }
            Change::ImportCalibre => self.open_import(None, cx),
            // The window comes to the front before Orca handles the key, and Orca said only
            // "Readwyn frame". So a live status names the library later
            // (`Self::follow_opened_library`).
            Change::OpenLibrary(library) => {
                if self.state.is_other_library(library) && !self.asks_before_switch(cx) {
                    self.select_library(library.clone(), cx);
                    self.desk.opened_pending =
                        Some((library.clone(), self.state.library.rows_version));
                }
            }
            Change::Library3d(settings) => {
                if let Some(view) = &self.library3d {
                    let settings = settings.clone();
                    view.update(cx, |view, cx| {
                        if view.screen.settings_to_share().as_ref() != Some(&settings) {
                            view.set_settings(settings, cx);
                        }
                    });
                }
            }
        }
    }

    pub(crate) fn watch_server(&self, window: &Window, cx: &mut Context<Self>) -> Task<()> {
        let backend = self.backend.clone();
        cx.spawn_in(window, async move |this, cx| {
            let mut ticks: u32 = 0;
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(TICK_SECONDS))
                    .await;
                crate::presence::shown(cx).await;
                ticks += 1;
                let Ok((request, shown)) = this.update(cx, |view, _| {
                    let request = view.state.poll_request(u64::from(ticks), TICK_SECONDS);
                    (request, view.state.server.connection.clone())
                }) else {
                    break;
                };
                let backend = backend.clone();
                let mut found = cx
                    .background_executor()
                    .spawn(async move {
                        ryn_view::server::actions::poll_server(backend.as_ref(), request)
                    })
                    .await;
                let alive = this.update_in(cx, |view, window, cx| {
                    view.open_urls(cx);
                    let open = view.reader.is_some() || view.comic.is_some() || view.edit.is_some();
                    let started = view.session.started;
                    let given = view.state.notices.given;
                    if let Some(version) = &found.version {
                        if let Some(reader) = &view.reader {
                            reader.update(cx, |reader, cx| reader.follow(version, cx));
                        }
                        if let Some(comic) = &view.comic {
                            comic.update(cx, |comic, cx| comic.follow(version, cx));
                        }
                    }
                    let now = view.state.server.connection.clone();
                    if now != shown {
                        // The poll can have read it before a switch. The next one reads again.
                        found.connection = None;
                    }
                    let next = found.connection.clone().unwrap_or(now);
                    let follow_up = view
                        .take_connection(&next, cx, |state| state.apply_poll(found, open, started));
                    if view.state.notices.given != given {
                        view.message_shown(cx);
                        cx.notify();
                    }
                    if let VersionStep::Reload { load_detail } = follow_up.version {
                        view.reload_libraries(cx);
                        if let Some(book) = load_detail {
                            view.load_detail(book, cx);
                        }
                    }
                    if let Some(connection) = follow_up.connection {
                        view.after_connection(connection, cx);
                    }
                    if !follow_up.shows.is_empty() {
                        view.show_pages(&follow_up.shows, window, cx);
                    }
                    if follow_up.load_words {
                        view.load_words(cx);
                    }
                    if follow_up.redraw {
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
    }

    /// On Linux and Windows, the activation of the app does nothing: only the activation of a
    /// window raises that window.
    fn show_pages(
        &mut self,
        shows: &[ryn_api::ShowRequest],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut urls = crate::OPEN_URLS.lock();
        for show in shows {
            urls.push(show.url.clone());
            urls.extend(show.more.iter().cloned());
        }
        drop(urls);
        let settings_opened = self.open_urls(cx);
        if !settings_opened {
            window.activate_window();
        }
        cx.activate(true);
    }

    pub(crate) fn open_urls(&mut self, cx: &mut Context<Self>) -> bool {
        let mut urls: Vec<String> = std::mem::take(&mut *crate::OPEN_URLS.lock());
        let files = Self::take_file_urls(&mut urls);
        match self.state.queued_files(files) {
            QueuedFiles::NoFile => {}
            QueuedFiles::Open(files) => self.open_book_files(files, cx),
            QueuedFiles::Wait(waiting) => {
                crate::OPEN_URLS.lock().extend(waiting);
            }
        }
        for link in ryn_view::opened::take_book_links(&mut urls) {
            if self.state.library.first_list_came {
                self.open_book_link(link, cx);
            } else {
                crate::OPEN_URLS.lock().push(link.url());
            }
        }
        let mut settings_opened = false;
        for url in urls {
            let Some(link) = ryn_api::server::ServerLink::parse(&url) else {
                continue;
            };
            let Some(handle) = settings::open(Some(Tab::Devices), cx) else {
                continue;
            };
            settings_opened = true;
            let _ = handle.update(cx, |view, _, cx| match link {
                ryn_api::server::ServerLink::Pair => view.open_pairing(ryn_api::Level::Reading, cx),
                ryn_api::server::ServerLink::MenuBar => {
                    view.state.message = Some(tray_hidden(ryn_api::system::NAME));
                    cx.notify();
                }
                ryn_api::server::ServerLink::Server => {}
            });
        }
        settings_opened
    }

    pub fn open_settings_at(&mut self, tab: Option<Tab>, cx: &mut Context<Self>) {
        self.desk.menu = None;
        shared::set_backend(self.backend.clone(), cx);
        settings::open(tab, cx);
        cx.notify();
    }

    pub fn open_create_library(&mut self, cx: &mut Context<Self>) {
        self.desk.menu = None;
        shared::set_backend(self.backend.clone(), cx);
        settings::open_create_library(cx);
        cx.notify();
    }

    pub(crate) fn try_again(&mut self, cx: &mut Context<Self>) {
        let line = ryn_text::text!("server-connecting");
        self.call(
            Some(Step::only(line, Place::App).with_line(line)),
            |reason| ryn_text::text!("server-not-connected", reason = reason),
            cx,
            ryn_view::server::actions::try_again,
            |view, tried, cx| {
                let connection = view.state.apply_try_again(tried);
                view.set_connection(connection, cx);
                cx.notify();
            },
        );
    }

    pub(crate) fn book_not_available(&mut self, book: BookId, cx: &mut Context<Self>) {
        self.state.note_book_away(book);
        self.message_shown(cx);
        cx.notify();
    }

    pub(crate) fn use_this_mac(&mut self, cx: &mut Context<Self>) {
        let held = self.held_before_switch(cx);
        let store = shared::open_stores(cx).begin_switch(move |backend| {
            held.run_then(backend, ryn_view::server::actions::use_this_mac)
        });
        self.store_result_before_quit(
            Step::only("server-switch", Place::App),
            cx,
            store,
            |view, switched, cx| {
                switched.show(|connection| view.show_this_mac(connection, cx));
            },
        );
    }

    fn show_this_mac(&mut self, connection: ApiResult<Connection>, cx: &mut Context<Self>) {
        let connection = match connection {
            Ok(connection) => connection,
            Err(error) => {
                return self.state.notices.failure(error, |reason| {
                    ryn_text::text!("server-connection-not-changed", reason = reason)
                });
            }
        };
        let said = self.state.server.leaves_another_device(&connection);
        self.set_connection(connection, cx);
        if said {
            self.desk.announcement = Some(ryn_text::text!("server-showing-this-device-libraries"));
            cx.notify();
        }
    }

    pub(crate) fn answer_request(
        &mut self,
        id: String,
        at: ryn_api::Timestamp,
        allow: bool,
        cx: &mut Context<Self>,
    ) {
        let step = Step::quiet("pair-answer", Place::App, &id);
        let answer = self.state.server.pair_answer(id, at, allow);
        self.store_change(
            step,
            |reason| ryn_text::text!("server-not-loaded", reason = reason),
            cx,
            Touched::server(),
            move |backend| ryn_view::server::actions::answer_request(backend, &answer),
            |view, answer, cx| {
                view.state.apply_pair_answer(answer);
                view.load_server(cx);
                shared::publish(Change::Server, cx);
            },
        );
    }
}
