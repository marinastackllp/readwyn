use std::sync::atomic::AtomicU32;

use super::*;
use crate::downloads::{Hold, hold};

fn work() -> (tempfile::TempDir, SharedWork) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let work = SharedWork::new(dir.path().join("one.lock"));
    (dir, work)
}

fn hold_of(work: &SharedWork) -> Hold {
    let held = hold(work.lock(), &AtomicBool::new(false));
    held.expect("the lock file opens").expect("the lock")
}

fn wait(what: &str, done: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn the_state_follows_the_work_and_ends_with_it() {
    let (_dir, work) = work();
    let done = Arc::new(AtomicU32::new(1));
    let lock = hold_of(&work);
    let shown = done.clone();
    let sharing = work.share(move || shown.load(Ordering::SeqCst), Arc::default());
    assert_eq!(work.elsewhere(), Some(Elsewhere::Runs(1)));
    done.store(2, Ordering::SeqCst);
    wait("the new state", || {
        work.elsewhere() == Some(Elsewhere::Runs(2))
    });
    sharing.end(None);
    drop(lock);
    assert_eq!(work.elsewhere::<u32>(), None);
}

#[test]
fn a_stop_reaches_its_run_and_not_the_next_one() {
    let (_dir, work) = work();
    let (stop, next) = (Arc::new(AtomicBool::new(false)), Arc::default());
    let lock = hold_of(&work);
    let first = work.share(|| 1, stop.clone());
    work.stop();
    assert_eq!(work.elsewhere::<u32>(), None);
    wait("the stop", || stop.load(Ordering::SeqCst));
    first.end(Some("a failure of the stop"));
    assert_eq!(work.elsewhere::<u32>(), None);
    let second = work.share(|| 1, Arc::clone(&next));
    assert_eq!(work.elsewhere(), Some(Elsewhere::Runs(1)));
    std::thread::sleep(STEP * 2);
    second.end(None);
    drop(lock);
    assert!(!next.load(Ordering::SeqCst));
}

#[test]
fn the_work_of_a_process_that_was_killed_does_not_run() {
    let (_dir, work) = work();
    let lock = hold_of(&work);
    drop(work.share(|| 1, Arc::default()));
    assert_eq!(work.elsewhere(), Some(Elsewhere::Runs(1)));
    drop(lock);
    assert_eq!(work.elsewhere::<u32>(), None);
}

#[test]
fn a_failure_shows_for_twelve_hours() {
    let (_dir, work) = work();
    let lock = hold_of(&work);
    work.share(|| 1, Arc::default()).end(Some("no network"));
    drop(lock);
    let failed = Some(Elsewhere::<u32>::Failed("no network".to_owned()));
    assert_eq!(work.elsewhere(), failed);
    let end = |hours: u64| {
        let file = OpenOptions::new().write(true).open(work.state_file());
        let time = SystemTime::now() - Duration::from_secs(hours * 60 * 60);
        file.and_then(|file| file.set_modified(time))
            .expect("the time of the state file");
    };
    end(11);
    assert_eq!(work.elsewhere(), failed);
    end(13);
    assert_eq!(work.elsewhere::<u32>(), None);
}
