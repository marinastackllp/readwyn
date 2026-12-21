use std::sync::{Barrier, Mutex};

use super::*;

/// The tests of the late reads count one static, so they run one at a time.
static SERIAL: Mutex<()> = Mutex::new(());

const SHORT: Duration = Duration::from_millis(50);
const LONG: Duration = Duration::from_secs(10);

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|poison| poison.into_inner())
}

fn wait_for_late_reads() {
    let start = Instant::now();
    while LATE.load(Ordering::SeqCst) > 0 {
        assert!(start.elapsed() < LONG, "a read stayed late");
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn both_steps_in_time_give_both_results() {
    let _serial = serial();
    let result = within(LONG, || Ok(1), || 2);
    assert_eq!(result, Ok((1, Some(2))));
}

#[test]
fn a_late_first_step_is_a_timeout() {
    let _serial = serial();
    let gate = Arc::new(Barrier::new(2));
    let late = gate.clone();
    let result = within(
        SHORT,
        move || {
            late.wait();
            Ok(1)
        },
        || 2,
    );
    assert_eq!(result, Err(PreviewError::TimedOut));
    gate.wait();
    wait_for_late_reads();
}

#[test]
fn a_late_second_step_keeps_the_first_result() {
    let _serial = serial();
    let gate = Arc::new(Barrier::new(2));
    let late = gate.clone();
    let start = Instant::now();
    let result = within(
        SHORT,
        || Ok(1),
        move || {
            late.wait();
            2
        },
    );
    assert_eq!(result, Ok((1, None)));
    assert!(start.elapsed() < LONG);
    gate.wait();
    wait_for_late_reads();
}

#[test]
fn an_error_of_the_first_step_skips_the_second() {
    let _serial = serial();
    let ran = Arc::new(Mutex::new(false));
    let flag = ran.clone();
    let result: Result<((), Option<()>), _> = within(
        LONG,
        || Err(PreviewError::TooLarge),
        move || *flag.lock().unwrap() = true,
    );
    assert_eq!(result, Err(PreviewError::TooLarge));
    wait_for_late_reads();
    assert!(!*ran.lock().unwrap());
}

#[test]
fn a_panic_of_the_first_step_is_an_error() {
    let _serial = serial();
    let result: Result<((), Option<()>), _> = within(LONG, || panic!("a bad file"), || ());
    assert!(matches!(result, Err(PreviewError::Unreadable(_))));
    wait_for_late_reads();
}

#[test]
fn a_panic_of_the_second_step_keeps_the_first_result() {
    let _serial = serial();
    let result: Result<(u8, Option<()>), _> = within(LONG, || Ok(1), || panic!("a bad text"));
    assert_eq!(result, Ok((1, None)));
    wait_for_late_reads();
}

#[test]
fn reads_past_their_limit_keep_a_new_read_from_starting() {
    let _serial = serial();
    let gate = Arc::new(Barrier::new(MAX_LATE + 1));
    for _ in 0..MAX_LATE {
        let late = gate.clone();
        let result = within(
            Duration::ZERO,
            move || {
                late.wait();
                Ok(())
            },
            || (),
        );
        assert_eq!(result, Err(PreviewError::TimedOut));
    }
    assert_eq!(within(LONG, || Ok(()), || ()), Err(PreviewError::Busy));
    gate.wait();
    wait_for_late_reads();
    assert_eq!(within(LONG, || Ok(()), || ()), Ok(((), Some(()))));
}
