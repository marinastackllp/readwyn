use super::*;

use std::sync::atomic::Ordering;

use ryn_api::{ErrorMark, Timestamp};
use ryn_store::Event;

use crate::store::append;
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
fn a_released_test_host_refuses_the_store() {
    let host = TestHost::new();
    let library = host.add_library("main");
    host.released.store(true, Ordering::SeqCst);
    let refused = host.store(&library).err().unwrap();
    assert_eq!(refused.mark, Some(ErrorMark::LibrariesClosed));
    assert!(host.store(&LibraryId("other".to_owned())).is_err());
}

struct Wrapper {
    host: TestHost,
}

crate::forward_host!(Wrapper, host);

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
