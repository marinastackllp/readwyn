//! The glue of `ryn-spines`: `impl SpinesHost for Core`, and the new spine of an edit of
//! details, which reads the spine as `DetailCalls::spine_image` does.

use ryn_api::{ApiResult, BookId, LibraryId, SpinePreview};
use ryn_spines::{SpinesFields, SpinesHost};

use crate::Core;

impl SpinesHost for Core {
    fn spines_fields(&self) -> &SpinesFields {
        &self.spines_fields
    }
}

impl Core {
    /// The new spine of `edit`, read before the store is taken: `None` if the edit does not
    /// change the spine, `Some(None)` if it removes the spine.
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

/// The start of the core sweeps the folder of the kept spine images.
#[cfg(test)]
#[path = "spines_start_sweep_tests.rs"]
mod start_sweep_tests;
