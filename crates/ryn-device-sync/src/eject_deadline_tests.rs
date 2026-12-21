use std::time::Duration;

use super::Failure;

/// An eject that hangs says so, and is not a busy device: the app does not try it again.
#[test]
fn a_timed_out_eject_says_so_and_is_not_busy() {
    let failure = Failure::TimedOut(super::UNMOUNT_DEADLINE);
    assert!(!failure.is_busy());
    assert_eq!(
        failure.error().message,
        ryn_text::text!("core-device-eject-timed-out")
    );
}

/// An eject and an unmount write the buffered data to a slow card first: they get 120 s.
/// The power-off after the unmount has nothing left to write.
#[test]
fn the_deadlines_give_a_slow_card_time_to_write() {
    assert_eq!(super::EJECT_DEADLINE, Duration::from_secs(120));
    assert_eq!(super::UNMOUNT_DEADLINE, Duration::from_secs(120));
    assert_eq!(super::POWER_OFF_DEADLINE, Duration::from_secs(30));
}

/// A system program that never ends is killed at its deadline, and the eject fails.
// The test runs `sleep`, which only a Unix system has.
#[cfg(unix)]
#[test]
fn a_program_that_does_not_end_is_killed_at_its_deadline() {
    let start = std::time::Instant::now();
    let deadline = Duration::from_millis(200);
    let result = super::output_of("sleep", &[std::ffi::OsStr::new("30")], deadline);
    assert_eq!(result, Err(Failure::TimedOut(deadline)));
    assert!(start.elapsed() < Duration::from_secs(5));
}

/// A program that does not exist does not start.
#[test]
fn a_program_that_does_not_exist_does_not_start() {
    let result = super::output_of(
        "/nonexistent/readwyn-no-such-eject",
        &[],
        Duration::from_secs(5),
    );
    assert!(matches!(result, Err(Failure::NotStarted(_))), "{result:?}");
}
