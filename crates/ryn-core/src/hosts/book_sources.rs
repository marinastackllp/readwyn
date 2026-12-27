use std::sync::Weak;

use ryn_book_sources::{BookSourcesFields, BookSourcesHost, QueueLibraries};

use crate::Core;

impl BookSourcesHost for Core {
    fn book_sources_fields(&self) -> &BookSourcesFields {
        &self.book_sources_fields
    }
}

impl Core {
    /// The queue of the book downloads runs only in a process that calls it.
    pub fn set_queue_libraries(&self, libraries: Weak<dyn QueueLibraries>) {
        self.as_book_sources().set_queue_libraries(libraries);
    }

    pub(crate) fn as_book_sources(&self) -> &dyn BookSourcesHost {
        self
    }
}
