use super::*;

#[derive(Default)]
struct Area {
    icon: Cell<bool>,
}

impl NotificationArea for Area {
    fn add(&self) -> bool {
        !self.icon.replace(true)
    }

    fn set_version(&self) {}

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
    assert!(area.icon.get());
    icon.refresh(false, &area);
    assert!(!area.icon.get(), "the icon is hidden");
}

#[test]
fn an_icon_that_a_new_explorer_lost_comes_back() {
    let (icon, area) = (Icon::new(), Area::default());
    icon.refresh(true, &area);
    area.icon.set(false);
    icon.taskbar_created(true, &area);
    assert!(area.icon.get());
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
