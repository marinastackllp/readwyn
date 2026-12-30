use std::time::{Duration, Instant};
#[cfg(target_os = "linux")]
use std::{collections::BTreeMap, ffi::OsString, sync::Mutex};

#[cfg(target_os = "linux")]
const LIMIT: Duration = Duration::from_secs(60);

#[cfg(target_os = "linux")]
static CALLERS: Mutex<Vec<OsString>> = Mutex::new(Vec::new());

/// In the place of a sleep: returns when each other thread of the process waits. The test needs
/// [`own_process!`](crate::own_process), because the tests of `cargo test` are such threads too.
#[cfg(target_os = "linux")]
pub fn until_the_other_threads_wait() {
    let link = std::fs::read_link("/proc/thread-self").expect("the thread has a folder");
    let caller = link.file_name().expect("the ID of the thread").to_owned();
    CALLERS.lock().unwrap().push(caller.clone());
    let began = Instant::now();
    let mut before = None;
    loop {
        let now = switches_of_the_waiting_threads();
        let nothing_ran_between = now == before;
        if now.is_some() && nothing_ran_between {
            break;
        }
        assert!(
            began.elapsed() < LIMIT,
            "a thread of the test runs for {LIMIT:?}"
        );
        before = now;
        std::thread::yield_now();
    }
    CALLERS.lock().unwrap().retain(|one| *one != caller);
}

#[cfg(target_os = "linux")]
fn switches_of_the_waiting_threads() -> Option<BTreeMap<OsString, String>> {
    let callers = CALLERS.lock().unwrap().clone();
    let threads = std::fs::read_dir("/proc/self/task").expect("the threads of the process");
    let mut switches = BTreeMap::new();
    for thread in threads {
        let thread = thread.expect("a thread of the process");
        if callers.contains(&thread.file_name()) {
            continue;
        }
        let Ok(status) = std::fs::read_to_string(thread.path().join("status")) else {
            continue;
        };
        let value = |name: &str| status.lines().find_map(|line| line.strip_prefix(name));
        if !value("State:")?.trim_start().starts_with('S') {
            return None;
        }
        let count = value("voluntary_ctxt_switches:")?.to_owned();
        switches.insert(thread.file_name(), count);
    }
    Some(switches)
}

#[cfg(not(target_os = "linux"))]
pub fn until_the_other_threads_wait() {
    std::thread::sleep(Duration::from_millis(100));
}

/// Takes a file lock that this process held before. Under `cargo test`, another test that starts a
/// process can hold a copy of the released lock for a moment.
pub fn until_the_lock_is_free<T>(mut try_take: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(lock) = try_take() {
            return lock;
        }
        assert!(Instant::now() < deadline, "the lock stays taken");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[cfg(test)]
#[path = "waits_tests.rs"]
mod tests;
