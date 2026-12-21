use parking_lot::Mutex;
use ryn_api::{PartialBackend, SpineKind};

use super::*;

/// A backend that answers only `library_3d_spines`: a printed spine for each book, and
/// it keeps the library and the books that it was asked.
#[derive(Default)]
struct Asked(Mutex<Vec<(LibraryId, Vec<BookId>)>>);

impl PartialBackend for Asked {
    fn library_3d_spines(
        &self,
        library: &LibraryId,
        books: &[BookId],
    ) -> ApiResult<Vec<Option<Library3dSpine>>> {
        self.0.lock().push((library.clone(), books.to_vec()));
        Ok(books
            .iter()
            .map(|_| {
                Some(Library3dSpine {
                    kind: SpineKind::Printed,
                    ink: None,
                    panel: None,
                    image: vec![9],
                })
            })
            .collect())
    }
}

#[test]
fn the_spines_come_from_the_backend_for_the_asked_books() {
    let backend = Asked::default();
    let library = LibraryId("home".to_owned());
    let books = [BookId(3), BookId(1)];
    let spines = spines(&backend, &library, &books).unwrap_or_default();
    assert_eq!(spines.len(), 2);
    assert!(spines.iter().all(Option::is_some));
    assert_eq!(*backend.0.lock(), vec![(library, books.to_vec())]);
}
