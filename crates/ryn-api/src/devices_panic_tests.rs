use super::*;

#[test]
fn the_total_of_the_sync_counts_stops_at_the_largest_count() {
    let counts = SyncCounts {
        from_device: ChangeCount {
            changes: u32::MAX,
            books: 1,
        },
        to_device: ChangeCount {
            changes: 1,
            books: 1,
        },
    };
    assert_eq!(counts.total(), u32::MAX);
}
