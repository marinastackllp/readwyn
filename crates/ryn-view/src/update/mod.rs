pub mod actions;

use ryn_api::UpdateNotice;

use crate::state::ViewState;

impl ViewState {
    pub fn apply_updates(&mut self, notices: Vec<UpdateNotice>) {
        self.updates = notices;
    }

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
