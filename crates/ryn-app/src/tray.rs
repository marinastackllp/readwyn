use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};

const WM_CONTEXTMENU: u32 = 0x7b;
const WM_LBUTTONUP: u32 = 0x202;
/// Enter or Space on the icon. For Enter, Windows can send it twice.
const NIN_KEYSELECT: u32 = 0x401;

pub(crate) trait NotificationArea {
    fn add(&self) -> bool;
    fn set_version(&self);
    fn modify(&self) -> bool;
    fn delete(&self);
}

pub(crate) struct Icon {
    shown: Cell<bool>,
    ended: Cell<bool>,
}

impl Icon {
    pub(crate) const fn new() -> Icon {
        Icon {
            shown: Cell::new(false),
            ended: Cell::new(false),
        }
    }

    pub(crate) fn refresh(&self, show: bool, area: &impl NotificationArea) {
        match (show && !self.ended.get(), self.shown.get()) {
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

    pub(crate) fn end(&self, area: &impl NotificationArea) {
        self.ended.set(true);
        self.refresh(false, area);
    }
}

pub(crate) struct Menu {
    open: AtomicBool,
}

impl Menu {
    pub(crate) const fn new() -> Menu {
        Menu {
            open: AtomicBool::new(false),
        }
    }

    pub(crate) fn on_event(&self, event: u32, show: impl FnOnce()) {
        let opens = matches!(event, WM_CONTEXTMENU | WM_LBUTTONUP | NIN_KEYSELECT);
        // An open menu runs a message loop of its own, so an event can arrive during `show`.
        if opens && !self.open.swap(true, Ordering::Relaxed) {
            show();
            self.open.store(false, Ordering::Relaxed);
        }
    }
}

/// With `NOTIFYICON_VERSION_4`, `wparam` holds the corner of the icon as two signed words.
pub(crate) fn keyboard_anchor(event: u32, wparam: usize) -> Option<(i32, i32)> {
    let word = |shift: u32| i32::from((wparam >> shift) as u16 as i16);
    (event == NIN_KEYSELECT).then(|| (word(0), word(16)))
}

#[cfg(test)]
#[path = "tray_tests.rs"]
mod tests;
