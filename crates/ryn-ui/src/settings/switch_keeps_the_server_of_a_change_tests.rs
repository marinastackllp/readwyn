use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::channel;
use std::sync::{Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use gpui::{TestAppContext, WindowHandle};
use ryn_api::server::ChosenServer;
use ryn_api::{
    BookId, ChangedNote, Computer, ConnectedMacs, DeveloperKeyState, HighlightChange, LibraryInfo,
    PartialBackend, ServiceInfo, ServiceKey, Target,
};
use ryn_test_rules::waits::until_the_other_threads_wait;

use super::*;
use crate::LibraryWindow;

const LONG: Duration = Duration::from_secs(10);

thread_local! {
    static KEPT: Cell<Option<&'static str>> = const { Cell::new(None) };
}

struct Kept(&'static str);

impl ChosenServer for Kept {
    fn run(&self, work: Box<dyn FnOnce() + '_>) {
        let before = KEPT.replace(Some(self.0));
        work();
        KEPT.set(before);
    }

    fn computer(&self) -> Option<Computer> {
        Some((&TwoServers::connection_to(self.0)).into())
    }
}

#[derive(Default)]
struct State {
    is_here: bool,
    next_read_waits: bool,
    first_may_end: bool,
    calls: Vec<String>,
}

/// The app shows the libraries of the computer "study", until the user chooses this one.
#[derive(Default)]
struct TwoServers {
    state: Mutex<State>,
    changed: Condvar,
}

impl TwoServers {
    fn now(&self) -> &'static str {
        match self.state.lock().unwrap().is_here {
            true => "here",
            false => "study",
        }
    }

    fn call(&self, change: impl std::fmt::Display) -> ApiResult<()> {
        let server = KEPT.get().unwrap_or_else(|| self.now());
        let mut state = self.state.lock().unwrap();
        state.calls.push(format!("{change} on {server}"));
        self.changed.notify_all();
        Ok(())
    }

    fn first_change(&self, change: impl std::fmt::Display) -> ApiResult<()> {
        self.call(change)?;
        self.wait_for_go_on();
        Ok(())
    }

    fn wait_for_go_on(&self) {
        let state = self.state.lock().unwrap();
        let wait = self
            .changed
            .wait_timeout_while(state, LONG, |state| !state.first_may_end);
        drop(wait.unwrap());
    }

    fn go_on(&self) {
        self.state.lock().unwrap().first_may_end = true;
        self.changed.notify_all();
    }

    fn calls(&self) -> Vec<String> {
        self.state.lock().unwrap().calls.clone()
    }

    fn shown(&self) -> Connection {
        Self::connection_to(self.now())
    }

    fn connection_to(server: &str) -> Connection {
        if server == "here" {
            return Connection::this_mac("Here");
        }
        Connection {
            target: Target::AnotherMac {
                address: "study:7313".into(),
            },
            level: Some(Level::Reading),
            ..Connection::this_mac("Study")
        }
    }
}

fn library(id: &str) -> LibraryInfo {
    LibraryInfo {
        id: LibraryId(id.into()),
        name: id.into(),
        data_folder: Default::default(),
    }
}

impl PartialBackend for TwoServers {
    fn chosen_server(&self) -> Option<Arc<dyn ChosenServer>> {
        Some(Arc::new(Kept(self.now())))
    }

    fn connection(&self) -> ApiResult<Connection> {
        let shown = self.shown();
        if std::mem::take(&mut self.state.lock().unwrap().next_read_waits) {
            self.wait_for_go_on();
        }
        Ok(shown)
    }

    fn use_this_mac(&self) -> ApiResult<Connection> {
        let mut state = self.state.lock().unwrap();
        state.is_here = true;
        state.calls.push("this computer".into());
        drop(state);
        Ok(self.shown())
    }

    fn ask_for_level(&self, level: Level) -> ApiResult<Connection> {
        self.call(format!("ask for {level:?}"))?;
        Ok(self.shown())
    }

    fn connected_macs(&self) -> ApiResult<ConnectedMacs> {
        Ok(ConnectedMacs::default())
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home")])
    }

    fn rename_library(&self, id: &LibraryId, name: &str) -> ApiResult<LibraryInfo> {
        self.first_change(format!("{} is {name}", id.0))?;
        Ok(library(name))
    }

    fn create_library(&self, name: &str) -> ApiResult<LibraryInfo> {
        self.call(format!("new {name}"))?;
        Ok(library(name))
    }

    fn set_service_key(&self, service: &str, _: &ServiceKey) -> ApiResult<()> {
        self.first_change(format!("key of {service}"))
    }

    fn disconnect_service(&self, service: &str) -> ApiResult<()> {
        self.call(format!("no {service}"))
    }

    fn set_on_device_connect(&self, action: OnDeviceConnect) -> ApiResult<()> {
        self.call(format!("{action:?}"))
    }

    fn computer_of_calls(&self) -> Option<Computer> {
        let server = KEPT.get().unwrap_or_else(|| self.now());
        Some((&Self::connection_to(server)).into())
    }

    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        change: &HighlightChange,
    ) -> ApiResult<ChangedNote> {
        self.call("a note")?;
        Ok(change.changed(None))
    }

    fn set_rating(&self, _: &LibraryId, _: BookId, rating: Option<u8>) -> ApiResult<()> {
        match rating {
            Some(1) => self.first_change("rating 1"),
            _ => self.call(format!("rating {}", rating.unwrap_or(0))),
        }
    }
}

