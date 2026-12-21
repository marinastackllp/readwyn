//! The glue of `ryn-platform`: the methods of `Core` that forward to it.

use ryn_api::UpdateNotice;
use ryn_platform::updates::ServerVersion;

use crate::Core;

impl Core {
    /// The notices of a new version, with the server that the app is connected to
    /// (`ryn_platform::updates::notices_with`).
    pub fn update_notices_with(&self, server: Option<&ServerVersion>) -> Vec<UpdateNotice> {
        ryn_platform::updates::notices_with(self, self.services.clock.now(), server)
    }
}
