use super::*;

/// The step `nextest` of the gate and the step of the daily set run the same profile on the
/// same packages, and their filters are a set and its complement: each test of the profile
/// `container` runs in one of them, and none in both.
#[test]
fn the_gate_and_the_daily_set_split_the_tests_of_the_container() {
    let (name, gate) = crate::land::GATE[3];
    assert_eq!(name, "nextest");
    let (daily_name, daily) = DAILY_STEP;
    assert_eq!(daily_name, "daily");
    let (gate_filter, gate_rest) = gate.split_last().expect("the words of the gate");
    let (daily_filter, daily_rest) = daily.split_last().expect("the words of the daily set");
    assert_eq!(gate_rest, daily_rest);
    assert_eq!(gate_rest.last(), Some(&"-E"));
    assert_eq!(*daily_filter, DAILY);
    assert_eq!(*gate_filter, format!("not ({DAILY})"));
    assert_eq!(gate.iter().filter(|w| **w == "-E").count(), 1);
}
