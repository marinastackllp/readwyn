use super::*;

const WM_MOUSEMOVE: u32 = 0x200;

#[derive(Default)]
struct Area {
    icon: Cell<bool>,
    /// Without its version, Windows sends the icon no event of the keyboard.
    version: Cell<bool>,
}

impl NotificationArea for Area {
    fn add(&self) -> bool {
        self.version.set(self.version.get() && self.icon.get());
        !self.icon.replace(true)
    }

    fn set_version(&self) {
        self.version.set(self.icon.get());
    }

    fn modify(&self) -> bool {
        self.icon.get()
    }

    fn delete(&self) {
        self.icon.set(false);
    }
}

#[test]
fn an_icon_that_outlived_a_new_taskbar_still_hides() {
    let (icon, area) = (Icon::new(), Area::default());
    icon.refresh(true, &area);
    icon.taskbar_created(true, &area);
    assert!(area.icon.get() && area.version.get());
    icon.refresh(false, &area);
    assert!(!area.icon.get(), "the icon is hidden");
}

#[test]
fn an_icon_that_a_new_explorer_lost_comes_back() {
    let (icon, area) = (Icon::new(), Area::default());
    icon.refresh(true, &area);
    assert!(area.version.get());
    area.icon.set(false);
    icon.taskbar_created(true, &area);
    assert!(area.icon.get() && area.version.get());
}

#[test]
fn the_icon_goes_away_when_the_server_stops_and_stays_away() {
    let (icon, area) = (Icon::new(), Area::default());
    icon.refresh(true, &area);
    icon.end(&area);
    assert!(!area.icon.get(), "the icon went with the server");
    icon.refresh(true, &area);
    icon.taskbar_created(true, &area);
    assert!(!area.icon.get(), "a late refresh does not show it again");
}

#[test]
fn a_click_and_the_keyboard_open_the_menu_of_the_icon() {
    let opens = |event| {
        let shown = Cell::new(false);
        Menu::new().on_event(event, || shown.set(true));
        shown.get()
    };
    assert!(opens(WM_LBUTTONUP));
    assert!(opens(WM_CONTEXTMENU));
    assert!(opens(NIN_KEYSELECT), "Enter and Space");
    assert!(!opens(WM_MOUSEMOVE));
}

#[test]
fn enter_opens_one_menu_although_windows_sends_it_twice() {
    let (menu, shown) = (Menu::new(), Cell::new(0));
    let show = || shown.set(shown.get() + 1);
    let enter_twice = || {
        menu.on_event(NIN_KEYSELECT, || {
            show();
            menu.on_event(NIN_KEYSELECT, show);
        });
    };
    enter_twice();
    assert_eq!(shown.get(), 1);
    enter_twice();
    assert_eq!(shown.get(), 2, "the next Enter opens it again");
}

#[test]
fn the_keyboard_opens_the_menu_at_the_icon() {
    let at = |x: i16, y: i16| usize::from(x as u16) | usize::from(y as u16) << 16;
    assert_eq!(
        keyboard_anchor(NIN_KEYSELECT, at(-300, 1040)),
        Some((-300, 1040))
    );
    assert_eq!(keyboard_anchor(WM_LBUTTONUP, at(5, 6)), None);
}