struct App {
    cx: TestAppContext,
    backend: Arc<TwoServers>,
    settings: WindowHandle<SettingsWindow>,
    main: WindowHandle<LibraryWindow>,
    threads: Vec<JoinHandle<bool>>,
}

impl App {
    fn new() -> App {
        let mut cx = TestAppContext::single();
        let backend = Arc::new(TwoServers::default());
        let shared: Arc<dyn Backend> = backend.clone();
        cx.update(|cx| {
            crate::install(cx);
            theme::apply(Appearance::default(), cx);
            shared::set_backend(shared.clone(), cx);
        });
        let of_settings = shared.clone();
        let settings = cx.add_window(move |window, cx| {
            SettingsWindow::new(of_settings, Tab::Reading, window, cx)
        });
        let main = cx.add_window(move |window, cx| LibraryWindow::new(shared, window, cx));
        cx.run_until_parked();
        let mut app = App {
            cx,
            backend,
            settings,
            main,
            threads: Vec::new(),
        };
        app.in_settings(|view, _, _| view.state.libraries = vec![library("home")]);
        app
    }

    fn in_settings(
        &mut self,
        act: impl FnOnce(&mut SettingsWindow, &mut Window, &mut Context<SettingsWindow>),
    ) {
        self.settings.update(&mut self.cx, act).unwrap();
    }

    fn in_main(&mut self, act: impl FnOnce(&mut LibraryWindow, &mut Context<LibraryWindow>)) {
        let act = |view: &mut LibraryWindow, _: &mut Window, cx: &mut Context<_>| act(view, cx);
        self.main.update(&mut self.cx, act).unwrap();
    }

    /// Each task of the background gets its own thread, as in the app. A task that waits stays.
    fn run_background(&mut self) {
        loop {
            let (ran, has_run) = channel();
            let dispatcher = self.cx.dispatcher.clone();
            self.threads.push(std::thread::spawn(move || {
                let is_one = dispatcher.tick(true);
                ran.send(is_one).ok();
                is_one
            }));
            until_the_other_threads_wait();
            if has_run.try_recv() == Ok(false) {
                return;
            }
        }
    }

    fn run(&mut self) {
        loop {
            self.run_background();
            if !self.cx.dispatcher.tick(false) {
                return;
            }
        }
    }

