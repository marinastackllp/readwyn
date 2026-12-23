use std::cell::Cell;

thread_local! {
    static SET: Cell<bool> = const { Cell::new(false) };
}

#[must_use]
pub(crate) struct Set;

impl Drop for Set {
    fn drop(&mut self) {
        SET.set(false);
    }
}

pub(crate) fn on_this_thread() -> Set {
    SET.set(true);
    Set
}

pub(super) fn set() -> bool {
    SET.get()
}
