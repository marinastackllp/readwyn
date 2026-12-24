use std::sync::OnceLock;

use ryn_host::Host;

use super::*;
use crate::support::{TestAddHost, no_spine};

static STORE: OnceLock<Arc<StoreLock>> = OnceLock::new();

const COMIC: BookId = BookId(1);

fn removes_the_comic(_: &Path, _: &str, _: &Path, _: &ComicScan) -> ApiResult<()> {
    let mut store = lock_store(STORE.get().unwrap())?;
    store
        .append(vec![Event::BookRemoved { book: COMIC }])
        .map(|_| ())
        .map_err(store_error)
}

#[test]
fn a_comic_that_the_user_removes_while_its_copy_is_made_does_not_stop_the_import() {
    let host = TestAddHost::new();
    let library = host.host.add_library("main");
    let store = STORE.get_or_init(|| host.store(&library).unwrap());
    let bytes = ryn_fixtures::books::cbz("Night Tram", "Ines Okafor", 3);
    let blob = {
        let mut store = lock_store(store).unwrap();
        let blob = store.blobs().put_bytes(&bytes, "cbz").unwrap();
        let added_at = store.now();
        store
            .append(vec![
                Event::BookAdded {
                    book: COMIC,
                    title: "Night Tram".to_owned(),
                    authors: vec!["Ines Okafor".to_owned()],
                    added_at,
                },
                Event::FormatAdded {
                    book: COMIC,
                    format: Format::Cbz,
                    blob: blob.clone(),
                    size: bytes.len() as u64,
                    original_name: None,
                },
            ])
            .unwrap();
        blob
    };
    let hooks = Hooks {
        spine: no_spine,
        spine_event: |_, _, _| unreachable!(),
        keep_comic_in: removes_the_comic,
        detail: |store, book| {
            store
                .cache()
                .book(book, store.blobs())
                .map_err(store_error)?
                .ok_or_else(|| ApiError::not_found("the book is gone"))
        },
    };
    let comics = tempfile::tempdir().unwrap();
    let counted = count_comic_pages(store, COMIC, Format::Cbz, &blob, comics.path(), &hooks);
    assert!(
        !lock_store(store)
            .unwrap()
            .cache()
            .book_exists(COMIC)
            .unwrap()
    );
    assert_eq!(counted, Ok(()));
}