    fn connections_from_now(&mut self) -> Rc<RefCell<Vec<Connection>>> {
        let told = Rc::<RefCell<Vec<_>>>::default();
        let to_windows = told.clone();
        self.cx.update(|cx| {
            let hub = shared::hub(cx);
            let keep = move |_, change: &shared::Change, _: &mut gpui::App| {
                if let shared::Change::Connection(connection) = change {
                    to_windows.borrow_mut().push(connection.clone());
                }
            };
            cx.subscribe(&hub, keep).detach();
        });
        told
    }

    fn end(&mut self) -> Vec<String> {
        self.backend.go_on();
        for thread in std::mem::take(&mut self.threads) {
            thread.join().unwrap();
        }
        self.cx.run_until_parked();
        self.backend.calls()
    }
}

fn rename_and_create(app: &mut App) {
    app.in_settings(|v, _, cx| {
        v.state.editing = Some(Editing::Library(LibraryId("home".into())));
        v.save_name("New".into(), cx);
    });
    app.run();
    app.in_settings(|v, _, cx| {
        v.state.editing = Some(Editing::NewLibrary);
        v.save_name("Kids".into(), cx);
    });
}

fn save_the_key(app: &mut App) {
    app.in_settings(|v, window, cx| {
        let service = ServiceInfo {
            id: "goodreads".into(),
            name: "Goodreads".into(),
            connected: true,
            unreadable: false,
            last_synced: None,
            developer_key: DeveloperKeyState::Saved,
        };
        v.open_service_key(&service, window, cx);
        v.type_service_key("typed", "secret", cx);
        v.save_service_key(cx);
    });
    app.run();
}

fn disconnect(app: &mut App) {
    app.in_settings(|v, _, cx| {
        let (id, name) = ("goodreads".into(), "Goodreads".into());
        v.ask(Confirm::DisconnectService { id, name }, cx);
        v.confirmed(cx);
    });
}

fn save_the_key_and_disconnect(app: &mut App) {
    save_the_key(app);
    disconnect(app);
}

fn rate(app: &mut App, rating: u8) {
    app.in_main(|v, cx| {
        v.state.library.current = Some(LibraryId("home".into()));
        v.state.book.selected = Some(BookId(1));
        v.set_rating(Some(rating), cx);
    });
    app.run();
}

fn rate_twice(app: &mut App) {
    for rating in [1, 2] {
        rate(app, rating);
    }
}

