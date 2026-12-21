//! The backend calls of the first-run sheet: the reader settings that "Easy-to-read
//! books" and "Stronger contrast" change.

use ryn_api::{ApiResult, Backend, ReaderSettings};

pub fn load_reader(backend: &dyn Backend) -> ApiResult<ReaderSettings> {
    backend.reader_settings()
}

pub fn set_reader(backend: &dyn Backend, settings: ReaderSettings) -> ApiResult<()> {
    backend.set_reader_settings(settings)
}
