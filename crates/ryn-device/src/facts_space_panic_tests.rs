use super::*;

#[test]
fn the_space_of_a_mount_is_the_product_of_its_blocks_up_to_the_largest_number() {
    for (available, blocks, free, total) in [
        (1_000, 4_000, 4_096_000, 16_384_000),
        (1 << 62, 1 << 62, u64::MAX, u64::MAX),
        (0, 1 << 62, 0, u64::MAX),
    ] {
        let space = space_of(available, blocks, 4096);
        assert_eq!(space, Space { free, total }, "{available} of {blocks}");
    }
}
