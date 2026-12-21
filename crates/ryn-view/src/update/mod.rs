//! The notice of a new version on Linux (`LinuxLibrary.dc.html`). The backend checks
//! readwyn.com at most once a day and has no notice on macOS (`docs/platforms/linux.md`, "Updates").

pub mod actions;

use ryn_api::UpdateNotice;

use crate::state::ViewState;

impl ViewState {
    /// The notices that the backend gave replace the notices that show.
    pub fn apply_updates(&mut self, notices: Vec<UpdateNotice>) {
        self.updates = notices;
    }

    /// "Later": takes the notice of the card. Returns `None` if no notice shows.
    pub fn take_update_notice(&mut self) -> Option<UpdateNotice> {
        if self.updates.is_empty() {
            return None;
        }
        Some(self.updates.remove(0))
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
