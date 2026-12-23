//! The switch that gives the plans of one thread the names of Windows on each system.

use std::cell::Cell;

thread_local! {
    static SET: Cell<bool> = const { Cell::new(false) };
}

/// The thread goes back to the names of its system when this value goes.
#[must_use]
pub(crate) struct Set;

impl Drop for Set {
    fn drop(&mut self) {
        SET.set(false);
    }
}

/// The plans of this thread take the names that Windows holds, until the value goes.
pub(crate) fn on_this_thread() -> Set {
    SET.set(true);
    Set
}

pub(super) fn set() -> bool {
    SET.get()
}
