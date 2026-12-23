use ryn_api::{ApiResult, Backend, UpdateNotice};

pub fn load_updates(backend: &dyn Backend) -> ApiResult<Vec<UpdateNotice>> {
    backend.update_notices()
}

pub fn later_update(backend: &dyn Backend, notice: &UpdateNotice) -> ApiResult<()> {
    backend.dismiss_update(notice.kind, &notice.version)
}
