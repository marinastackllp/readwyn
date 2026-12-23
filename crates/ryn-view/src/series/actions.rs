use ryn_api::{ApiResult, Backend, SeriesPage};

use super::state::SeriesRequest;

pub fn load_series(backend: &dyn Backend, request: &SeriesRequest) -> ApiResult<SeriesPage> {
    backend.series_page(&request.library, &request.series)
}
