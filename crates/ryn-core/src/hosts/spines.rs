use ryn_api::{ApiResult, BookId, LibraryId, SpinePreview};
use ryn_spines::{SpinesFields, SpinesHost};

use crate::Core;

impl SpinesHost for Core {
    fn spines_fields(&self) -> &SpinesFields {
        &self.spines_fields
    }
}

impl Core {
    pub(crate) fn spine_edit_preview(
        &self,
        library: &LibraryId,
        book: BookId,
        edit: &ryn_api::BookEdit,
    ) -> ApiResult<Option<Option<SpinePreview>>> {
        use ryn_api::calls::*;
        let Some(source) = &edit.spine else {
            return Ok(None);
        };
        Ok(Some(match source {
            None => None,
            Some(source) => Some(self.spine_image(library, book, source)?),
        }))
    }
}

#[cfg(test)]
#[path = "spines_start_sweep_tests.rs"]
mod start_sweep_tests;
