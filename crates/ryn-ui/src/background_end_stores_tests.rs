use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use super::*;

struct Library;

impl ryn_api::PartialBackend for Library {}

#[test]
fn the_end_of_the_app_goes_on_after_the_limit_if_a_store_does_not_end() {
    let stores = OpenStores::default();
    let (go, wait) = channel::<()>();
    let _store = stores.begin(move |_| wait.recv());
    let backend: Arc<dyn Backend> = Arc::new(Library);
    let began = Instant::now();
    end_stores(&stores, &backend, Duration::from_millis(50));
    assert!(began.elapsed() >= Duration::from_millis(50));
    // The second end of a quit does not wait for it again.
    end_stores(&stores, &backend, Duration::from_secs(600));
    drop(go);
}

#[test]
fn the_end_of_the_app_waits_until_each_store_ended() {
    let stores = OpenStores::default();
    let (ends, end) = channel();
    for number in 0..3 {
        let ends = ends.clone();
        drop(stores.begin(move |_| ends.send(number)));
    }
    let backend: Arc<dyn Backend> = Arc::new(Library);
    end_stores(&stores, &backend, Duration::from_secs(600));
    assert_eq!(end.try_iter().collect::<Vec<_>>(), [0, 1, 2]);
}
