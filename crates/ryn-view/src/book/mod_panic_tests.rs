use super::tests::middlemarch;
use super::*;

#[test]
fn the_longest_time_left_rounds_to_hours() {
    assert_eq!(about(u64::MAX), "about 5124095576030431 h");
    let mut detail = middlemarch();
    detail.time_left_seconds = Some(u64::MAX);
    let left = stats(&detail).pop().unwrap();
    assert_eq!(
        (left.value.as_str(), left.label.as_str()),
        ("about 5124095576030431 h", "left")
    );
}
