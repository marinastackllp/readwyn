use super::*;

#[test]
fn a_mount_that_reports_more_free_bytes_than_u64_holds_has_the_largest_free_space() {
    let space = space_of(1 << 62, 1 << 62, 4096);
    assert_eq!(
        space,
        Space {
            free: u64::MAX,
            total: u64::MAX,
        }
    );
}

#[test]
fn a_mount_that_reports_more_bytes_than_u64_holds_has_the_largest_total() {
    let space = space_of(0, 1 << 62, 4096);
    assert_eq!(
        space,
        Space {
            free: 0,
            total: u64::MAX,
        }
    );
}

#[test]
fn a_mount_of_a_usual_size_has_the_product_of_its_blocks() {
    let space = space_of(1000, 4000, 4096);
    assert_eq!(
        space,
        Space {
            free: 4_096_000,
            total: 16_384_000,
        }
    );
}
