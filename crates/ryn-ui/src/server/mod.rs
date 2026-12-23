//! The library window and Readwyn server: the connection to the server that the window
//! shows, the checks every few seconds, the requests to pair of the sidebar card, and
//! the `readwyn://` URLs of the menu bar icon. Settings › Other devices
//! (`crate::settings`) shows and changes the rest.

use ryn_api::Connection;
pub use ryn_view::server::ServerState;
use ryn_view::server::{ConnectionFollowUp, QueuedFiles, VersionStep};
use ryn_view::settings::state::{Tab, tray_hidden};

use crate::window::prelude::*;

const TICK_SECONDS: u64 = 2;
use crate::settings;
use crate::shared::{self, Change};

impl LibraryWindow {
    pub fn load_server(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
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
        self.call(
            None,
            cx,
            move |backend| ryn_view::server::actions::ask_for_next_level(backend, level),
            |view, connection, cx| view.set_connection(connection, cx),
        );
    }

    pub(crate) fn set_connection(&mut self, connection: Connection, cx: &mut Context<Self>) {
        if let Some(follow_up) = self.state.server.apply_new_connection(connection) {
            self.after_connection(follow_up, cx);
        }
    }

    fn after_connection(&mut self, follow_up: ConnectionFollowUp, cx: &mut Context<Self>) {
        if follow_up.other_server {
            // The books of another server are other books (`many/sheet.rs`).
            self.clear_many_books();
        }
        if follow_up.load_libraries {
            self.reload_libraries(cx);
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
                if let Some(reader) = &self.reader {
                    let settings = *settings;
                    reader.update(cx, |reader, cx| {
                        if reader.model.doc.settings != settings {
                            reader.set_settings(settings, cx);
                        }
                    });
                }
            }
            Change::Ereaders => {
                let request = self.state.ereaders_changed_request();
                let asked = request.clone();
                // The reload gives no error: a part that does not load keeps what shows.
                self.call(
                    None,
                    cx,
                    move |backend| {
                        Ok(ryn_view::server::actions::load_ereaders_changed(
                            backend, &request,
                        ))
                    },
                    move |view, reply, _| view.state.apply_ereaders_changed(&asked, reply),
                );
            }
            Change::EreaderOptions => {
                let key = self.state.ereader_options_request();
                let asked = key.clone();
                self.call(
                    None,
                    cx,
                    move |backend| {
                        ryn_view::server::actions::load_ereader_options(backend, key.as_deref())
                    },
                    // An option that changes what the device that shows counts with
                    // loads the change counts again.
                    move |view, options, cx| {
                        if view
                            .state
                            .apply_ereader_options(asked.as_deref(), options)
                            .load_sync
                        {
                            view.load_sync(cx);
                        }
                    },
                );
            }
            // The library window made this change: it shows its devices already.
            Change::Devices(_) => {}
            Change::HighlightUndone { undo, error } => {
                self.undo_ended_after_close(undo.clone(), error.as_deref(), cx)
            }
            Change::Server => self.load_server(cx),
            // Settings › Reading services connected or disconnected an account, or changed a
            // developer key: the Sync screen shows the services as they are now.
            Change::Services => self.load_services(cx),
            Change::CurrentLibrary(_) => {}
            Change::NoteNotStored(why) => self.say(why.clone(), true, cx),
            Change::ImportCalibre => self.open_import(None, cx),
            // "Open" of Settings › Libraries: the library window shows that library, as a
            // choice in the library switcher does. The window comes to the front with the
            // focus on the new library before Orca handles the key, and Orca said only
            // "Readwyn frame": a live status names the library once the window is active and
            // its books came (`Self::follow_opened_library`).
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

    /// Checks the server every [`TICK_SECONDS`]. While the app is hidden, the check waits;
    /// when the app shows again, it runs at once (`crate::presence`). The check asks for
    /// `Backend::version` of the current library: if it changed (the list of libraries or
    /// the store of the library changed, also by another Mac), the window loads the
    /// libraries, the list, and the open book again. The reader and the edit sheet wait
    /// until they close.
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
                let Ok(request) = this.update(cx, |view, _| {
                    view.state.poll_request(u64::from(ticks), TICK_SECONDS)
                }) else {
                    break;
                };
                let backend = backend.clone();
                let found = cx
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
                    let follow_up = view.state.apply_poll(found, open, started);
                    // The toast of the changes from offline that the other Mac refused
                    // starts as the toast of a call does.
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
                    if let Some(show) = &follow_up.show {
                        view.show_page(show, window, cx);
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

    /// Opens the URLs of `show` and comes to the front: Settings if a URL opened it, else the
    /// library window. The activation of the app is not enough: on Linux and Windows it does
    /// nothing, and only the activation of a window raises that window.
    fn show_page(
        &mut self,
        show: &ryn_api::ShowRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut urls = crate::OPEN_URLS.lock();
        urls.push(show.url.clone());
        urls.extend(show.more.iter().cloned());
        drop(urls);
        let settings_opened = self.open_urls(cx);
        if !settings_opened {
            window.activate_window();
        }
        cx.activate(true);
    }

    /// Opens the URLs of [`crate::OPEN_URLS`]. Returns true if one of them opened Settings.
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
            if self.state.library.loaded {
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
                // The user hid the menu bar icon: the tab shows where to show it again.
                ryn_api::server::ServerLink::MenuBar => {
                    view.state.message = Some(tray_hidden(ryn_api::system::NAME));
                    cx.notify();
                }
                ryn_api::server::ServerLink::Server => {}
            });
        }
        settings_opened
    }

    /// Opens Settings at `tab` (⌘, and Settings in the sidebar open it at the tab that
    /// it shows).
    pub fn open_settings_at(&mut self, tab: Option<Tab>, cx: &mut Context<Self>) {
        self.desk.menu = None;
        shared::set_backend(self.backend.clone(), cx);
        settings::open(tab, cx);
        cx.notify();
    }

    /// "Create library…" of the library switcher: Settings › Libraries with the row of a
    /// new library open, so the user types the name at once. The name field has the focus:
    /// a screen reader is then in the field, not on the window.
    pub fn open_create_library(&mut self, cx: &mut Context<Self>) {
        self.desk.menu = None;
        shared::set_backend(self.backend.clone(), cx);
        settings::open_create_library(cx);
        cx.notify();
    }

    pub(crate) fn try_again(&mut self, cx: &mut Context<Self>) {
        self.call(
            Some(ryn_text::text!("server-connecting")),
            cx,
            ryn_view::server::actions::try_again,
            |view, connection, cx| {
                view.state.apply_try_again(&connection);
                view.set_connection(connection, cx);
            },
        );
    }

    pub(crate) fn book_not_available(&mut self, book: BookId, cx: &mut Context<Self>) {
        self.state.note_book_away(book);
        self.message_shown(cx);
        cx.notify();
    }

    /// "Use the libraries on this computer": a live status says the change, since only the
    /// name of the switcher shows it (`ServerState::leaves_another_device`).
    pub(crate) fn use_this_mac(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            cx,
            ryn_view::server::actions::use_this_mac,
            |view, connection, cx| {
                let said = view.state.server.leaves_another_device(&connection);
                view.set_connection(connection, cx);
                if said {
                    view.desk.announcement =
                        Some(ryn_text::text!("server-showing-this-device-libraries"));
                    cx.notify();
                }
            },
        );
    }

    /// Allow or Deny of a request to pair in the sidebar card: the request at `at` that the
    /// card shows. The card loads the requests again also when the server refuses the
    /// answer, because another request replaced the shown one.
    pub(crate) fn answer_request(
        &mut self,
        id: String,
        at: ryn_api::Timestamp,
        allow: bool,
        cx: &mut Context<Self>,
    ) {
        let answer = self.state.server.pair_answer(id, at, allow);
        self.call(
            None,
            cx,
            move |backend| ryn_view::server::actions::answer_request(backend, &answer),
            |view, answer, cx| {
                view.state.apply_pair_answer(answer);
                view.load_server(cx);
                shared::publish(Change::Server, cx);
            },
        );
    }
}
