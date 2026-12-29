use std::thread::{Scope, ScopedJoinHandle};

/// Starts `call` in a thread, and returns when the thread waits (for a lock, or for another
/// thread) or has ended.
#[cfg(target_os = "linux")]
pub fn spawn_until_it_waits<'scope, T: Send + 'scope>(
    scope: &'scope Scope<'scope, '_>,
    call: impl FnOnce() -> T + Send + 'scope,
) -> ScopedJoinHandle<'scope, T> {
    let (send, id) = std::sync::mpsc::channel();
    let thread = scope.spawn(move || {
        // SAFETY: gettid has no preconditions.
        send.send(unsafe { libc::gettid() }).unwrap();
        call()
    });
    let stat = format!("/proc/self/task/{}/stat", id.recv().unwrap());
    let sleeps = || {
        let stat = std::fs::read_to_string(&stat).unwrap_or_default();
        // The name of the thread, which is in parentheses, can hold each character.
        stat.rsplit_once(") ")
            .is_none_or(|(_, state)| state.starts_with('S'))
    };
    while !thread.is_finished() && !sleeps() {
        std::thread::yield_now();
    }
    thread
}

/// No call of these systems tells simply that a thread waits.
#[cfg(not(target_os = "linux"))]
pub fn spawn_until_it_waits<'scope, T: Send + 'scope>(
    scope: &'scope Scope<'scope, '_>,
    call: impl FnOnce() -> T + Send + 'scope,
) -> ScopedJoinHandle<'scope, T> {
    let thread = scope.spawn(call);
    std::thread::sleep(std::time::Duration::from_millis(100));
    thread
}
