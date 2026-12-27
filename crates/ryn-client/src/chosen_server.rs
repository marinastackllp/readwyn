use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::server::ChosenServer;

use crate::wired::Wired;

/// `None`: this computer has the libraries.
#[derive(Clone, Default)]
pub(crate) struct Kept {
    pub(crate) wired: Option<Arc<Wired>>,
    pub(crate) offline: Option<PathBuf>,
}

thread_local! {
    static KEPT: RefCell<Option<Kept>> = const { RefCell::new(None) };
}

/// `None`: the calls of this thread follow the switch.
pub(crate) fn kept() -> Option<Kept> {
    KEPT.with_borrow(Clone::clone)
}

struct Restores(Option<Kept>);

impl Drop for Restores {
    fn drop(&mut self) {
        KEPT.set(self.0.take());
    }
}

impl ChosenServer for Kept {
    fn run(&self, work: Box<dyn FnOnce() + '_>) {
        let _restores = Restores(KEPT.replace(Some(self.clone())));
        work();
    }
}
