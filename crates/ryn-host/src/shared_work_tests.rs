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
        std::thread::sleep(Duration::from_millis(1));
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
    let states = Arc::new(AtomicU32::new(0));
    let asked = states.clone();
    let second = work.share(
        move || {
            asked.fetch_add(1, Ordering::SeqCst);
            1
        },
        Arc::clone(&next),
    );
    assert_eq!(work.elsewhere(), Some(Elsewhere::Runs(1)));
    wait("two looks at the stop", || {
        states.load(Ordering::SeqCst) > 2 || next.load(Ordering::SeqCst)
    });
    second.end(None);
    drop(lock);
    assert!(!next.load(Ordering::SeqCst));
}

thread_local! {
    static ENDS_AT_THE_READ: std::cell::RefCell<Option<Sharing>> = const { std::cell::RefCell::new(None) };
}

struct StateOfAnEnd;

impl<'de> serde::Deserialize<'de> for StateOfAnEnd {
    fn deserialize<D: serde::Deserializer<'de>>(state: D) -> Result<Self, D::Error> {
        serde::de::IgnoredAny::deserialize(state)?;
        if let Some(sharing) = ENDS_AT_THE_READ.take() {
            sharing.end(None);
        }
        Ok(StateOfAnEnd)
    }
}

#[test]
fn a_stopped_run_that_ends_during_a_read_does_not_show_again() {
    let (_dir, work) = work();
    let _lock = hold_of(&work);
    let sharing = work.share(|| 1, Arc::default());
    work.stop();
    ENDS_AT_THE_READ.set(Some(sharing));
    assert!(work.elsewhere::<StateOfAnEnd>().is_none());
}

#[test]
fn a_stop_that_waits_returns_after_the_end_of_the_work_or_at_its_limit() {
    let (_dir, work) = work();
    let stop = Arc::new(AtomicBool::new(false));
    let lock = hold_of(&work);
    let sharing = work.share(|| 1, stop.clone());
    work.stop();
    work.wait_for_the_end(Duration::ZERO);
    assert!(work.is_held(), "the work still runs at the limit");
    let worker = std::thread::spawn(move || {
        wait("the stop", || stop.load(Ordering::SeqCst));
        sharing.end(None);
        drop(lock);
    });
    work.wait_for_the_end(Duration::from_secs(10));
    assert!(!work.is_held(), "the work ended before the return");
    worker.join().expect("the work");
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
