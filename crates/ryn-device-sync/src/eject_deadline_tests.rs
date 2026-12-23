use std::time::Duration;

use super::Failure;

#[test]
fn a_timed_out_eject_says_so_and_is_not_busy() {
    let failure = Failure::TimedOut(super::UNMOUNT_DEADLINE);
    assert!(!failure.is_busy());
    assert_eq!(
        failure.error().message,
        ryn_text::text!("core-device-eject-timed-out")
    );
}

#[test]
fn the_deadlines_give_a_slow_card_time_to_write() {
    assert_eq!(super::EJECT_DEADLINE, Duration::from_secs(120));
    assert_eq!(super::UNMOUNT_DEADLINE, Duration::from_secs(120));
    assert_eq!(super::POWER_OFF_DEADLINE, Duration::from_secs(30));
}

#[cfg(unix)]
#[test]
fn a_program_that_does_not_end_is_killed_at_its_deadline() {
    let start = std::time::Instant::now();
    let deadline = Duration::from_millis(200);
    let result = super::output_of("sleep", &[std::ffi::OsStr::new("30")], deadline);
    assert_eq!(result, Err(Failure::TimedOut(deadline)));
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_program_that_does_not_exist_does_not_start() {
    let result = super::output_of(
        "/nonexistent/readwyn-no-such-eject",
        &[],
        Duration::from_secs(5),
    );
    assert!(matches!(result, Err(Failure::NotStarted(_))), "{result:?}");
}
