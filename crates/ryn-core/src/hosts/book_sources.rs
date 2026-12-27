use ryn_book_sources::{BookSourcesFields, BookSourcesHost};

use crate::Core;

impl BookSourcesHost for Core {
    fn book_sources_fields(&self) -> &BookSourcesFields {
        &self.book_sources_fields
    }
}

impl Core {
    pub(crate) fn as_book_sources(&self) -> &dyn BookSourcesHost {
        self
    }
}
