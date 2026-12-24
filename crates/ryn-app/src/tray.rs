use std::cell::Cell;

pub(crate) trait NotificationArea {
    fn add(&self) -> bool;
    fn set_version(&self);
    fn modify(&self) -> bool;
    fn delete(&self);
}

pub(crate) struct Icon {
    shown: Cell<bool>,
}

impl Icon {
    pub(crate) const fn new() -> Icon {
        Icon {
            shown: Cell::new(false),
        }
    }

    pub(crate) fn refresh(&self, show: bool, area: &impl NotificationArea) {
        match (show, self.shown.get()) {
            (true, false) => {
                // Windows refuses to add an icon that it still has.
                if area.add() || area.modify() {
                    area.set_version();
                    self.shown.set(true);
                }
            }
            (true, true) => {
                area.modify();
            }
            (false, _) => {
                area.delete();
                self.shown.set(false);
            }
        }
    }

    pub(crate) fn taskbar_created(&self, show: bool, area: &impl NotificationArea) {
        self.shown.set(false);
        self.refresh(show, area);
    }
}

#[cfg(test)]
#[path = "tray_tests.rs"]
mod tests;
