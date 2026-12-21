use super::*;

fn checks(counts: &[u32]) -> Vec<CheckCount> {
    counts
        .iter()
        .map(|&count| CheckCount {
            check: Check::Case,
            count,
            ignored: 0,
        })
        .collect()
}

#[test]
fn the_total_of_the_library_health_stops_at_the_largest_count() {
    let health = LibraryHealth {
        duplicate_count: u32::MAX,
        checks: checks(&[1]),
        ..Default::default()
    };
    assert_eq!(health.total(), u32::MAX);
    let health = LibraryHealth {
        duplicate_count: 0,
        checks: checks(&[u32::MAX, u32::MAX]),
        ..Default::default()
    };
    assert_eq!(health.total(), u32::MAX);
}
