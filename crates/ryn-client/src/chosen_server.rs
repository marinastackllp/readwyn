use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use ryn_api::server::ChosenServer;
use ryn_api::{ApiError, ApiResult, Computer};

use crate::wired::Wired;

/// `None`: this computer has the libraries.
#[derive(Clone, Default)]
pub(crate) struct Place {
    pub(crate) wired: Option<Arc<Wired>>,
    pub(crate) offline: Option<PathBuf>,
    pub(crate) computer: Computer,
}

/// The saved connection while it does not read. `place` stays empty if the user replaces it.
pub(crate) struct Unread {
    pub(crate) error: ApiError,
    pub(crate) place: OnceLock<Place>,
}

#[derive(Clone)]
pub(crate) enum Kept {
    Known(Place),
    Unread(Arc<Unread>),
}

thread_local! {
    static KEPT: RefCell<Option<Kept>> = const { RefCell::new(None) };
}

/// `None`: the calls of this thread follow the switch.
pub(crate) fn kept() -> Option<Place> {
    KEPT.with_borrow(|kept| match kept.as_ref()? {
        Kept::Known(place) => Some(place.clone()),
        Kept::Unread(unread) => Some(unread.place.get().cloned().unwrap_or_default()),
    })
}

/// Without this check, a change of a connection that never read goes to this computer.
pub(crate) fn is_known() -> ApiResult<()> {
    KEPT.with_borrow(|kept| match kept {
        Some(Kept::Unread(unread)) if unread.place.get().is_none() => Err(unread.error.clone()),
        _ => Ok(()),
    })
}

struct Restores(Option<Kept>);

impl Drop for Restores {
    fn drop(&mut self) {
        KEPT.set(self.0.take());
    }
}

/// A switch of the server during `work` changes neither the connection nor the folder of the offline
/// copies in it.
pub(crate) fn with_place<T>(place: Place, work: impl FnOnce() -> T) -> T {
    let _restores = Restores(KEPT.replace(Some(Kept::Known(place))));
    work()
}

pub(crate) fn with_offline<T>(offline: PathBuf, work: impl FnOnce() -> T) -> T {
    let place = Place {
        offline: Some(offline),
        ..kept().unwrap_or_default()
    };
    with_place(place, work)
}

impl ChosenServer for Kept {
    fn run(&self, work: Box<dyn FnOnce() + '_>) {
        let _restores = Restores(KEPT.replace(Some(self.clone())));
        work();
    }

    fn computer(&self) -> Option<Computer> {
        let place = match self {
            Kept::Known(place) => place,
            Kept::Unread(unread) => unread.place.get()?,
        };
        Some(place.computer.clone())
    }
}
