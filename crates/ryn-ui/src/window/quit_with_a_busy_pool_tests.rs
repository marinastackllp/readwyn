use std::sync::mpsc::channel;

use ryn_api::{BookId, LibraryId, PartialBackend};

use super::*;

struct Nothing;

impl PartialBackend for Nothing {}

/// The end of the app stores it, and so must the quit that waits for it.
#[test]
fn a_quit_stores_a_change_while_each_thread_of_the_pool_hangs() {
    let stores = OpenStores::with_limit(Duration::from_millis(20));
    let (hangs, released) = channel::<()>();
    let hanging = stores.begin_change(Touched::default(), move |_| released.recv().is_err());
    let of_the_voice = Touched::voice(&LibraryId("home".into()), BookId(1));
    let voice = stores.begin_change_without_limit(of_the_voice, |_| ());
    let (changed, changes) = unbounded();
    stores.begin_quit(move || {
        let _ = changed.unbounded_send(());
    });
    let awaited = [
        (hanging.without_reply(), true),
        (voice.without_reply(), false),
    ];
    let awaited = awaited.map(|(store, has_limit)| Awaited { store, has_limit });
    let executor = gpui::BackgroundExecutor::with_a_busy_pool();
    let quit = end_or_pass(
        Arc::new(Nothing),
        stores,
        awaited.to_vec(),
        changes,
        executor,
    );
    let (tell, goes_on) = channel();
    std::thread::spawn(move || {
        futures::executor::block_on(quit);
        tell.send(()).unwrap();
    });
    let goes_on = goes_on.recv_timeout(Duration::from_secs(10));
    assert!(goes_on.is_ok(), "the quit waits for the pool");
    assert_eq!(voice.take_reply(), Some(()));
    assert!(hanging.without_reply().is_passed());
    drop(hangs);
}
