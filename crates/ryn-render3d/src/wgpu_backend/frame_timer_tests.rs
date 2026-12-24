use super::*;

fn ticks(start: u64, end: u64) -> Vec<u8> {
    [start.to_le_bytes(), end.to_le_bytes()].concat()
}

#[test]
fn the_time_of_a_frame_runs_from_its_first_tick_to_its_last() {
    assert_eq!(elapsed_ms(&ticks(1_000_000, 6_000_000), 2.0), 10.0);
}

#[test]
fn a_counter_that_starts_again_gives_no_time() {
    assert_eq!(elapsed_ms(&ticks(u64::MAX, 5), 1.0), 0.0);
}
