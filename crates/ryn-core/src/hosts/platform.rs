use ryn_api::UpdateNotice;
use ryn_platform::updates::ServerVersion;

use crate::Core;

impl Core {
    pub fn update_notices_with(&self, server: Option<&ServerVersion>) -> Vec<UpdateNotice> {
        ryn_platform::updates::notices_with(self, self.services.clock.now(), server)
    }
}
