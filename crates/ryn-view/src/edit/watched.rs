use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::server::ChosenServer;
use ryn_api::*;

use super::writes::{DetailWrites, Writing, Written};

/// Each call of the app goes through it, so no caller has to mark its write for the sheet "Edit
/// details".
pub struct WatchedBackend {
    inner: Arc<dyn Backend>,
    writes: DetailWrites,
}

impl WatchedBackend {
    pub fn new(inner: Arc<dyn Backend>, writes: DetailWrites) -> Self {
        WatchedBackend { inner, writes }
    }

    fn begin(&self, written: Option<Written>) -> Option<Writing> {
        written.map(|written| self.writes.begin(written))
    }
}

/// The start of a find of covers or details writes nothing: only its save does.
macro_rules! written_by {
    (edit_details $library:ident $book:ident $edit:ident) => {
        Some(Written::Books(vec![$book]))
    };
    (fetch_metadata $library:ident $book:ident) => {
        Some(Written::Books(vec![$book]))
    };
    (count_words $library:ident $book:ident) => {
        Some(Written::Books(vec![$book]))
    };
    (edit_books $library:ident $books:ident $edit:ident) => {
        Some(Written::Books($books.to_vec()))
    };
    (apply_found_covers $job:ident $books:ident) => {
        Some(Written::Books($books.to_vec()))
    };
    (apply_found_details $job:ident $picks:ident) => {
        Some(Written::Books(
            $picks.iter().map(|pick| pick.book).collect(),
        ))
    };
    (apply_fix $library:ident $changes:ident) => {
        Some(Written::Books(
            $changes.iter().map(|fix| fix.book).collect(),
        ))
    };
    (merge_duplicates $library:ident $merge:ident) => {
        Some(Written::Books(vec![$merge.keep]))
    };
    (add_books $($arg:ident)*) => {
        Some(Written::AnyBook)
    };
    (add_reviewed $($arg:ident)*) => {
        Some(Written::AnyBook)
    };
    (apply_device_sync $($arg:ident)*) => {
        Some(Written::AnyBook)
    };
    (import_calibre $($arg:ident)*) => {
        Some(Written::AnyBook)
    };
    (import_device_books $($arg:ident)*) => {
        Some(Written::AnyBook)
    };
    (import_goodreads $($arg:ident)*) => {
        Some(Written::AnyBook)
    };
    (sync_service $($arg:ident)*) => {
        Some(Written::AnyBook)
    };
    ($other:ident $($arg:ident)*) => {
        None
    };
}

/// An import goes on after the call that starts it.
macro_rules! note_imports {
    (start_import $writes:expr, $asked:ident, $answer:ident) => {
        if let Ok(job) = &$answer {
            $writes.import_began(job.id);
        }
    };
    (jobs $writes:expr, $asked:ident, $answer:ident) => {
        if let Ok(jobs) = &$answer {
            $writes.jobs_listed($asked, jobs);
        }
    };
    ($other:ident $writes:expr, $asked:ident, $answer:ident) => {};
}

macro_rules! define_watched {
    ($(
        $area:ident {
            $(#[$area_doc:meta])*
            plain {$(
                $(#[$plain_doc:meta])*
                $level:ident $path:ident $variant:ident
                fn $plain:ident(
                    &$plain_self:ident $(, $($arg:ident: $mode:ident $($ty:ty)?),+ $(,)?)?
                ) -> $plain_ret:ty $(= $plain_fake:expr)?;
            )*}
            special {$(
                $(#[$special_doc:meta])*
                fn $special:ident(
                    &$special_self:ident $(, $param:ident: $param_ty:ty)* $(,)?
                ) -> $special_ret:ty $(= $special_fake:expr)?;
            )*}
        }
    )*) => {$(
        impl $area for WatchedBackend {
            $(
                fn $plain(
                    &self $(, $($arg: ryn_api::call_arg!(signature $mode $($ty)?)),+)?
                ) -> $plain_ret {
                    let _writing = self.begin(written_by!($plain $($($arg)+)?));
                    self.inner.$plain($($($arg),+)?)
                }
            )*
            $(
                fn $special(&self $(, $param: $param_ty)*) -> $special_ret {
                    let _writing = self.begin(written_by!($special $($param)*));
                    let _asked = self.writes.now();
                    let answer = self.inner.$special($($param),*);
                    note_imports!($special self.writes, _asked, answer);
                    answer
                }
            )*
        }
    )*};
}

ryn_api::backend_calls!(define_watched);

#[cfg(test)]
#[path = "watched_tests.rs"]
mod tests;
