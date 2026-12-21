use super::*;

#[test]
fn the_speed_starts_at_the_default_and_moves_to_the_history() {
    assert_eq!(words_per_minute(0, 0), 250.0);
    // Ten minutes at 350 words a minute: halfway.
    assert_eq!(words_per_minute(3_500, 600), 300.0);
    // Ten hours at 350 words a minute: nearly 350.
    assert!((words_per_minute(210_000, 36_000) - 350.0).abs() < 2.0);
}

#[test]
fn the_time_is_rounded_up_to_the_second() {
    assert_eq!(seconds_for(250, 250.0), 60);
    assert_eq!(seconds_for(1, 250.0), 1);
    assert_eq!(seconds_for(0, 250.0), 0);
}
