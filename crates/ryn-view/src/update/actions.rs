//! The backend calls of the notice of a new version.

use ryn_api::{ApiResult, Backend, UpdateNotice};

/// Reads the notices. The backend answers from its last check within the day.
pub fn load_updates(backend: &dyn Backend) -> ApiResult<Vec<UpdateNotice>> {
    backend.update_notices()
}

/// "Later": hides `notice` until the next version.
pub fn later_update(backend: &dyn Backend, notice: &UpdateNotice) -> ApiResult<()> {
    backend.dismiss_update(notice.kind, &notice.version)
}
