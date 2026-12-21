use std::cell::Cell;
use std::time::Duration;

use super::*;

#[test]
fn a_busy_device_gets_two_more_tries() {
    let tries = Cell::new(0);
    let result = eject_with_tries(
        || {
            tries.set(tries.get() + 1);
            if tries.get() < 3 { Err("busy") } else { Ok(()) }
        },
        |v| *v == "busy",
        Duration::ZERO,
    );
    assert_eq!(result, Ok(()));
    assert_eq!(tries.get(), 3);
}

#[test]
fn a_device_that_stays_busy_gives_its_veto_after_three_tries() {
    let tries = Cell::new(0);
    let result = eject_with_tries(
        || {
            tries.set(tries.get() + 1);
            Err::<(), _>("busy")
        },
        |v| *v == "busy",
        Duration::ZERO,
    );
    assert_eq!(result, Err("busy"));
    assert_eq!(tries.get(), 3);
}

#[test]
fn another_refusal_returns_at_once() {
    let tries = Cell::new(0);
    let result = eject_with_tries(
        || {
            tries.set(tries.get() + 1);
            Err::<(), _>("failed")
        },
        |v| *v == "busy",
        Duration::ZERO,
    );
    assert_eq!(result, Err("failed"));
    assert_eq!(tries.get(), 1);
}
