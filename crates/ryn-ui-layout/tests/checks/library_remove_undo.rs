use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

type Removals = common::Shared<(&'static str, Vec<BookId>)>;

fn window(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext, Removals) {
    let fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
        detail(row(3, "Walden", &["Henry David Thoreau"])),
    ]);
    let removals = fake.removals.clone();
    let (view, vcx) = open_with(cx, fake);
    (view, vcx, removals)
}

fn wait(vcx: &mut VisualTestContext, millis: u64) {
    vcx.executor().advance_clock(Duration::from_millis(millis));
    settle(vcx);
}

fn calls(removals: &Removals) -> Vec<(&'static str, Vec<BookId>)> {
    removals.lock().unwrap().clone()
}

fn listed(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, book: u64) -> bool {
    view.read_with(vcx, |v, _| {
        v.state.library.rows.iter().any(|r| r.id == BookId(book))
    })
}

fn held_texts(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(vcx, |v, _| {
        v.state
            .notices
            .held
            .toasts()
            .iter()
            .map(|t| t.text.clone())
            .collect()
    })
}

fn remove_middlemarch(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(view, vcx, |v, _, cx| {
        v.state.book.ask_removal();
        cx.notify();
    });
    assert!(
        tab_to_named(vcx, "Remove book", 6),
        "the alert has Remove book: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
}

fn remove_two_books(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, window, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        v.ask_remove_selection(window, cx);
    });
    assert!(
        tab_to_named(vcx, "Remove 2 books", 6),
        "the alert has Remove 2 books: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
}

#[test]
fn a_removed_book_goes_at_once_and_its_removal_waits_for_the_end_of_the_toast() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removals) = window(&mut cx);
    remove_middlemarch(&view, vcx);
    assert!(!listed(&view, vcx, 1), "Middlemarch goes at once");
    assert!(listed(&view, vcx, 2));
    assert_eq!(held_texts(&view, vcx), ["Removed “Middlemarch”."]);
    assert!(calls(&removals).is_empty(), "{:?}", calls(&removals));
    wait(vcx, 4_900);
    assert!(calls(&removals).is_empty(), "{:?}", calls(&removals));
    assert!(!listed(&view, vcx, 1), "a refresh does not bring it back");
    wait(vcx, 5_000);
    assert_eq!(calls(&removals), [("remove_book", vec![BookId(1)])]);
    assert!(held_texts(&view, vcx).is_empty());
    view.read_with(vcx, |v, _| {
        assert!(v.state.library.removing.pending().is_empty());
    });
}

#[test]
fn undo_keeps_the_book_and_nothing_goes_to_the_backend() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removals) = window(&mut cx);
    remove_middlemarch(&view, vcx);
    wait(vcx, 2_000);
    click_on(vcx, "held-toast-undo 0");
    assert!(listed(&view, vcx, 1), "Middlemarch is back in the list");
    assert!(held_texts(&view, vcx).is_empty());
    wait(vcx, 10_000);
    assert!(calls(&removals).is_empty(), "{:?}", calls(&removals));
    assert!(listed(&view, vcx, 1));
}

#[test]
fn dismiss_sends_the_removal_at_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removals) = window(&mut cx);
    remove_middlemarch(&view, vcx);
    click_on(vcx, "held-toast-dismiss 0");
    assert_eq!(calls(&removals), [("remove_book", vec![BookId(1)])]);
    wait(vcx, 10_000);
    assert_eq!(calls(&removals).len(), 1, "{:?}", calls(&removals));
}

#[test]
fn removed_books_go_at_once_and_their_removal_waits_for_the_end_of_the_toast() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removals) = window(&mut cx);
    remove_two_books(&view, vcx);
    assert!(!listed(&view, vcx, 1));
    assert!(!listed(&view, vcx, 2));
    assert!(listed(&view, vcx, 3));
    assert!(view.read_with(vcx, |v, _| v.selection().is_empty()));
    assert_eq!(held_texts(&view, vcx), ["Removed 2 books."]);
    wait(vcx, 4_900);
    assert!(calls(&removals).is_empty(), "{:?}", calls(&removals));
    wait(vcx, 5_000);
    assert_eq!(
        calls(&removals),
        [("remove_books", vec![BookId(1), BookId(2)])]
    );
}

#[test]
fn undo_brings_both_removed_books_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removals) = window(&mut cx);
    remove_two_books(&view, vcx);
    wait(vcx, 2_000);
    click_on(vcx, "held-toast-undo 0");
    assert!(listed(&view, vcx, 1));
    assert!(listed(&view, vcx, 2));
    wait(vcx, 10_000);
    assert!(calls(&removals).is_empty(), "{:?}", calls(&removals));
}

