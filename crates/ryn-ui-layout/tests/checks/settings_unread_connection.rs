use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use common::*;
use gpui::{Modifiers, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

const UNREAD: &str = "Readwyn can’t read the file of the connection.";

#[derive(Default)]
struct UnreadConnection {
    this_mac_chosen: AtomicBool,
    unlocked: AtomicBool,
    tries: AtomicUsize,
}

impl UnreadConnection {
    fn restored(&self) -> ApiResult<()> {
        if self.this_mac_chosen.load(Ordering::SeqCst) || self.unlocked.load(Ordering::SeqCst) {
            Ok(())
        } else {
            Err(ApiError::other(UNREAD))
        }
    }
}

impl PartialBackend for UnreadConnection {
    fn connection(&self) -> ApiResult<Connection> {
        self.restored()?;
        Ok(Connection::this_mac("Sid’s iMac"))
    }
    fn check_connection(&self) -> ApiResult<Connection> {
        self.tries.fetch_add(1, Ordering::SeqCst);
        self.connection()
    }
    fn use_this_mac(&self) -> ApiResult<Connection> {
        self.this_mac_chosen.store(true, Ordering::SeqCst);
        Ok(Connection::this_mac("Sid’s iMac"))
    }
    fn server_status(&self) -> ApiResult<ServerStatus> {
        Ok(ServerStatus {
            name: "Sid’s iMac".into(),
            ..ServerStatus::default()
        })
    }
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        self.restored()?;
        Ok(vec![library("home", "Home library")])
    }
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(Vec::new())
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        self.restored()?;
        Ok(vec![row(1, "Middlemarch", &["George Eliot"])])
    }
    fn book(&self, _: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        Ok(detail(row(1, "Middlemarch", &["George Eliot"])))
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        self.restored()?;
        Ok(Facets::default())
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        self.restored()?;
        Ok(DeviceOptions::default())
    }
}

#[test]
fn this_mac_opens_its_libraries_again_if_the_connection_does_not_read() {
    for another_first in [false, true] {
        let mut cx = TestAppContext::single();
        cx.update(|cx| {
            ryn_ui::install(cx);
            ryn_ui::theme::apply(Appearance::default(), cx);
        });
        let backend = Arc::new(UnreadConnection::default());
        let shared = backend.clone();
        let library = cx.add_window(move |window, cx| LibraryWindow::new(shared, window, cx));
        let mut lvcx = VisualTestContext::from_window(library.into(), &cx);
        lvcx.simulate_resize(size(px(1280.), px(800.)));
        lvcx.update(|window, _| window.set_a11y_forced(true));
        settle(&mut lvcx);
        assert_eq!(times_said(&tree(&mut lvcx), "Middlemarch"), 0);
        let shared = backend.clone();
        let settings =
            cx.add_window(move |window, cx| SettingsWindow::new(shared, Tab::Devices, window, cx));
        let mut svcx = VisualTestContext::from_window(settings.into(), &cx);
        svcx.simulate_resize(size(px(780.), px(1000.)));
        svcx.update(|window, _| window.set_a11y_forced(true));
        settle(&mut svcx);
        assert_ne!(times_said(&tree(&mut svcx), UNREAD), 0);
        if another_first {
            let another = bounds(&mut svcx, "from-another");
            svcx.simulate_click(another.center(), Modifiers::none());
            settle(&mut svcx);
        }
        let this_mac = bounds(&mut svcx, "from-this-mac");
        svcx.simulate_click(this_mac.center(), Modifiers::none());
        settle(&mut svcx);
        settle(&mut lvcx);
        assert!(backend.this_mac_chosen.load(Ordering::SeqCst));
        assert_eq!(times_said(&tree(&mut svcx), UNREAD), 0);
        assert_ne!(times_said(&tree(&mut lvcx), "Middlemarch"), 0);
    }
}

fn library_window(
    cx: &mut TestAppContext,
    backend: Arc<UnreadConnection>,
) -> &mut VisualTestContext {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (_, vcx) = cx.add_window_view(move |window, cx| LibraryWindow::new(backend, window, cx));
    vcx.simulate_resize(size(px(1280.), px(800.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    vcx
}

#[test]
fn the_window_says_why_no_library_shows_until_a_try_reads_the_connection() {
    let mut cx = TestAppContext::single();
    let backend = Arc::new(UnreadConnection::default());
    let vcx = library_window(&mut cx, backend.clone());
    bounds(vcx, "connection-unread");
    let on_the_page = times_said(&tree(vcx), UNREAD);
    assert_ne!(on_the_page, 0);
    assert!(vcx.debug_bounds("welcome-add").is_none());

    click_on(vcx, "connection-try-again");
    assert_eq!(backend.tries.load(Ordering::SeqCst), 1);
    bounds(vcx, "connection-unread");
    assert!(times_said(&tree(vcx), UNREAD) > on_the_page, "the notice");

    backend.unlocked.store(true, Ordering::SeqCst);
    click_on(vcx, "connection-try-again");
    assert_eq!(backend.tries.load(Ordering::SeqCst), 2);
    assert_eq!(times_said(&tree(vcx), UNREAD), 0);
    assert_ne!(times_said(&tree(vcx), "Middlemarch"), 0);
}

#[test]
fn the_window_offers_the_libraries_here_if_the_connection_does_not_read() {
    let mut cx = TestAppContext::single();
    let backend = Arc::new(UnreadConnection::default());
    let vcx = library_window(&mut cx, backend.clone());
    click_on(vcx, "connection-use-here");
    assert!(backend.this_mac_chosen.load(Ordering::SeqCst));
    assert_eq!(times_said(&tree(vcx), UNREAD), 0);
    assert_ne!(times_said(&tree(vcx), "Middlemarch"), 0);
}

#[test]
fn the_server_of_this_mac_shows_if_the_connection_does_not_read() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(UnreadConnection::default());
    let (_, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Devices, window, cx));
    vcx.simulate_resize(size(px(780.), px(1000.)));
    settle(vcx);
    bounds(vcx, "server-switch");
}
