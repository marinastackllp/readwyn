use crate::common;
use crate::settings_appearance::{applied_notes, wait};

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::{Editing, Tab};

const ERROR: &str = "The disk is full.";

struct Disk {
    full: AtomicBool,
    appearance: Mutex<Appearance>,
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
    fn set_appearance(&self, appearance: Appearance) -> ApiResult<()> {
        self.answer(())?;
        *self.appearance.lock().unwrap() = appearance;
        Ok(())
    }
    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        Ok(ReaderSettings::default())
    }
    fn set_reader_settings(&self, _: ReaderSettings) -> ApiResult<()> {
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
            unreadable: false,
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
        appearance: Mutex::default(),
    });
    let backend = disk.clone();
    cx.update(|cx| ryn_ui::shared::set_backend(disk.clone(), cx));
    let (view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(backend, tab, window, cx));
    vcx.simulate_resize(size(px(880.), px(1000.)));
    vcx.update(|window, _| {
        window.activate_window();
        window.set_a11y_forced(true)
    });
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

#[test]
fn a_change_that_is_not_saved_says_the_error_and_not_saved() {
    let mut cx = TestAppContext::single();
    for tab in [Tab::Appearance, Tab::Reading] {
        let (disk, view, vcx) = open_full(&mut cx, tab);
        let change = |vcx: &mut VisualTestContext| {
            view.update(vcx, |v, cx| match tab {
                Tab::Appearance => {
                    let now = ryn_ui::theme::appearance(cx);
                    let next = Appearance {
                        larger_covers: !now.larger_covers,
                        ..now
                    };
                    v.set_appearance(next, cx)
                }
                _ => {
                    let mut next = v.state.reader;
                    next.toggle_easy_to_read();
                    v.set_reader(next, cx)
                }
            });
            wait(vcx, 1100);
        };
        change(vcx);
        assert_eq!(applied_notes(vcx), [], "{tab:?}: a save that failed");
        let nodes = tree(vcx);
        let alert = labeled(&nodes, Role::Alert, ERROR).expect("the alert");
        assert!(alert.live().is_some());
        let live = live_names(&nodes);
        assert_eq!(live.iter().filter(|(_, n)| n == ERROR).count(), 1);
        disk.full.store(false, Ordering::SeqCst);
        change(vcx);
        assert_eq!(applied_notes(vcx).len(), 1, "{tab:?}: a save that worked");
    }
}

#[test]
fn a_choice_of_accessibility_that_is_not_saved_says_the_error_and_not_saved() {
    let choices: [fn(&mut VisualTestContext); 2] = [
        |vcx| {
            if !focused(vcx).is_some_and(|(role, _)| role == Role::RadioButton) {
                press(vcx, "tab");
            }
            press(vcx, "right");
        },
        |vcx| {
            let nodes = tree(vcx);
            let (id, _) = find_with_id(&nodes, Role::Switch, "Shapes").expect("the switch");
            a11y_press(vcx, id);
        },
    ];
    for (index, choose) in choices.into_iter().enumerate() {
        let mut cx = TestAppContext::single();
        let (disk, _view, vcx) = open_full(&mut cx, Tab::Accessibility);
        choose(vcx);
        wait(vcx, 1100);
        assert!(shows_the_error(vcx), "choice {index}");
        assert_eq!(applied_notes(vcx), [], "choice {index}: a failed save");
        disk.full.store(false, Ordering::SeqCst);
        choose(vcx);
        wait(vcx, 1100);
        assert!(!shows_the_error(vcx), "choice {index}");
        assert_eq!(applied_notes(vcx).len(), 1, "choice {index}: a saved one");
    }
}

#[test]
fn a_saved_size_of_the_menu_removes_the_error_of_the_size_before_it() {
    let mut cx = TestAppContext::single();
    let (disk, _view, vcx) = open_full(&mut cx, Tab::Accessibility);
    vcx.dispatch_action(ryn_ui::menus::LargerTextUp);
    wait(vcx, 1100);
    assert!(shows_the_error(vcx));
    disk.full.store(false, Ordering::SeqCst);
    vcx.dispatch_action(ryn_ui::menus::LargerTextUp);
    wait(vcx, 1100);
    assert!(!shows_the_error(vcx));
    assert_eq!(applied_notes(vcx).len(), 1);
}

#[test]
fn the_size_that_was_not_saved_is_saved_at_the_next_click_on_it() {
    let mut cx = TestAppContext::single();
    let (disk, _view, vcx) = open_full(&mut cx, Tab::Accessibility);
    let choose = |vcx: &mut VisualTestContext| {
        let nodes = tree(vcx);
        let (id, _) = find_with_id(&nodes, Role::RadioButton, "150\u{a0}%").expect("the size");
        a11y_press(vcx, id);
        wait(vcx, 1100);
    };
    for _ in 0..2 {
        choose(vcx);
        assert!(shows_the_error(vcx));
        assert_eq!(applied_notes(vcx), []);
    }
    disk.full.store(false, Ordering::SeqCst);
    choose(vcx);
    assert!(!shows_the_error(vcx));
    assert_eq!(applied_notes(vcx).len(), 1);
    let saved = disk.appearance.lock().unwrap().accessibility.larger_text;
    assert_eq!(saved, LargerText::Percent150);
}
