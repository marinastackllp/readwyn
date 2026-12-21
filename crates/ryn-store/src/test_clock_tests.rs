use super::*;

#[test]
fn the_step_clock_moves_on_by_its_step_at_each_read() {
    let clock = StepClock::at(1_000, 1);
    assert_eq!(clock.now(), Timestamp(1_000));
    assert_eq!(clock.now(), Timestamp(1_001));
    clock.advance(60);
    assert_eq!(clock.now(), Timestamp(61_002));
    clock.set(5_000);
    assert_eq!(clock.now(), Timestamp(5_000));
    assert_eq!(clock.now(), Timestamp(5_001));

    let seconds = StepClock::at(1_000, 1_000);
    assert_eq!(seconds.now(), Timestamp(1_000));
    assert_eq!(seconds.now(), Timestamp(2_000));
}
