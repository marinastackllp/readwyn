use std::sync::mpsc::Receiver;
use std::thread;
use std::time::Duration;

/// The time is only for a fault: without the signal the test fails and does not hang.
pub fn signal(from: &Receiver<()>) {
    from.recv_timeout(Duration::from_secs(30)).unwrap();
}

/// Work that does not wait is over before many later threads are.
pub fn is_over_soon(is_over: impl Fn() -> bool) -> bool {
    (0..100).any(|_| {
        thread::spawn(|| {}).join().unwrap();
        is_over()
    })
}
