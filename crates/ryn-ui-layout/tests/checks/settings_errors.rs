use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::{Editing, Tab};

const ERROR: &str = "The disk is full.";

struct Disk {
    full: AtomicBool,
}

impl Disk {
    fn answer<T>(&self, value: T) -> ApiResult<T> {
        if self.full.load(Ordering::SeqCst) {
            Err(ApiError::other(ERROR))
        } else {
            Ok(value)
        }
    }
}

impl PartialBackend for Disk {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home")])
    }
    fn rename_library(&self, _: &LibraryId, name: &str) -> ApiResult<LibraryInfo> {
        self.answer(library("home", name))
    }
    fn appearance(&self) -> ApiResult<Appearance> {
        Ok(Appearance::default())
    }
    fn set_appearance(&self, _: Appearance) -> ApiResult<()> {
        self.answer(())
    }
    fn library_3d_settings(&self) -> ApiResult<Library3dSettings> {
        self.answer(Library3dSettings::default())
    }
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(vec![ServiceInfo {
            id: "goodreads".into(),
            name: "Goodreads".into(),
            connected: false,
            last_synced: None,
            developer_key: DeveloperKeyState::Configured,
        }])
    }
    fn begin_connect(&self, _: &str) -> ApiResult<AuthStart> {
        self.answer(AuthStart {
            url: "https://example.org".into(),
        })
    }
}

fn open_full(
    cx: &mut TestAppContext,
    tab: Tab,
) -> (Arc<Disk>, Entity<SettingsWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let disk = Arc::new(Disk {
        full: AtomicBool::new(true),
    });
    let backend = disk.clone();
    let (view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(backend, tab, window, cx));
    vcx.simulate_resize(size(px(880.), px(1000.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (disk, view, vcx)
}

fn shows_the_error(vcx: &mut VisualTestContext) -> bool {
    times_said(&tree(vcx), ERROR) > 0
}

#[test]
fn a_saved_appearance_choice_removes_the_error_of_the_choice_before_it() {
    let mut cx = TestAppContext::single();
    let (disk, _view, vcx) = open_full(&mut cx, Tab::Appearance);
    press(vcx, "tab");
    press(vcx, "right");
    assert!(shows_the_error(vcx));
    disk.full.store(false, Ordering::SeqCst);
    press(vcx, "right");
    assert!(!shows_the_error(vcx));
}

#[test]
fn a_rename_that_works_removes_the_error_of_the_rename_before_it() {
    let mut cx = TestAppContext::single();
    let (disk, view, vcx) = open_full(&mut cx, Tab::Libraries);
    let rename = |vcx: &mut VisualTestContext| {
        view.update_in(vcx, |v, window, cx| {
            let home = Editing::Library(LibraryId("home".into()));
            v.edit_name(home, "Home", window, cx);
            v.save_name("Novels".into(), cx);
        });
        settle(vcx);
    };
    rename(vcx);
    assert!(shows_the_error(vcx));
    disk.full.store(false, Ordering::SeqCst);
    rename(vcx);
    assert!(!shows_the_error(vcx));
}

#[test]
fn a_connect_that_works_removes_the_error_of_the_try_before_it() {
    let mut cx = TestAppContext::single();
    let (disk, _view, vcx) = open_full(&mut cx, Tab::Services);
    press_button(vcx, "Connect Goodreads");
    assert!(shows_the_error(vcx));
    disk.full.store(false, Ordering::SeqCst);
    press_button(vcx, "Connect Goodreads");
    assert!(!shows_the_error(vcx));
}

#[test]
fn the_error_of_a_load_stays_until_that_load_works() {
    let mut cx = TestAppContext::single();
    let (disk, view, vcx) = open_full(&mut cx, Tab::Library3d);
    assert!(shows_the_error(vcx));
    disk.full.store(false, Ordering::SeqCst);
    view.update(vcx, |v, cx| v.reload(cx));
    settle(vcx);
    assert!(!shows_the_error(vcx));
}