struct Change {
    makes: fn(&mut App),
    calls: [&'static str; 3],
}

const NAME: Change = Change {
    makes: rename_and_create,
    calls: ["home is New on study", "this computer", "new Kids on study"],
};

const KEY: Change = Change {
    makes: save_the_key_and_disconnect,
    calls: [
        "key of goodreads on study",
        "this computer",
        "no goodreads on study",
    ],
};

const RATING: Change = Change {
    makes: rate_twice,
    calls: ["rating 1 on study", "this computer", "rating 2 on study"],
};

fn switch_in_settings(app: &mut App) {
    app.in_settings(|v, _, cx| v.use_this_mac(cx));
}

fn switch_in_main(app: &mut App) {
    app.in_main(|v, cx| v.use_this_mac(cx));
}

const SWITCHES: [fn(&mut App); 2] = [switch_in_settings, switch_in_main];

fn a_change_that_waits_goes_to_the_server_that_the_user_saw(
    Change { makes, calls }: Change,
    switch: fn(&mut App),
) {
    let mut app = App::new();
    makes(&mut app);
    app.run();
    switch(&mut app);
    app.run();
    assert_eq!(app.backend.calls(), calls[..2], "the switch does not wait");
    assert_eq!(app.end(), calls);
}

#[test]
fn a_name_that_waits_goes_to_the_server_that_the_user_saw() {
    ryn_test_rules::own_process!();
    a_change_that_waits_goes_to_the_server_that_the_user_saw(NAME, switch_in_settings);
}

#[test]
fn a_service_key_that_waits_goes_to_the_server_that_the_user_saw() {
    ryn_test_rules::own_process!();
    a_change_that_waits_goes_to_the_server_that_the_user_saw(KEY, switch_in_main);
}

#[test]
fn a_rating_that_waits_goes_to_the_server_that_the_user_saw() {
    ryn_test_rules::own_process!();
    a_change_that_waits_goes_to_the_server_that_the_user_saw(RATING, switch_in_settings);
}

fn a_change_that_waits_at_a_quit_after_a_switch_goes_to_the_server_that_the_user_saw(
    Change { makes, calls }: Change,
    switch: fn(&mut App),
) {
    let mut app = App::new();
    makes(&mut app);
    app.run();
    switch(&mut app);
    app.run();
    let backend = app.backend.clone();
    let goes_on = std::thread::spawn(move || {
        until_the_other_threads_wait();
        backend.go_on();
    });
    app.cx.quit();
    assert_eq!(app.backend.calls(), calls, "at the end of the app");
    goes_on.join().unwrap();
    app.end();
}

#[test]
fn a_name_that_waits_at_a_quit_after_a_switch_goes_to_the_server_that_the_user_saw() {
    ryn_test_rules::own_process!();
    a_change_that_waits_at_a_quit_after_a_switch_goes_to_the_server_that_the_user_saw(
        NAME,
        switch_in_main,
    );
}

#[test]
fn a_service_key_that_waits_at_a_quit_after_a_switch_goes_to_the_server_that_the_user_saw() {
    ryn_test_rules::own_process!();
    a_change_that_waits_at_a_quit_after_a_switch_goes_to_the_server_that_the_user_saw(
        KEY,
        switch_in_settings,
    );
}

#[test]
fn a_rating_that_waits_at_a_quit_after_a_switch_goes_to_the_server_that_the_user_saw() {
    ryn_test_rules::own_process!();
    a_change_that_waits_at_a_quit_after_a_switch_goes_to_the_server_that_the_user_saw(
        RATING,
        switch_in_main,
    );
}

#[test]
fn a_change_for_the_new_server_does_not_wait_for_one_of_the_server_that_the_user_left() {
    ryn_test_rules::own_process!();
    for switch in SWITCHES {
        let mut app = App::new();
        rate(&mut app, 1);
        switch(&mut app);
        app.run();
        rate(&mut app, 2);
        assert_eq!(
            app.backend.calls(),
            ["rating 1 on study", "this computer", "rating 2 on here"]
        );
        app.end();
    }
}

/// Another computer can end the access of this one: no choice of the user tells the windows.
#[test]
fn a_change_for_a_server_that_only_settings_read_does_not_wait_for_one_of_the_server_before_it() {
    ryn_test_rules::own_process!();
    let mut app = App::new();
    save_the_key(&mut app);
    PartialBackend::use_this_mac(&*app.backend).unwrap();
    app.in_settings(|v, _, cx| v.load_connection(cx));
    app.run();
    app.in_settings(|v, _, _| assert_eq!(v.state.connection, Connection::this_mac("Here")));
    disconnect(&mut app);
    app.run();
    assert_eq!(
        app.backend.calls(),
        [
            "key of goodreads on study",
            "this computer",
            "no goodreads on here"
        ]
    );
    app.end();
}

#[test]
fn a_change_goes_to_the_shown_server_until_the_window_shows_the_new_one() {
    for switch in SWITCHES {
        let mut app = App::new();
        switch(&mut app);
        while app.backend.calls().is_empty() {
            assert!(app.cx.dispatcher.tick(false), "the switch runs");
        }
        app.in_settings(|v, _, cx| v.set_on_connect(OnDeviceConnect::ShowSync, cx));
        app.cx.run_until_parked();
        app.in_settings(|v, _, cx| v.set_on_connect(OnDeviceConnect::Stay, cx));
        app.cx.run_until_parked();
        assert_eq!(
            app.end(),
            ["this computer", "ShowSync on study", "Stay on here"]
        );
    }
}

#[test]
fn the_library_window_shows_the_new_server_if_settings_closes_before_the_reply() {
    let mut app = App::new();
    switch_in_settings(&mut app);
    app.in_settings(|_, window, _| window.remove_window());
    app.cx.run_until_parked();
    app.in_main(|v, _| assert_eq!(v.state.server.connection, Connection::this_mac("Here")));
}

#[test]
fn the_end_of_the_app_does_a_call_of_the_library_window_that_did_not_run() {
    type Call = fn(&mut LibraryWindow, &mut Context<LibraryWindow>);
    let calls: [(Call, &str); 2] = [
        (|v, cx| v.use_this_mac(cx), "this computer"),
        (|v, cx| v.ask_for_next_level(cx), "ask for Admin on study"),
    ];
    for (call, stored) in calls {
        for quit in [true, false] {
            let mut app = App::new();
            app.in_main(call);
            assert_eq!(app.backend.calls(), [""; 0], "the call must not have run");
            if quit {
                app.cx.quit();
            } else {
                let close = |_: &mut LibraryWindow, window: &mut Window, _: &mut Context<_>| {
                    window.remove_window()
                };
                app.main.update(&mut app.cx, close).unwrap();
            }
            assert_eq!(app.backend.calls(), [stored], "quit: {quit}");
        }
    }
}

type Read = fn(&mut SettingsWindow, &mut Context<SettingsWindow>);

const READS: [Read; 2] = [
    SettingsWindow::load_connection,
    SettingsWindow::load_devices,
];

#[test]
fn a_text_typed_after_only_the_settings_read_the_connection_is_for_its_computer() {
    ryn_test_rules::own_process!();
    for read in READS {
        let mut app = App::new();
        app.backend.state.lock().unwrap().is_here = true;
        app.in_settings(|v, _, cx| read(v, cx));
        app.run();
        let backend = app.backend.clone();
        app.in_main(|v, cx| {
            assert_eq!(v.state.server.computer(), Computer::default());
            let target = ryn_view::book::BookTarget {
                library: LibraryId("home".into()),
                book: BookId(1),
            };
            let change = HighlightChange::note(Some("typed".into()));
            let id = "highlight".into();
            let edit = ryn_view::book::NoteEdit { id, change };
            let note = shared::unsaved_notes(cx).book_page_note(target, edit, Some(None));
            assert!(note.run(backend.as_ref()).unwrap().is_some());
        });
        assert_eq!(app.end(), ["a note on here"]);
    }
}

fn a_connection_read_before_a_switch_does_not_show_after_it(read: impl Fn(&mut App)) {
    for switch in SWITCHES {
        let mut app = App::new();
        app.backend.state.lock().unwrap().next_read_waits = true;
        read(&mut app);
        switch(&mut app);
        app.run();
        let told = app.connections_from_now();
        app.end();
        let here = Connection::this_mac("Here");
        assert!(told.borrow().iter().all(|one| *one == here), "{told:?}");
        app.in_settings(|v, _, _| assert_eq!(v.state.connection, here));
        app.in_main(|v, _| assert_eq!(v.state.server.connection, here));
    }
}

#[test]
fn a_connection_that_settings_read_before_a_switch_does_not_show_after_it() {
    ryn_test_rules::own_process!();
    a_connection_read_before_a_switch_does_not_show_after_it(|app| {
        app.in_settings(|v, _, cx| v.load_connection(cx));
        app.run();
    });
}

#[test]
fn a_connection_that_the_devices_tab_read_before_a_switch_does_not_show_after_it() {
    ryn_test_rules::own_process!();
    a_connection_read_before_a_switch_does_not_show_after_it(|app| {
        app.in_settings(|v, _, cx| v.load_devices(cx));
        app.run();
    });
}

#[test]
fn a_connection_that_the_library_window_read_before_a_switch_does_not_show_after_it() {
    ryn_test_rules::own_process!();
    a_connection_read_before_a_switch_does_not_show_after_it(|app| {
        while app.backend.state.lock().unwrap().next_read_waits {
            app.cx.dispatcher.advance_clock_to_next_delayed();
            app.run();
        }
    });
}
