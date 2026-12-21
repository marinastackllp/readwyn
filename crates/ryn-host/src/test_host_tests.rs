use super::*;

use std::sync::atomic::Ordering;

use ryn_api::{ErrorKind, ErrorMark, Timestamp};
use ryn_store::Event;

use crate::reading::rating_events;
use crate::store::{append, reading_state};
use crate::with_store;

fn book_added(book: u64, title: &str) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: title.to_owned(),
        authors: vec!["Someone".to_owned()],
        added_at: Timestamp(10),
    }
}

#[test]
fn a_library_of_the_test_host_keeps_what_a_step_appends() {
    let host = TestHost::new();
    let library = host.add_library("main");
    let rating = with_store(&host, &library, |store| {
        append(store, vec![book_added(1, "Dune")])?;
        let state = reading_state(store, BookId(1))?;
        append(
            store,
            rating_events(BookId(1), &state, Some(14), Timestamp(20))?,
        )?;
        Ok(reading_state(store, BookId(1))?.rating)
    })
    .unwrap();
    assert_eq!(rating, Some(14));

    // The next step finds the same store, and a book that is not there is gone.
    let again = with_store(&host, &library, |store| {
        Ok(reading_state(store, BookId(1))?.rating)
    })
    .unwrap();
    assert_eq!(again, Some(14));
    let gone = with_store(&host, &library, |store| reading_state(store, BookId(2)));
    assert_eq!(gone.unwrap_err().kind, ErrorKind::NotFound);
}

#[test]
fn the_test_host_gives_the_detail_of_the_cache() {
    let host = TestHost::new();
    let library = host.add_library("main");
    let (title, missing) = with_store(&host, &library, |store| {
        append(store, vec![book_added(1, "Dune")])?;
        let title = host.detail(store, BookId(1))?.row.title;
        Ok((title, host.detail(store, BookId(2)).is_err()))
    })
    .unwrap();
    assert_eq!(title, "Dune");
    assert!(missing);
}

#[test]
fn a_released_test_host_refuses_the_store() {
    let host = TestHost::new();
    let library = host.add_library("main");
    host.released.store(true, Ordering::SeqCst);
    let refused = host.store(&library).err().unwrap();
    assert_eq!(refused.mark, Some(ErrorMark::LibrariesClosed));
    assert!(host.store(&LibraryId("other".to_owned())).is_err());
}

/// A host of an area test: the state of the area beside the test host.
struct Wrapper {
    host: TestHost,
}

crate::forward_host!(Wrapper, host);

/// The address of the value of an `Arc`, without the metadata of a trait object.
fn address<T: ?Sized>(value: &Arc<T>) -> *const u8 {
    Arc::as_ptr(value).cast::<u8>()
}

#[test]
fn the_macro_forwards_each_method_of_host() {
    let wrapper = Wrapper {
        host: TestHost::new(),
    };
    let library = wrapper.host.add_library("main");
    let inner = &wrapper.host;
    let host: &dyn Host = &wrapper;

    assert!(std::ptr::eq(host.paths(), &inner.paths));
    assert_eq!(address(&host.clock()), address(&inner.clock));
    assert_eq!(address(&host.http()), address(&inner.http));
    assert_eq!(host.owner(), "owner");
    assert_eq!(host.device_id(), "device");
    assert_eq!(host.library(&library).unwrap().name, "main");
    assert!(host.store_slot(&library).is_some());
    assert_eq!(
        address(&host.store(&library).unwrap()),
        address(&inner.store(&library).unwrap())
    );
    // Not UI text: an error of a test.
    let error = ApiError::other("an error of a step");
    assert_eq!(host.refine_store_error(&library, error.clone()), error);
    let title = with_store(host, &library, |store| {
        append(store, vec![book_added(1, "Dune")])?;
        Ok(host.detail(store, BookId(1))?.row.title)
    })
    .unwrap();
    assert_eq!(title, "Dune");
    let path = inner.paths.app_support.clone();
    assert!(host.open_access(&path));
    host.sandbox_open(&path);
    host.sandbox_forget(&path);
    assert!(host.refuse_if_released().is_ok());
    inner.released.store(true, Ordering::SeqCst);
    assert!(host.refuse_if_released().is_err());
}
