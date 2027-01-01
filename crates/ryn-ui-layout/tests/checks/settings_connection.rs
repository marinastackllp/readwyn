use crate::common;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use common::*;
use gpui::{Modifiers, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

struct Shown {
    connection: Connection,
    offline: Mutex<OfflineBooks>,
}

impl PartialBackend for Shown {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(self.connection.clone())
    }
    fn offline_storage(&self) -> ApiResult<OfflineBooks> {
        Ok(*self.offline.lock().unwrap())
    }
    fn remove_offline_books(&self) -> ApiResult<()> {
        *self.offline.lock().unwrap() = OfflineBooks::default();
        Ok(())
    }
}

fn settings(cx: &mut TestAppContext, backend: Arc<dyn Backend>) -> &mut VisualTestContext {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (_, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Devices, window, cx));
    vcx.simulate_resize(size(px(780.), px(1000.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    vcx
}

fn guest_with(books: u32) -> Arc<Shown> {
    Arc::new(Shown {
        connection: Connection {
            target: Target::AnotherMac {
                address: "192.168.1.20:7313".into(),
            },
            state: LinkState::Connected,
            level: Some(Level::Guest),
            ..Connection::this_mac("Sid’s iMac")
        },
        offline: Mutex::new(OfflineBooks {
            books,
            bytes: u64::from(books) * 1_800_000,
        }),
    })
}

#[test]
fn a_guest_sees_and_removes_the_books_that_are_still_kept_offline() {
    let mut cx = TestAppContext::single();
    let backend = guest_with(2);
    let vcx = settings(&mut cx, backend.clone());
    assert_ne!(times_said(&tree(vcx), "Offline books"), 0);
    let kept = match ryn_api::system::MAC {
        true => "2 books kept on this Mac · 3.6 MB",
        false => "2 books kept on this computer · 3.6 MB",
    };
    assert_ne!(times_said(&tree(vcx), kept), 0);
    assert_eq!(times_said(&tree(vcx), "Available offline"), 0);
    press_button(vcx, "Remove all…");
    settle(vcx);
    let go = bounds(vcx, "confirm-go");
    vcx.simulate_click(go.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(backend.offline.lock().unwrap().books, 0);
    assert_eq!(times_said(&tree(vcx), "Offline books"), 0);
}

#[test]
fn a_guest_without_kept_books_has_no_offline_books() {
    let mut cx = TestAppContext::single();
    let vcx = settings(&mut cx, guest_with(0));
    assert_eq!(times_said(&tree(vcx), "Offline books"), 0);
}

/// The other computer answers again, and the first change to this computer is refused.
#[derive(Default)]
struct AwayOnce {
    is_checked: AtomicBool,
    this_mac_works: AtomicBool,
}

impl PartialBackend for AwayOnce {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection {
            state: match self.is_checked.load(Ordering::SeqCst) {
                true => LinkState::Connected,
                false => LinkState::Unreachable,
            },
            ..guest_with(0).connection.clone()
        })
    }
    fn check_connection(&self) -> ApiResult<Connection> {
        self.is_checked.store(true, Ordering::SeqCst);
        self.connection()
    }
    fn use_this_mac(&self) -> ApiResult<Connection> {
        match self.this_mac_works.load(Ordering::SeqCst) {
            true => Ok(Connection::this_mac("Sid’s iMac")),
            false => Err(ApiError::other("The disk is full.")),
        }
    }
}

#[test]
fn a_check_of_the_connection_ends_no_failure_of_a_change_to_this_computer() {
    let mut cx = TestAppContext::single();
    let backend = Arc::new(AwayOnce::default());
    let vcx = settings(&mut cx, backend.clone());
    click_on(vcx, "from-this-mac");
    click_on(vcx, "confirm-go");
    assert_ne!(times_said(&tree(vcx), "The disk is full."), 0);
    press_button(vcx, "Try again");
    settle(vcx);
    assert!(backend.is_checked.load(Ordering::SeqCst));
    assert_ne!(times_said(&tree(vcx), "The disk is full."), 0);
    backend.this_mac_works.store(true, Ordering::SeqCst);
    click_on(vcx, "from-this-mac");
    click_on(vcx, "confirm-go");
    assert_eq!(times_said(&tree(vcx), "The disk is full."), 0);
}