#[test]
fn a_removal_goes_when_the_app_quits() {
    let mut cx = TestAppContext::single();
    let (view, vcx, removals) = window(&mut cx);
    remove_middlemarch(&view, vcx);
    assert!(calls(&removals).is_empty(), "{:?}", calls(&removals));
    // Not `vcx`: the quit frees the test context of the window.
    cx.quit();
    assert_eq!(calls(&removals), [("remove_book", vec![BookId(1)])]);
}

const NO_LIBRARY: &str = "no library";

#[derive(Clone)]
struct TwoServers {
    connection: Arc<Mutex<Connection>>,
    calls: common::Shared<&'static str>,
    refuses_removal: bool,
}

impl TwoServers {
    fn new(connection: Connection) -> TwoServers {
        TwoServers {
            connection: Arc::new(Mutex::new(connection)),
            calls: Arc::default(),
            refuses_removal: false,
        }
    }

    fn library(&self) -> LibraryInfo {
        if self.connection.lock().unwrap().shows_another_mac() {
            library("remote", "Remote library")
        } else {
            library("home", "Home library")
        }
    }

    fn has(&self, library: &LibraryId) -> ApiResult<()> {
        if self.library().id == *library {
            Ok(())
        } else {
            Err(ApiError::not_found(NO_LIBRARY))
        }
    }

    fn switch_to(&self, next: Connection) -> ApiResult<Connection> {
        self.calls.lock().unwrap().push("switch");
        *self.connection.lock().unwrap() = next.clone();
        Ok(next)
    }
}

impl PartialBackend for TwoServers {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(self.connection.lock().unwrap().clone())
    }
    fn use_this_mac(&self) -> ApiResult<Connection> {
        self.switch_to(Connection::this_mac("This Mac"))
    }
    fn connect_to(&self, _: &str) -> ApiResult<Connection> {
        self.switch_to(another_mac())
    }
    fn check_connection(&self) -> ApiResult<Connection> {
        if self.connection()?.state == LinkState::Waiting {
            return self.switch_to(another_mac());
        }
        self.connection()
    }
    fn server_status(&self) -> ApiResult<ServerStatus> {
        Ok(ServerStatus::default())
    }
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![self.library()])
    }
    fn list_books(&self, library: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        self.has(library)?;
        Ok(vec![
            row(1, "Middlemarch", &["George Eliot"]),
            row(2, "Persuasion", &["Jane Austen"]),
        ])
    }
    fn facets(&self, library: &LibraryId) -> ApiResult<Facets> {
        self.has(library)?;
        Ok(Facets::default())
    }
    fn book(&self, library: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        self.has(library)?;
        Ok(detail(row(1, "Middlemarch", &["George Eliot"])))
    }
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(Vec::new())
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn remove_book(&self, library: &LibraryId, _: BookId) -> ApiResult<()> {
        self.calls.lock().unwrap().push("remove_book");
        self.has(library)?;
        if self.refuses_removal {
            return Err(ApiError::other(REFUSED));
        }
        Ok(())
    }
}

const REFUSED: &str = "The library is read-only.";

fn another_mac() -> Connection {
    Connection {
        level: Some(Level::Admin),
        ..waiting_for_code(LinkState::Connected)
    }
}

fn two_servers_window<'a>(
    cx: &'a mut TestAppContext,
    servers: &TwoServers,
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend: Arc<dyn Backend> = Arc::new(servers.clone());
    let (view, vcx) = open_view(
        cx,
        gpui::size(gpui::px(1280.), gpui::px(800.)),
        true,
        move |window, cx| LibraryWindow::new(backend, window, cx),
    );
    (view, vcx)
}

fn devices_settings(
    vcx: &VisualTestContext,
    servers: &TwoServers,
) -> (Entity<SettingsWindow>, VisualTestContext) {
    let backend: Arc<dyn Backend> = Arc::new(servers.clone());
    let mut cx = vcx.cx.clone();
    let window =
        cx.add_window(move |window, cx| SettingsWindow::new(backend, Tab::Devices, window, cx));
    let view = window.root(&mut cx).expect("the Settings window");
    let mut settings = VisualTestContext::from_window(window.into(), &cx);
    settings.simulate_resize(size(px(780.), px(1000.)));
    settings.update(|window, _| window.set_a11y_forced(true));
    settle(&mut settings);
    (view, settings)
}

fn use_the_libraries_of_this_computer(vcx: &mut VisualTestContext) {
    click_on(vcx, "library-switcher");
    let label = ryn_text::text!("window-use-libraries-here");
    let item = tree(vcx)
        .into_iter()
        .find(|(_, node)| node.label().is_some_and(|l| l.starts_with(label)))
        .map(|(id, _)| id)
        .expect("the switcher has the libraries of this computer");
    a11y_press(vcx, item);
    settle(vcx);
}

