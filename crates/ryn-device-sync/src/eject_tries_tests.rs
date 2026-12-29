use std::cell::Cell;
use std::time::Duration;

use super::*;

#[test]
fn a_busy_device_gets_two_more_tries_and_another_refusal_none() {
    for (refusals, result, tries) in [
        (vec!["busy", "busy"], Ok(()), 3),
        (vec!["busy", "busy", "busy"], Err("busy"), 3),
        (vec!["failed"], Err("failed"), 1),
    ] {
        let made = Cell::new(0);
        let ejected = eject_with_tries(
            || {
                let refusal = refusals.get(made.get()).copied();
                made.set(made.get() + 1);
                refusal.map_or(Ok(()), Err)
            },
            |veto| *veto == "busy",
            Duration::ZERO,
        );
        assert_eq!((ejected, made.get()), (result, tries), "{refusals:?}");
    }
}
