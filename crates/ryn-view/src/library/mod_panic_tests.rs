use super::*;

#[test]
fn the_longest_import_estimate_rounds_to_hours() {
    assert_eq!(
        estimate_line(u64::MAX),
        "About 5124095576030431 hours for this library."
    );
}