fn current(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> String {
    view.read_with(vcx, |v, _| v.state.library.current.clone().unwrap().0)
}

fn removed_before_the_switch(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    servers: &TwoServers,
    library: &str,
) {
    assert_eq!(current(view, vcx), library);
    assert_eq!(*servers.calls.lock().unwrap(), ["remove_book", "switch"]);
    assert!(held_texts(view, vcx).is_empty());
    wait(vcx, 10_000);
    assert_eq!(*servers.calls.lock().unwrap(), ["remove_book", "switch"]);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.notices.message, None);
        assert!(v.state.library.removing.pending().is_empty());
        assert_eq!(v.state.library.rows.len(), 2);
    });
}

#[test]
fn a_removal_goes_to_the_other_computer_before_the_libraries_of_this_one_show() {
    let mut cx = TestAppContext::single();
    let servers = TwoServers::new(another_mac());
    let (view, vcx) = two_servers_window(&mut cx, &servers);
    remove_middlemarch(&view, vcx);
    assert!(!listed(&view, vcx, 1));
    use_the_libraries_of_this_computer(vcx);
    removed_before_the_switch(&view, vcx, &servers, "home");
}

#[test]
fn a_removal_goes_before_settings_connects() {
    a_removal_goes_before_the_change_of(Connection::this_mac("This Mac"), "remote");
}

#[test]
fn a_removal_goes_before_settings_disconnects() {
    a_removal_goes_before_the_change_of(another_mac(), "home");
}

fn a_removal_goes_before_the_change_of(connection: Connection, library: &str) {
    let mut cx = TestAppContext::single();
    let servers = TwoServers::new(connection.clone());
    let (view, vcx) = two_servers_window(&mut cx, &servers);
    let (settings, mut svcx) = devices_settings(vcx, &servers);
    remove_middlemarch(&view, vcx);
    if connection.shows_another_mac() {
        press_button(&mut svcx, "Disconnect");
        settle(&mut svcx);
        click_on(&mut svcx, "confirm-go");
    } else {
        settings.update(&mut svcx, |v, cx| v.type_address("127.0.0.1:7410", cx));
        settle(&mut svcx);
        press_button(&mut svcx, "Connect");
        settle(&mut svcx);
    }
    settle(vcx);
    removed_before_the_switch(&view, vcx, &servers, library);
}

#[test]
fn a_removal_goes_before_the_other_computer_allows_the_pairing() {
    let mut cx = TestAppContext::single();
    let servers = TwoServers::new(waiting_for_code(LinkState::Waiting));
    let (view, vcx) = two_servers_window(&mut cx, &servers);
    remove_middlemarch(&view, vcx);
    wait(vcx, 4_000);
    assert_eq!(
        held_texts(&view, vcx).len(),
        1,
        "Undo stays for its 5 seconds"
    );
    assert!(servers.calls.lock().unwrap().is_empty());
    wait(vcx, 4_000);
    removed_before_the_switch(&view, vcx, &servers, "remote");
}

#[test]
fn a_removal_that_fails_before_the_switch_says_why() {
    let mut cx = TestAppContext::single();
    let mut servers = TwoServers::new(another_mac());
    servers.refuses_removal = true;
    let (view, vcx) = two_servers_window(&mut cx, &servers);
    remove_middlemarch(&view, vcx);
    use_the_libraries_of_this_computer(vcx);
    assert_eq!(current(&view, vcx), "home");
    view.read_with(vcx, |v, _| {
        let said = format!("The book was not removed. {REFUSED}");
        assert_eq!(v.state.notices.message, Some(said));
        assert!(v.state.library.removing.pending().is_empty());
    });
}

fn adds_and_removals_after(add_to: &str) -> (Vec<&'static str>, usize) {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    *fake.add_answer.lock().unwrap() = Some(Ok(AddReport::default()));
    let order = fake.call_order.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    remove_middlemarch(&view, vcx);
    update(&view, vcx, |v, _, cx| {
        let file = std::path::PathBuf::from("/books/Middlemarch.epub");
        v.add_files(LibraryId(add_to.into()), vec![file], cx)
    });
    let held = held_texts(&view, vcx).len();
    wait(vcx, 10_000);
    let calls = order.lock().unwrap().clone();
    let changes = |call: &&str| matches!(*call, "add_books" | "remove_book");
    (calls.into_iter().filter(changes).collect(), held)
}

#[test]
fn a_book_that_is_added_again_during_its_removal_stays_in_the_library() {
    assert_eq!(
        adds_and_removals_after("home"),
        (vec!["remove_book", "add_books"], 0)
    );
}

#[test]
fn an_add_to_another_library_keeps_undo_for_the_removed_book() {
    assert_eq!(
        adds_and_removals_after("work"),
        (vec!["add_books", "remove_book"], 1)
    );
}
